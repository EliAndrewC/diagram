// A TASK WAITING ON ITS FEATURE'S TOOLING FIX (477 T643): a piece of work whose tasks' hand-in a round-arbiter tooling fix open in
// its feature would refuse at its tick - not made, or made and pending on another task - is passed over, said with the fix, as a
// lane repair is (`repairs::set_aside`); the task whose line cites the fix's `ask:` trigger builds it and is offered, past the
// builder count too (`handout::passes`). Read at `staging`, where the handout is applied: a fix a hand-in settled there refuses
// no tick. WHY: on 2026-12-16 477's fix ask:lane-551-dead-attempt stood open while 477 builders held the trees, each hand-in
// refused for it, and its own task 477 T625 got no tree at the stepped count of 2.
// GUARD_EDIT_OK: feature 477 T643 - a new operation, the tasks waiting on their feature's open tooling fix passed over

use super::passed::Passed;

// Each piece of `out` but a lane repair (its own wait is the offer's) whose hand-in its feature's open tooling fix would refuse,
// dropped and said in `passed`.
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let common = super::super::common_of(g.clone);
    let mut aside = super::super::repairs::Aside::new(&common);
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        let Some(why) = aside.waits(&w.key, &w.tasks, None, true) else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why,
        });
        false
    });
}
