// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// THE HAND-OUT'S READING OF A RANKING: the work a brief or a start asks for ([`asked`]), the departure test against the policy's
// pick ([`departs`], [`departs_from`]) and the split of a ranking into the pick and the rest a handout path names ([`handout`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{
    benefit_of, boxes_by, bugfix, detection, dir_of, rank, ranks_blocking, run, Ranked, Ranking,
    Source, Work,
};

// THE WORK A BRIEF OR A START ASKS FOR, as the ranking would hold it: `tasks` of the feature keyed `key` in the clone at `clone`,
// its classes read from their open boxes (a task with no open box is in no class). A file `specs` (a ranking's) holds is not read
// again. Its source is the feature's first.
#[must_use]
pub fn asked(clone: &Path, key: &str, tasks: &[String], specs: &BTreeMap<PathBuf, String>) -> Work {
    let read = |d: &Path, n: &str| specs.get(&d.join(n)).cloned();
    let (open, plan) = dir_of(clone, key)
        .as_deref()
        .map(|d| boxes_by(&|n| read(d, n).unwrap_or_else(|| super::super::facts::spec_text(d, n))))
        .unwrap_or_default();
    let title = |t: &String| open.iter().find(|(id, _)| id == t).map(|(_, x)| x.clone());
    let any = |f: &dyn Fn(&String, &str) -> bool| {
        tasks.iter().any(|t| title(t).is_some_and(|x| f(t, &x)))
    };
    Work {
        key: key.to_owned(),
        tasks: tasks.to_vec(),
        source: Source::Entry(0),
        command: String::new(),
        perf: any(&|t, x| crate::builder_queue::perf::performance(t, x, &plan)),
        bugfix: any(&|_, x| bugfix(x)),
        blocking: any(&|_, x| ranks_blocking(x)),
        detection: any(&|_, x| detection(x)),
        measurement: any(&|_, x| super::measurement(x)),
        benefit: benefit_of(
            &mut tasks
                .iter()
                .filter_map(title)
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str),
        ),
    }
}

// A DEPARTURE FROM THE POLICY, which a brief or a start is refused for with the policy's own pick named: the pick - the ranking's
// first - and the member that departs, where `tasks` of the feature keyed `key` in the clone at `clone` - the work a brief asks
// for - rank below it, by [`departs_from`]; none where the ranking is empty.
#[must_use]
pub fn departs<'a>(
    r: &'a Ranking,
    clone: &Path,
    key: &str,
    tasks: &[String],
) -> Option<(&'a Ranked, Ranked)> {
    departs_from(r.work.first()?, r, clone, key, tasks)
}

// THE DEPARTURE TEST from `pick` (the ranking's first for a brief, its first class work for a start): none where the work asked
// shares a task of its feature with the pick (the pick itself, a bundle holding it, an unlisted pick being briefed); else the
// first member, asked ALONE as [`asked`] reads it, that ranks below the pick, with its rank. A BUNDLE IS ASKED BY EACH MEMBER:
// asked as one piece of work it would take the class of any member, so a class task bundled beside one of no class would hide the
// other's departure.
//
// ONLY THREE STEPS OF THE POLICY'S RANK COUNT: the CLASS, a performance task's BENEFIT and the feature's FORM, since those are
// what the GM's words set. The caller's feature, the features' name order and a queue's own order are the tooling's tie-breaks,
// so a brief for one `share` feature's task while another `share` feature's stands first is no departure; counted, they would
// refuse every brief but the first feature's wherever the record names no feature. Under a run list or a priority the place in it
// stands for all three.
#[must_use]
pub fn departs_from<'a>(
    pick: &'a Ranked,
    r: &Ranking,
    clone: &Path,
    key: &str,
    tasks: &[String],
) -> Option<(&'a Ranked, Ranked)> {
    if pick.work.key == key && pick.work.tasks.iter().any(|t| tasks.contains(t)) {
        return None;
    }
    // with no run standing, a member ranks under the priority as the pick did
    let first = if r.run.is_none() {
        run::priority_of(clone)
    } else {
        Vec::new()
    };
    let member = |t: &String| {
        let mut w = asked(clone, key, std::slice::from_ref(t), &r.specs);
        w.measurement |= briefed_measurement(r, key, t);
        let mut one = rank(&r.read.policy, vec![w], &r.held, "");
        // under a run list a member ranks by its place in it, off the list last
        if let Some(s) = &r.run {
            run::order(&mut one, &s.run);
        }
        run::prioritized(&mut one, &first);
        one.pop()
    };
    tasks
        .iter()
        .filter_map(member)
        .find(|me| (pick.key.0, &pick.key.1, pick.key.2) < (me.key.0, &me.key.1, me.key.2))
        .map(|me| (pick, me))
}

// A QUEUE ENTRY BRIEFED KIND=measurement: is `task` of the feature keyed `key` on such an entry of the ranking's boards? The
// ranking counts it a measurement whatever its line says (`entries`), so the member asked alone must count as one too; read from
// its line alone it would rank below another measurement that is the pick, and be refused as a departure though both stand in the
// one class.
fn briefed_measurement(r: &Ranking, key: &str, task: &String) -> bool {
    r.boards
        .iter()
        .filter(|b| b.key == key)
        .flat_map(|b| &b.entries)
        .any(|e| e.kind == "measurement" && e.tasks.contains(task))
}

// WHAT A HANDOUT PATH NAMES, of `work` - a ranking, best first, less any work a `SCHED_OK` ground passed over: the pick, the
// ranking's first whatever its source - a queue entry, a repair, or an unlisted task offered by its `make builder-brief`, which
// [`departs`] never refuses (it shares the pick's task) - and, where the pick is unlisted, the other unlisted work ranked above
// every listed piece, best first. Listed work an unlisted task outranks is not named, since its brief is a departure while that
// one stands. The Stop guard and the gate's commands share this one split, so none of them names a brief the departure test
// refuses.
//
// ONE TASK A HANDOUT: the pick is never joined with other small tasks. Replayed over 406 one-task builders, a bundle of small
// related tasks saved little of their time and cost more tokens than it saved, half the bundles passing the context cap
// (`docs/process/BUILDER_SCHEDULING_POLICY/measurements/2026-12-18/489-t93-fixed-cost/results.md`). A brief of several
// tasks (`T=a,b`) and a hand-in's `ALSO=` stand.
#[must_use]
pub fn handout<'a>(work: &[&'a Ranked]) -> (Vec<&'a Ranked>, Option<&'a Ranked>) {
    let unlisted = |w: &&&Ranked| matches!(w.work.source, Source::Unlisted(_));
    let Some(pick) = work.first().copied() else {
        return (Vec::new(), None);
    };
    let rest = if unlisted(&&pick) {
        work[1..].iter().take_while(unlisted).copied().collect()
    } else {
        Vec::new()
    };
    (rest, Some(pick))
}
