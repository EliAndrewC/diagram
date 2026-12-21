// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// THE HAND-OUT'S READING OF A RANKING (461 T82; moved out of `policy.rs` for the file-scale bar, 477 T376): the work a brief or a
// start asks for ([`asked`]), the departure test against the policy's pick ([`departs`], [`departs_from`]) and the split of a ranking
// into the pick and the rest a handout path names ([`handout`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{
    benefit_of, boxes_by, bugfix, detection, dir_of, rank, ranks_blocking, run, Ranked, Ranking,
    Source, Work,
};

// THE WORK A BRIEF OR A START ASKS FOR (461 T82), as the ranking would hold it: `tasks` of the feature keyed `key` in the clone at
// `clone`, its classes read from their open boxes (a task with no open box is in no class), a file `specs` (a ranking's) holds
// not read again (472 T31). Its source is the feature's first.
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
        perf: any(&|t, x| crate::guards::set_down_hooks::performance(t, x, &plan)),
        bugfix: any(&|_, x| bugfix(x)),
        blocking: any(&|_, x| ranks_blocking(x)),
        detection: any(&|_, x| detection(x)), // GUARD_EDIT_OK: feature 477 T626 - the detection class read as blocking is
        measurement: any(&|_, x| super::measurement(x)), // 477 T649: the measurement class read as detection is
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

// A DEPARTURE FROM THE POLICY (461 T82, FR-011: "A brief or a Stop that departs from it is refused with the policy's own pick"): the
// pick - the ranking's first - and the member that departs, where `tasks` of the feature keyed `key` in the clone at `clone` - the work
// a brief asks for - rank below it by the GM's words, its CLASS, a perf task's BENEFIT or its feature's FORM (the module's steps 1,
// 1b and 2; the benefit 461 T220's, the GM 2026-11-30): [`departs_from`]
// the ranking's first; none where the ranking is empty.
#[must_use]
pub fn departs<'a>(
    r: &'a Ranking,
    clone: &Path,
    key: &str,
    tasks: &[String],
) -> Option<(&'a Ranked, Ranked)> {
    departs_from(r.work.first()?, r, clone, key, tasks)
}

// GUARD_EDIT_OK: feature 461 T114 - a bundle asked member by member, the one test a brief and a start share (T111)
// THE DEPARTURE TEST from `pick` (the ranking's first for a brief, its first class work for a start, 461 T104): none where the work
// asked shares a task of its feature with the pick (the pick itself, a bundle holding it, an unlisted pick being briefed); else the
// first member, asked ALONE as [`asked`] reads it, that ranks below the pick, with its rank. A BUNDLE IS ASKED BY EACH MEMBER (461
// T114, T104's D3): asked as one piece of work it took the class of any member, so a class task bundled beside one of no class hid
// the other's departure. WHY ONLY STEPS 1, 1B AND 2 (1b, a perf task's benefit, since 461 T220: his words of 2026-11-30 rank it,
// so a brief for a lesser estimate while a greater stands is a departure; `GUARD_EDIT_OK`: feature 461 T220): the caller's feature, the features' name order and a queue's own order (steps 3-5)
// are the tooling's tie-breaks, no words of the GM's, so a brief for one `share` feature's task while another `share` feature's
// stands first is no departure (a DECISION of T82: the record, with no feature line, would else refuse every brief but for the
// lowest-numbered feature).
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
    // GUARD_EDIT_OK: feature 477 T436 - with no run standing, a member ranks under the priority as the pick did
    let first = if r.run.is_none() {
        run::priority_of(clone)
    } else {
        Vec::new()
    };
    let member = |t: &String| {
        let mut w = asked(clone, key, std::slice::from_ref(t), &r.specs);
        w.measurement |= briefed_measurement(r, key, t);
        let mut one = rank(&r.read.policy, vec![w], &r.held, "");
        // GUARD_EDIT_OK: feature 477 T344 - under a run list a member ranks by its place in it, off the list last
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

// A QUEUE ENTRY BRIEFED KIND=measurement (490 T66): is `task` of the feature keyed `key` on such an entry of the ranking's boards?
// The ranking counts it a measurement whatever its line says (`entries`), so the member asked alone counts one too; read from its
// line alone it ranked below another measurement as the pick and was refused as a departure, though both stand in the one class.
fn briefed_measurement(r: &Ranking, key: &str, task: &String) -> bool {
    r.boards
        .iter()
        .filter(|b| b.key == key)
        .flat_map(|b| &b.entries)
        .any(|e| e.kind == "measurement" && e.tasks.contains(task))
}

// GUARD_EDIT_OK: feature 461 T82 - one split of the ranking into the lines owed and the work to hand out, which the Stop guard and
// the gate's three commands share, so none names a brief its departure test refuses
// GUARD_EDIT_OK: feature 461 T178 - the first unlisted task is the pick itself, briefed as a READY entry is: under FR-012's builder
// tier nothing is queued, and naming only its queue line left builder-next saying "the queue is empty" over 20-odd open class tasks
// WHAT A HANDOUT PATH NAMES (461 T82, T178), of `work` - a ranking, best first, less any work a `SCHED_OK` ground passed over: the
// pick, the ranking's first whatever its source - a queue entry, a repair, or an unlisted task offered by its `make builder-brief`,
// which [`departs`] never refuses (it shares the pick's task) - and, where the pick is unlisted, the other unlisted work ranked above
// every listed piece, best first. Listed work an unlisted task outranks is not named: its brief is a departure while that one stands.
// ONE TASK A HANDOUT (494 T43): the standing bundle of small related unlisted tasks (461 T225) is retired. WHY: replayed over 406
// one-task builders (489 T93, `docs/records/measurements/2026-12-18/489-t93-fixed-cost/results.md`) it joined 14 tasks in 6 groups,
// saving 0.5 to 2.9 h of 285 h and 1.8 to 3.8 M input-token equivalents against 8.4 M added, 3 of the 6 past the 300k context cap.
// A brief of several tasks (`T=a,b`) and a hand-in's `ALSO=` stand.
// GUARD_EDIT_OK: feature 494 T43 - the bundle retired, the pick named as ranked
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
