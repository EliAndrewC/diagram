// RED FIRST (485 T115): the hand-in writes each touched ident's `refs.json` into the tree before its first pass (486 T10,
// `generated.rs`), but recorded none of them in its resolved list. A first pass that refused left them written; the resume's end
// (`verified`) then read a `refs.json` the work changed, written back to the base's own text, as the work's change lost - 485 T65's
// hand-in on 2026-12-15, NOT VERIFIED on `docs/process/GATE_PREFLIGHT_FIRST/refs.json` and `NO_POLLING/refs.json`, a hand put-back
// and an extra rerun.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::{none as clear, Asked};
use super::{commit, handed, handed_out, landed, nothing_done, pool};

const REFS: &str = "docs/process/FLOW_RULE/refs.json";

#[test]
fn a_refs_json_the_hand_in_regenerated_to_the_base_s_text_is_held_on_its_resume() {
    let (_dir, root, tree) = pool("hand-in-regenerated-refs");
    // the base: a new-layout ident, a file naming it, and its refs.json as generated
    commit(
        &root,
        "the ident",
        &[
            ("docs/process/FLOW_RULE/CLAUDE.md", "the summary\n"),
            ("docs/process/FLOW_RULE/why.md", "Why.\n"),
            ("docs/named.md", "under FLOW_RULE\n"),
        ],
    );
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&root, &["FLOW_RULE"])
        .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "its refs"]);
    handed_out(&root, &tree);
    let base = std::fs::read_to_string(root.join(REFS)).unwrap();
    // the work: the naming file touched, and the refs.json as the builder's tree held it, out of date against the base
    put(&tree, "docs/named.md", "under FLOW_RULE, again\n");
    put(&tree, REFS, &base.replace("named.md", "stale.md"));
    let owed = |_: &Asked| vec!["owed".to_owned()];
    let said = handed(&tree, "clone", &owed);
    nothing_done(&root, &said, 2, "hand-in: refused by the first pass");
    // the hand-in wrote it back to the base's text before its first pass
    assert_eq!(std::fs::read_to_string(tree.join(REFS)).unwrap(), base);
    // the resume ends verified and commits the work, its refs.json the base's
    let again = handed(&tree, "clone", &clear);
    landed(&again);
    let names = git(
        &root,
        &["show", "--name-only", "--format=", "refs/l7r/done/9001-T01"],
    );
    assert_eq!(names, "docs/named.md");
}
