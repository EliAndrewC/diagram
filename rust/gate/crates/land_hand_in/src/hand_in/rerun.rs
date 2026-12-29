// The command a stopped hand-in prints to run it again.

use karo_hooks::guards::conflict_marker_hooks::has_conflict;

use super::{onto_staging, Hand};

// The re-run a stop prints: `make builder-done`'s own form, but the gate script's wherever the tree's Makefile, or a piece of it, holds a
// conflict's markers. make cannot parse it then (`missing separator`), so neither `make builder-done` nor `make guard-edit` runs until it is
// resolved; and the Makefile is a guard file whose edit wants a permit, so make guard-edit's own form is named beside it. The
// script is the one the recipe picks: the coordinator's, stale allowed.
pub(super) fn rerun(hand: &Hand) -> String {
    let marked = karo_text::makefile::files(&hand.tree)
        .iter()
        .map(|path| hand.tree.join(path))
        .find(|at| std::fs::read_to_string(at).is_ok_and(|t| has_conflict(&t)));
    let Some(makefile) = marked else {
        return if hand.named.bring {
            onto_staging::command(hand.f)
        } else {
            hand.f.command()
        };
    };
    // the coordinator's tree by the layout resolver, never the common directory's parent, which can be the main checkout instead
    let top = karo_text::layout::Layout::from_common(hand.f.common()).coordinator();
    let launcher = karo_os::kept_build::launcher(&top);
    let mut script = hand.f.script_command(&launcher, true);
    // the running build's launcher answers for the tree it is told, which a person's shell does not name
    let kept = !launcher.starts_with(&top);
    if let Some((name, tree)) = karo_os::kept_build::told(&top).filter(|_| kept) {
        script = script.replacen("&& ", &format!("&& {name}={} ", tree.display()), 1);
    }
    if hand.named.bring {
        script = script.replacen("&& ", &format!("&& {}=1 ", onto_staging::VAR), 1);
    }
    format!(
        "{} (make cannot parse the Makefile while its conflict's markers stand: edit it after {} permit grant {} \"<why>\" (make guard-edit's own form))",
        script,
        karo_os::kept_build::script(&hand.tree, "scripts/hooks/karo-guard.sh").display(),
        makefile.display()
    )
}
