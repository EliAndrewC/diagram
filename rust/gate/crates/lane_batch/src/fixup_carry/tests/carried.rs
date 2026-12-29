// The carry over a repository held in memory, whose commits, refs and merges are git's own work that no value given in a test can
// stand in for. The carry's decisions are those of [`super::super::onto::next`] and [`super::super::conflicts::next`], tested in the
// files beside this one on outcomes as given. Each test says what it asks of git.

use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{commit, git, held_repo as repo, put};

use super::super::{Ended, STAGING};

// A repository with `staging` at its first commit and the fix-up one commit past it.
fn world(tag: &str) -> (karo_os::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    commit(dir.path(), "rust/a.rs", "a\n");
    git(dir.path(), &["update-ref", STAGING, "HEAD"]);
    commit(dir.path(), "rust/fix.rs", "the fix-up's lines\n");
    let commit = git(dir.path(), &["rev-parse", "HEAD"]);
    let fix = Ended {
        commit,
        repair: "r34".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

// Ten numbered lines, line `at` replaced by `with` where given.
fn ten(edits: &[(usize, &str)]) -> String {
    (1..=10)
        .map(|i| {
            edits
                .iter()
                .find(|(at, _)| *at == i)
                .map_or_else(|| format!("{i}\n"), |(_, t)| format!("{t}\n"))
        })
        .collect()
}

// Asks git for the readers' and actors' calls at once: `staging` read and moved by the swap, the outside delta made in a scratch
// index, the kept ref written, and the batch's end reading `origin/main` and `staging`.
//
// The fix-up is carried onto `staging` whole, or but for the ejected change's files, the commit then
// kept for that change's repair. One that mends only those files is kept and owes no carry.
#[test]
fn a_fix_up_is_carried_whole_or_but_for_the_ejected_files() {
    let kept = "refs/karo/fixup-ended/lane-13";
    let (dir, fix) = world("lane-end-staged");
    let p: &Path = dir.path();
    let common = p.join(".git");
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let mends = ["rust/fix.rs".to_owned()].into();
    let was = git(p, &["rev-parse", STAGING]);
    let said = super::super::keeping(p, |at| {
        super::super::outside_carry(&common, at, &fix, "lane-13", &mends)
    });
    let only = "mends only the ejected change's files";
    assert!(said.contains(only), "{said}");
    assert_eq!(git(p, &["rev-parse", kept]), fix.commit);
    assert_eq!(git(p, &["rev-parse", STAGING]), was);

    let said = super::super::carried(&common, &lines, "lane-13", "ask:lane-13");
    let tip = git(p, &["rev-parse", STAGING]);
    let to = format!("carried onto staging as {}", &tip[..10]);
    assert!(said.contains(&to), "{said}");
    let text = git(p, &["show", &format!("{tip}:rust/fix.rs")]);
    assert_eq!(text, "the fix-up's lines");

    // a fix-up of two files, one of them the ejected change's
    put(p, "rust/mine.rs", "kept out\n");
    put(p, "rust/other.rs", "carried\n");
    git(p, &["add", "rust"]);
    git(p, &["commit", "-qm", "the second fix-up"]);
    let two = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        ..fix
    };
    let mends = ["rust/mine.rs".to_owned()].into();
    let said = super::super::keeping(p, |at| {
        super::super::outside_carry(&common, at, &two, "lane-13", &mends)
    });
    let but = "but for the ejected change's files";
    assert!(said.contains(but), "{said}");
    let held = git(p, &["ls-tree", "--name-only", "-r", STAGING]);
    assert!(held.contains("rust/other.rs") && !held.contains("rust/mine.rs"));
    assert_eq!(git(p, &["rev-parse", kept]), two.commit);

    // the batch's end read against the repository (no origin/main, no change landed): a fix-up a run dropped kept, never carried
    let dropped = [
        serde_json::json!({"event": "fixup", "batch": "lane-14", "repair": "r35", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-14", "commit": two.commit, "code": 2}),
    ];
    let said = super::super::at_end(&common, &dropped, "lane-14");
    let words = "lane: batch lane-14 ended; its fix-up r35";
    assert!(
        said.starts_with(words) && said.contains("not carried: a run of the batch dropped it"),
        "{said}"
    );
    assert_eq!(
        git(p, &["rev-parse", "refs/karo/fixup-ended/lane-14"]),
        two.commit
    );
}

// Asks git because the failure is git's own: a ref standing at `refs/karo/fixup-ended` lets it write none below that name.
//
// A commit that could not be kept is said, with git's reason and the command that keeps it, since the batch's ref is deleted next and
// the `owed` line would else name a ref that is not there.
#[test]
fn a_fix_up_that_could_not_be_kept_is_said_with_the_command_that_keeps_it() {
    let (dir, fix) = world("lane-end-unkept");
    let p: &Path = dir.path();
    git(p, &["update-ref", "refs/karo/fixup-ended", STAGING]);
    let dropped = [
        serde_json::json!({"event": "fixup", "batch": "lane-14", "repair": "r35", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-14", "commit": fix.commit, "code": 2}),
    ];
    let said = super::super::at_end(&p.join(".git"), &dropped, "lane-14");
    let lost = "; BUT refs/karo/fixup-ended/lane-14 was NOT written (";
    let by_hand = format!(
        "): keep the commit before git prunes it, git update-ref refs/karo/fixup-ended/lane-14 {}",
        fix.commit
    );
    assert!(said.contains(lost), "{said}");
    assert!(said.ends_with(&by_hand), "{said}");
}

// Asks git because `diff-tree` reads the ejected change's files and the fix-up's own, and `merge-base` reads `staging`.
//
// A batch that landed nothing and ejected a change, its fix-up mending none of that change's files, in a clone with no `staging`:
// the fix-up is kept whole and said so. Once `staging` holds the fix-up, the batch ended on a
// ruling owes no carry.
#[test]
fn an_outside_road_with_no_mend_keeps_the_fix_up_and_one_staging_holds_is_not_carried() {
    let kept = "refs/karo/fixup-ended/lane-13";
    let (dir, fix) = world("lane-end-outside");
    let p: &Path = dir.path();
    let common = p.join(".git");
    let base = git(p, &["rev-parse", STAGING]);
    git(p, &["update-ref", "-d", STAGING]);
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "eject", "batch": "lane-13", "change": base}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let road = super::super::Road::Outside;
    let said = super::super::keeping(p, |at| {
        super::super::taken(&common, at, &fix, ("lane-13", &lines), road, || false)
    });
    let words = "is kept at refs/karo/fixup-ended/lane-13, not carried: there is no staging";
    assert!(said.contains(words), "{said}");
    assert_eq!(git(p, &["rev-parse", kept]), fix.commit);

    git(p, &["update-ref", STAGING, &fix.commit]);
    let said = super::super::carried(&common, &lines, "lane-13", "ask:lane-13");
    let on = "; its fix-up r34 (";
    let standing = ") is on staging already, merged there by its hand-in (497 T48): no carry owed";
    assert!(said.starts_with(on) && said.ends_with(standing), "{said}");
}

// Asks git for its own reading of three sides: merge-tree's conflicts as git stages them (a path that `staging` deleted, a hunk
// that each side changed), and `git merge-file`'s hunk take.
//
// A carry with `hunks` takes each hunk of the fix-up that applies and leaves `staging`'s side where the two conflict, a path that
// `staging` deleted left absent; without `hunks` the same carry stops, naming the paths. The ejected files are taken out of the
// delta first ([`super::super::scratch::outside`]): a file that the fix-up added becomes the parent's absence, one it changed the
// parent's text.
#[test]
fn a_carry_outside_the_ejected_files_takes_the_fix_up_hunk_by_hunk() {
    let dir = repo("lane-end-carry-hunks");
    let p: &Path = dir.path();
    commit(p, "m.txt", &ten(&[]));
    commit(p, "gone.txt", "g\n");
    commit(p, "x.txt", "x\n");
    let base = git(p, &["rev-parse", "HEAD"]);
    // staging: line 9 changed, gone.txt deleted
    commit(p, "m.txt", &ten(&[(9, "9 staging")]));
    git(p, &["rm", "-q", "gone.txt"]);
    git(p, &["commit", "-qm", "gone"]);
    git(p, &["update-ref", STAGING, "HEAD"]);
    // the fix-up on the batch: lines 1 and 9 of m.txt, gone.txt, the ejected x.txt and a new ejected y.txt
    git(p, &["checkout", "-q", "--detach", &base]);
    std::fs::write(p.join("m.txt"), ten(&[(1, "1 mended"), (9, "9 mended")])).unwrap();
    std::fs::write(p.join("gone.txt"), "g mended\n").unwrap();
    std::fs::write(p.join("x.txt"), "x mended\n").unwrap();
    std::fs::write(p.join("y.txt"), "y\n").unwrap();
    git(p, &["add", "-A"]);
    git(p, &["commit", "-qm", "the fix-up"]);
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r9".to_owned(),
        dropped: false,
    };
    let ejected = ["x.txt".to_owned(), "y.txt".to_owned()];
    let delta = super::super::scratch::outside(p, &fix.commit, &ejected).unwrap();
    let names = git(p, &["diff", "--name-only", &format!("{delta}^"), &delta]);
    assert_eq!(names, "gone.txt\nm.txt");
    // nothing outside: none
    assert_eq!(
        super::super::scratch::outside(
            p,
            &fix.commit,
            &[
                "gone.txt".to_owned(),
                "m.txt".to_owned(),
                "x.txt".to_owned(),
                "y.txt".to_owned()
            ]
        ),
        None
    );
    let quiet = || ();
    let why = super::super::put(p, &fix, &delta, false, "lane-9", "t", &quiet).unwrap_err();
    assert_eq!(
        why,
        "its carry onto staging stops in conflict on gone.txt, m.txt"
    );
    let to = super::super::put(p, &fix, &delta, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    assert_eq!(
        git(p, &["show", &format!("{to}:m.txt")]) + "\n",
        ten(&[(1, "1 mended"), (9, "9 staging")])
    );
    let files = git(p, &["ls-tree", "--name-only", "-r", &to]);
    let gone = files.contains("gone.txt") || files.contains("y.txt");
    assert!(!gone, "{files}");
    assert_eq!(git(p, &["show", &format!("{to}:x.txt")]), "x");
}

// What `make rust-compiles` runs, which the scratch repository must hold: the target stands in a file the Makefile includes (S1813).
const RUN: [(&str, &str); 5] = [
    ("Makefile", "include scripts/make/x.mk\n"),
    ("scripts/make/x.mk", "rust-compiles:\n"),
    ("scripts/gates/rust-compiles.sh", "g\n"),
    ("scripts/hooks/lib/build-slot.sh", "s\n"),
    ("scripts/hooks/lib/build-slot-pool.sh", "p\n"),
];

// `make rust-compiles` answered from here on with the exit `code`, no `make` started, once its tree is seen to hold all it runs
// ([`RUN`]): the words of each ask, and the tree its line is booked to.
fn compiling(code: i32) -> Rc<RefCell<Vec<String>>> {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&asked);
    karo_os::spawn::answering(Some(Rc::new(move |cmd: &Command, _: &str| {
        if cmd.get_program() != "make" {
            return None;
        }
        let tree = cmd.get_current_dir().unwrap();
        for (rel, text) in RUN {
            assert_eq!(std::fs::read_to_string(tree.join(rel)).unwrap(), text);
        }
        let booked = cmd.get_envs().find(|(k, _)| *k == "KARO_COMPILES_ROOT");
        let words = cmd.get_args().chain(booked.unwrap().1);
        kept.borrow_mut()
            .extend(words.map(|w| w.to_string_lossy().into_owned()));
        Some(Output {
            status: ExitStatus::from_raw(code << 8),
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    })));
    asked
}

// A crate `rust/c` whose file the fix-up mends at lines 1 and 9: with `conflict`, `staging` rewrote line 9 (so the carry stops on
// it and is taken hunk by hunk); without, `staging` changed only an unrelated `notes.txt` (so the fix-up is carried whole). The
// carried tree holds the files that `make rust-compiles` runs: the repository and the fix-up.
fn crate_carry(tag: &str, conflict: bool) -> (karo_os::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    karo_gate_core::ci::fixtures::put(p, "rust/c/Cargo.toml", "[package]\nname = \"c\"\n");
    for (rel, text) in RUN {
        karo_gate_core::ci::fixtures::put(p, rel, text);
    }
    commit(p, "rust/c/src/lib.rs", &ten(&[]));
    let base = git(p, &["rev-parse", "HEAD"]);
    if conflict {
        commit(p, "rust/c/src/lib.rs", &ten(&[(9, "9 staging")]));
    } else {
        commit(p, "notes.txt", "n\n");
    }
    git(p, &["update-ref", STAGING, "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &base]);
    commit(
        p,
        "rust/c/src/lib.rs",
        &ten(&[(1, "1 mended"), (9, "9 mended")]),
    );
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r9".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

// Asks git, and `make rust-compiles` in the scratch repository the carried tree is checked out into, because the decider reads that
// check only as its outcome.
//
// A carry onto `staging` taken hunk by hunk is committed only where the crates of the fix-up's `.rs` files compile in the carried
// tree. A red check leaves `staging` where it was and says why, for the fix-up to be kept. A green one is carried, each crate
// checked once. A carry with no stop is not checked.
#[test]
fn a_carry_taken_hunk_by_hunk_that_does_not_compile_is_not_committed() {
    let quiet = || ();
    let red = compiling(1);
    let (dir, fix) = crate_carry("lane-end-carry-red", true);
    let p: &Path = dir.path();
    let tip = git(p, &["rev-parse", STAGING]);
    let why = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap_err();
    assert_eq!(
        why,
        "its carry onto staging, taken hunk by hunk, does not compile (make rust-compiles CRATE=\"rust/c\")"
    );
    assert_eq!(git(p, &["rev-parse", STAGING]), tip);
    assert_eq!(red.borrow().len(), 4);
    let checked = compiling(0);
    let (dir, fix) = crate_carry("lane-end-carry-green", true);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    // checked once, its line booked to the lane's tree
    let booked = p.to_string_lossy();
    assert_eq!(
        *checked.borrow(),
        [
            "--no-print-directory",
            "rust-compiles",
            "CRATE=rust/c",
            &*booked
        ]
    );
    // no stop: the fix-up whole, never checked
    let whole = compiling(1);
    let (dir, fix) = crate_carry("lane-end-carry-whole", false);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    assert!(whole.borrow().is_empty());
}

const TASKS: &str = "specs/open/features/468-x/tasks.md";

// The tasks.md of three open boxes, each with its research line.
fn three() -> String {
    ["T1", "T2", "T3"]
        .iter()
        .flat_map(|t| {
            [
                "- [ ] ",
                *t,
                " the task ",
                *t,
                "\n      research: rendering\n",
            ]
        })
        .collect()
}

// A repository whose `staging` wrote `ours` over [`three`] (and `rust/b.rs` where `code`), and a fix-up on the base writing
// `theirs` and `rust/b.rs` (its own text): the repository and the fix-up.
fn tasks_world(
    tag: &str,
    ours: &str,
    theirs: &str,
    code: bool,
) -> (karo_os::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    put(p, "rust/b.rs", "b\n");
    commit(p, TASKS, &three());
    let base = git(p, &["rev-parse", "HEAD"]);
    if code {
        put(p, "rust/b.rs", "b staging\n");
    }
    commit(p, TASKS, ours);
    git(p, &["update-ref", STAGING, "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &base]);
    put(p, "rust/b.rs", "b mended\n");
    commit(p, TASKS, theirs);
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r231".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

// Asks git because merge-tree's stages are read, and the union is written by `git merge-file`.
//
// `staging` archived one task and filed another where the fix-up edited the first one's open box and filed one of its own. The
// union takes the archive over the edit, both filed boxes, and the fix-up's code. With no `hunks` (a carry of the whole fix-up)
// there is no compile check.
#[test]
fn a_tasks_md_conflict_is_carried_as_the_union() {
    let ours = three().replace("- [ ] T2 the task T2\n      research: rendering\n", "")
        + "- [ ] T4 filed on staging\n      research: rendering\n";
    let theirs = three().replace("the task T2", "the task T2, restated by the fix-up")
        + "- [ ] T5 filed by the fix-up\n      research: rendering\n";
    let (dir, fix) = tasks_world("lane-end-carry-tasks", &ours, &theirs, false);
    let p: &Path = dir.path();
    let quiet = || ();
    let to = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    let want = ours + "- [ ] T5 filed by the fix-up\n      research: rendering\n";
    assert_eq!(git(p, &["show", &format!("{to}:{TASKS}")]) + "\n", want);
    assert_eq!(git(p, &["show", &format!("{to}:rust/b.rs")]), "b mended");
}

// Asks git for the merge of a delta cut before the features moved, onto a `staging` that has the move: its file arrives in the feature's
// new place, and an unknown tip's git is said.
#[test]
fn a_fix_up_cut_before_the_features_moved_is_carried_into_the_new_layout() {
    let dir = repo("lane-end-relaid");
    let p: &Path = dir.path();
    commit(p, "specs/498-a/spec.md", "# S\n");
    let base = git(p, &["rev-parse", "HEAD"]);
    commit(p, "specs/498-a/note.md", "of specs/498-a/spec.md\n");
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r34".to_owned(),
        dropped: false,
    };
    git(p, &["checkout", "-q", "--detach", &base]);
    git(p, &["rm", "-qr", "specs"]);
    commit(p, "specs/open/features/498-a/spec.md", "# S\n");
    git(p, &["update-ref", STAGING, "HEAD"]);
    let put = super::super::onto::put;
    let new = put(p, &fix, &fix.commit, false, "lane-13", "landed", &|| ()).unwrap();
    let specs = git(p, &["ls-tree", "-r", "--name-only", &new, "specs/"]);
    let home = "specs/open/features/498-a";
    assert_eq!(specs, format!("{home}/note.md\n{home}/spec.md"));
    let note = git(p, &["show", &format!("{new}:{home}/note.md")]);
    assert_eq!(note, "of F498/spec.md");
}
