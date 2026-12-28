// A whole hand-in over each green a builder may have, on repositories in memory: the greens are the lines the live script writes ([`green`]),
// which `e2e` holds to it.

use super::*;

// Would catch a hand-in that goes on with a crate nobody tested, or one that asks for a build where only a document moved.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_is_refused_until_a_green_stands_for_what_it_holds() {
    let (_dir, root, t01, _t02) = world("confirmed");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    put(&t01, "rust/two/src/lib.rs", "fn two() {}\n");
    let refused = |why: &str| {
        let said = handed(&t01, &clear);
        nothing_done(&root, &said, 2, why);
        // refused before anything was applied
        assert!(!said.stderr.contains("the work applied onto"));
    };
    refused("run `make builder-checks CRATE=\"rust/one rust/two\"` to its green");
    green(&t01, &["one"]);
    refused("run `make builder-checks CRATE=\"rust/two\"` to its green");
    // each crate's own green counts, whichever run it was of
    green(&t01, &["rust/two/"]);
    // the code moved: the greens before it are of other code
    put(&t01, "rust/one/src/lib.rs", "fn one() { more() }\n");
    refused("CRATE=\"rust/one rust/two\"");
    green(&t01, &["one", "two"]);
    // a comment and a document since: the quick checks alone
    put(&t01, "rust/one/src/lib.rs", "// why\nfn one() { more() }\n");
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    refused("since the last one these moved: rust/one/src/lib.rs, specs/open/features/9002-y/notes.md), and a hand-in checks nothing itself (516 T01) - run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    // the crates' tests alone are no green of the quick checks
    put(&t01, "docs/b.md", "b\n");
    green(&t01, &["--tests", "one", "two"]);
    refused("since the last one these moved: docs/b.md)");
    green(&t01, &[]);
    // a builder's scratch is no part of what is handed in
    put(&t01, "note.out", "scratch\n");
    landed(&handed(&t01, &clear));
}

// A conflict resolved by hand in code is code nobody tested: asked again until its green, and then not of the whole tree.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_resume_is_asked_for_the_code_edited_since_its_stop() {
    let (_dir, root, t01, t02) = world("confirmed-resume");
    let file = "rust/one/src/lib.rs";
    put(&t01, file, "fn ours() {}\n");
    green(&t01, &["one"]);
    put(&t02, file, "fn theirs() {}\n");
    green(&t02, &["one"]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", file]);
    for _ in 0..2 {
        let said = handed(&t01, &clear);
        nothing_done(&root, &said, 2, "CRATE=\"rust/one\"");
    }
    green(&t01, &["one"]);
    put(&t01, "docs/since.md", "a\n");
    let said = handed(&t01, &clear);
    landed(&said);
    has(&said.stdout, "refs/heads/staging moved to it");
}

// Would catch `ONTO_STAGING=1`, which asks no green, opening a way in for work nobody tested: its stop resumed by a plain hand-in, and the
// work it left on the tip, are each asked for every crate the work changes and for the quick checks.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn work_brought_onto_staging_is_handed_in_on_its_green_alone() {
    for resumed in [true, false] {
        let (_dir, root, t01, t02) = world("confirmed-brought");
        let file = "rust/one/src/lib.rs";
        put(&t01, file, "fn ours() {}\n");
        put(&t01, "rust/two/src/lib.rs", "fn untested() {}\n");
        put(&t02, file, "fn theirs() {}\n");
        green(&t02, &["one"]);
        landed(&second(&t02));
        let args = ["T01".to_owned(), "9001".to_owned()];
        let bring = || super::super::super::onto_staging::run(&args, &t01, Named::default());
        nothing_done(&root, &bring(), 2, "STOPPED");
        put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
        git(&t01, &["add", "--", file]);
        if !resumed {
            assert_eq!(bring().code, 0);
        }
        let refused = |why: &str| nothing_done(&root, &handed(&t01, &clear), 2, why);
        refused("CRATE=\"rust/one rust/two\"");
        green(&t01, &["one"]);
        refused("CRATE=\"rust/two\"");
        green(&t01, &["one", "two"]);
        put(&t01, "docs/since.md", "a\n");
        refused("since the last one these moved: docs/since.md)");
        green(&t01, &[]);
        landed(&handed(&t01, &clear));
    }
}

// Would catch a hand-in that asks for the crates again after a plan section was written while they were tested: the quick checks alone.
// Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
#[test]
fn a_plan_section_written_while_the_tests_ran_costs_no_second_build() {
    let (_dir, root, t01, _t02) = world("confirmed-beside");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    // what the script keeps of a green over which only documents moved
    green(&t01, &["--tests", "one"]);
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    let said = handed(&t01, &clear);
    nothing_done(&root, &said, 2, "run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    landed(&handed(&t01, &clear));
}

// A list the builder's green left unwritten, or that lacks what `staging` gained since, is written by the hand-in. Would catch a hand-in
// that takes the lists for the green's own.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_writes_the_list_its_green_and_staging_s_move_left_short() {
    let (_dir, root, t01, t02) = world("confirmed-lists");
    let list = "docs/process/FLOW_RULE/refs.json";
    put(&root, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&root, "docs/process/FLOW_RULE/why.md", "Why.\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the decision"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    for (tree, file) in [(&t01, "docs/one.md"), (&t02, "docs/two.md")] {
        git(tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
        put(tree, file, "under FLOW_RULE\n");
        green(tree, &[]);
    }
    let stored = || git(&root, &["show", &format!("refs/heads/staging:{list}")]);
    landed(&second(&t02));
    assert!(stored().contains("docs/two.md"), "{}", stored());
    landed(&handed(&t01, &clear));
    let both = stored();
    assert!(both.contains("docs/one.md"), "{both}");
    assert!(both.contains("docs/two.md"), "{both}");
}

// Would catch a resume that takes in documents its builder's last check found at fault, as 525 T02's was, and one refused where the
// check's red is of a text since mended.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_resume_over_a_red_of_what_the_tree_holds_is_refused() {
    let (_dir, root, t01, t02) = world("confirmed-red");
    put(&t01, "docs/a.md", "ours\n");
    green(&t01, &[]);
    put(&t02, "docs/a.md", "theirs\n");
    green(&t02, &[]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, "docs/a.md", "ours\ntheirs\n");
    git(&t01, &["add", "--", "docs/a.md"]);
    let last = |now: &str| {
        format!("builder-checks\t2\t2026-12-28T00:00:00Z\t{now}\tthe.log\tmake builder-checks\n")
    };
    printing("bash", &last("stands"));
    let why = "last check, `make builder-checks`, is red over exactly what it holds";
    nothing_done(&root, &handed(&t01, &clear), 2, why);
    printing("bash", &last("moved"));
    landed(&handed(&t01, &clear));
}
