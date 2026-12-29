// The end of an attempt whose runner was killed while its gate ran. The gate is a child that the kill leaves running to its end,
// but neither the attempt's `run` line nor its fix-up's ended `fixup` line is written, and nothing else would end the attempt. The
// fix-up's builder, where its brief is held for the gate's end, would get none until the lane reports the fix-up overdue
// (`FIXUP_UNBUILT_S` in `fixup/stuck.rs`), the gate's later reds would never join the repair, and the batch would stand open.
//
// So a resume, and each poll of an open batch, first look for such an attempt and end it ([`adopt`]). It is found ([`orphan`]) by
// the batch's last `fixup` line, where that line:
//
// - is marked early and names an attempt file of the batch's own: `<batch>-<n>.log`, or a gate beside the review or a fix-up's
//   check, `<batch>.beside-<n>...log`;
// - has no `run` or `beside` line of that file, and no ended `fixup` line of its repair after it;
// - was started by a runner that is not this one, by the pid of the last lane `start` line before it, read as
//   `rust/gate/crates/land_hand_in/src/hand_in/fixup/later.rs` reads it.
//
// While a gate still holds the lane's tree and the attempt's file shows no end, it is left for the next poll. Then what the
// attempt's own end does is done here. The reds are read from the attempt's file and from the event log of the repair's feature
// over the gate's span (`attribute::reds`). The `run` line is written, its `code` 2 where the file shows the gate red, 0 where it
// shows it green and -1 where it shows no end (a gate killed with its runner), and its `adopted` the dead runner's pid. The
// fix-up's end is asked for as ever (`fixup::owed`): its ended line, its lint head start, its builder's brief. The result is read
// from the attempt's log and the gate is not run again, the algorithmically easier route.
//
// A gate beside the review ends at its `beside` line alone, so adopting one is writing that line: `done` 2 red, 0 green, -1 no
// end, its `t0` the early line's, its `head` the lane's tree's (the gate moves no commit), and `adopted`. The poll then briefs the
// fix-up's builder, or takes its lint head start whole (`fixup/unbriefed.rs`, `fixup::head::held`). Without the line the head
// start would be held for good, and no poll would brief the builder.
//
// An attempt with no early `fixup` line is no orphan: its batch reads `gating`, which the resume runs again as a new attempt.

use std::path::Path;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_text::layout::log_path_in;
use serde_json::{json, Value};

use super::fixup::{self, Fix};
use super::{Lane, Redden};
use crate::attribute::{self, Verdict};
use crate::lines::BESIDE;
use crate::log::{self, Batch};
use crate::place::Place;

// Whether the attempt output `text` shows its gate's end - `make done`'s verdict, green or red, or the top-level make's own
// failure - and whether that end is red. The bold codes are stripped first.
// `rust/gate/crates/land_hand_in/src/hand_in/fixup/later.rs` reads a gate's end the same way.
fn ended(text: &str) -> (bool, bool) {
    let plain = |l: &str| l.replace("\x1b[1m", "").replace("\x1b[0m", "");
    let red = text
        .lines()
        .map(plain)
        .any(|l| l.starts_with("GATE FAILED:") || l.starts_with("make: ***"));
    let green = text.lines().map(plain).any(|l| l.contains("gate green"));
    (red || green, red)
}

// The early `fixup` line of batch `b` whose attempt a runner other than `me` started and left (the file's opening comment), found
// among the whole lane log `all`; with it that runner's pid, 0 where no `start` line names one, and whether its gate was beside
// the review.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log
#[must_use]
pub fn orphan(all: &[Value], b: &Batch, me: u32) -> Option<(Value, u64, bool)> {
    let i = all
        .iter()
        .rposition(|l| l["event"] == fixup::KIND && l["batch"] == b.id.as_str())?;
    let line = &all[i];
    let at = line["attempt"].as_str()?;
    let n = line["n"].as_u64()?;
    // a line naming no repair is none of the lane's fix-ups
    line["repair"].as_str()?;
    let name = Path::new(at).file_name()?.to_string_lossy().into_owned();
    let beside = name.starts_with(&format!("{}.{BESIDE}-{n}.", b.id));
    if line[fixup::EARLY] != true || (name != format!("{}-{n}.log", b.id) && !beside) {
        return None;
    }
    // its gate's end is looked for in the whole log, since a fix-up owed again by a late red reply (`fixup/late.rs`) writes its
    // early line anew after that gate's `beside` line. Its repair's ended line needs no test here: it would be the batch's last
    // `fixup` line and is never early, so the test above has already ruled it out
    let gate_end = |l: &Value| {
        l["batch"] == b.id.as_str()
            && (l["event"] == "run" || l["event"] == BESIDE)
            && l["attempt"] == at
    };
    if all.iter().any(gate_end) {
        return None;
    }
    let by = all[..i]
        .iter()
        .rev()
        .find(|l| l["event"] == "start" && l["tier"].is_null())
        .and_then(|l| l["pid"].as_u64())
        .unwrap_or(0);
    (by != u64::from(me)).then(|| (line.clone(), by, beside))
}

// Ends the attempt that a runner other than `me` left in the open batch `b`. True where it ended one, and the caller then runs
// nothing more of the batch in this step, since it holds the batch as it was before these lines.
//
// # Errors
//
// A git directory of the lane's tree that cannot be named, or a line or the fix-up's end that could not be written.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log
pub fn adopt(l: &Lane, b: &Batch, me: u32) -> Result<bool, String> {
    let Some((line, by, beside)) = orphan(&log::read(l.common), b, me) else {
        return Ok(false);
    };
    let Some((tree, dir)) = super::bring::lane_tree(l, &b.id, super::gate_lock::GIT_DIR_WAIT_S)?
    else {
        return Ok(false);
    };
    let held = karo_gate_tree::lock::holder(&dir, Path::new("/proc")).is_some();
    take(l, b, (&tree, held), (&line, by, beside))
}

// What the attempt whose output is `text` came to: 2 red, 0 green, -1 where it shows no end. None while it shows no end and a gate
// still holds the lane's tree (`held`).
fn code(text: &str, held: bool) -> Option<i32> {
    let (end, red) = ended(text);
    let code = if red { 2 } else { i32::from(end) - 1 };
    (end || !held).then_some(code)
}

// [`adopt`]'s work, on the attempt of the early line `line` that runner `by` left. `held` says whether a gate holds the lock of
// the lane's `tree`, and `beside` whether the attempt's gate was beside the review.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log
fn take(
    l: &Lane,
    b: &Batch,
    (tree, held): (&Path, bool),
    (line, by, beside): (&Value, u64, bool),
) -> Result<bool, String> {
    let at = line["attempt"].as_str().unwrap_or_default().to_owned();
    let output = std::fs::read_to_string(&at).unwrap_or_default();
    // its gate still running: the next poll reads it again
    let Some(code) = code(&output, held) else {
        return Ok(false);
    };
    if beside {
        let head = super::git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
        let t1 = now_stamp(std::time::SystemTime::now());
        let fields = json!({"batch": b.id, "n": line["n"], "head": head, "done": code, "t0": line[fixup::T0], "t1": t1,
            "minutes": 0.0, "attempt": at, "adopted": by});
        l.append(BESIDE, &fields)?;
        return Ok(true);
    }
    let n = usize::try_from(line["n"].as_u64().unwrap_or_default()).unwrap_or_default();
    let r = line["repair"].as_str().unwrap_or_default();
    let spec = fixup::entry_of(l, r)["feature"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let events = log::lines_of(&log_path_in(tree, &spec, l.env));
    let span = (
        line[fixup::T0].as_str().unwrap_or_default(),
        now_stamp(std::time::SystemTime::now()),
    );
    let place = Place::read(tree, &events);
    let output = output
        + &super::stream::steps(l.common, &events, (span.0, &span.1), &place)
        + &super::stream::hook_reds(l.common, (&b.id, n), span.0);
    let reds = attribute::reds(&events, (span.0, &span.1), &place, &output);
    let head_start = fixup::head::of(&reds);
    let units: Vec<String> = reds.into_iter().map(|x| x.unit).collect();
    let set: Vec<String> = line["carried"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(super::short)
        .collect();
    l.append(
        "run",
        &json!({"batch": b.id, "n": n, "set": set, "code": code, "minutes": 0.0, "attempt": at, "red": units, "adopted": by}),
    )?;
    let mut out = Redden {
        n,
        attempt: at,
        units,
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: head_start,
    };
    fixup::owed(l, &b.id, tree, &[], &mut out, false, &mut Fix::default())?;
    Ok(true)
}

#[cfg(test)]
mod tests;
