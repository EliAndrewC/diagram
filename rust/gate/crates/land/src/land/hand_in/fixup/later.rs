// A FIX-UP OWED WHILE ITS GATE RUNS IS HANDED IN WITH EVERY RED OF THAT GATE (468 T28, lane-71's tier-review finding f111; 461
// FR-004, the GM 2026-11-28: "let's fix all the coverage issues all at once"): since 468 T18 the batch's one fix-up is owed at
// the gate's first one-pass red, and since T20 each later red of the same attempt is appended to its repair entry with one `owed`
// wake (`appended`). A builder that handed in before such a red was appended left it to no one: the commit arrived, the fix-up
// counted spent, and the next attempt read that red by the rules before it - placed ejects, unplaced halves (the lane's
// `lane_batch/src/run/fixup.rs` module doc). Lane-72 and lane-73 (2026-12-01) had their cover-step reds appended 16 and 12 minutes after
// the early fix-up was owed, well inside a fix-up builder's time to a hand-in.
//
// So the hand-in of a fix-up is held at its `ready` step (the lane takes the commit only once that attempt ends anyway, so the hold
// costs the batch nothing):
//
// 1. WHILE THE GATE STILL RUNS: the repair's last `fixup` line marked early names its attempt's file, no `run`, `beside` or
//    ended `fixup` line of the batch names that file after it, no line before it ended its own gate (a `run` line of the file, a
//    `beside` line of its `t0`; 472 T39), the attempt's own runner (the pid of the last lane `start` line before the early line)
//    lives and holds the lane's lock, and the attempt log shows no gate's end. A runner gone mid-gate appends nothing more, so
//    its death lets the hand-in through (no line would ever end the wait) - even where another runner, restarted since, holds
//    the lock (477 T625, the round arbiter's ruling ask:lane-551-dead-attempt: lane-551's runner killed by memguard at 14:24Z,
//    its gate ended red at 14:53Z, fix-up r573's hand-in refused for good until make lane-end).
// 2. WHILE A RED APPENDED SINCE THE BRIEF IS UNSHOWN: an `owed` wake of the repair whose `appended` units the builder was not
//    briefed with (stamped at or after the tree's last brief line; every one where that line has no time) and no refusal of this
//    tree has named.
//
// Each refusal names the reds and records them as shown in the tree's git directory ([`SHOWN`]), so a builder is told each red
// once and the hand-in after the last passes.

use std::path::Path;

use l7r_gate_reviews::reviews::tier_review;
use l7r_shared::builder_queue::repairs::Repair;
use l7r_shared::lane_log::lines_of;
use l7r_shared::lane_wake;
use serde_json::Value;

// The file of the tree's git directory holding the units its refusals named.
pub(super) const SHOWN: &str = "l7r-fixup-shown";

// The strings of `v`, an array.
fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

// Unit `unit` of batch `batch` as a refusal names it (468 T244): a tier review finding (`review <id> <class>`) with its commit and
// text from the review's `log`, as the restart's Mend list named it (the lane's `dispatch/builder.rs` `mend`) - since 468 T228 a
// builder at work learns of an appended finding only here, with no session to ask; any other unit, or a finding the log holds no
// line for, as it stands.
fn told(log: &[Value], batch: &str, unit: &str) -> String {
    let finding = |(id, class): (&str, &str)| {
        let f = log
            .iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id)?;
        let on = f["commit"].as_str().unwrap_or_default();
        let text = f["text"].as_str().unwrap_or_default();
        Some(format!(
            "review {id} ({class}, on {}): {text}",
            on.get(..10).unwrap_or(on)
        ))
    };
    unit.strip_prefix("review ")
        .and_then(|rest| rest.split_once(' '))
        .and_then(finding)
        .unwrap_or_else(|| unit.to_owned())
}

// Whether the attempt log `at` shows its gate's end (477 T625): `make done`'s closing verdict, green or red (`gate green`, `GATE
// FAILED:`), or the top-level make's own failure (`make: ***`, a gate red before `done`), read with its bold codes stripped.
fn log_ended(at: &str) -> bool {
    let text = std::fs::read_to_string(at).unwrap_or_default();
    text.lines().any(|l| {
        let plain = l.replace("\x1b[1m", "").replace("\x1b[0m", "");
        plain.contains("gate green")
            || plain.starts_with("GATE FAILED:")
            || plain.starts_with("make: ***")
    })
}

// Whether `pid`, the runner that started an attempt, still runs the lane (477 T625): it lives and holds the lane's lock, the pid
// the lock file names. Another runner holding the lock - one restarted mid-gate after memguard killed the first (lane-551,
// 2026-12-16) - is no sign the attempt runs: no line of its own will ever end it.
fn own_runner_lives(common: &Path, pid: u64) -> bool {
    let named =
        std::fs::read_to_string(l7r_shared::names::lane_dir(common).join(lane_wake::RUNNER_LOCK))
            .ok()
            .and_then(|t| t.trim().parse::<u64>().ok());
    named == Some(pid)
        && Path::new(&format!("/proc/{pid}")).exists()
        && lane_wake::runner_lives(common)
}

// The pid of the lane runner that started the gate of `r`'s last early `fixup` line: the last lane `start` line before it in the
// whole lane log `all` (a correctness-tier runner's, marked `tier`, is not the lane's); none where no line names one.
fn attempt_runner(r: &Repair, all: &[Value]) -> Option<u64> {
    let i = all.iter().rposition(|l| {
        l["batch"] == r.batch.as_str()
            && l["event"] == "fixup"
            && l["repair"] == r.id.as_str()
            && l["early"] == true
    })?;
    all[..i]
        .iter()
        .rev()
        .find(|l| l["event"] == "start" && l["tier"].is_null())?["pid"]
        .as_u64()
}

// The attempt file of `r`'s gate where it still runs (the module's 1), among its batch's `lines` of the whole lane log `all`.
fn running(common: &Path, r: &Repair, all: &[Value], lines: &[&Value]) -> Option<String> {
    let early =
        |l: &&Value| l["event"] == "fixup" && l["repair"] == r.id.as_str() && l["early"] == true;
    let i = lines.iter().rposition(early)?;
    let at = lines[i]["attempt"].as_str()?;
    let ends = |l: &&&Value| {
        matches!(l["event"].as_str(), Some("run" | "beside" | "fixup")) && l["attempt"] == at
    };
    // a line that ended the early line's own gate ends it wherever it stands: a fix-up owed again on top of its commit after the
    // gate ended (a tier review's red) writes a `fixup` line still marked early naming the same attempt (lane-147's r196, held
    // after its gate's `beside` line of 15:37:58 by the re-owed line of 15:42:46, a wait no later line would end). A `run` line's
    // file is its one gate's; a `beside` file is not - 13 batches (lane-108 to lane-143) reused `<batch>.beside-1.log` for the
    // fix-up check's gate - so before the early line a `beside` line counts only where its `t0` is the early line's, the gate's
    // start the lane stamps on it (472 T39); an early line with no `t0` (written before it) takes any, as it did
    let t0 = &lines[i]["t0"];
    let gate_end = |l: &&Value| {
        l["attempt"] == at
            && (l["event"] == "run" || (l["event"] == "beside" && (t0.is_null() || l["t0"] == *t0)))
    };
    let ended = lines[i + 1..].iter().any(|l| ends(&l)) || lines.iter().any(gate_end);
    let own = attempt_runner(r, all).is_some_and(|pid| own_runner_lives(common, pid));
    (!ended && own && !log_ended(at)).then(|| at.to_owned())
}

// Why fix-up `r`'s hand-in from the tree of `git_dir`, briefed at `briefed`, waits (the module's doc), its refusal's words before
// the re-run; none where it goes on. The units it names are recorded as shown.
//
// # Errors
//
// The shown units that could not be written.
pub(super) fn held(
    common: &Path,
    git_dir: &Path,
    r: &Repair,
    briefed: Option<&str>,
) -> Result<Option<String>, String> {
    let lane = lines_of(&l7r_shared::names::lane_dir(common).join(l7r_shared::names::LANE_LOG));
    let lines: Vec<&Value> = lane
        .iter()
        .filter(|l| l["batch"] == r.batch.as_str())
        .collect();
    let file = git_dir.join(SHOWN);
    let mut shown: Vec<String> = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .map(|v| strings(&v))
        .unwrap_or_default();
    let since = |l: &&Value| briefed.is_none_or(|b| l["utc"].as_str().unwrap_or_default() >= b);
    let mut appended: Vec<String> = Vec::new();
    for l in lines
        .iter()
        .filter(|l| l["event"] == "owed" && l["repair"] == r.id.as_str())
        .filter(|l| since(l))
    {
        for u in strings(&l["appended"]) {
            if !appended.contains(&u) {
                appended.push(u);
            }
        }
    }
    let unseen: Vec<String> = appended
        .iter()
        .filter(|u| !shown.contains(u))
        .cloned()
        .collect();
    let gate = running(common, r, &lane, &lines);
    let named: Vec<String> = match &gate {
        Some(_) => {
            let mut all = r.units.clone();
            all.extend(appended.iter().filter(|u| !r.units.contains(u)).cloned());
            all
        }
        None if unseen.is_empty() => return Ok(None),
        None => unseen,
    };
    let log = tier_review::read(common);
    let reds: Vec<String> = named.iter().map(|u| told(&log, &r.batch, u)).collect();
    let (batch, id, reds) = (&r.batch, &r.id, reds.join(", "));
    let why = gate.map_or_else(
        || format!("red(s) were appended to batch {batch}'s fix-up (repair {id}) after you were briefed or last told: {reds}. The batch takes ONE fix-up, so mend them in this same pass, then run it again"),
        |at| format!("batch {batch}'s fix-up (repair {id}) was owed while its gate still runs ({at}), and each later red that gate shows is appended to this repair for this same pass (468 T20) - the lane takes the commit only once that gate ends. Its reds so far: {reds}. Mend any not yet mended, wait for that gate to end (make lane says where the batch stands), then run it again"),
    );
    for u in named {
        if !shown.contains(&u) {
            shown.push(u);
        }
    }
    std::fs::write(&file, Value::from(shown).to_string())
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(Some(why))
}

#[cfg(test)]
mod tests;
