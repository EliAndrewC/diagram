// The one snapshot case kept on real `git` beside its described run (at most five a module): a bisection that ejects one change, runs a
// prefix with a later repair applied and moves `develop`. The tier acts there on what `git` itself left in its tree one command
// before - an index with a revert or a pick in it, then put back - and nothing else asks the two together.

use super::*;

// Would catch: a command of the tier's that real `git` refuses or answers otherwise than the described repository does.
#[test]
fn a_bisection_past_a_repair_runs_on_real_git_as_it_does_described() {
    let w = waits::based(World::real("waits-bisect-real"));
    waits::bisected_past_a_repair(&w);
}
