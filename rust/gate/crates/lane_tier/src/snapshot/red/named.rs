// The red suites run by name: a prefix of a red snapshot runs each hook suite the snapshot was red in, whether or not its hook
// changed there. `hooks-changed` (`HOOKS_OWN=develop`) alone runs only the suites whose hook's own sources changed since
// `develop`. A suite turned red by a file outside its hook would then run only from the change that edited the hook, and that
// change would be charged with it. With the suites named (`HOOKS_NAMED`, the Makefile's `hooks-test`), the prefix before that
// change is red too, and the change is not ejected (`super::bisect::stands_before`).

// A red unit of a hook suite (`l7r_gate_lane_base::attribute`'s `hooks <guard file>`).
const SUITE: &str = "hooks ";

// The targets whose run reads `HOOKS_OWN` and takes the names: the tier's `hooks-changed`.
const OWN: &str = "hooks-changed";

// The targets that run hook suites at all: a prefix before a placed change asks these alone.
const HOOKS: [&str; 2] = [OWN, "hooks-test"];

// The guard files of the suite units among `units`, in their order.
pub(super) fn suites(units: &[String]) -> Vec<&str> {
    units.iter().filter_map(|u| u.strip_prefix(SUITE)).collect()
}

// Whether `unit` is a hook suite's.
pub(super) fn is_suite(unit: &str) -> bool {
    unit.starts_with(SUITE)
}

// `target` as a prefix runs it over the red `units`: `hooks-changed` with ` HOOKS_NAMED=<guard>,<guard>` where any is a suite's, else
// as it stands (a guard file holds no comma or space; the run's words are split on spaces, `snapshot::command`).
pub(super) fn target(target: &str, units: &[String]) -> String {
    let names = suites(units);
    if names.is_empty() || target.split_whitespace().next() != Some(OWN) {
        return target.to_owned();
    }
    format!("{target} HOOKS_NAMED={}", names.join(","))
}

// The run of the hook suites of `guards` alone: nothing differs from `HEAD`, so no suite is picked but the named, which stand on no
// stamp.
pub(super) fn alone(guards: &[String]) -> String {
    format!("hooks-test HOOKS_OWN=HEAD HOOKS_NAMED={}", guards.join(","))
}

// Whether `target` runs hook suites.
pub(super) fn runs_hooks(target: &str) -> bool {
    target
        .split_whitespace()
        .next()
        .is_some_and(|w| HOOKS.contains(&w))
}

#[cfg(test)]
mod tests;
