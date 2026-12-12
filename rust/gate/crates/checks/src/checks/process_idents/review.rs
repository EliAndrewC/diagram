//! The judged format standards' review, its bundles (feature 483 T14; spec US7 scenario 5, FR-027, SC-016; plan D13): `check
//! process-idents --format-owed` (`make process-format-owed`) lists each new-layout ident whose directory the tree's delta touches,
//! and `--format-bundle [--idents A,B]` (`make process-format-bundle [IDENTS=]`) writes one bundle an ident - those named, else the
//! owed - under `<git common dir>/l7r-process-format/<UTC stamp>/<IDENT>.md`, holding the standards file and every file of the
//! ident's directory but its measurement runs, which it names, and prints one `process-format` dispatch line each, a wave.
//!
//! WHY one bundle an ident: the roll-out reviews 106 idents, each a fresh agent that reads one file and nothing under the
//! repository, so it never loads the instructions a read attaches (`coverage-check`'s bundles, 479 T04). The verdicts are review
//! ledger rows, as every reviewer's (`ledger.rs`'s `CHECKS`), never a file here.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::format::{CHECKED_HERE, HELD_ELSEWHERE, STANDARDS};
use super::{place, DIR};
use crate::checks::Outcome;

/// The agent a bundle is dispatched to.
const AGENT: &str = "process-format";
/// A wave this long or longer goes through the `check-wave` workflow, as the agent waves' authorization counts one (4 or more).
// PROCESS: GUESS
const WAVE: usize = 4;
/// The run directories named in a bundle, not given: a run's data is no part of the format (US7 scenario 5's judged rules read
/// the decision's files).
const RUNS: [&str; 2] = ["measurements/results", "measurements/quiz"];

/// Whether `name` is a new-layout ident of `root`: its directory holds `CLAUDE.md` and `why.md` and no `decision.md`.
pub(super) fn new_layout(root: &Path, name: &str) -> bool {
    let dir = root.join(DIR).join(name);
    dir.join("CLAUDE.md").is_file()
        && dir.join("why.md").is_file()
        && !dir.join("decision.md").exists()
}

/// The new-layout idents the delta's files touch, sorted, each once.
fn owed(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = super::super::file_scale::delta_files(root)
        .iter()
        .filter_map(|f| {
            f.strip_prefix(&format!("{DIR}/"))?
                .split_once('/')
                .map(|(n, _)| n.to_owned())
        })
        .filter(|n| new_layout(root, n))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Every file under `dir`, sorted.
fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// A fence longer than any run of backticks in `text`.
fn fenced(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(3) + 1);
    format!("{fence}text\n{text}\n{fence}\n")
}

/// One ident's bundle, written to `path`.
pub(super) fn bundle_text(root: &Path, name: &str, path: &Path) -> String {
    let standards = std::fs::read_to_string(root.join(STANDARDS)).unwrap_or_default();
    let mut md = format!(
        "# process-format, {name} (483 T14)\n\nBUNDLE: {}\nIDENT: {name}\n\nRule every judged rule of the standards below on this ident's files, by your agent file, and reply in its form. The checked rules ({}) are check-process-idents'; report one only where these files show it broken.\n\n## The standards ({STANDARDS})\n\n{}",
        path.display(),
        CHECKED_HERE.iter().chain(&HELD_ELSEWHERE).copied().collect::<Vec<_>>().join(", "),
        fenced(&standards)
    );
    let dir = root.join(DIR).join(name);
    let mut all = Vec::new();
    files(&dir, &mut all);
    let _ = write!(md, "\n## The ident's files ({})\n", place(name));
    let mut runs = Vec::new();
    for p in all {
        let rel = p.strip_prefix(&dir).unwrap_or(&p).display().to_string();
        // a run is a directory of its own there; a file beside the runs (the quiz's questions) is bundled
        let held = RUNS.iter().find_map(|r| {
            rel.strip_prefix(&format!("{r}/"))?
                .split_once('/')
                .map(|(unit, _)| (r, unit.to_owned()))
        });
        if let Some((run, unit)) = held {
            let named = format!("{run}/{unit}/");
            if !runs.contains(&named) {
                runs.push(named);
            }
            continue;
        }
        let text = String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()).into_owned();
        let _ = write!(md, "\n### {}{rel}\n\n{}", place(name), fenced(&text));
    }
    if !runs.is_empty() {
        let _ = writeln!(
            md,
            "\nRUNS NOT BUNDLED (their data, no part of the format): {}",
            runs.join(", ")
        );
    }
    // each entry's named source, so `reasons_sourced` judges a reason against its text (483 T29, plan D16)
    if let Ok(history) = std::fs::read_to_string(dir.join("history.md")) {
        let _ = write!(
            md,
            "\n## The sources history.md's entries name\n\nUnder each entry's heading, the task line of each `<feature> T<n>` it names and the ruling of each `ask:` trigger, for `reasons_sourced`.\n{}",
            super::capture::sources(root, &history)
        );
    }
    // the tests of the code citing it, for `tested_behaviors_stated` (483 T44)
    md.push_str(&super::tested::section(root, &dir));
    md
}

/// `--format-owed [ROOT]`.
fn owed_cli(root: &Path) -> Outcome {
    let names = owed(root);
    if names.is_empty() {
        return Outcome::out(
            "process-format-owed: no new-layout ident in the delta - none owed\n".to_owned(),
        );
    }
    Outcome::out(format!(
        "process-format-owed: {} owed - {}; make process-format-bundle writes their bundles\n",
        names.len(),
        names.join(", ")
    ))
}

/// The git common directory of `root`, absolute.
fn common(root: &Path) -> Option<PathBuf> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(PathBuf::from(String::from_utf8_lossy(&done.stdout).trim()))
}

/// `--format-bundle [--idents A,B] [ROOT]`.
fn bundle_cli(root: &Path, named: Option<&str>) -> Outcome {
    let idents: Vec<String> = match named {
        Some(list) => list
            .split([',', ' '])
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        None => owed(root),
    };
    for n in &idents {
        if !new_layout(root, n) {
            return Outcome::usage(&format!("process-format-bundle: {n} is no new-layout ident ({DIR}/{n}/ holding CLAUDE.md and why.md) - an old-layout ident is reviewed once the roll-out rewrites it (483 spec FR-001)\n"));
        }
    }
    if idents.is_empty() {
        return Outcome::out("process-format-bundle: no new-layout ident in the delta and none named (IDENTS=) - nothing to bundle\n".to_owned());
    }
    let Some(git) = common(root) else {
        return Outcome::refuse(format!(
            "process-format-bundle: {} is in no git repository\n",
            root.display()
        ));
    };
    let stamp = l7r_gate_core::record::repo::utc_now().replace([':', '-'], "");
    // PROCESS: NONE - where a bundle is written
    let out = git.join("l7r-process-format").join(stamp);
    if let Err(e) = std::fs::create_dir_all(&out) {
        return Outcome::refuse(format!(
            "process-format-bundle: {} cannot be made: {e}\n",
            out.display()
        ));
    }
    let mut said = format!(
        "process-format-bundle: {} bundle(s), one an ident, under {}\n",
        idents.len(),
        out.display()
    );
    if idents.len() >= WAVE {
        said.push_str("Dispatch them AT ONCE as a check-wave (agentType process-format, a unit an ident), each a fresh agent, never the ident's author:\n");
    } else {
        said.push_str("Dispatch each to a fresh agent, never the ident's author:\n");
    }
    for n in &idents {
        let path = out.join(format!("{n}.md"));
        if let Err(e) = std::fs::write(&path, bundle_text(root, n, &path)) {
            return Outcome::refuse(format!(
                "process-format-bundle: {} cannot be written: {e}\n",
                path.display()
            ));
        }
        let _ = writeln!(said, "  Agent(subagent_type: \"{AGENT}\", prompt: \"Read the bundle {} and rule the ident in it.\")", path.display());
    }
    said.push_str("Record each pass's findings as review ledger rows: make ledger-owed names them owed, WRITE= writes them\n");
    Outcome::out(said)
}

/// The two modes, `args` after the mode word: `--idents <list>` (bundle alone) and the root.
pub(super) fn cli(mode: &str, args: &[String]) -> Outcome {
    let usage = || {
        Outcome::usage("usage: l7r-gate check process-idents --format-owed [ROOT] | --format-bundle [--idents A,B] [ROOT]\n")
    };
    let mut rest = args;
    let mut named = None;
    if mode == "--format-bundle" && rest.first().map(String::as_str) == Some("--idents") {
        let Some(list) = rest.get(1) else {
            return usage();
        };
        named = Some(list.as_str());
        rest = &rest[2..];
    }
    if rest.len() > 1 || rest.first().is_some_and(|a| a.starts_with("--")) {
        return usage();
    }
    let root = PathBuf::from(rest.first().map_or(".", String::as_str));
    if mode == "--format-owed" {
        owed_cli(&root)
    } else {
        bundle_cli(&root, named)
    }
}
