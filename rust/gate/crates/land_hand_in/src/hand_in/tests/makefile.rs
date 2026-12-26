// A hand-in whose carry conflicts in the Makefile leaves the conflict's markers in it, and make cannot parse such a Makefile
// (`Makefile:N: *** missing separator. Stop.`), so neither `make builder-done` nor `make guard-edit` runs there. Wherever the tree's
// Makefile holds markers, every re-run the hand-in prints is therefore the script's own form, with `make guard-edit`'s beside it;
// everywhere else it is the make form.

use super::super::run;
use super::{commit, handed_out, has, landed, nothing_done, pool, put, CLONE};
use l7r_gate_core::ci::fixtures::git;
use l7r_text::builder_pool::Base;

const MAKE: &str = "make builder-done T=T01 F=9001 MSG='9001 T01: the work'";

#[test]
fn a_hand_in_conflicting_in_the_makefile_prints_the_gate_script_s_own_form() {
    let (_dir, root, tree) = pool("hand-in-makefile");
    commit(
        &root,
        "the Makefile",
        &[("Makefile", "all:\n\t@echo base\n")],
    );
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[("Makefile", "all:\n\t@echo clone\n")],
    );
    put(&tree, "Makefile", "all:\n\t@echo builder\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let hand = || {
        run(
            &args,
            &tree,
            ("9001 T01: the work", "the reason", ""),
            &CLONE,
            &super::clear,
        )
    };
    let said = hand();
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "Makefile (");
    let t = tree.display();
    has(
        &said.stderr,
        &format!("then run it again: cd {t} && MSG='9001 T01: the work' GUARD='the reason' {t}/scripts/gates/l7r-gate.sh land --hand-in T01 9001"),
    );
    has(
        &said.stderr,
        &format!("make cannot parse the Makefile while its conflict's markers stand: edit it after {t}/scripts/hooks/l7r-guard.sh permit grant {t}/Makefile \"<why>\" (make guard-edit's own form)"),
    );
    assert!(!said.stderr.contains(MAKE), "{}", said.stderr);
    // resolved and added, the markers gone: the resume runs as the script form said, and lands
    put(&tree, "Makefile", "all:\n\t@echo both\n");
    git(&tree, &["add", "--", "Makefile"]);
    landed(&hand());
}

#[test]
fn at_staged_the_script_form_is_the_clone_s_launcher_its_stale_tool_allowed() {
    let (_dir, root, tree) = pool("hand-in-makefile-staged");
    commit(
        &root,
        "the Makefile",
        &[("Makefile", "all:\n\t@echo base\n")],
    );
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[("Makefile", "all:\n\t@echo clone\n")],
    );
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "Makefile", "all:\n\t@echo builder\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "the reason", ""),
        &Ok(Base::Staged),
        &super::clear,
    );
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    let (t, r) = (tree.display(), root.display());
    has(
        &said.stderr,
        &format!("cd {t} && MSG='9001 T01: the work' GUARD='the reason' L7R_GATE_STALE_OK=1 {r}/scripts/gates/l7r-gate.sh land --hand-in T01 9001 (make cannot parse"),
    );
}

// A conflict in a file the Makefile includes (S1813) stops make as one in the Makefile does: the script's form is printed, and the
// permit names that file.
#[test]
fn a_conflict_in_a_file_the_makefile_includes_prints_the_script_s_form_too() {
    let (_dir, root, tree) = pool("hand-in-makefile-piece");
    let piece = "scripts/make/x.mk";
    let base = [
        ("Makefile", "include $(MAKE_PARTS)x.mk\n"),
        (piece, "all:\n\t@echo base\n"),
    ];
    commit(&root, "the Makefile", &base);
    handed_out(&root, &tree);
    commit(&root, "the clone's", &[(piece, "all:\n\t@echo clone\n")]);
    put(&tree, piece, "all:\n\t@echo builder\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let words = ("9001 T01: the work", "the reason", "");
    let said = run(&args, &tree, words, &CLONE, &super::clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    let t = tree.display();
    has(&said.stderr, &format!("permit grant {t}/{piece} "));
    assert!(!said.stderr.contains(MAKE), "{}", said.stderr);
}
