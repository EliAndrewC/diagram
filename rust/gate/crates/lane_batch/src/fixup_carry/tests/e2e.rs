// THE CARRY'S TESTS KEPT END TO END (491 T17, plan D4): four, each running git's own work that no description stands in for - the
// carry's decisions are [`super::super::onto::next`]'s and [`super::super::conflicts::next`]'s, tested beside them on outcomes as
// given. Each says below why it stays.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};

use super::super::{Ended, STAGING};

// A repository with `staging` at its first commit and the fix-up one commit past it.
fn world(tag: &str) -> (l7r_base::tempdir::TempDir, Ended) {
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

// KEPT: the carry under the `staged` setting, whole and but for the ejected change's files - `staging` read and moved by the swap,
// the outside delta made in a scratch index, the kept ref written, and the batch's end reading `origin/main` and `staging`: the
// readers' and actors' every call against a repository at once.
// Under the `staged` setting the fix-up is carried onto `staging`: whole, or but for the ejected change's files (468 T123), the commit
// then kept for that change's repair; one that mends only those files is kept and owes no carry.
#[test]
fn under_the_staged_setting_a_fix_up_is_carried_whole_or_but_for_the_ejected_files() {
    let staged = r#"{"hand-in-base": {"state": "staged"}}"#;
    let kept = "refs/l7r/fixup-ended/lane-13";
    let (dir, fix) = world("lane-end-staged");
    let p: &Path = dir.path();
    let common = p.join(".git");
    put(p, "docs/settings/switches.json", staged);
    let keep = super::super::keeper(p);
    let at = super::super::At {
        clone: p,
        keep: &keep,
    };
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let mends = ["rust/fix.rs".to_owned()].into();
    let was = git(p, &["rev-parse", STAGING]);
    let said = super::super::outside_carry(&common, &at, &fix, "lane-13", &mends);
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
    let said = super::super::outside_carry(&common, &at, &two, "lane-13", &mends);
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
        git(p, &["rev-parse", "refs/l7r/fixup-ended/lane-14"]),
        two.commit
    );
}

// KEPT: the ejected change's files and the fix-up's own read by `diff-tree`, and `staging` read by `merge-base` - git's own answers.
// A batch that landed nothing and ejected a change, its fix-up mending none of that change's files and no `staged` setting: kept whole
// and said so, `staging` left where it was; once `staging` holds the fix-up, the batch ended on a ruling owes no carry.
#[test]
fn an_outside_road_with_no_mend_keeps_the_fix_up_and_one_staging_holds_is_not_carried() {
    let kept = "refs/l7r/fixup-ended/lane-13";
    let (dir, fix) = world("lane-end-outside");
    let p: &Path = dir.path();
    let common = p.join(".git");
    let keep = super::super::keeper(p);
    let at = super::super::At {
        clone: p,
        keep: &keep,
    };
    let base = git(p, &["rev-parse", STAGING]);
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "eject", "batch": "lane-13", "change": base}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let road = super::super::Road::Outside;
    let said = super::super::taken(&common, &at, &fix, ("lane-13", &lines), road, || false);
    let words = "is kept at refs/l7r/fixup-ended/lane-13, not carried: hand-in-base is not staged";
    assert!(said.contains(words), "{said}");
    assert_eq!(git(p, &["rev-parse", kept]), fix.commit);
    assert_eq!(git(p, &["rev-parse", STAGING]), base);

    git(p, &["update-ref", STAGING, &fix.commit]);
    let said = super::super::carried(&common, &lines, "lane-13", "ask:lane-13");
    let on = "; its fix-up r34 (";
    let standing = ") is on staging already, merged there by its hand-in (497 T48): no carry owed";
    assert!(said.starts_with(on) && said.ends_with(standing), "{said}");
}

// KEPT: merge-tree's conflicts as git stages them (a path `staging` deleted, a hunk each side changed) and `git merge-file`'s hunk take,
// with the ejected files taken out of the delta in a scratch index - git's own reading of three sides.
// 468 T123: a carry with `hunks` takes each hunk of the fix-up that applies and leaves `staging`'s side where the two conflict, a
// path `staging` deleted left absent; without `hunks` the same carry stops naming the paths. The ejected files are taken out of the
// delta first ([`super::super::scratch::outside`]): a file the fix-up added as the parent's absence, one it changed as the parent's text.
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

// A crate `rust/c` whose file the fix-up mends at lines 1 and 9: with `conflict`, `staging` rewrote line 9 (so the carry stops on
// it and is taken hunk by hunk); without, `staging` changed only an unrelated `notes.txt` (so the fix-up is carried whole). The
// carried tree's `make rust-compiles` as `rule` gives it: the repository and the fix-up.
fn crate_carry(tag: &str, rule: &str, conflict: bool) -> (l7r_base::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    l7r_gate_core::ci::fixtures::put(p, "rust/c/Cargo.toml", "[package]\nname = \"c\"\n");
    l7r_gate_core::ci::fixtures::put(p, "Makefile", &format!("rust-compiles:\n\t{rule}\n"));
    l7r_gate_core::ci::fixtures::put(p, "scripts/gates/rust-compiles.sh", "g\n");
    l7r_gate_core::ci::fixtures::put(p, "scripts/hooks/lib/build-slot.sh", "s\n");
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

// KEPT: the carried tree checked out into a scratch repository and compiled there by `make rust-compiles` - the check's own run,
// which the decider reads only as its outcome.
// 468 T126: a carry onto `staging` taken hunk by hunk is committed only where the crates of the fix-up's `.rs` files compile in the
// carried tree (`make rust-compiles`, as the lane's cut carry since 468 T124): a red one leaves `staging` where it was and says why,
// for the fix-up to be kept; a green one is carried, each crate checked once; a carry with no stop is not checked.
#[test]
fn a_carry_taken_hunk_by_hunk_that_does_not_compile_is_not_committed() {
    let quiet = || ();
    let (dir, fix) = crate_carry("lane-end-carry-red", "@exit 1", true);
    let p: &Path = dir.path();
    let tip = git(p, &["rev-parse", STAGING]);
    let why = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap_err();
    assert_eq!(
        why,
        "its carry onto staging, taken hunk by hunk, does not compile (make rust-compiles CRATE=\"rust/c\")"
    );
    assert_eq!(git(p, &["rev-parse", STAGING]), tip);
    let checked = l7r_gate_core::ci::fixtures::scratch("lane-end-carry-checked");
    let out = checked.path().join("checked");
    // what the check runs under one build slot (497 T54) stands in the scratch repository, and its line is booked to the lane's tree
    let rule = format!(
        "@cat scripts/gates/rust-compiles.sh scripts/hooks/lib/build-slot.sh >> '{0}'; printf '%s\\n' '$(CRATE)' \"$$L7R_COMPILES_ROOT\" >> '{0}'",
        out.display()
    );
    let (dir, fix) = crate_carry("lane-end-carry-green", &rule, true);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        format!("g\ns\nrust/c\n{}\n", p.display())
    );
    // no stop: the fix-up whole, never checked
    let (dir, fix) = crate_carry("lane-end-carry-whole", "@exit 1", false);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
}

const TASKS: &str = "specs/468-x/tasks.md";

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
) -> (l7r_base::tempdir::TempDir, Ended) {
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

// KEPT: a tasks.md conflict carried as the union - merge-tree's stages read and the union written by `git merge-file` (468 T174).
// r231's case: `staging` archived T2 and filed T4 where the fix-up edited T2's open box and filed T5 - the union: T2's archive over
// its edit, both filed boxes, the fix-up's code carried; with no `hunks` (a carry of the whole fix-up), no compile check.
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
