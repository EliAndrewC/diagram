// The md-size bar at a hand-in onto `staging`. A builder's own checks run no md-size, so a .md grown past the bar would first be
// refused at the lane, after the work was done, and cost a repair and a round of the lane. `l7r-gate check md-size`, the lane's own
// rule, is asked here over the .md files the work touches against the base it was applied onto. The plan, the open tasks and the
// request have rolled over by then (`plan.rs`), so what is refused is a file no tool rolls, refused while its writer is there.

use super::super::Land;
use super::{own_check, Asked};

// The refusal `l7r-gate check md-size --base <base>` gives the work in its tree - its own lines, each naming the file and how to
// bring it within the bar - and the re-run; none where it is clean.
pub fn refusal(own: Option<&Land>, asked: &Asked) -> Option<String> {
    let (code, said) = own_check::ask(own, asked, &["md-size", "--base", asked.base]);
    (code != 0).then(|| format!("md-size refused a .md the work touches, as the lane's gate would (477 T411) - bring each within the bar as its line says (split it by topic into parts its index names, or roll it over by its tool), then run make builder-done again:\n{}", said.trim_end()))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::put;

    use super::super::tests::pool;
    use super::{refusal, Asked};

    // A .md no tool rolls, grown past the bar by the work, is refused at the hand-in with md-size's own line; one within the bar is
    // not.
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
        assert_eq!(refusal(None, &asked), None);
        put(
            &tree,
            "docs/notes.md",
            &"a row of the index\n".repeat(1_200),
        );
        let why = refusal(None, &asked).unwrap_or_default();
        let head = "md-size refused a .md the work touches, as the lane's gate would (477 T411)";
        assert!(why.starts_with(head), "{why}");
        assert!(why.contains("docs/notes.md"), "{why}");
    }
}
