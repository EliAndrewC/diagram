// What the report reads beside the events: the feature's commits, its diff's hand-written lines, its gate runs, its spec rounds and
// plan reviews, its tasks' starts and ticks.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::record::py_lines;
use karo_records::features::lookup::is_home;
use karo_records::features::review_record;
use karo_text::logs_dir;
use serde_json::{Map, Value};

use super::super::events::{git, head, iso_utc, py_int, re, read_text, s, ts, Raised, Tally};

static SPEC_ROUND: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*-\s*Round \d+ \(.*?\):\s*([A-Z][A-Z -]+?)\s+-"));
static SPEC_ROUND_FIDELITY: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^\s*-\s*spec-fidelity[\w-]*, (?:Mode \d,|amendment \d+) round \d+ \(.*?\):\s*([A-Z][A-Z ]+?)(?=[.:]|\s+-|$)",
    )
});
static TICKED: LazyLock<Regex> = LazyLock::new(|| re(r"^\+- \[[xX]\] ([ST]\d+[a-z]?)\b"));
static DONE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[[xX]\]"));
static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[[ xX]\]"));
// Files that no session writes by hand, and the specs' own bookkeeping. They are left out of the feature's diff because the report
// divides the check dispatches by its lines: a few regenerated files of thousands of lines would make 96 dispatches look like 0.02
// a line.
static GENERATED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\.(svg|json|jsonl|png|webp)$|^specs/|^dev/(run-log|perf-log|bypass-log|idle-log)/|^pool/.*\.notes\.md$",
    )
});

// Whether a session wrote `path` by hand. A commit names a log by the path it had then: under `dev/`, in `docs/records/`, or today's.
fn by_hand(path: &str) -> bool {
    !GENERATED.is_match(path).unwrap_or(false) && !logs_dir::holds(&logs_dir::today(path))
}

// A commit: (sha, UTC time, subject).
pub type Commit = (String, String, String);

// Whether a UTC time is inside [since, until], both bounds cut to the second and either one empty for none.
fn inside(t: &str, since: &str, until: &str) -> bool {
    (since.is_empty() || t >= head(since, 19))
        && (until.is_empty() || t <= format!("{}Z", head(until, 19)).as_str())
}

// (sha, UTC time, subject) of every commit in [since, until] whose message names the feature (`Feature 375`, `375 T04`, `375:
// ...`), or a standalone task where they are asked for (`S2: ...`, `standalone S2: ...`). The colon form is the research clone's: without it a feature worked there seems to have changed almost nothing.
//
// # Errors
//
// A line of git's output that is not in the three parts asked for, or a time that cannot be read.
pub fn commits(
    root: &Path,
    feature: &str,
    since: &str,
    until: &str,
) -> Result<Vec<Commit>, Raised> {
    let grep = if is_home(feature) {
        "--grep=^standalone S[0-9]|^S[0-9]+:".to_owned()
    } else {
        let n = py_int(feature)?;
        format!("--grep=(Feature|feature) {n}\\b|^{n}[ :]")
    };
    let mut out = Vec::new();
    for raw in py_lines(&git(
        root,
        &["log", "--all", "-E", &grep, "--format=%H\x1f%aI\x1f%s"],
    )?) {
        let mut parts = raw.splitn(3, '\x1f');
        let (Some(sha), Some(t), Some(subj)) = (parts.next(), parts.next(), parts.next()) else {
            return Err("ValueError: not enough values to unpack".to_owned());
        };
        let t = iso_utc(t)?;
        if inside(&t, since, until) {
            out.push((sha.to_owned(), t, subj.to_owned()));
        }
    }
    Ok(out)
}

// Lines added and removed by the feature's commits in hand-written files outside `specs/`.
//
// # Errors
//
// A git run that could not be read.
pub fn diff_lines(root: &Path, shas: &[&str]) -> Result<u64, Raised> {
    let mut total = 0;
    for sha in shas {
        for raw in py_lines(&git(root, &["show", "--numstat", "--format=", sha])?) {
            let parts: Vec<&str> = raw.split('\t').collect();
            if parts.len() == 3
                && !parts[0].is_empty()
                && parts[0].bytes().all(|b| b.is_ascii_digit())
                && by_hand(parts[2])
            {
                total +=
                    parts[0].parse::<u64>().unwrap_or(0) + parts[1].parse::<u64>().unwrap_or(0);
            }
        }
    }
    Ok(total)
}

// Every `*.json` under the run records' `run-log/`; a symlinked directory is not walked.
fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for name in super::super::events::names(dir) {
        let p = dir.join(&name);
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
            json_files(&p, out);
        }
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "`rglob(\"*.json\")` is case-sensitive on Linux, as this is"
        )]
        let json = name.ends_with(".json");
        if json {
            out.push(p);
        }
    }
}

// The run log's gate runs (`target` `done`) at one of the feature's commits inside its window, as (UTC, result).
fn runs(
    root: &Path,
    shas: &HashSet<&str>,
    since: &str,
    until: &str,
) -> Result<Vec<(String, Value)>, Raised> {
    let mut files = Vec::new();
    json_files(
        &karo_records::records::log_dir(root, karo_records::records::RUN),
        &mut files,
    );
    let mut out = Vec::new();
    for p in files {
        // a file that cannot be read, or is not UTF-8 or not JSON, is skipped; one that is JSON but no object is an error
        let Ok(text) = read_text(&p) else { continue };
        let Ok(d) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let Some(d) = d.as_object() else {
            return Err(format!("AttributeError: {} is no object", p.display()));
        };
        let d: &Map<String, Value> = d;
        let utc = super::super::events::field(d, "utc");
        if d.get("target").and_then(Value::as_str) != Some("done") || !inside(&utc, since, until) {
            continue;
        }
        let commit = super::super::events::or_text(d.get("commit").unwrap_or(&Value::Null), "-");
        if shas.iter().any(|sha| sha.starts_with(&commit)) {
            out.push((utc, d.get("result").cloned().unwrap_or(Value::Null)));
        }
    }
    Ok(out)
}

// (UTC, green|red) of the feature's gate runs in order.
#[expect(clippy::implicit_hasher, reason = "the report's own set of shas")]
pub fn gate_sequence(
    root: &Path,
    shas: &HashSet<&str>,
    since: &str,
    until: &str,
) -> Result<Vec<(String, String)>, Raised> {
    let mut out: Vec<(String, String)> = runs(root, shas, since, until)?
        .into_iter()
        .filter(|(_, r)| r.as_str() != Some("already-verified"))
        .map(|(utc, r)| {
            let red = karo_gate_core::record::bundle::py_str(&r).starts_with("failed");
            (utc, if red { "red" } else { "green" }.to_owned())
        })
        .collect();
    out.sort();
    Ok(out)
}

// Gate runs at one of the feature's commits, inside its window, by result.
#[expect(clippy::implicit_hasher, reason = "the report's own set of shas")]
pub fn gates(
    root: &Path,
    shas: &HashSet<&str>,
    since: &str,
    until: &str,
) -> Result<Tally<String>, Raised> {
    let mut out = Tally::default();
    for (_, r) in runs(root, shas, since, until)? {
        let res = super::super::events::or_text(&r, "");
        out.add(
            &if res.starts_with("failed") {
                "red".to_owned()
            } else {
                res
            },
            1.0,
        );
    }
    Ok(out)
}

// The spec's Review history, by verdict.
#[must_use]
pub fn spec_rounds(text: &str) -> Tally<String> {
    let mut out = Tally::default();
    for line in py_lines(text) {
        let hit = [&*SPEC_ROUND, &*SPEC_ROUND_FIDELITY]
            .into_iter()
            .find_map(|p| p.captures(line).ok().flatten());
        if let Some(c) = hit {
            out.add(
                &c[1].trim_matches(karo_text::py_text::is_space).to_owned(),
                1.0,
            );
        }
    }
    out
}

// How many recorded plan reviews were BLOCKED: the rounds of the feature's record outside git and of its archived parts, else, for a feature reviewed while the record
// was checked in, over every version of `plan-review.json` its commits wrote.
//
// # Errors
//
// A git run that could not be read.
#[expect(clippy::implicit_hasher, reason = "the report's own set of shas")]
pub fn plan_blocks(root: &Path, name: &str, shas: &HashSet<&str>) -> Result<usize, Raised> {
    // wherever it stood, `specs/` itself among them
    let files: Vec<String> = super::super::events::homes(root, name)
        .iter()
        .map(|h| format!("{h}/plan-review.json"))
        .collect();
    let own = files
        .first()
        .map(|f| review_record::path(&root.join(f).with_file_name("")));
    if let Some(record) = own.and_then(|p| std::fs::read_to_string(p).ok()) {
        // `make archive-split` once cut a closed task's rounds out of the record into parts, which it holds no more
        let texts = files.iter().flat_map(|f| review_parts(&root.join(f)));
        let blocked = |text: String| {
            let record: Value = serde_json::from_str(&text).unwrap_or_default();
            let rounds = record["block_reviews"].as_array().into_iter().flatten();
            rounds.filter(|r| r["verdict"] == "BLOCKED").count()
        };
        return Ok(texts.chain([record]).map(blocked).sum());
    }
    let mut args = vec!["log", "--format=%H", "--"];
    args.extend(files.iter().map(String::as_str));
    let mut n = 0;
    for sha in git(root, &args)?.split_whitespace() {
        if shas.contains(sha) && blocked_at(root, sha, &files)? {
            n += 1;
        }
    }
    Ok(n)
}

// The texts of the parts beside the record's old place `file`, `archive/plan-review/*.json`.
fn review_parts(file: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(file.with_file_name("archive/plan-review"));
    let paths = entries.into_iter().flatten().flatten().map(|e| e.path());
    paths
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect()
}

// Whether the plan review record at `sha`, at whichever of `files` it stood, holds a BLOCKED verdict.
fn blocked_at(root: &Path, sha: &str, files: &[String]) -> Result<bool, Raised> {
    for file in files {
        if git(root, &["show", &format!("{sha}:{file}")])?.contains("\"verdict\": \"BLOCKED\"") {
            return Ok(true);
        }
    }
    Ok(false)
}

// (ticked, boxes) of `tasks.md` and of the ticked tasks archived in `tasks-done.md`, or in its parts where the feature is split: a
// split feature's `tasks-done.md` read alone holds only its latest ticks.
pub fn tasks_done(d: &Path) -> Result<(usize, usize), Raised> {
    super::super::events::text_if_file(&d.join("tasks.md"))?;
    // the open tasks, with the parts of a `tasks.md` that was split
    let text = karo_records::features::tasks::joined(
        &karo_records::features::task_view::open_tasks(d),
        &karo_records::features::tasks::done_text(d)?,
    );
    Ok((
        DONE.find_iter(&text).map_while(Result::ok).count(),
        BOX.find_iter(&text).map_while(Result::ok).count(),
    ))
}

// Each task's first `make task-start`, as epoch seconds, in the order first seen.
//
// # Errors
//
// A starts file that cannot be read, a row that is no object, or one whose time cannot be read.
pub fn task_starts(root: &Path, name: &str) -> Result<Vec<(String, f64)>, Raised> {
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let common = karo_text::py_text::strip(&common);
    let mut out: Vec<(String, f64)> = Vec::new();
    if common.is_empty() {
        return Ok(out);
    }
    let path = Path::new(common).join("task-starts.jsonl");
    // a start that `make task-unstart` took back is no start
    let text =
        karo_records::features::marks::live_starts(&super::super::events::text_if_file(&path)?);
    for raw in py_lines(&text) {
        let Ok(row) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        let Value::Object(row) = row else {
            return Err("AttributeError: a task start is no object".to_owned());
        };
        let row = super::super::events::Event::from(row);
        if row.is("feature", name) && super::super::events::on(&row, "task") {
            let task = s(&row, "task");
            let t = ts(&karo_gate_core::record::bundle::py_str(
                &super::super::events::need(&row, "utc")?,
            ))?;
            if !out.iter().any(|(k, _)| *k == task) {
                out.push((task, t));
            }
        }
    }
    Ok(out)
}

// When each task was ticked: the first commit adding its `- [x] Txx` line, to the feature's `tasks.md`, or to `tasks-done.md` or
// one of its parts where the tick archived the task in the same write. A task ticked in `tasks.md` and archived later keeps the
// time of its tick, the earlier commit. A task that is a file of its own is ticked by its file's move to `tasks/closed/`.
//
// # Errors
//
// A git run that could not be read.
pub fn task_ticks(root: &Path, name: &str) -> Result<Vec<(String, f64)>, Raised> {
    // wherever it stood, in either layout; a split feature's tick archives the task into a new part in the same write
    let mut paths = vec!["--".to_owned()];
    paths.extend(super::super::events::ticked_in(root, name));
    let text = git(
        root,
        &["log", "--reverse", "--no-renames", "--format=@@%ct", "-p"]
            .into_iter()
            .chain(paths.iter().map(String::as_str))
            .collect::<Vec<_>>(),
    )?;
    let text = karo_records::features::task_diff::as_lines(&text);
    let mut out: Vec<(String, f64)> = Vec::new();
    let mut when = 0.0;
    for line in py_lines(&text) {
        let rest = line.strip_prefix("@@").unwrap_or("");
        if line.starts_with("@@") && !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            when = rest.parse().unwrap_or(0.0);
        } else if let Ok(Some(c)) = TICKED.captures(line) {
            if !out.iter().any(|(k, _)| *k == c[1]) {
                out.push((c[1].to_owned(), when));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
