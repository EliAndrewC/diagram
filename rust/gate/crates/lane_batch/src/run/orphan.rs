// AN ATTEMPT ITS RUNNER LEFT, ADOPTED (477 T646, the first half of 477 T625, which the round arbiter's fix left): a runner killed
// while its attempt's gate ran - memguard killed lane-551's (pid 2567202) at 2026-12-16 14:24Z - writes neither the attempt's
// `run` line nor its fix-up's ended `fixup` line, while the gate, a child outside the killed process, runs on to its end (lane-551's
// red at 14:53Z). The restarted runner's Recovery passed the batch by as `awaiting its fix-up` and nothing ever ended the attempt:
// the fix-up's builder, its brief held for the gate's end (`dispatch::builder`, BEFORE THE GATE ENDS), was briefed only at the
// 45-minute ceiling (`fixup/unbriefed.rs`), the gate's later reds never joined its repair, and the batch stood until `make lane-end`
// at 15:18Z.
//
// So the resume and each poll of an open batch ([`adopt`]) first look for such an attempt ([`orphan`]): the batch's last `fixup`
// line marked early, naming an attempt file of the batch's own (`<batch>-<n>.log`, or a gate beside the review or a fix-up's check,
// `<batch>.beside-<n>...log`), with no `run` or `beside` line of that file and no ended `fixup` line of its repair after it, started by a runner that is not
// this one (the pid of the last lane `start` line before it, as `land`'s `hand_in/fixup/later.rs` reads it). While a gate still
// holds the lane's tree and the attempt's file shows no end, it waits for the next poll. Then it does what the attempt's end does:
// the reds read from the attempt's file and the event log of the repair's feature over the gate's span (`attribute::reds`, as the
// stream reads them), the `run` line written - `code` 2 where the file shows the gate red, -1 where it shows no end (a gate killed
// with its runner), `adopted` the dead runner's pid - and the fix-up's end asked as the attempt's own end asks it (`fixup::owed`):
// its ended line, its lint head start, its builder briefed. The batch then reads `awaiting its fix-up` and the poll after takes
// the commit as before. Label: the algorithmically easier route - the result read from the attempt's log, not the gate run again.
//
// A GATE BESIDE THE REVIEW (`snapshot::review::beside_gate`) ends at its `beside` line alone - its early fix-up's builder started at
// the owed line, or its whole head start taken once that line and the reply are in (`fixup::head::held`), else briefed then
// (`fixup/unbriefed.rs`) - so its adoption is that line: `done` 2 red, 0 green, -1 no end, its `t0` the early line's, its `head` the
// lane's tree's (the gate moves no commit), `adopted` the dead runner's pid. Without it `head::held` held the fix-up for good.
//
// An attempt with no early `fixup` line is no orphan here: its batch reads `gating`, which the resume runs again as a new attempt
// (`super::resume`), as before.

use std::path::Path;

use l7r_base::layout::log_path_in;
use l7r_event_log::guards::event_log_hooks::now_stamp;
use serde_json::{json, Value};

use super::fixup::{self, Fix};
use super::{Lane, Redden};
use crate::attribute::{self, Verdict};
use crate::lines::BESIDE;
use crate::log::{self, Batch};
use crate::place::Place;

// Whether the attempt output `text` shows its gate's end (477 T625's reading, `land`'s `hand_in/fixup/later.rs`): `make done`'s
// verdict, green or red, or the top-level make's own failure - and whether that end is red. Bold codes stripped.
fn ended(text: &str) -> (bool, bool) {
    let plain = |l: &str| l.replace("\x1b[1m", "").replace("\x1b[0m", "");
    let red = text
        .lines()
        .map(plain)
        .any(|l| l.starts_with("GATE FAILED:") || l.starts_with("make: ***"));
    let green = text.lines().map(plain).any(|l| l.contains("gate green"));
    (red || green, red)
}

// The early `fixup` line of batch `b` whose attempt a runner other than `me` started and left (the module's doc), among the whole
// lane log `all`, with that runner's pid (0 where no `start` line names one) and whether its gate was beside the review.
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
    // its gate's end anywhere in the log (a fix-up re-owed by a late red reply, `fixup/late.rs`, writes its early line again after
    // that gate's `beside` line); its repair's ended line needs no test of its own, being the batch's last `fixup` line, never early
    // (`fixup.rs` drops `early` as it writes `ended`), so the test above has already said none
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

// THE ADOPTION (the module's doc) of open batch `b`'s attempt left by a runner other than `me`: true where it adopted one - the
// caller then runs nothing more of the batch this step, whose lines it has just written.
//
// # Errors
//
// The lane's tree's git directory that cannot be named, or a line or the fix-up's end that could not be written.
pub fn adopt(l: &Lane, b: &Batch, me: u32) -> Result<bool, String> {
    let Some((line, by, beside)) = orphan(&log::read(l.common), b, me) else {
        return Ok(false);
    };
    let Some((tree, dir)) = super::bring::lane_tree(l, &b.id, super::gate_lock::GIT_DIR_WAIT_S)?
    else {
        return Ok(false);
    };
    let held = l7r_gate_tree::lock::holder(&dir, Path::new("/proc")).is_some();
    take(l, b, (&tree, held), (&line, by, beside))
}

// What the attempt whose output is `text` came to: 2 red, 0 green, -1 where it shows no end - and none while it shows none and a
// gate still holds the lane's tree (`held`).
fn code(text: &str, held: bool) -> Option<i32> {
    let (end, red) = ended(text);
    let code = if red { 2 } else { i32::from(end) - 1 };
    (end || !held).then_some(code)
}

// [`adopt`]'s work on the attempt of the early line `line` in the lane's `tree`, whose lock a gate holds where `held`: runner `by`'s,
// its gate beside the review where `beside`.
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
