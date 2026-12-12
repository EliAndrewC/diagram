//! THE MD-SIZE BAR AT A HAND-IN ONTO `staging` (477 T411, RN-190). WHY: a builder's first tier runs no md-size (its checks are
//! `make builder-checks`, `make quick` the lane's), so a .md a builder grew past the bar was first refused at the lane, after the work
//! was done: lane-382 (`rust/gate/crates/lane/CLAUDE.md`, 477 T151 ejected) and 483 T25 (the quiz's own files), each a repair or a
//! hand split and a lane round, about 20 to 60 minutes (2026-12-10 to -12). `l7r-gate check md-size`, the lane's own rule, is asked
//! here in process over the .md files the work touches against the base it was applied onto - after the plan, the open tasks and the
//! request rolled over (`plan.rs`), so what stands refused is a file no tool rolls, refused in the writer's tree.

use super::Asked;

/// The refusal `l7r-gate check md-size --base <base>` gives the work in its tree - its own lines, each naming the file and how to
/// bring it within the bar - and the re-run; none where it is clean.
pub(super) fn refusal(asked: &Asked) -> Option<String> {
    let args = ["md-size", "--base", asked.base].map(str::to_owned);
    let said = l7r_gate_checks::checks::cli(&args, asked.tree);
    (said.code != 0).then(|| format!("md-size refused a .md the work touches, as the lane's gate would (477 T411) - bring each within the bar as its line says (split it by topic into parts its index names, or roll it over by its tool), then run make builder-done again:\n{}", (said.stdout + &said.stderr).trim_end()))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::put;

    use super::super::tests::pool;
    use super::{refusal, Asked};

    /// RED FIRST (477 T411): a .md no tool rolls grown past the bar by the work is refused at the hand-in with md-size's own line;
    /// one within the bar is not.
    #[test]
    fn a_non_rolling_md_the_work_grows_past_the_bar_is_refused_at_the_hand_in() {
        let (_dir, _root, tree) = pool("hand-in-md-size");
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
        put(&tree, "docs/notes.md", &"a row of the index\n".repeat(100));
        assert_eq!(refusal(&asked), None);
        put(
            &tree,
            "docs/notes.md",
            &"a row of the index\n".repeat(1_200),
        );
        let why = refusal(&asked).unwrap_or_default();
        let head = "md-size refused a .md the work touches, as the lane's gate would (477 T411)";
        assert!(why.starts_with(head), "{why}");
        assert!(why.contains("docs/notes.md"), "{why}");
    }
}
