// A task whose change is wording alone owes no plan review; the tick checks that it was (feature 385 T118, D137/D138; `gates/wording.py`,
// ported by feature 449 T131).
//
// WHY (the GM 2026-10-19, amendment 10: "I would also like to implement all 3 of your suggestions" - the third, "skip the plan review for
// wording-only tasks that decide nothing new"). A task's Decisions block holding `**Wording only.** <what is reworded>` and no
// `**D<n> - ` line declares it (the plan gate's `wording_only`); `make tick` refuses it when a commit since its `make task-start` changed
// anything but the feature's records or a glossary entry - its own hand-ins' commits (the pool log's `done` lines naming it) read in
// place of that window where it has any (483 T54).
//
// A `.py` file changed only outside what runs (its comments, docstrings and claims) passed too, its `semantic_bytes` asked of `codeid.py`
// (feature 449 T062), until feature 449 T247 deleted that script with the last `.py` file outside `specs/` (`ask:449-T158-codeid`): every
// file a commit changed is a change in what runs now, but those three kinds.
//
// A FILING CHECKLIST'S TASK is asked the same way (489 T89): its checklist stands in place of the plan review for work that lands no
// code (the plan gate's `checklist_answered`), so a change to code (`lands_code`) refuses its hand-in and its tick.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::splitlines;
use serde_json::Value;

use crate::tick::text::re;
use crate::tick::Raise;
use crate::{common_text, git, read_strict};

const WORDING: &str = "**Wording only.**";

// What a wording-only task may change: its feature's records, the run records, and a glossary entry (a word's definition, which the page check reads).
static FREE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(specs/|dev/|l7r/diagram/interactive/assets/glossary/[^/]+\.json$)"));

// The UTC of the task's last `make task-start`, from `task-starts.jsonl`; "" when it has none (a row's `utc` as Python's `str` gives it).
pub(crate) fn started(root: &Path, feature: &str, task: &str) -> Raise<Value> {
    let common = common_text(root)?;
    let mut last = Value::from("");
    if common.is_empty() {
        return Ok(last);
    }
    let log = PathBuf::from(common).join("task-starts.jsonl");
    if !log.is_file() {
        return Ok(last);
    }
    // a start and its `make task-unstart` read as no start (451 T359)
    for line in splitlines(&l7r_records::features::marks::live_starts(&read_strict(
        &log,
    )?)) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Value::Object(map) = &row else {
            return Err("AttributeError: the row has no attribute 'get'".to_owned());
        };
        if map.get("feature") == Some(&Value::from(feature))
            && map.get("task") == Some(&Value::from(task))
        {
            last = map.get("utc").cloned().unwrap_or_else(|| Value::from(""));
        }
    }
    Ok(last)
}

// THE BRIEF IS THE START OF A TASK NEVER STARTED BY HAND (494 T73): the UTC of the last `brief` line of the pool's log naming `task`
// of the feature directory `feature` (`make builder-brief`'s, the runner's and a session's alike; its `detail`, `<feature number>
// <task>[,<task>...]`); "" where none names it. WHY: no brief names `make task-start`, so 496 T33's documents were refused at their
// hand-in for want of one (2026-12-19). Read here, never written by the handout as a start: the start log's other readers would take
// it for one somebody made (451 T332, `event_log_hooks/filed.rs`'s `pool_task`).
fn briefed(root: &Path, feature: &str, task: &str) -> Raise<Value> {
    let log = PathBuf::from(common_text(root)?).join(l7r_base::names::POOL_LOG);
    let number = feature.split('-').next().unwrap_or_default();
    let names = |line: &Value| {
        let detail = line["detail"].as_str().and_then(|d| d.split_once(' '));
        detail.is_some_and(|(f, ts)| f == number && ts.split(',').any(|t| t == task))
    };
    let last = l7r_lane::lane_log::lines_with(&log, &["\"brief\""])
        .into_iter()
        .rfind(|l| l["event"] == "brief" && names(l));
    Ok(last.map_or_else(|| Value::from(""), |l| l["utc"].clone()))
}

// Whether a start's time is none, as Python reads a value as false.
fn falsy(since: &Value) -> bool {
    match since {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}

// git's output as text: its names are quoted (`core.quotepath`), so it is ASCII, which the Python's `decode()` never failed on.
fn text_of(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

// Whether a path is free to a task whose section owes no plan review.
type Free = fn(&str) -> bool;

fn wording_free(path: &str) -> bool {
    FREE.is_match(path).unwrap_or(false)
}

fn checklist_free(path: &str) -> bool {
    !l7r_gate_plan::plan::lands_code(path)
}

// Every file a commit since `since` (merges skipped: main's work is not the task's) changed beyond wording (D138).
fn changed_in_what_runs(root: &Path, since: &str, free: Free) -> Vec<String> {
    let (_, revs) = git(
        root,
        &[
            "rev-list",
            "--no-merges",
            &format!("--since={since}"),
            "HEAD",
        ],
    );
    let revs = text_of(&revs);
    changed_beyond_wording(root, &l7r_base::py_text::split(&revs), free)
}

// THE TASK'S OWN HAND-INS (483 T54): the commit of each hand-in `done` line of the pool's log (`builder-pool.log` of `common`)
// naming `task` of the feature keyed `key` - its own or its repair's, a several-task line's, another feature's line naming it
// `<key>:<task>` - in the log's order; none where no line names it. WHY: the window since its start read every commit on HEAD,
// so in a lane batch a started wording-only task was refused for any other task's hand-in committed after its start.
fn own_hand_ins(common: &Path, key: &str, task: &str) -> Vec<String> {
    let pool =
        l7r_lane::lane_log::lines_with(&common.join(l7r_base::names::POOL_LOG), &["\"done\""]);
    let me = (key.to_owned(), task.to_owned());
    l7r_lane::lane_log::hand_ins(&pool)
        .into_iter()
        .filter(|h| h.owned().contains(&me))
        .map(|h| h.commit)
        .collect()
}

// Every file the commits `revs` changed beyond wording (D138), each once, in the order first changed.
fn changed_beyond_wording<S: AsRef<str>>(root: &Path, revs: &[S], free: Free) -> Vec<String> {
    let mut changes: Vec<(String, Vec<String>)> = Vec::new();
    for c in revs.iter().map(AsRef::as_ref) {
        let (_, names) = git(
            root,
            &[
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                "--root",
                c,
            ],
        );
        let names = text_of(&names);
        changes.push((
            c.to_owned(),
            splitlines(&names).into_iter().map(str::to_owned).collect(),
        ));
    }
    let mut out: Vec<String> = Vec::new();
    for (_, files) in &changes {
        for f in files {
            if f.is_empty() || out.contains(f) || free(f) {
                continue;
            }
            out.push(f.clone());
        }
    }
    out
}

// Why a wording-only task may not tick: a commit since its start changed a file beyond wording; "" otherwise (D138).
//
// # Errors
// What the Python raised: an unreadable start log, a row that is not an object.
pub(crate) fn refusal(
    root: &Path,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
) -> Raise<String> {
    asked(root, spec_dir, task, section, None, "then tick")
}

// THE TICK'S CHECK ASKED AT THE HAND-IN (483 T49): a wording-only `task`'s refusal with `changed`, the tree's changed paths, read
// in place of the commits since its start, and its `make task-start` owed as the tick owes it; "" otherwise. WHY: 483 T47's
// hand-in declared its section wording only and only the lane's tick refused it, ejected at lane-427 as repair r466.
//
// # Errors
// What [`refusal`] raises: an unreadable start log, a row that is not an object.
pub fn hand_in_refusal(
    root: &Path,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: &[String],
) -> Raise<String> {
    let then = "then run make builder-done again";
    asked(root, spec_dir, task, section, Some(changed), then)
}

// [`refusal`] and [`hand_in_refusal`]: the files `changed` where given, else those the commits since the start changed; `then` the
// step the refusal ends on.
fn asked(
    root: &Path,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: Option<&[String]>,
    then: &str,
) -> Raise<String> {
    let wording = section.is_some_and(l7r_gate_plan::plan::section_wording_only);
    if !wording && !section.is_some_and(l7r_gate_plan::plan::checklist_answered) {
        return Ok(String::new());
    }
    let (free, says): (Free, &str) = if wording {
        (wording_free, "section says wording only")
    } else {
        (checklist_free, "filing checklist says no code")
    };
    let off = |f: &String| {
        if !wording {
            return format!("{}, {then}", l7r_gate_plan::plan::beside_code(task, f));
        }
        format!("{task}'s section says wording only, but {f} changed in what runs - write its decision (`**D<n> - `) in place of the `{WORDING}` line and `make decide`, {then}")
    };
    // the tree's own change refuses first: the decision written in its place owes no start
    if let Some(f) = changed.and_then(|c| c.iter().find(|f| !free(f))) {
        return Ok(off(f));
    }
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    // the task's own start, else its brief's time (494 T73)
    let mut since = started(root, &name, task)?;
    if falsy(&since) {
        since = briefed(root, &name, task)?;
    }
    if falsy(&since) {
        return Ok(format!("{task}'s {says}, but it has no `make task-start` to read its commits from - start it (make task-start F={name} T={task}), {then}"));
    }
    if changed.is_some() {
        return Ok(String::new());
    }
    // its own hand-ins' commits where the pool's log names any (483 T54), else the commits since its start: a task the session
    // built in its own tree has no done line
    let key: String = name.chars().take_while(char::is_ascii_digit).collect();
    let own = own_hand_ins(Path::new(&common_text(root)?), &key, task);
    let files = if own.is_empty() {
        changed_in_what_runs(root, &l7r_base::pyjson::py_str(&since), free)
    } else {
        changed_beyond_wording(root, &own, free)
    };
    Ok(files.first().map_or(String::new(), off))
}

#[cfg(test)]
mod tests;
