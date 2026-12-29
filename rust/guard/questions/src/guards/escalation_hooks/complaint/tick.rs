// What moves a complaint on with nobody asked (`make complaint-tick`, run each hour by the lane's runner while one stands open): the GM's
// saying it again held against its number, its fixes seen on `develop`, and the number taken again over the hours after them.
//
// Each wait has its end. The tasks are the lane's to carry, a step an agent owes is the runner's to start again, and either standing past its
// days is said to the session once. A stretch with too little work in it, or a number that no longer runs, is waited on for a week, and
// then another number is chosen.

use std::path::Path;

use karo_base::state::field;
use karo_lane::owed_due::stamp;
use karo_records::features::{spec_dir, task_view};
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use serde_json::{json, Value};

use super::super::owed::{now, rows};
use super::number::{keep, missed, run, Read};
use super::{change, file, is, list, say, shut, turn, wrong};

// How long after its task is ticked on develop a fix is taken to act: the running tools are built and taken by then. S1588's took 32 minutes.
// PROCESS: GUESS
const TAKEN: u64 = 3_600;
// How long an agent's step may stand before the session is told: two days.
// PROCESS: GUESS
const LEFT: u64 = 172_800;
// How long a stretch with too little in it, or the tasks, may be waited for: a week.
// PROCESS: GUESS
const WEEK: u64 = 604_800;

fn secs(utc: &str) -> u64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = karo_os::iso::parse(utc).unwrap_or(0.0) as u64;
    at
}

// Whether `task`, `S12` or `F123.T04`, is ticked on develop.
fn ticked(clone: &Path, task: &str) -> bool {
    let (feature, id) = if is_standalone(task) {
        (STANDALONE, task)
    } else {
        task.trim_start_matches('F')
            .split_once('.')
            .unwrap_or_default()
    };
    spec_dir::matching(clone, feature).iter().any(|home| {
        let files = task_view::of_named(clone, "develop", &spec_dir::name(home));
        task_view::holding(&files, id).is_some_and(|t| !t.open)
    })
}

// The number taken again over the hours since the fixes act.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
fn take(clone: &Path, id: usize, row: &Value) -> Result<(), String> {
    let (live, now) = (field(row, "live"), now());
    let numbers = list(row, "numbers");
    let hours = numbers.iter().filter_map(|n| n["hours"].as_f64());
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let most = (hours.fold(0.0, f64::max) * 3600.0) as u64;
    if now < secs(live) + most {
        return Ok(());
    }
    let until = stamp(now);
    let all: Result<Vec<Read>, String> = numbers
        .iter()
        .map(|n| run(clone, n, live, &until))
        .collect();
    let stale = |why: &str| {
        if now < secs(live) + WEEK {
            return Ok(());
        }
        change(clone, id, |row| wrong(row, why))
    };
    let all = match all {
        Ok(all) => all,
        Err(why) => return stale(&why),
    };
    let bad = all.iter().any(|r| r.bad);
    if !bad && all.iter().any(|r| !r.enough) {
        return stale("a week after its fixes the number had still not seen enough work to say");
    }
    let (state, why) = if bad {
        ("tried", "its fixes are live and its number is still past the bar: what they left out is to be counted")
    } else {
        (
            "proving",
            "its number passed, and a reader who built none of it is to prove it not done",
        )
    };
    change(clone, id, |row| {
        keep(row, &all);
        turn(row, state, why);
    })
}

// Says once that `row` has stood where it is past its time.
fn overdue(clone: &Path, id: usize, row: &Value) -> Result<(), String> {
    let fixing = is(row, "fixing");
    let most = if fixing { WEEK } else { LEFT };
    if row["told"] == true || now() < secs(field(row, "since")) + most {
        return Ok(());
    }
    let owes = if fixing {
        "its tasks have not all landed"
    } else {
        "no agent of the runner's has answered it"
    };
    say(clone, &format!("The GM's complaint #{id}, \"{}\", has been {} since {}: {owes} (make complaints). Carry it on; it is not for the GM to ask about.", field(row, "words"), field(row, "state"), field(row, "since")));
    change(clone, id, |row| row["told"] = json!(true))
}

fn step(clone: &Path, id: usize, row: &Value) -> Result<(), String> {
    let (miss, read) = missed(clone, row)?;
    if let Some(utc) = miss {
        let why = format!(
            "the GM raised it again at {utc}, and its number calls the hours before that good"
        );
        return change(clone, id, |row| wrong(row, &why));
    }
    if read > 0 {
        change(clone, id, |row| {
            let all = row["moments"].as_array_mut().into_iter().flatten();
            all.for_each(|m| m["checked"] = json!(true));
        })?;
    }
    if is(row, "fixing") {
        if !field(row, "live").is_empty() {
            return take(clone, id, row);
        }
        let mut tasks = list(row, "sources").iter().map(|s| field(s, "task"));
        if tasks.all(|t| t.is_empty() || ticked(clone, t)) {
            let live = stamp(now() + TAKEN);
            return change(clone, id, |row| row["live"] = json!(live));
        }
    }
    overdue(clone, id, row)
}

// Every complaint not closed, moved on where it can be: whose turn each is.
pub(super) fn tick(clone: &Path) -> Result<String, String> {
    let mut stopped = Vec::new();
    for (id, row) in (1..).zip(&rows(&file(clone))) {
        if !shut(row) {
            // one that fails stops no other
            stopped.extend(
                step(clone, id, row)
                    .err()
                    .map(|why| format!("#{id}: {why}")),
            );
        }
    }
    if !stopped.is_empty() {
        return Err(stopped.join("; "));
    }
    let all = rows(&file(clone));
    let open = (1..).zip(&all).filter(|(_, r)| !shut(r));
    let said: Vec<String> = open
        .map(|(id, r): (usize, _)| format!("#{id} {}", field(r, "state")))
        .collect();
    Ok(format!("complaints: {}", said.join(", ")))
}
