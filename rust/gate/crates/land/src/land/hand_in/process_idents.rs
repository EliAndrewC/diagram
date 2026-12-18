// THE PROCESS IDENTS AT A HAND-IN ONTO `staging` (489 T85). `make builder-checks` asks `check process-idents --delta` of the
// builder's tree, and here it is held, after the hand-in wrote the touched idents' `refs.json` (`generated.rs`) and on the base the
// work goes onto. WHY: at `staged` no first pass is asked (462 T592), so what the hand-in itself wrote was judged by nothing: 489
// T60's (96aa999967, 2026-12-18) was clean by the builder's checks, its 13 unstated tests stood out only beside the `refs.json` it
// regenerated, and the red reached `develop` and stopped every validation batch from lane-588. Only the problems the work's own
// files name refuse; another task's red is the landing's.

use super::Asked;

// The refusal `check process-idents --delta` gives the work in its tree, its own lines each with its fix, and the re-run; none
// where it is clean.
pub(super) fn refusal(asked: &Asked) -> Option<String> {
    let args = [
        "process-idents".to_owned(),
        "--delta".to_owned(),
        asked.tree.to_string_lossy().into_owned(),
    ];
    let said = l7r_gate_core::delta_base::with(asked.base, || {
        l7r_gate_checks::checks::cli(&args, asked.tree)
    });
    (said.code != 0).then(|| format!("process-idents refused the work, as the lane's gate would (489 T85) - mend each as its line says, then run make builder-done again:\n{}", (said.stdout + &said.stderr).trim_end()))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::put;

    use super::super::tests::pool;
    use super::{refusal, Asked};

    // RED FIRST (489 T85): a setting the work adds citing no process decision is refused at the hand-in with the check's own line;
    // work adding none is not. The flow's own case is `lane`'s `flow/tests/hand_in.rs`.
    #[test]
    fn an_uncited_setting_the_work_adds_is_refused_at_the_hand_in() {
        let (_dir, _root, tree) = pool("hand-in-process-idents");
        let tasks = ["T01".to_owned()];
        let asked = Asked {
            tree: &tree,
            base: "HEAD",
            feature: "9001",
            tasks: &tasks,
            note: "9001 T01: the work",
            message: "9001 T01: the work",
            kind: "",
            staged: true,
        };
        put(&tree, "rust/gate/new.rs", "fn a() {}\n");
        assert_eq!(refusal(&asked), None);
        put(&tree, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
        let why = refusal(&asked).unwrap_or_default();
        let head = "process-idents refused the work, as the lane's gate would (489 T85)";
        assert!(why.starts_with(head), "{why}");
        let line = "rust/gate/new.rs:1: the setting NEW (6)";
        assert!(why.contains(line), "{why}");
    }
}
