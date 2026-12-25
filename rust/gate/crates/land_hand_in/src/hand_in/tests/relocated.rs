// A hand-in's conflict resolved by taking the base's side of a file whole, with the work's change laid into the file the base moved
// that code to. The check at the hand-in's end (`verified`) reads the first file as not holding the work's change, and
// `MOVED="<file>=<the file it moved to>"` on the resume says where the change went, so that the file is held. Without it the only way
// through would be an edit made to differ from the base.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::super::super::tests::has;
use super::super::{none as clear, run};
use super::{commit, handed_out, landed, nothing_done, pool, CLONE, DONE};

const DISPATCH: &str = "fn dispatch(verb: &str) {\n    match verb {\n        \"--a\" => a(),\n        _ => {}\n    }\n}\n";
const ARM: &str = "        \"--b\" => b(),\n";

// 9001 T01's hand-in at the clone's HEAD, `MOVED` given as `moved`.
fn handed(tree: &Path, moved: &str) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    run(
        &args,
        tree,
        ("9001 T01: the work", "", moved),
        &CLONE,
        &clear,
    )
}

// The world: the builder adds an arm to `rust/lib.rs`'s dispatch while the base moves the dispatch into `rust/verbs.rs`; the
// hand-in stops on `rust/lib.rs`, and the builder resolves it by taking the base's side whole and laying the arm into
// `rust/verbs.rs`. The clone's root, the tree and the temp directory holding them.
fn moved_world(
    tag: &str,
) -> (
    l7r_base::tempdir::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let (dir, root, tree) = pool(tag);
    commit(&root, "the dispatch", &[("rust/lib.rs", DISPATCH)]);
    handed_out(&root, &tree);
    let split = "fn dispatch(verb: &str) {\n    verbs::dispatch(verb)\n}\n";
    commit(
        &root,
        "T89: the dispatch moved",
        &[("rust/lib.rs", split), ("rust/verbs.rs", DISPATCH)],
    );
    put(
        &tree,
        "rust/lib.rs",
        &DISPATCH.replace("        _ =>", &format!("{ARM}        _ =>")),
    );
    nothing_done(&root, &handed(&tree, ""), 2, "STOPPED");
    put(&tree, "rust/lib.rs", split);
    put(
        &tree,
        "rust/verbs.rs",
        &DISPATCH.replace("        _ =>", &format!("{ARM}        _ =>")),
    );
    git(&tree, &["add", "--", "rust/lib.rs", "rust/verbs.rs"]);
    (dir, root, tree)
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn a_change_its_resolver_moved_and_named_is_held() {
    let (_dir, root, tree) = moved_world("relocated-named");
    // unnamed, the file at the base's text reads as the change dropped, and the refusal names the road
    let said = handed(&tree, "");
    nothing_done(
        &root,
        &said,
        1,
        "the working tree does not hold the applied commit's rust/lib.rs",
    );
    has(&said.stderr, "MOVED=\"<file>=<the file it moved to>\"");
    landed(&handed(&tree, "rust/lib.rs=rust/verbs.rs"));
    let verbs = git(&root, &["show", &format!("{DONE}:rust/verbs.rs")]);
    assert!(verbs.contains(ARM.trim()), "{verbs}");
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn a_name_that_does_not_hold_is_refused_with_the_stop_standing() {
    let (_dir, root, tree) = moved_world("relocated-refused");
    for (moved, why) in [
        ("rust/lib.rs", "MOVED=rust/lib.rs: no `=`"),
        (
            "rust/other.rs=rust/verbs.rs",
            "rust/other.rs is no file of the work outside specs/",
        ),
        (
            "rust/lib.rs=rust/none.rs",
            "rust/none.rs stands unchanged in the working tree",
        ),
        (
            "rust/lib.rs=rust/lib.rs",
            "rust/lib.rs stands unchanged in the working tree",
        ),
    ] {
        nothing_done(&root, &handed(&tree, moved), 2, why);
    }
    landed(&handed(&tree, "rust/lib.rs=rust/verbs.rs"));
}
