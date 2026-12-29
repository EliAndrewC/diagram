// The tests on real git: `builder-green.sh` and `last-run.sh` are the code tested, live, and each starts a git of its own, which no
// repository in memory answers. What a whole hand-in makes of their answers is tested in `whole`.

use std::process::Command;

use super::super::super::tests::on_git;
use super::*;

// The live script, since it is the code tested, over fixture trees.
fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(WRITER)
}

fn run(tree: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(script())
        .args(args)
        .current_dir(tree)
        .output()
        .unwrap();
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8(said).unwrap().trim().to_owned(),
    )
}

// The live script's record of a green naming `crates`.
fn recorded(tree: &Path, crates: &[&str]) {
    let (_, held) = run(tree, &["tree"]);
    let (ok, said) = run(tree, &[&["record", held.as_str()][..], crates].concat());
    assert!(ok, "{said}");
}

// `make builder-checks`' or another check's end in `tree`, `code` its exit, its output kept as a builder's own run is, by the running
// build's copy of the live script. No gate stands beside that copy: the repository's own script finds one there, which writes its line of
// the event log into the fixture after the run has ended, while the fixture is removed, and so left it behind (check-4873).
fn checked(tree: &Path, goal: &str, code: u8) {
    let rules = tree.join("../rules.mk");
    std::fs::write(&rules, format!("{goal}:\n\t@exit {code}\n")).unwrap();
    let mut c = Command::new("bash");
    c.arg(karo_os::kept_build::script(tree, KEEPER))
        .arg(goal)
        .current_dir(tree);
    // whoever runs the test hands down names that make, git and the script read
    c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
    let out = c.env("MAKEFILES", &rules).output().unwrap();
    assert_eq!(out.status.success(), code == 0);
}

// Would catch the live script and its reader falling apart: a red of the checks is read as one while the tree holds what they read, and
// neither one mended since nor the red of a plan's own check. One tree for the three, since each run of the live script takes seconds.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_red_the_live_script_kept_is_read_while_nothing_moved() {
    on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-red-live");
    let live = script().with_file_name("last-run.sh");
    // the running build's, the tree having none
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    let kept = t01.join("../kept");
    put(&kept, KEEPER, &std::fs::read_to_string(live).unwrap());
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    put(&t01, "docs/a.md", "ours\n");
    let red = || super::super::red(&t01);
    assert_eq!(red(), None);
    checked(&t01, "builder-checks", 1);
    has(
        &red().unwrap(),
        "last check, `make builder-checks`, is red over exactly what it holds",
    );
    put(&t01, "docs/a.md", "ours\nmended\n");
    assert_eq!(red(), None);
    checked(&t01, "decide", 1);
    assert_eq!(red(), None);
}

// The checks read the files as they went: code moved meanwhile leaves no green, but for the lock their own builds write. Documents alone
// leave the crates' green standing, and none of the checks that read them. Would catch a green thrown away for a plan section written
// beside the tests, and one kept over other code or a setting.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
// Asserts BUILDER_REPORT_FIXED_FORMAT.fields_fixed.
#[test]
fn a_green_over_files_that_moved_while_it_ran_is_not_kept() {
    on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-moved");
    let (_, held) = run(&t01, &["tree"]);
    // a builder's scratch is no part of what the checks read
    put(&t01, "note.out", "scratch\n");
    assert_eq!(run(&t01, &["tree"]), (true, held.clone()));
    put(&t01, "rust/Cargo.lock", "# written by the build\n");
    // a kept green prints the report's form, which no page holds
    let (ok, said) = run(&t01, &["record", &held, "one"]);
    assert!(
        ok && said.contains(" NOT BUILT: ") && said.contains(" FOR THE SESSION: "),
        "{said}"
    );
    // the text in a call of its own, which a guard's refusal of the hand-in's call leaves standing.
    // Asserts BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in.
    has(
        &said,
        "Two Bash calls in ONE message, its text in the first alone",
    );
    has(&said, "&& cp <scratch> <the REPORT path>`");
    // would catch the turn 145 of 325 builders spent on writing the commit into a report already in place (S2539)
    has(&said, "no commit id is added and it is not read again");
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

// Would catch a builder sent to run the checks again for the text of an open task's file, standalone or a feature's, or a task it filed, which
// none of them reads, and a green kept over what one does read: a task's size, a ticked box, a task gone, a path a decision
// names, or another file.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_green_stands_where_only_open_tasks_own_files_moved() {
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
    recorded(&t01, &[]);
    assert_eq!(owed(), None);
    put(&t01, own, &text.replace("section", "section, answered"));
    assert_eq!(owed(), None);
    let long = format!("{text}{}\n", "a".repeat(20_000));
    for read in [long, format!("{text}- [x] S1 done\n")] {
        put(&t01, own, &read);
        assert!(owed().is_some());
    }
    put(&t01, own, &text.replace("section", "answers"));
    // a task filed since is read by none of them, but where a decision's files name its path
    let (filed, card) = (
        "specs/open/standalone-tasks/S2.md",
        "docs/process/A_B/why.md",
    );
    put(&t01, filed, "---\nid: S2\n---\na\n");
    assert_eq!(owed(), None);
    put(&t01, filed, "- [x] S2 done\n");
    assert!(owed().is_some());
    std::fs::remove_file(t01.join(filed)).unwrap();
    put(&t01, card, &format!("{filed}\n"));
    recorded(&t01, &[]);
    put(&t01, filed, "a\n");
    assert!(owed().unwrap().contains(filed));
    std::fs::remove_file(t01.join(filed)).unwrap();
    assert_eq!(owed(), None);
    std::fs::remove_file(t01.join(own)).unwrap();
    assert!(owed().is_some());
    put(&t01, own, text);
    for other in ["docs/a.md", "specs/open/standalone-tasks/notes.md"] {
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
    std::fs::write(&greens, kept).unwrap();
    // a feature's task is read as a standalone one's, whatever of the feature the work holds, and the feature's other files are not
    let task = "specs/open/features/9002-y/tasks/F9002.T01.md";
    put(&t01, "specs/open/features/9002-y/notes.md", "a note\n");
    put(&t01, task, text);
    recorded(&t01, &[]);
    put(&t01, task, &text.replace("section", "section, answered"));
    put(&t01, own, &text.replace("section", "part"));
    assert_eq!(owed(), None);
    // its fields too, which these checks tell of and never refuse
    put(&t01, task, &text.replace("title: one", "title: two"));
    assert_eq!(owed(), None);
    for other in ["plan.md", "tasks/closed/F9002.T02.md"] {
        let other = format!("specs/open/features/9002-y/{other}");
        put(&t01, &other, "b\n");
        assert!(owed().unwrap().contains(&other));
        std::fs::remove_file(t01.join(other)).unwrap();
    }
}
