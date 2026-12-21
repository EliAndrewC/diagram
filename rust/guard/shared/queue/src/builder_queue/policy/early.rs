// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// A TASK WHOSE BUILDER STOPPED BEFORE BUILDING, TOO EARLY (499 T73): the lane's runner logs a [`EARLY`] move where a run-list
// builder's report says `stopped before building` for any reason but `already built` (the lane crate's `dispatch::run::early`),
// and the ranking passes that task over, said with the report's reason and what lifts it ([`held_back`]), until the reason can
// have changed: the time its STATE names (`not before <utc>`) has passed, the task it names (`until <feature> T<n> lands`) is
// ticked, the lane repair it names (`until r<n> lands`, 499 T62's wait on r673) is no longer open, or, where it names neither, [`EARLY_S`] since the move. The last move of a task stands. A lane repair is never held so.
// WHY: on 2026-12-21 02:07Z to 02:15Z the runner briefed 499 T63 three times (its window held 8 of the 40 code tasks it recounts),
// each builder stopping before building for the same reason; 499 T65's working day had not passed either.
// GUARD_EDIT_OK: feature 499 T73 - a new operation, a task its builder found too early passed over until its reason can have changed

use std::path::Path;

use serde_json::Value;

use super::passed::Passed;
use super::run::{mark, Mark};

// The `move` the lane's runner logs for a run-list builder that stopped before building (the module's doc).
pub const EARLY: &str = "run-early";

// GUESS knob (499 T73): how long a task whose builder stopped before building, naming no time and no task, is held off. Four hours:
// long beside the 2 to 7 minutes 499 T63's three briefs came apart, short beside the day 499 T63 and T65 each waited on.
// PROCESS: GUESS
pub const EARLY_S: f64 = 4.0 * 3600.0;

// A task held off ([`standing`]): its name, and why, said as the ranking passes it over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Early {
    // `499 T63`.
    pub name: String,
    // The reason and what lifts it.
    pub why: String,
}

// The [`EARLY`] moves among the lane log's `lines`, the last of each task.
fn moves(lines: &[Value]) -> Vec<&Value> {
    let mut last: Vec<&Value> = Vec::new();
    for l in lines
        .iter()
        .filter(|l| l["event"] == "move" && l["move"] == EARLY)
    {
        last.retain(|o| o["task"] != l["task"]);
        last.push(l);
    }
    last
}

// The tasks held off at `now` (epoch seconds) by the lane log's `lines`, the clone at `clone` reading a named task's box and the
// lane's open repairs (read once, and only where a hold names a repair); each with the time it lapses by the clock, where a time
// bounds it.
fn standing_in(lines: &[Value], clone: &Path, now: f64) -> Vec<(Early, Option<f64>)> {
    let open = std::cell::OnceCell::new();
    let landed = |t: &str| {
        if !is_repair(t) {
            return mark(clone, t) == Mark::Ticked;
        }
        let ids: &Vec<String> = open.get_or_init(|| {
            super::super::repairs::open(&super::super::common_of(clone))
                .into_iter()
                .map(|r| r.id)
                .collect()
        });
        !ids.iter().any(|id| id == t)
    };
    moves(lines)
        .into_iter()
        .filter_map(|m| held(m, now, &landed))
        .collect()
}

// Whether `name` is a lane repair's id, `r673`.
fn is_repair(name: &str) -> bool {
    name.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The tasks held off at `now` under the git common directory `common`, its lane's log read afresh (the module's doc).
#[must_use]
pub fn standing(common: &Path, clone: &Path, now: f64) -> Vec<Early> {
    let lane = l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG);
    let token = format!("\"{EARLY}\"");
    let lines = l7r_lane::lane_log::kept::lines_kept(&lane, common, &[token.as_str()]);
    standing_in(&lines, clone, now)
        .into_iter()
        .map(|(e, _)| e)
        .collect()
}

// The hold move `m` makes at `now`, `landed` saying whether a task is ticked, with the time it lapses by the clock (none where only
// a task bounds it); none once lifted.
fn held(m: &Value, now: f64, landed: &dyn Fn(&str) -> bool) -> Option<(Early, Option<f64>)> {
    let text = |k: &str| m[k].as_str().filter(|s| !s.is_empty());
    let name = text("task")?;
    let until = text("until");
    let after = text("after");
    let mut lifts = Vec::new();
    let mut stands = false;
    let mut lapses = None;
    if let Some(u) = until {
        lapses = l7r_base::iso::parse(u);
        stands |= lapses.is_some_and(|t| now < t);
        lifts.push(format!("not before {u}"));
    }
    if let Some(a) = after {
        stands |= !landed(a);
        lifts.push(format!("until {a} lands"));
    }
    if lifts.is_empty() {
        let end = l7r_base::iso::parse(text("utc")?)? + EARLY_S;
        stands = now < end;
        lapses = Some(end);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        lifts.push(format!(
            "not before {} (no time or task named; 499 T73's GUESS bound)",
            l7r_base::iso::utc(end as u64)
        ));
    }
    let early = Early {
        name: name.to_owned(),
        why: format!(
            "its run-list builder stopped before building ({}): held off {}",
            text("why").unwrap_or("no reason given"),
            lifts.join(" and ")
        ),
    };
    stands.then_some((early, lapses))
}

// Each piece of `out` but a lane repair with a task held off, read from the ranking's one reading of the lane's log, dropped and
// said in `passed`; the earliest time a hold lapses by the clock told to the kept ranking (`super::kept::lapses_at`).
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let early = standing_in(g.reads.lane(), g.clone, l7r_base::iso::now());
    for (_, t) in &early {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        t.inspect(|t| super::kept::lapses_at(t.ceil() as u64));
    }
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        let found = w.tasks.iter().find_map(|t| {
            let name = format!("{} {t}", w.key);
            early.iter().find(|(e, _)| e.name == name)
        });
        let Some((e, _)) = found else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why: e.why.clone(),
        });
        false
    });
}

#[cfg(test)]
mod tests;
