// What shows, in the lane's log and never by the session's word alone, that promotion is stopped and which check is broken: the two
// questions `make develop-fix` asks before it runs anything.
//
// 1. PROMOTION IS STOPPED. `BATCH=` names each snapshot the fault turned red, and the log holds a red run of it. With no `BATCH=` it
//    stands still: `staging` has held a change that `develop` lacks for [`STILL_S`], and no `moved` line was written in that time.
//    That is a check that hangs, a runner that ends on an error, or a wait that never ends, none of which leaves a red run.
// 2. THE CHECK `SKIP_CHECK=` NAMES IS BROKEN. It is one of promotion's own that can stop it, and a named snapshot's run was red in it.
//    With no `BATCH=` it is the one the last snapshot entered and never left: that snapshot has no `run` line, and the last check its
//    attempt's file opens is this one.

use serde_json::Value;

use super::{git, Fix, DEVELOP, STAGING};
use crate::log;
use crate::snapshot::{GOAL, REPORTED};

// How long promotion has stood with a change waiting before it is read as stopped where no run was red.
// PROCESS: GUESS - 30 minutes; a snapshot of the slowest tests took 12
pub(super) const STILL_S: f64 = 1800.0;

// Question 1 of the lane's lines `own`: why this is no stopped promotion, None where it is one.
pub(super) fn not_stopped(f: &Fix, own: &[Value], batches: &[String]) -> Option<String> {
    let red = |b: &&String| !own.iter().any(|l| ran_red(l, b));
    if let Some(b) = batches.iter().find(red) {
        return Some(format!("the lane's log holds no red run of {b} - BATCH= names the snapshots of promotion (check-<n>) the fault turned red; a change that mends no red one reaches develop in its turn"));
    }
    (batches.is_empty() && !still(f, own)).then(|| {
        format!(
            "promotion is not stopped: develop moved, or nothing waited on staging, within {} minutes - BATCH= names the snapshots (check-<n>) the fault turned red; any other change reaches develop in its turn",
            STILL_S / 60.0
        )
    })
}

fn ran_red(l: &Value, id: &str) -> bool {
    l["event"] == "run" && l["id"] == id && l["code"] != 0
}

// Whether the oldest change `develop` lacks, and the last move of `develop`, are both [`STILL_S`] old.
fn still(f: &Fix, own: &[Value]) -> bool {
    let range = format!("{DEVELOP}..{STAGING}");
    let times = git(f.cwd, &["log", "--first-parent", "--format=%ct", &range]).unwrap_or_default();
    let waits = times.lines().filter_map(|t| t.parse::<f64>().ok());
    let moved = own.iter().rfind(|l| l["event"] == "moved");
    let moved = moved
        .and_then(|l| l["utc"].as_str())
        .map(karo_os::iso::epoch);
    waits
        .reduce(f64::min)
        .is_some_and(|w| (f.now)() - w.max(moved.unwrap_or(0.0)) >= STILL_S)
}

// Question 2: why the check `skip` may not be left out, None where it may.
pub(super) fn not_broken(f: &Fix, own: &[Value], batches: &[String], skip: &str) -> Option<String> {
    let stops = |c: &&String| !REPORTED.contains(&c.as_str());
    let checks: Vec<&str> = f.checks.iter().filter(stops).map(String::as_str).collect();
    if !checks.contains(&skip) {
        return Some(format!("SKIP_CHECK= names one check of promotion's that can stop it ({}), never {skip} - the fix's own tests and every other check are run", checks.join(", ")));
    }
    let names = |red: &Value| red.as_array().is_some_and(|r| r.iter().any(|c| c == skip));
    let red = own
        .iter()
        .any(|l| names(&l["red"]) && batches.iter().any(|b| ran_red(l, b)));
    let broken = red || (batches.is_empty() && hung(f, own).as_deref() == Some(skip));
    (!broken).then(|| format!("nothing in the lane's log shows {skip} broken: no snapshot of BATCH= was red in it, and the last one did not stop inside it - run the command without SKIP_CHECK="))
}

// The check the last snapshot is still inside, by its attempt's file; None where that snapshot's run ended.
fn hung(f: &Fix, own: &[Value]) -> Option<String> {
    let last = own.iter().rfind(|l| l["event"] == "snapshot")?;
    if own
        .iter()
        .any(|l| l["event"] == "run" && l["id"] == last["id"])
    {
        return None;
    }
    let file = format!("{}.log", last["id"].as_str()?);
    let dir = f.common.join(log::DIR).join(crate::ask::ATTEMPTS);
    let text = std::fs::read(dir.join(file)).ok()?;
    let head = format!("== make {GOAL} ");
    let text = String::from_utf8_lossy(&text);
    let entered = text.lines().rev().find_map(|l| l.strip_prefix(&head))?;
    entered.split_whitespace().next().map(str::to_owned)
}
