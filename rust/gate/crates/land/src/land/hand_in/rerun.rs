// The command a stopped hand-in prints to run it again, split out of `hand_in.rs` at the 1,000-line bar (494 T56).

use l7r_base::builder_pool::Base;
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;

use super::{onto_staging, Hand};

// The re-run a stop prints (461 T164): `make builder-done`'s own form, but the gate script's wherever the tree's Makefile holds a
// conflict's markers - make cannot parse it then (`missing separator`), so neither `make builder-done` nor `make guard-edit` runs
// until it is resolved, and the Makefile is a guard file whose edit wants a permit: make guard-edit's own form is named beside it.
// The script is the one the recipe picks: the clone's, stale allowed, at `staged` (462 T592), the tree's own elsewhere. WHY: 461
// T130's builder (2026-11-28) was told to run `make builder-done` over a Makefile with markers and resumed by calling the script.
pub(super) fn rerun(hand: &Hand) -> String {
    let makefile = hand.tree.join("Makefile");
    if !std::fs::read_to_string(&makefile).is_ok_and(|t| has_conflict(&t)) {
        return if hand.named.bring {
            onto_staging::command(hand.f)
        } else {
            hand.f.command()
        };
    }
    let staged = hand.knob == Base::Staged;
    // the coordinator's tree by the layout resolver (463 T048): the registry's entry in the develop branch layout - never the
    // common directory's parent, which there is the main checkout
    let top = if staged {
        l7r_base::layout::Layout::from_common(hand.f.common()).coordinator()
    } else {
        hand.tree.clone()
    };
    let launcher = top.join("scripts/gates/l7r-gate.sh");
    let mut script = hand.f.script_command(&launcher, staged);
    if hand.named.bring {
        script = script.replacen("&& ", &format!("&& {}=1 ", onto_staging::VAR), 1);
    }
    format!(
        "{} (make cannot parse the Makefile while its conflict's markers stand: edit it after {} permit grant {} \"<why>\" (make guard-edit's own form))",
        script,
        hand.tree.join("scripts/hooks/l7r-guard.sh").display(),
        makefile.display()
    )
}
