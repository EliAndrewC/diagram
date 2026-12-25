// A TASK WAITING ON ITS FEATURE'S TOOLING FIX: a round arbiter's ruling can ask for a fix of the tooling, and while it is open in
// a feature it can refuse the ticks of that feature's hand-ins. A piece of work whose hand-in it would refuse - the fix not made,
// or made and pending on another task - is passed over, said with the fix, as a lane repair is (`repairs::set_aside`): built now,
// it could not be handed in. The task whose line cites the fix's `ask:` trigger builds it and is offered, past the builder count
// too (`handout::passes`), since the others wait on it. Read at `staging`, where the handout is applied: a fix a hand-in settled
// there refuses no tick.

use super::passed::Passed;

// Each piece of `out` but a lane repair (its own wait is the offer's) whose hand-in its feature's open tooling fix would refuse,
// dropped and said in `passed`.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits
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
