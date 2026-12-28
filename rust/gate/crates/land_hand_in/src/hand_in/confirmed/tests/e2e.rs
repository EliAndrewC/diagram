// The tests on real git: the live `builder-green.sh` starts a git of its own.

use super::super::super::tests::on_git;
use super::*;

// Would catch a hand-in that goes on with a crate nobody tested, or one that asks for a build where only a document moved.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_is_refused_until_a_green_stands_for_what_it_holds() {
    on_git();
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
    on_git();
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

// `make builder-checks`' or another check's end in `tree`, its output kept by the live script as a builder's own run is: `code` its exit.
fn checked(tree: &Path, goal: &str, code: u8) {
    let rules = tree.join("../rules.mk");
    std::fs::write(&rules, format!("{goal}:\n\t@exit {code}\n")).unwrap();
    let live = script().with_file_name("last-run.sh");
    let mut c = Command::new("bash");
    c.arg(live).arg(goal).current_dir(tree);
    // whoever runs the test hands down names that make, git and the script read
    c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
    let out = c.env("MAKEFILES", &rules).output().unwrap();
    assert_eq!(out.status.success(), code == 0);
}

// Would catch a resume that takes in documents its builder's last check found at fault, as 525 T02's was, and one refused for a red mended
// since or for the red of a plan's own check. One tree for the three, since each run of the live script takes seconds.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_resume_over_a_red_of_what_the_tree_holds_is_refused() {
    on_git();
    let (_dir, root, t01, t02) = world("confirmed-red");
    let live = script().with_file_name("last-run.sh");
    put(&t01, "docs/a.md", "ours\n");
    put(&t01, KEEPER, &std::fs::read_to_string(live).unwrap());
    green(&t01, &[]);
    put(&t02, "docs/a.md", "theirs\n");
    green(&t02, &[]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, &clear), 2, "STOPPED");
    put(&t01, "docs/a.md", "ours\ntheirs\n");
    git(&t01, &["add", "--", "docs/a.md"]);
    checked(&t01, "builder-checks", 1);
    let why = "last check, `make builder-checks`, is red over exactly what it holds";
    nothing_done(&root, &handed(&t01, &clear), 2, why);
    // the red is of a text since mended, and the plan's red, the last there is, of no check of the work
    put(&t01, "docs/a.md", "ours\ntheirs\nmended\n");
    checked(&t01, "decide", 1);
    landed(&handed(&t01, &clear));
}

// Would catch `ONTO_STAGING=1`, which asks no green, opening a way in for work nobody tested: its stop resumed by a plain hand-in, and the
// work it left on the tip, are each asked for every crate the work changes and for the quick checks.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn work_brought_onto_staging_is_handed_in_on_its_green_alone() {
    on_git();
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

// The checks read the files as they went: code moved meanwhile leaves no green, but for the lock their own builds write. Documents alone
// leave the crates' green standing, and none of the checks that read them. Would catch a green thrown away for a plan section written
// beside the tests, and one kept over other code or a setting.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_green_over_files_that_moved_while_it_ran_is_not_kept() {
    on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-moved");
    let (_, held) = run(&t01, &["tree"]);
    put(&t01, "rust/Cargo.lock", "# written by the build\n");
    assert!(run(&t01, &["record", &held, "one"]).0);
    let greens = || {
        let at = git(&t01, &["rev-parse", "--absolute-git-dir"]);
        std::fs::read_to_string(Path::new(&at).join("builder-green")).unwrap()
    };
    put(&t01, "docs/a.md", "a\n");
    let (ok, said) = run(&t01, &["record", &held, "one"]);
    assert!(!ok);
    has(&said, "only documents moved while the checks ran");
    has(&said, "docs/a.md");
    assert!(greens().ends_with(&format!("{held} --tests one\n")));
    // a repair's own mark is not written twice, and no crate leaves nothing to keep
    assert!(!run(&t01, &["record", &held, "--tests", "two"]).0);
    let kept = greens();
    assert!(kept.ends_with(&format!("{held} --tests two\n")));
    assert!(!run(&t01, &["record", &held]).0);
    for (path, text) in [(".settings/a.json", "{}\n"), ("rust/one/src/lib.rs", "x\n")] {
        put(&t01, path, text);
        let (ok, said) = run(&t01, &["record", &held, "one"]);
        assert!(!ok);
        has(&said, "these moved while the checks ran");
        has(&said, path);
        std::fs::remove_file(t01.join(path)).unwrap();
        git(&t01, &["checkout", "--", "rust"]);
    }
    assert_eq!(greens(), kept);
    assert!(!run(&t01, &["other"]).0);
    // the index stands as it was
    assert_eq!(git(&t01, &["diff", "--cached", "--name-only"]), "");
}

// Would catch a hand-in that asks for the crates again after a plan section was written while they were tested: the quick checks alone.
// Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
#[test]
fn a_plan_section_written_while_the_tests_ran_costs_no_second_build() {
    on_git();
    let (_dir, root, t01, _t02) = world("confirmed-beside");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    let (_, held) = run(&t01, &["tree"]);
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    assert!(!run(&t01, &["record", &held, "one"]).0);
    let said = handed(&t01, &clear);
    nothing_done(&root, &said, 2, "run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    landed(&handed(&t01, &clear));
}

// An edit of the same size made in the clock tick the tree's index was written in is in both readings of the tree: the hand-in's and
// the green's. git tells such an edit by the index's mtime, no newer than the file's; a copy of the index with a new one hid it, so the
// work kept, and the green taken to stand for it, could lack a builder's last edit.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn an_edit_in_the_tick_the_index_was_written_in_is_read() {
    on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-tick");
    let path = t01.join("rust/one/src/lib.rs");
    // the tick is made by hand: the change time, which no test can set, left out of git's comparison
    git(&t01, &["config", "core.trustctime", "false"]);
    let tick = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    let at_tick = |p: &Path| {
        let file = std::fs::File::options().write(true).open(p).unwrap();
        file.set_modified(tick).unwrap();
    };
    at_tick(&path);
    git(&t01, &["update-index", "--refresh"]);
    let was = git(&t01, &["write-tree"]);
    std::fs::write(&path, "fn other() {}\n").unwrap();
    at_tick(&path);
    let index = git(&t01, &["rev-parse", "--absolute-git-dir"]);
    at_tick(&Path::new(&index).join("index"));
    let kept = super::super::super::kept_work::snapshot(&t01).unwrap();
    assert_ne!(kept, was);
    assert_eq!(run(&t01, &["tree"]), (true, kept));
}

// The lists the builder's green left are handed in as they stand, and written anew once another's work reached the same decision. The
// green here wrote none, so a list in the commit is the hand-in's own writing. Would catch a hand-in that writes every list again after
// the green did, and one that leaves a list without what `staging` gained.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_hand_in_writes_a_list_only_where_staging_moved_it_since_the_green() {
    on_git();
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
    let holds_list = || {
        git(
            &root,
            &["ls-tree", "-r", "--name-only", "refs/heads/staging"],
        )
        .contains(list)
    };
    landed(&second(&t02));
    assert!(!holds_list());
    landed(&handed(&t01, &clear));
    assert!(holds_list());
    let text = git(&root, &["show", &format!("refs/heads/staging:{list}")]);
    assert!(text.contains("docs/one.md"), "{text}");
}

// Would catch a builder sent to run the checks again for the text of its own task's file, which none of them reads, and a green kept over
// what one does read: the file's fields, its size, a ticked box, another file, a new one, or any where a feature's files moved too.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_green_stands_where_only_the_text_of_a_standalone_task_moved() {
    on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-own-text");
    write_executable(
        &t01.join(WRITER),
        &std::fs::read_to_string(script()).unwrap(),
    );
    let own = "specs/open/standalone-tasks/S1.md";
    let text = "---\nid: S1\ntitle: one\n---\n\nthe section\n";
    put(&t01, own, text);
    let owed = || super::super::refused(&t01, None).unwrap();
    assert!(owed().is_some());
    green(&t01, &[]);
    assert_eq!(owed(), None);
    put(&t01, own, &text.replace("section", "section, answered"));
    assert_eq!(owed(), None);
    let long = format!("{text}{}\n", "a".repeat(20_000));
    for read in [
        text.replace("title: one", "title: two"),
        long,
        format!("{text}- [x] S1 done\n"),
    ] {
        put(&t01, own, &read);
        assert!(owed().is_some());
    }
    put(&t01, own, &text.replace("section", "answers"));
    for other in ["docs/a.md", "specs/open/standalone-tasks/S2.md"] {
        put(&t01, other, "a\n");
        assert!(owed().unwrap().contains(other));
        std::fs::remove_file(t01.join(other)).unwrap();
    }
    assert_eq!(owed(), None);
    // the crates' tests alone are no green of these checks, and a last green git has dropped stands for nothing
    let greens = Path::new(&git(&t01, &["rev-parse", "--absolute-git-dir"])).join("builder-green");
    let kept = std::fs::read_to_string(&greens).unwrap();
    std::fs::write(&greens, kept.replace(' ', " --tests one")).unwrap();
    assert!(owed().is_some());
    std::fs::write(&greens, format!("{}\n", "0123456789".repeat(4))).unwrap();
    assert!(owed().is_some());
    // a feature's file in the work: its lint reads every file
    std::fs::write(&greens, kept).unwrap();
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    green(&t01, &[]);
    assert_eq!(owed(), None);
    put(&t01, own, text);
    assert!(owed().is_some());
}
