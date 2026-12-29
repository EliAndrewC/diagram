// A TASK WHOSE REPAIR IS HANDED IN AND WAITS FOR ITS PROMOTION: the lane ejected the task's last hand-in, and an integrate repair of it,
// built on top of `staging`, is committed there. That repair is no hand-in (`karo_lane::lane_log::hand_ins_and_fix_ups`), so the ejected
// one still reads as the task's last, and a build half's task would be offered as its closing half ([`super::half::open`]). Nothing can be
// done with it yet: a tick is refused until `develop` holds the repair (the task_tick crate's `ejected_refusal`), and the repair may hold
// the closing half already, its builder having taken it up in the task's own tree. So the task is passed over while `staging` alone holds
// the repair, and offered as before once `develop` or main does, or where no branch holds it. A repair still to be built holds nothing
// here: it is offered itself, ahead of the task.

use std::collections::BTreeMap;

use karo_lane::lane_log::{answers, HandIn, Mentions};
use karo_text::names::{own, STAGING};

use super::super::facts::held_by_each;
use super::on_main::{DEVELOP, MAIN};
use super::passed::Passed;

// PROCESS: TASK_TICK_BRANCH.done_on_develop
// Each piece of `out` but a lane repair with a task so repaired, dropped and said in `passed`.
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let ejected = ejected(out, g);
    // the usual ranking: no offered task's last hand-in is ejected, and git is asked nothing
    if ejected.is_empty() {
        return;
    }
    let by = answers(g.reads.pool());
    let commits = |r: &str| by.get(r).cloned().unwrap_or_default();
    let asked: Vec<&str> = ejected.values().flat_map(|r| commits(r)).collect();
    let revs = [STAGING, DEVELOP, MAIN];
    let held = held_by_each(g.clone, &revs.map(|r| (r, asked.clone())));
    let on = |rev: usize, c: &str| held[rev].contains(c);
    let waits = |name: &String| {
        let repair = ejected.get(name)?;
        let done = commits(repair);
        if done.iter().any(|c| on(1, c) || on(2, c)) {
            return None;
        }
        let commit = done.into_iter().rfind(|c| on(0, c))?;
        let short = commit.get(..10).unwrap_or(commit);
        Some(format!("handed in by its repair {repair}, whose {short} is on staging, not yet on develop: no tick of it is taken before"))
    };
    out.retain(|w| {
        let Some(why) = names(w).iter().find_map(waits) else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why,
        });
        false
    });
}

// The tasks of `w`, each as `<key> <task>`; none of a lane repair, the lane's own entry.
fn names(w: &super::Work) -> Vec<String> {
    if matches!(w.source, super::Source::Repair(_)) {
        return Vec::new();
    }
    w.tasks.iter().map(|t| format!("{} {t}", w.key)).collect()
}

// The tasks of `out` whose last hand-in the lane ejected, each with the repair that ejection names.
fn ejected(out: &[super::Work], g: &super::Ground) -> BTreeMap<String, String> {
    let mut last: BTreeMap<String, &HandIn> = BTreeMap::new();
    for h in g.reads.hand_ins() {
        for t in &h.tasks {
            let (key, id) = own(&h.feature, t);
            last.insert(format!("{key} {id}"), h);
        }
    }
    let lane = g.reads.lane();
    let index = Mentions::new(lane);
    out.iter()
        .flat_map(names)
        .filter_map(|name| {
            let repair = index.ejected_repair(&last.get(&name)?.commit, lane)?;
            Some((name, repair))
        })
        .collect()
}
