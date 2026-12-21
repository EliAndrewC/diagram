// THE WORK A BRIEF WILL TAKE (477 T602): of the scheduling policy's ranking, the work `make builder-brief` briefs without a
// refusal of its own - the one reading `make builder-next`'s offer, the brief's departure test and the watchdog's free pick share.
// WHY: at 2026-12-16 ~04:14Z `make builder-next` and the watchdog offered 477 T587 (place 134 of the run list) while `make
// builder-brief` refused it for 477 T600 (place 2): the offer passed T600 over as the lane's runner's (477 T419) and named T599,
// which the brief refuses as already built (477 T159), while the departure test ranked the ranking whole. Two things pass a piece
// over here, each said as a line:
//
// - the run list's picks the lane's runner takes (`policy::run::runners_said`), at the session's own brief alone - the runner's own
//   brief (`L7R_LANE_AGENT`) ranks them as its walk does;
// - a pick whose task line names its standing evidence of being built (`super::built::found`), which the brief refuses for want of
//   `BUILT_OK` - a lane repair is briefed for its entry and never asked, as the brief never asks it.
//
// A pick whose tree the handout refuses (the count, the clone's own commits) is the walk's own (`builder_queue.rs`'s
// `walked`), named with its `SCHED_OK`, which the brief takes.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_queue::builder_queue::policy::{self, Ranked, Ranking, Source};

// The ranking's work in order less what a brief would not take, and a line for each piece passed over (`passed over: <name> -
// <why>`): `runner` true for the lane's runner's own brief, which passes none of its run list's picks over; `staged` whether the
// clone hands in at `staged`, where a task line is read as `staging` holds it.
pub(crate) fn offered<'a>(
    clone: &Path,
    common: &Path,
    r: &'a Ranking,
    staged: bool,
    runner: bool,
) -> (Vec<&'a Ranked>, Vec<String>) {
    // 497 T04: the built check first, over the ranking whole - asked after the runner's partition, a built run-list pick was said
    // `the lane's runner takes it`, which the runner's walk passes over in silence (495 T29 on 2026-12-19)
    let mut specs = BTreeMap::new();
    let mut said = Vec::new();
    let mut out = Vec::new();
    for w in &r.work {
        if matches!(w.work.source, Source::Repair(_)) {
            out.push(w);
            continue;
        }
        match built(
            clone,
            common,
            &w.work.key,
            &w.work.tasks,
            staged,
            &mut specs,
        ) {
            Some(why) => said.push(format!("passed over: {} - {why}", w.work.name())),
            None => out.push(w),
        }
    }
    if runner {
        return (out, said);
    }
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let (kept, taken) = policy::run::runners(&read, r.run.as_ref(), out);
    let takes = policy::run::RUNNER_TAKES;
    said.extend(taken.iter().map(|n| format!("passed over: {n} - {takes}")));
    (kept, said)
}

// [`offered`] as `make builder-next` asks it over the pool `p`: the session's offer, read as the clone hands in.
#[must_use]
pub fn of<'a>(p: &crate::builder_tree::Pool, r: &'a Ranking) -> (Vec<&'a Ranked>, Vec<String>) {
    let staged =
        l7r_lane::tiers::hand_in_base(&p.common) == Ok(l7r_base::builder_pool::Base::Staged);
    offered(&p.clone, &p.common, r, staged, false)
}

// Why `make builder-brief` refuses `tasks` of the feature keyed `key` as built already, in one clause; none where it would not.
// `specs` keeps each feature's tasks text read once.
#[must_use]
pub fn built(
    clone: &Path,
    common: &Path,
    key: &str,
    tasks: &[String],
    staged: bool,
    specs: &mut BTreeMap<String, String>,
) -> Option<String> {
    let text = specs.entry(key.to_owned()).or_insert_with(|| {
        super::spec_of(clone, key, false, staged)
            .map(|(_, t)| t)
            .unwrap_or_default()
    });
    let lines: Vec<(&String, String)> = tasks
        .iter()
        .filter_map(|t| super::task_line(text, t).map(|l| (t, l)))
        .collect();
    let (task, why) = super::built::found(clone, common, key, &lines, staged)?;
    Some(format!("make builder-brief refuses it as built already ({key} {task}: {why}); withdraw it (make task-withdraw F={key} T={task}) or brief it on BUILT_OK"))
}
