// The two tools of a trial. A trial is a question that a measurement answers, asked before any decision to build
// (docs/process/feature-work.md, "The trial form").
//
// `l7r-gate trial-start <slug>` (`make trial SLUG=<slug>`) claims a feature number by [`crate::claim`] and writes the trial's
// brief as its `spec.md`, from `.tooling/templates/trial-template.md` (`**Form**: trial`). The trial is measured first and
// reviewed once, when its evidence is fixed and its status turns Done: a review made while the evidence still changes has to be
// made again.
//
// `l7r-gate trial-review <n>` (`make trial-review F=<n>`) makes the bundle of that one review and prints its dispatch, for
// spec-fidelity's MODE 2. The research files record each measurement's output beside its figure, so the review of a trial that
// landed no engine code checks a figure against that output and runs a command again only where the output is missing or
// disagrees; a trial whose code lands is reviewed in full. The bundle (`trial-review-<NNN>/`) holds the brief, `request.md`,
// every `research/*.md` and `*.json`, and a `MANIFEST.md`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::py_text::strip;
use l7r_base::tooling_home;
use l7r_gate_core::Reply;
use l7r_records::features::{lookup, splitlines};

use crate::{raised, read_strict, reply};

const REQUEST: &str =
    "# Feature {n} - the GM's request, verbatim\n\n> [the GM's words, verbatim]\n";

// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted
// The trial brief and the request stub written into a claimed feature `directory`. Its approval line carries `approved`, the GM's
// words verbatim, when given, so that the approval guard passes the brief's first commit.
fn brief(directory: &Path, today: &str, template: &Path, approved: &str) -> Result<(), String> {
    let name = directory
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let head = name.split('-').next().unwrap_or("");
    let n: i128 = head
        .parse()
        .map_err(|_| format!("ValueError: invalid literal for int() with base 10: '{head}'"))?;
    let mut text = read_strict(template)?
        .replace("[DATE]", today)
        .replace("[N]", &n.to_string());
    if !strip(approved).is_empty() {
        let words = strip(approved).replace('"', "'");
        text = text.replace("\"[his words, verbatim]\"", &format!("\"{words}\""));
    }
    let write =
        |p: PathBuf, t: &str| std::fs::write(&p, t).map_err(|e| format!("{}: {e}", p.display()));
    write(directory.join("spec.md"), &text)?;
    if !directory.join("request.md").exists() {
        write(
            directory.join("request.md"),
            &REQUEST.replace("{n}", &n.to_string()),
        )?;
    }
    Ok(())
}

// `l7r-gate trial-start <slug>` over `tree`, `approved` the GM's words (`TRIAL_APPROVED`).
#[must_use]
pub fn start_cli(args: &[String], tree: &Path, approved: &str) -> Reply {
    if args.len() != 1 || strip(&args[0]).is_empty() {
        return reply(
            String::new(),
            "make trial: SLUG=<kebab-slug> is required - e.g. make trial SLUG=fewer-seat-candidates\n".to_owned(),
            2,
        );
    }
    let claimed = crate::claim::cli(&["--".to_owned(), args[0].clone()], tree);
    if claimed.code != 0 {
        return reply(String::new(), claimed.stderr, claimed.code);
    }
    let name = claimed
        .stdout
        .lines()
        .last()
        .map(str::to_owned)
        .unwrap_or_default();
    let template = tooling_home::path(tree, "templates/trial-template.md");
    let dir = l7r_gate_core::spec_dir::dir(tree, &name);
    let home = lookup::place_of(&dir).1;
    if let Err(why) = brief(
        &dir,
        &l7r_gate_core::record::bundle::today(),
        &template,
        approved,
    ) {
        return raised("trial-start", String::new(), &claimed.stderr, &why);
    }
    reply(
        format!("{name}\n"),
        format!("{}trial: {home}/spec.md is the brief (**Form**: trial) - fill its question, rule and request.md; measure first; one review when Done\n", claimed.stderr),
        0,
    )
}

const INSTRUCTION: &str = "Each figure in the brief and its research is recorded with the command that measured it and its output (a fenced block beside it): CHECK each figure against the output recorded beside it, and re-run a command only where no output is recorded for it or the output disagrees with its figure.";

// What the Status line of a trial that landed no engine code says. Only such a trial's review is told to check the figures rather
// than measure again; one whose trial code lands takes the ordinary full review.
const STOPPED: [&str; 2] = ["set down", "stopped at the measurement"];

// Does the brief's Status open Done and say the trial was set down or stopped at the measurement?
fn measurement_only(spec_text: &str) -> bool {
    splitlines(spec_text)
        .into_iter()
        .find(|line| line.starts_with("**Status**:"))
        .is_some_and(|line| {
            let low = line.to_lowercase();
            strip(low.strip_prefix("**status**:").unwrap_or(&low)).starts_with("done")
                && STOPPED.iter().any(|s| low.contains(s))
        })
}

// The entries of `dir`, hidden ones among them, in path order.
fn listed(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", from.display()))
}

// The trial's brief, request and research copied into `out` and its MANIFEST written; the MANIFEST's path.
fn bundle(feature: &Path, out: &Path, stopped: bool) -> Result<PathBuf, String> {
    let fail = |e: std::io::Error| format!("{}: {e}", out.display());
    if out.exists() || out.is_symlink() {
        if out.is_dir() && !out.is_symlink() {
            std::fs::remove_dir_all(out).map_err(fail)?;
        } else {
            return Err(format!("NotADirectoryError: {}", out.display()));
        }
    }
    std::fs::create_dir_all(out.join("research")).map_err(fail)?;
    let names = ["spec.md", "request.md"];
    for name in names {
        if feature.join(name).is_file() {
            copy(&feature.join(name), &out.join(name))?;
        }
    }
    // the request whole, its parts too where it is split
    if !l7r_records::features::archive::request::parts(feature).is_empty() {
        let whole = l7r_records::features::archive::request::full(feature);
        std::fs::write(out.join("request.md"), whole).map_err(fail)?;
    }
    // the JSON a measurement wrote rides with its notes: without it the reviewer would have to run the measurement again to
    // check its tables
    let research: Vec<PathBuf> = if feature.join("research").is_dir() {
        listed(&feature.join("research"))
            .into_iter()
            .filter(|f| f.extension().is_some_and(|x| x == "md" || x == "json"))
            .collect()
    } else {
        Vec::new()
    };
    let mut files: Vec<String> = names
        .iter()
        .filter(|n| out.join(n).is_file())
        .map(|n| (*n).to_owned())
        .collect();
    for f in &research {
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        copy(f, &out.join("research").join(&name))?;
        files.push(format!("research/{name}"));
    }
    let feature_name = feature
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let manifest = format!(
        "# The one review of trial {feature_name}\n\nThe brief (`spec.md`, **Form**: trial) with its evidence fixed, and the GM's words (`request.md`).\n\n{}\n\nJudge whether the brief and its verdict do what the GM asked, and whether the verdict is the branch of the brief's own rule its measurement took.\n\n## Files\n\n{}",
        if stopped { INSTRUCTION } else { "Its spike lands engine code: review it in full, re-running what you need." },
        files.iter().fold(String::new(), |mut all, n| {
            let _ = writeln!(all, "- `{n}`");
            all
        })
    );
    std::fs::write(out.join("MANIFEST.md"), manifest).map_err(fail)?;
    Ok(out.join("MANIFEST.md"))
}

// `l7r-gate trial-review <n>` over `tree`, its bundle under `check_dir`.
#[must_use]
pub fn review_cli(args: &[String], tree: &Path, check_dir: &Path) -> Reply {
    let refuse = |why: String| reply(String::new(), why, 2);
    // a digit outside ASCII, as a superscript `²`, is an error that names it; the usage line below answers whatever else is
    // no number
    if let Some(odd) = args
        .first()
        .map(|a| strip(a))
        .filter(|a| args.len() == 1 && a.chars().all(char::is_numeric) && !a.is_ascii())
    {
        return raised(
            "trial-review",
            String::new(),
            "",
            &format!(
                "ValueError: invalid literal for int() with base 10: {}",
                l7r_base::py_text::repr(odd)
            ),
        );
    }
    let number = args
        .first()
        .map(|a| strip(a))
        .filter(|a| args.len() == 1 && !a.is_empty() && a.bytes().all(|b| b.is_ascii_digit()));
    let Some(number) = number else {
        return refuse(
            "make trial-review: F=<feature number> is required - e.g. make trial-review F=441\n"
                .to_owned(),
        );
    };
    // the digits with their leading zeros dropped, padded to three
    let n = format!("{:0>3}", number.trim_start_matches('0'));
    let mut found: Vec<PathBuf> = l7r_records::features::feature_dirs(&tree.join("specs"))
        .into_iter()
        .filter(|p| {
            p.file_name()
                .is_some_and(|f| f.to_string_lossy().starts_with(&format!("{n}-")))
        })
        .collect();
    found.truncate(1);
    let spec = found.first().map(|d| d.join("spec.md"));
    let text = match spec.as_deref().filter(|s| s.is_file()).map(read_strict) {
        Some(Ok(t)) => Some(t),
        Some(Err(why)) => return raised("trial-review", String::new(), "", &why),
        None => None,
    };
    let (Some(feature), Some(text)) = (
        found.first(),
        text.filter(|t| t.contains("**Form**: trial")),
    ) else {
        return refuse(format!("make trial-review: feature {n} is no trial brief (**Form**: trial) - an ordinary spec takes its review from spec-fidelity's MODE 2 as before\n"));
    };
    let stopped = measurement_only(&text);
    let manifest = match bundle(
        feature,
        &check_dir.join(format!("trial-review-{n}")),
        stopped,
    ) {
        Ok(m) => m,
        Err(why) => return raised("trial-review", String::new(), "", &why),
    };
    let name = feature
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tail = if stopped {
        format!(" {INSTRUCTION}")
    } else {
        " Its spike lands engine code: review it in full.".to_owned()
    };
    reply(
        format!("MODE 2: SPECIFICATION REVIEW of trial {name} - its one review: read {} and the files beside it.{tail}\n", manifest.display()),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
