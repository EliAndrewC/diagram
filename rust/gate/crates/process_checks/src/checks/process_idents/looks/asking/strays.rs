// THE FIXES MADE BY HAND THAT WENT ROUND `make hand-fix`, looked for once a UTC day among the commits `develop` gained since the day before: those
// that change what our process runs on and that no hand-in, no tool of the lane and no kept answers account for. Beside them, answers kept
// for a commit that never came to `develop`, which would wait for a first look for ever. All go into one task as a note.
//
// A tool's commit is told by its subject, so one in a form not known here is listed for nothing: the list is for a look and holds nothing up.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_with_no_answers_listed

use l7r_gate_plan::plan::hand_fix;
use l7r_lane_facts::watch_filing::Filing;
use l7r_text::regex;
use serde_json::{json, Value};

use super::super::take::World;
use super::super::words;
use super::hand::{unjudged, DAY_S};
use super::{day_of, keep, kept};

// The last day the commits were read, and `develop`'s tip then, in the lane's directory.
const SEEN: &str = "looks-strays.json";
// The most commits a note names.
// PROCESS: GUESS
const NAMED: usize = 12;
// What a tool of the lane, or a step that has its own record, writes as a commit's subject.
const BY_TOOL: &str = r"^(eject|file-staged|chore|arbiter): |^fix-up r\d|^withdrawn as |^ticked as |^r\d+: |\brepair r\d|\bformat fix round\b|^process-looks: ";

// The commits of `old..new` that change our process and that nothing accounts for, each its short id and subject.
fn unaccounted(w: &World, old: &str, new: &str) -> Vec<String> {
    let kept: Vec<Value> = hand_fix::all(w.common);
    let by_tool = regex::build(BY_TOOL).ok();
    let by_tool = |s: &str| {
        by_tool
            .as_ref()
            .is_some_and(|r| r.is_match(s).unwrap_or(false))
    };
    let form = "--format=%x1e%H%x1f%s%x1f%(trailers:key=Ledger-rows)%x1f";
    let log = w.git(&[
        "log",
        "--no-merges",
        "--name-only",
        form,
        &format!("{old}..{new}"),
    ]);
    let mut out = Vec::new();
    for commit in log.split('\u{1e}') {
        let parts: Vec<&str> = commit.split('\u{1f}').collect();
        let [id, subject, trailer, files] = parts[..] else {
            continue;
        };
        let answered = kept.iter().any(|r| words(r, "commit") == id);
        if answered || !trailer.trim().is_empty() || by_tool(subject) {
            continue;
        }
        // git writes an empty line before a commit's files, and an empty path would pass for a page
        let mut paths = files.lines().filter(|p| !p.is_empty());
        if paths.any(hand_fix::shapes_process) {
            out.push(format!("{} {subject}", &id[..10]));
        }
    }
    out
}

// The task, or the note in it, of the list `all`, made on `today`.
fn filing(today: &str, all: &[String], what: &str) -> Filing {
    let shown = all
        .iter()
        .take(NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    let rest = all.len().saturating_sub(NAMED);
    let more = if rest > 0 {
        format!("; and {rest} more")
    } else {
        String::new()
    };
    let note = format!("{today}: {what}, {}: {shown}{more}", all.len());
    Filing {
        key: format!("strays {what} {today}"),
        mark: "hand fixes with no answers to judge".to_owned(),
        title: format!("fixes made by hand that nobody can judge - {note}"),
        note,
        asks: "Give each fix its answers by `make hand-fix COMMIT=<commit> ANSWERS=<file>`, and its rule is judged by itself. One that a tool or a finished task made is none: add the form of its subject to `BY_TOOL` of the process checks' `looks/asking/strays.rs`. Say why the command was gone round, and mend that.".to_owned(),
        rule: "serves PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept".to_owned(),
        ..Filing::default()
    }
}

// Lists them where none were listed today. The first time of all only `develop`'s tip is noted.
pub fn list(w: &World) -> Result<String, String> {
    let seen = kept::read(w.common, SEEN);
    let today = day_of(w.now);
    if words(&seen, "day") == today {
        return Ok(String::new());
    }
    let tip = w.git(&["rev-parse", l7r_os::work_base::of(w.tree)]);
    let tip = tip.trim();
    let old = words(&seen, "tip");
    let gone = if old.is_empty() {
        Vec::new()
    } else {
        unaccounted(w, old, tip)
    };
    // a day old since the last listing, so that each is listed once
    let last = seen["t"].as_f64().unwrap_or(0.0);
    let long_ago = |r: &Value| {
        let aged = l7r_os::iso::parse(words(r, "kept")).map(|t| t + DAY_S);
        aged.is_some_and(|t| t < w.now && t >= last)
    };
    let lost: Vec<String> = unjudged(w)
        .iter()
        .filter(|(r, start)| start.is_none() && long_ago(r))
        .map(|(r, _)| format!("{:.10} {}", words(r, "commit"), words(r, "subject")))
        .collect();
    for (all, what) in [
        (&gone, "commits with no answers kept"),
        (&lost, "answers kept for a commit that is not on develop"),
    ] {
        if !all.is_empty() {
            keep(w, &filing(&today, all, what))?;
        }
    }
    kept::write(
        w.common,
        SEEN,
        &json!({"day": today, "tip": tip, "t": w.now}),
    )?;
    let n = gone.len() + lost.len();
    Ok(if n > 0 {
        format!("process-looks: {n} hand fix(es) that nobody can judge\n")
    } else {
        String::new()
    })
}

#[cfg(test)]
mod tests;
