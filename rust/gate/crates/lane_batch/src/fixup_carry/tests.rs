// The carry of an ended batch's fix-up onto `staging` (464 T69 (4)) where it cannot be made: no `staging`, a commit git refuses,
// and a swap lost on every try.

use std::cell::Cell;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};

use super::{onto, Ended, STAGING, TRIES};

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

#[test]
fn a_swap_lost_on_every_try_gives_up_naming_the_tries() {
    let (dir, fix) = world("lane-end-carry-lost");
    let p: &Path = dir.path();
    let moves = Cell::new(0);
    // another hand-in moves staging between each commit and its swap
    let other = || {
        moves.set(moves.get() + 1);
        let tip = git(p, &["rev-parse", STAGING]);
        let tree = git(p, &["rev-parse", &format!("{tip}^{{tree}}")]);
        let next = git(
            p,
            &["commit-tree", &tree, "-p", &tip, "-m", "another hand-in"],
        );
        git(p, &["update-ref", STAGING, &next]);
    };
    let why = onto(p, &fix, "lane-13", "t", &other).unwrap_err();
    assert_eq!(why, format!("{STAGING} moved under each of {TRIES} swaps"));
    assert_eq!(moves.get(), TRIES);
}

#[test]
fn no_staging_and_a_commit_git_refuses_are_said() {
    let (dir, fix) = world("lane-end-carry-refused");
    let p: &Path = dir.path();
    let quiet = || ();
    // the carry made once, staging moved onto it
    let made = onto(p, &fix, "lane-13", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), made);
    // an empty committer name: git's commit-tree refuses it
    git(p, &["config", "user.name", ""]);
    let why = onto(p, &fix, "lane-13", "t", &quiet).unwrap_err();
    assert_eq!(why, "git commit-tree failed");
    git(p, &["update-ref", "-d", STAGING]);
    let why = onto(p, &fix, "lane-13", "t", &quiet).unwrap_err();
    assert_eq!(why, format!("{STAGING} does not exist"));
}

// 463 T049: the ended batch's fix-up is carried in the coordinator's tree - in the develop branch layout the registry's entry,
// never the main checkout that holds the git common directory (the old shape's clone answer removed by 476 T34).
#[test]
fn the_fix_up_is_carried_in_the_coordinator_s_tree() {
    let dir = l7r_gate_core::ci::fixtures::scratch("end-carry-layout");
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_of(dir.path());
    let common = dir.path().join(".git");
    assert_eq!(super::tree_of(&common), coordinator);
    assert_ne!(super::tree_of(&common), dir.path());
}

// 468 T111: the fix-up's delta held on a rev but for the named files is read so, those files named; one the rev lacks elsewhere, or
// holds whole, is not.
#[test]
fn a_fix_up_held_but_for_the_ejected_files_names_only_those() {
    use std::collections::BTreeSet;
    let (dir, fix) = world("lane-end-carry-outside");
    let p: &Path = dir.path();
    let files = |f: &[&str]| {
        f.iter()
            .map(|x| (*x).to_owned())
            .collect::<BTreeSet<String>>()
    };
    // staging lacks rust/fix.rs: held but for it, not held but for another file
    let got = super::held_outside(p, STAGING, &fix.commit, &files(&["rust/fix.rs"]));
    assert_eq!(got, Some(vec!["rust/fix.rs".to_owned()]));
    assert_eq!(
        super::held_outside(p, STAGING, &fix.commit, &files(&["rust/a.rs"])),
        None
    );
    // the fix-up's own commit holds it whole: nothing differs, so nothing is named
    assert_eq!(
        super::held_outside(p, &fix.commit, &fix.commit, &files(&["rust/fix.rs"])),
        None
    );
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

// 468 T123: a carry with `hunks` takes each hunk of the fix-up that applies and leaves `staging`'s side where the two conflict, a
// path `staging` deleted left absent; without `hunks` the same carry stops naming the paths. The ejected files are taken out of the
// delta first ([`super::outside`]): a file the fix-up added as the parent's absence, one it changed as the parent's text.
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
    let delta = super::outside(p, &fix.commit, &ejected).unwrap();
    let names = git(p, &["diff", "--name-only", &format!("{delta}^"), &delta]);
    assert_eq!(names, "gone.txt\nm.txt");
    // nothing outside: none
    assert_eq!(
        super::outside(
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
    let why = super::put(p, &fix, &delta, false, "lane-9", "t", &quiet).unwrap_err();
    assert_eq!(
        why,
        "its carry onto staging stops in conflict on gone.txt, m.txt"
    );
    let to = super::put(p, &fix, &delta, true, "lane-9", "t", &quiet).unwrap();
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

// 468 T123: an outside carry that cannot be made (here no `staged` setting) keeps the fix-up whole and says why, as any carry does.
#[test]
fn an_outside_carry_that_cannot_be_made_keeps_the_fix_up_and_says_why() {
    use std::collections::BTreeSet;
    let (dir, _) = world("lane-end-carry-outside-kept");
    let p: &Path = dir.path();
    std::fs::write(p.join("rust/a.rs"), "a mended\n").unwrap();
    std::fs::write(p.join("rust/fix.rs"), "mended too\n").unwrap();
    git(p, &["commit", "-qam", "the fix-up"]);
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r9".to_owned(),
        dropped: false,
    };
    let files: BTreeSet<String> = ["rust/a.rs".to_owned()].into();
    let said = super::outside_carry(&p.join(".git"), p, &fix, "lane-9", &files);
    let kept = git(p, &["rev-parse", "refs/l7r/fixup-ended/lane-9"]);
    assert_eq!(kept, fix.commit);
    assert!(said.ends_with("not carried: hand-in-base is not staged - carry it onto staging by hand, then make file-staged"), "{said}");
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

// 468 T126: a carry onto `staging` taken hunk by hunk is committed only where the crates of the fix-up's `.rs` files compile in the
// carried tree (`make rust-compiles`, as the lane's cut carry since 468 T124): a red one leaves `staging` where it was and says why,
// for the fix-up to be kept; a green one is carried, each crate checked once; a carry with no stop is not checked.
#[test]
fn a_carry_taken_hunk_by_hunk_that_does_not_compile_is_not_committed() {
    let quiet = || ();
    let (dir, fix) = crate_carry("lane-end-carry-red", "@exit 1", true);
    let p: &Path = dir.path();
    let tip = git(p, &["rev-parse", STAGING]);
    let why = super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap_err();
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
    let to = super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        format!("g\ns\nrust/c\n{}\n", p.display())
    );
    // no stop: the fix-up whole, never checked
    let (dir, fix) = crate_carry("lane-end-carry-whole", "@exit 1", false);
    let p: &Path = dir.path();
    let to = super::put(p, &fix, &fix.commit, true, "lane-9", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
}

mod stands;
mod tasks;

// 477 T29: a stopped carry whose repair entry cannot be written (here the lane's directory a file) is kept with the hand words and
// says why, its delta still kept at its ref; one never tried files nothing.
#[test]
fn a_stopped_carry_that_cannot_be_filed_keeps_the_hand_words() {
    let (dir, fix) = world("lane-end-carry-unfiled");
    let p: &Path = dir.path();
    let common = l7r_gate_core::ci::fixtures::scratch("lane-end-carry-unfiled-common");
    std::fs::write(common.path().join("l7r-lane"), "not a directory").unwrap();
    let said = super::kept_or_filed(
        common.path(),
        p,
        &fix,
        &fix.commit,
        "lane-9",
        "it stops",
        true,
    );
    let hand = said.contains("carry it onto staging by hand")
        && said.contains("its repair could not be filed");
    assert!(hand, "{said}");
    assert_eq!(
        git(p, &["rev-parse", "refs/l7r/fixup-carry/lane-9"]),
        fix.commit
    );
    let said = super::kept_or_filed(
        common.path(),
        p,
        &fix,
        &fix.commit,
        "lane-8",
        "dropped",
        false,
    );
    let tail = "not carried: dropped - carry it onto staging by hand, then make file-staged";
    let ends = said.ends_with(tail);
    assert!(ends, "{said}");
}

// `make lane-end`'s words of an ended batch's fix-up: none where none was asked, and where no `staged` setting lets it be carried,
// the commit kept and said.
#[test]
fn an_ended_batch_s_fix_up_is_said_and_one_never_asked_is_not() {
    let (dir, fix) = world("lane-end-carried");
    let common = dir.path().join(".git");
    assert_eq!(super::carried(&common, &[], "lane-13", "ask:lane-13"), "");
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let said = super::carried(&common, &lines, "lane-13", "ask:lane-13");
    assert!(said.contains("hand-in-base is not staged"), "{said}");
    let kept = git(dir.path(), &["rev-parse", "refs/l7r/fixup-ended/lane-13"]);
    assert_eq!(kept, fix.commit);
}

// 465 T19 (lane-54's r94): a fix-up a run of the batch dropped, the batch having landed nothing, is kept at the batch's end and said,
// never carried.
#[test]
fn a_dropped_fix_up_is_kept_at_its_batch_s_end_and_said() {
    let (dir, fix) = world("lane-end-dropped");
    let common = dir.path().join(".git");
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 2}),
    ];
    let said = super::at_end(&common, &lines, "lane-13");
    let words =
        "is kept at refs/l7r/fixup-ended/lane-13, not carried: a run of the batch dropped it";
    assert!(said.contains(words), "{said}");
}

// THE ROAD OF AN ENDED BATCH'S FIX-UP (491 T11): a batch that landed nothing keeps a dropped one (465 T19), carries it but for the ejected
// files where it ejected (468 T123) and whole where it did not (468 T122), never reading the mend; one that landed keeps it where main
// lacks only the ejected files' mend (468 T111), else carries it (464 T175).
#[test]
fn an_ended_batch_s_fix_up_goes_by_what_landed_and_what_was_ejected() {
    use super::Road;
    let reads = Cell::new(0);
    let unread = || {
        reads.set(reads.get() + 1);
        None::<Vec<String>>
    };
    assert_eq!(super::road(false, true, true, unread), Road::Dropped);
    assert_eq!(super::road(false, true, false, unread), Road::Dropped);
    assert_eq!(super::road(false, false, true, unread), Road::Outside);
    let whole = super::road(false, false, false, unread);
    let how = "landed nothing and ejected nothing";
    assert!(matches!(whole, Road::Carry(h) if h.contains(how)));
    assert_eq!(reads.get(), 0);
    let mend = vec!["x.txt".to_owned()];
    let kept = super::road(true, false, true, || Some(mend.clone()));
    assert_eq!(kept, Road::Mend(mend));
    let landed = super::road(true, false, true, unread);
    let how = "its fix-up not on origin/main";
    assert!(matches!(landed, Road::Carry(h) if h.contains(how)));
    assert_eq!(reads.get(), 1);
}

// Each road's words at the batch's end, on a bare directory where no git answers: kept, never said carried.
#[test]
fn each_road_s_words_name_the_fix_up_and_where_it_is_kept() {
    use serde_json::json;
    let dir = l7r_base::tempdir::TempDir::new("lane-end-road");
    let fix = Ended {
        commit: "c0ffee".to_owned(),
        repair: "r34".to_owned(),
        dropped: false,
    };
    let mut lines = vec![
        json!({"event": "batch", "batch": "lane-13", "changes": ["a", "b"]}),
        json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    for ejected in [false, true] {
        if ejected {
            lines.push(json!({"event": "eject", "batch": "lane-13", "change": "a"}));
        }
        let said = super::at_end(dir.path(), &lines, "lane-13");
        assert!(said.starts_with("lane: batch lane-13 ended; its fix-up r34 (c0ffee)"));
        assert!(said.contains("hand-in-base is not staged"), "{said}");
    }
    let road = super::Road::Mend(vec!["x.txt".to_owned()]);
    let said = super::taken(dir.path(), dir.path(), &fix, ("lane-13", &lines), road);
    let named = said.contains("kept at refs/l7r/fixup-ended/lane-13");
    assert!(named, "{said}");
    let named = said.contains("the ejected change's mend (x.txt), no carry owed");
    assert!(named, "{said}");
}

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
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let mends = ["rust/fix.rs".to_owned()].into();
    let was = git(p, &["rev-parse", STAGING]);
    let said = super::outside_carry(&common, p, &fix, "lane-13", &mends);
    let only = "mends only the ejected change's files";
    assert!(said.contains(only), "{said}");
    assert_eq!(git(p, &["rev-parse", kept]), fix.commit);
    assert_eq!(git(p, &["rev-parse", STAGING]), was);

    let said = super::carried(&common, &lines, "lane-13", "ask:lane-13");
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
    let said = super::outside_carry(&common, p, &two, "lane-13", &mends);
    let but = "but for the ejected change's files";
    assert!(said.contains(but), "{said}");
    let held = git(p, &["ls-tree", "--name-only", "-r", STAGING]);
    assert!(held.contains("rust/other.rs") && !held.contains("rust/mine.rs"));
    assert_eq!(git(p, &["rev-parse", kept]), two.commit);
}

// 497 T48: a fix-up its own hand-in merged into `staging` is not carried there again, whichever road its batch ended by: no empty
// commit, the words say it stands there, and a fix-up another repair reads is still kept.
#[test]
fn a_fix_up_staging_holds_already_is_not_carried_again() {
    use super::Road;
    let (dir, fix) = world("lane-end-on-staging");
    let p: &Path = dir.path();
    let common = p.join(".git");
    let staged = r#"{"hand-in-base": {"state": "staged"}}"#;
    put(p, "docs/settings/switches.json", staged);
    let kept = "refs/l7r/fixup-ended/lane-13";
    git(p, &["update-ref", STAGING, &fix.commit]);
    let lines = [
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": fix.commit, "code": 0}),
    ];
    let said = super::carried(&common, &lines, "lane-13", "ask:lane-13");
    assert_eq!(git(p, &["rev-parse", STAGING]), fix.commit, "{said}");
    let words = "is on staging already, merged there by its hand-in";
    assert!(said.contains(words), "{said}");
    for (road, keeps) in [
        (Road::Carry("ended"), false),
        (Road::Dropped, true),
        (Road::Outside, true),
    ] {
        let said = super::taken(&common, p, &fix, ("lane-13", &lines), road);
        assert!(said.contains(words), "{said}");
        assert_eq!(said.contains(kept), keeps, "{said}");
        assert_eq!(git(p, &["for-each-ref", kept]).is_empty(), !keeps);
    }
    assert_eq!(git(p, &["rev-parse", STAGING]), fix.commit);
}
