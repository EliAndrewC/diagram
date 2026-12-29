// The arbiter bundle's sections: the cascade and the oscillation, the round counters, the red gates, the cited evidence. The review and
// plan rounds and the feature's own files are [`super::reviews`]; what the project adds of its own is [`crate::arbiter::project`].

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_check_rounds::checks::rounds::ROUND_CAP;
use karo_check_rounds::checks::state_path;
use karo_event_log::guards::event_log_hooks::read::{read_jsonl, reversals};
use karo_os::log::civil;
use karo_text::env::Rooted;
use karo_text::layout::common_git_dir;
use karo_text::layout::log_path_in;
use karo_text::py_text::strip;
use serde_json::{json, Value};

use crate::record::bundle::{head, py_str, sort_paths, write};
use crate::record::py_lines;
use crate::record::repo::{fail, git, git_out, Fail};

// A diff between two reds past this many lines is shown by its stat alone. The number rests on no measurement.
const BETWEEN_DIFF_LINES: usize = 1500;

// stdout on success, else "".
pub fn g(root: &Path, args: &[&str]) -> String {
    git(root, args)
}

pub fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

// Whether a value is there and is not empty, zero or false.
pub fn truthy(v: Option<&Value>) -> bool {
    !karo_text::pyjson::falsy(v)
}

// The field `k` as text, or `default` where there is none.
pub fn field(v: &Value, k: &str, default: &str) -> String {
    v.get(k).map_or_else(|| default.to_owned(), py_str)
}

// The commits touching `files`, oldest first, as cascade lines.
fn git_flow(root: &Path, files: &[String]) -> Vec<String> {
    let mut args = vec!["log", "--reverse", "--format=%cI %h %s", "--"];
    args.extend(files.iter().map(String::as_str));
    py_lines(&g(root, &args))
        .into_iter()
        .filter_map(|ln| {
            ln.split_once(' ').map(|(_, rest)| {
                format!(
                    "{} commit {rest}",
                    ln.chars().skip(11).take(8).collect::<String>()
                )
            })
        })
        .collect()
}

// The cascade and the oscillation; for a unit, only the edits and reversals on its own files.
pub fn flow_sections(
    root: &Rooted,
    out: &Path,
    d: Option<&Path>,
    files: &[String],
) -> Result<Vec<String>, Fail> {
    let log = d.map(|d| {
        log_path_in(
            root,
            &d.file_name().unwrap_or_default().to_string_lossy(),
            root.reader(),
        )
    });
    let events = log
        .filter(|l| l.is_file())
        .map_or_else(Vec::new, |l| read_jsonl(&l).unwrap_or_default());
    let mine = |p: Option<&Value>| {
        let p = p
            .filter(|v| truthy(Some(v)))
            .map_or_else(String::new, py_str);
        files.is_empty() || files.iter().any(|f| p.ends_with(f.as_str()))
    };
    let mut flow: Vec<String> = events
        .iter()
        .filter(|e| {
            text(e, "ev") == "PreToolUse"
                && ((text(e, "cat") == "edit" && mine(e.get("path")))
                    || (text(e, "tool") == "Agent" && files.is_empty()))
        })
        .map(|e| {
            let t: String = e
                .get("t")
                .map(py_str)
                .unwrap_or_default()
                .chars()
                .skip(11)
                .take(8)
                .collect();
            let what = ["path", "agent", "make"]
                .iter()
                .find_map(|k| e.get(*k).filter(|v| truthy(Some(v))))
                .map_or_else(String::new, py_str);
            format!("{t} {} {what}", field(e, "tool", "None"))
        })
        .collect();
    let mut source = "";
    if !files.is_empty() && flow.is_empty() {
        flow = git_flow(root, files);
        source = " (from the git log - the event log held no edit on them)";
    }
    let tail = &flow[flow.len().saturating_sub(200)..];
    write(&out.join("cascade.txt"), &(tail.join("\n") + "\n"))?;
    let scope = format!(
        "{}{source}",
        if files.is_empty() {
            "the feature"
        } else {
            "the unit's files"
        }
    );
    let rev: Vec<String> = reversals(
        &events
            .iter()
            .filter_map(Value::as_object)
            .collect::<Vec<_>>(),
    )
    .into_iter()
    .filter(|(p, _)| files.is_empty() || files.iter().any(|f| p.ends_with(f.as_str())))
    .map(|(p, t)| {
        format!(
            "- {p} at {}: an edit put back text an earlier edit replaced",
            t.chars().skip(11).take(8).collect::<String>()
        )
    })
    .collect();
    let rev = if rev.is_empty() {
        format!("- none on {scope} in the event log")
    } else {
        rev.join("\n")
    };
    Ok(vec![
        format!(
            "## The cascade\n\n`cascade.txt`: the last {} edits{} on {scope}, in order.\n",
            flow.len().min(200),
            if files.is_empty() {
                " and dispatches"
            } else {
                ""
            }
        ),
        format!("## Oscillation\n\n{rev}\n"),
    ])
}

pub fn json_file(path: &Path) -> Result<Value, ()> {
    let t = std::fs::read_to_string(path).map_err(|_| ())?;
    serde_json::from_str(&t).map_err(|_| ())
}

// What the record checks' guard counted for a record check's `unit`; none where it holds nothing.
fn record_round_counter(root: &Path, unit: &str) -> Vec<String> {
    let state = match state_path(&root.to_string_lossy()) {
        Some(p) => match json_file(&p) {
            Ok(v) => v,
            Err(()) => return Vec::new(),
        },
        None => json!({}),
    };
    let n = state
        .get("rounds")
        .and_then(|r| r.get(unit))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if n == 0 {
        return Vec::new();
    }
    let base = state
        .get("rebased")
        .and_then(|r| r.get(unit))
        .filter(|b| truthy(Some(b)));
    let since = base.map_or_else(String::new, |b| {
        format!(
            "; a new change rebased the count at round {}",
            field(b, "n", "0")
        )
    });
    vec![format!("## The round counter\n\nrecord check `{unit}`: {n} round(s) counted{since} (`rust/guard/shared/check_rounds/src/checks/rounds.rs`, the cap ROUND_CAP = {ROUND_CAP} past the rebase).\n")]
}

// What the pair guard counted for `unit`'s round cap, or for a record check's what [`record_round_counter`] reads.
pub fn round_counter(root: &Path, unit: &str) -> Vec<String> {
    let record = record_round_counter(root, unit);
    if !record.is_empty() {
        return record;
    }
    let (Ok(feature), Ok(rounds)) = (
        json_file(&karo_os::tooling_home::pointer(root)),
        json_file(&common_git_dir(root).join("review-rounds.json")),
    ) else {
        return Vec::new();
    };
    let feature = feature
        .get("feature_directory")
        .filter(|v| truthy(Some(v)))
        .map_or_else(|| "none".to_owned(), py_str);
    let kept: Vec<String> = rounds
        .get(&feature)
        .and_then(|f| f.get(unit))
        .and_then(Value::as_array)
        .map(|a| a.iter().map(py_str).collect())
        .unwrap_or_default();
    let branch = karo_os::work_base::of(root);
    let paths = karo_records::features::task_diff::landed_in(
        &karo_records::features::lookup::pointed(root, &feature),
    );
    let mut args = vec!["log", "-1", "--format=%ct", branch, "--"];
    args.extend(paths.iter().map(String::as_str));
    let landed: i64 = strip(&g(root, &args)).parse().unwrap_or(0);
    let live: Vec<&String> = kept
        .iter()
        .filter(|k| {
            k.rsplit_once('@')
                .map_or(0, |p| p.1.parse::<i64>().unwrap_or(0))
                >= landed
        })
        .collect();
    let when = if landed == 0 {
        "never (nothing landed)".to_owned()
    } else {
        let (y, mo, d, h, mi, s) = civil(u64::try_from(landed).unwrap_or(0));
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
    };
    let names = if live.is_empty() {
        "none".to_owned()
    } else {
        live.iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    vec![format!("## The round counter\n\nepoch: {when} (the feature's tasks.md last landed on {}). Rounds counted after it: {} of the {} kept - {names}.\n", karo_os::work_base::word(branch), live.len(), kept.len())]
}

// The commits on HEAD's first-parent line, or None outside a repository.
fn own_line(root: &Path) -> Option<HashSet<String>> {
    let mut ask = Command::new("git");
    ask.arg("-C").arg(root);
    ask.args(["rev-list", "--first-parent", "HEAD"]);
    let done = karo_os::spawn::output(&mut ask).ok()?;
    done.status.success().then(|| {
        String::from_utf8_lossy(&done.stdout)
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    })
}

// What changed between two counted reds.
fn between(root: &Path, a: &Value, b: &Value) -> Vec<String> {
    let commit = |v: &Value| {
        v.get("commit")
            .filter(|c| truthy(Some(c)))
            .map_or_else(String::new, py_str)
    };
    let (ca, cb) = (commit(a), commit(b));
    if ca.is_empty() || cb.is_empty() {
        return vec!["  (between these two: a run without a commit - no diff)".to_owned()];
    }
    if ca == cb {
        return vec!["  (between these two: the same commit; uncommitted edits between them are not recorded)".to_owned()];
    }
    let stat = strip(&git_out(root, &["diff", "--stat", &ca, &cb])).to_owned();
    let diff = git_out(root, &["diff", &ca, &cb])
        .trim_end_matches(karo_text::py_text::is_space)
        .to_owned();
    if stat.is_empty() && diff.is_empty() {
        return vec![format!("  (between these two: no diff from {ca} to {cb} - a commit is not in this clone, or nothing changed)")];
    }
    if diff.matches('\n').count() > BETWEEN_DIFF_LINES {
        return vec![format!("  between {ca} and {cb} (the diff runs past {BETWEEN_DIFF_LINES} lines - its stat alone):"), String::new(), "```".to_owned(), stat, "```".to_owned(), String::new()];
    }
    vec![
        format!("  between {ca} and {cb}:"),
        String::new(),
        "```".to_owned(),
        stat,
        String::new(),
        diff,
        "```".to_owned(),
        String::new(),
    ]
}

// A red-gate trigger's evidence: the last four red `make done` runs of this feature's line, each with its own failed tests.
pub fn red_gate_runs(root: &Path) -> Vec<String> {
    let mut files: Vec<PathBuf> = Vec::new();
    for d in std::fs::read_dir(karo_records::records::log_dir(
        root,
        karo_records::records::RUN,
    ))
    .into_iter()
    .flatten()
    .flatten()
    {
        files.extend(
            std::fs::read_dir(d.path())
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json")),
        );
    }
    sort_paths(&mut files);
    let mut runs: Vec<Value> = files
        .iter()
        .filter_map(|f| json_file(f).ok())
        .filter(|r| {
            let result = field(r, "result", "");
            r.get("target").and_then(Value::as_str) == Some("done")
                && result.starts_with("failed")
                && result != "failed: tree moved"
        })
        .collect();
    if let Some(line) = own_line(root) {
        runs.retain(|r| {
            let c = r
                .get("commit")
                .filter(|c| truthy(Some(c)))
                .map_or_else(|| "-".to_owned(), py_str);
            !truthy(r.get("commit"))
                || line
                    .iter()
                    .any(|l| c.starts_with(head(l, c.chars().count())))
        });
    }
    let shown_runs = &runs[runs.len().saturating_sub(4)..];
    let mut lines = Vec::new();
    for (k, r) in shown_runs.iter().enumerate() {
        if k > 0 {
            lines.extend(between(root, &shown_runs[k - 1], r));
        }
        lines.push(format!(
            "- {} at {}: {}, {} test(s) failed",
            field(r, "utc", "?"),
            field(r, "commit", "?"),
            field(r, "result", "None"),
            field(r, "failed_tests", "?")
        ));
        lines.extend(
            r.get("failed_names")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|n| format!("  - {}", py_str(n))),
        );
    }
    let body = if lines.is_empty() {
        "- (no red make done in the run log)".to_owned()
    } else {
        lines.join("\n")
    };
    vec![format!(
        "## The red gates counted, each with its own failed tests\n\n{body}\n"
    )]
}

// Copy each file a question cites into `evidence/` beside the MANIFEST and name each.
pub fn evidence_section(out: &Path, files: &[String]) -> Result<Vec<String>, Fail> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let ev = out.join("evidence");
    if !ev.is_dir() {
        std::fs::create_dir(&ev).map_err(fail)?;
    }
    let mut rows = Vec::new();
    for f in files {
        let src = crate::record::bundle::py_path(f);
        if src.is_file() {
            let (stem, suffix) = (
                src.file_stem()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                src.extension()
                    .map_or_else(String::new, |s| format!(".{}", s.to_string_lossy())),
            );
            let mut dst = ev.join(src.file_name().unwrap_or_default());
            let mut n = 2;
            while dst.exists() {
                dst = ev.join(format!("{stem}-{n}{suffix}"));
                n += 1;
            }
            std::fs::copy(&src, &dst).map_err(fail)?;
            rows.push(format!(
                "- `evidence/{}` (from `{f}`)",
                dst.file_name().unwrap_or_default().to_string_lossy()
            ));
        } else {
            rows.push(format!(
                "- MISSING: `{f}` - cited, not found when the bundle was built"
            ));
        }
    }
    Ok(vec![format!(
        "## The evidence the question cites\n\n{}\n",
        rows.join("\n")
    )])
}

#[cfg(test)]
mod tests;
