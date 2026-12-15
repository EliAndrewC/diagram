// THE ONE RUST COMMENT FORM AT A HAND-IN ONTO `staging` (477 T576, the GM 2026-12-15: plain `//` everywhere). `make builder-checks`
// asks it of the builder's tree, and here it is held: `l7r-gate check comment-form --delta` asked in process of the work in its tree
// against the base it was applied onto, so only the lines the work wrote are judged - never a `///` the workspace held before its
// sweep, nor another task's.

use super::Asked;

// The refusal `check comment-form --delta` gives the work in its tree - each `///` or `//!` line it wrote, and the fix - and the
// re-run; none where it is clean.
pub(super) fn refusal(asked: &Asked) -> Option<String> {
    let args = [
        "comment-form".to_owned(),
        "--delta".to_owned(),
        asked.tree.to_string_lossy().into_owned(),
    ];
    let said = l7r_gate_core::delta_base::with(asked.base, || {
        l7r_gate_checks::checks::cli(&args, asked.tree)
    });
    (said.code != 0).then(|| format!("comment-form refused a line the work wrote (477 T576) - run make comment-form-fix in the tree, then make builder-done again:\n{}", (said.stdout + &said.stderr).trim_end()))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::put;

    use super::super::tests::pool;
    use super::{refusal, Asked};

    // RED FIRST (477 T576): a doc marker the work wrote is refused at the hand-in with the check's own line; the plain form is not.
    #[test]
    fn a_doc_marker_the_work_writes_is_refused_at_the_hand_in() {
        let (_dir, _root, tree) = pool("hand-in-comment-form");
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
        put(&tree, "rust/a/src/lib.rs", "// a plain doc\nfn a() {}\n");
        assert_eq!(refusal(&asked), None);
        put(&tree, "rust/a/src/lib.rs", "/// a doc\nfn a() {}\n");
        let why = refusal(&asked).unwrap_or_default();
        let head = "comment-form refused a line the work wrote (477 T576)";
        assert!(why.starts_with(head), "{why}");
        assert!(why.contains("rust/a/src/lib.rs:1: `///`"), "{why}");
    }
}
