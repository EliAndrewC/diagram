// The correctness tier's edges: the step's loop at rest after an ejection and its `staging` gone, an attempt file that cannot be
// made, `develop` moved by another writer during a run and during a bisection, a red the record places on several changes, a
// bisection ending on a change it cannot eject, a revert that cannot be made, and a filing put onto `develop` meanwhile.

use std::cell::Cell;

use super::*;

// One step with a tree that runs `on_tree` before each bringing and a make that runs `on_make(tree, attempt)` after `m`'s own.
fn hooked(
    w: &World,
    m: &ByFile,
    on_tree: &dyn Fn(),
    on_make: &dyn Fn(&Path, &Path),
) -> Result<bool, String> {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| {
        on_tree();
        brought(&w.common, c)
    };
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let code = m.run(tree, target, attempt);
        on_make(tree, attempt);
        code
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, &mut None)
}

fn nothing() {}

fn no_make(_: &Path, _: &Path) {}

fn owed_lines(w: &World) -> Vec<String> {
    of(w, "owed")
        .iter()
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_loop_rests_where_staging_and_develop_meet_after_an_ejection_and_fails_where_staging_is_gone()
{
    // develop brought to staging's tip once the ejection is made: the loop's rest
    let w = World::new("check-edge-rest");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("bad.txt");
    let moved = Cell::new(false);
    let meet = || {
        if !moved.get() && !of(&w, "eject").is_empty() {
            moved.set(true);
            git(&w.root, &["update-ref", DEVELOP, STAGING]);
        }
    };
    assert_eq!(hooked(&w, &m, &meet, &no_make), Ok(true));
    assert!(moved.get());
    assert_eq!(of(&w, "snapshot").len(), 1);
    // staging gone once the ejection is made: the step's error names it
    let w = World::new("check-edge-gone");
    w.hand_in("bad.txt");
    let gone = Cell::new(false);
    let drop_staging = || {
        if !gone.get() && !of(&w, "eject").is_empty() {
            gone.set(true);
            git(&w.root, &["update-ref", "-d", STAGING]);
        }
    };
    let e = hooked(&w, &m, &drop_staging, &no_make).unwrap_err();
    assert!(e.contains("names no commit - make tiers-init"), "{e}");
}

#[test]
fn an_attempt_file_that_cannot_be_made_is_the_step_s_error() {
    let w = World::new("check-edge-attempt");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let attempts = w.common.join(crate::log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(attempts.join("check-1.log")).unwrap();
    let e = hooked(&w, &m, &nothing, &no_make).unwrap_err();
    assert!(e.contains("check-1.log"), "{e}");
    // a prefix's attempt file that cannot be made: the bisection's error
    let w = World::new("check-edge-prefix-attempt");
    w.hand_in("a2.txt");
    w.hand_in("bad.txt");
    let attempts = w.common.join(crate::log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(attempts.join("check-1-p1.log")).unwrap();
    let e = hooked(&w, &m, &nothing, &no_make).unwrap_err();
    assert!(e.contains("check-1-p1.log"), "{e}");
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn develop_moved_by_another_writer_during_a_run_or_a_bisection_is_an_error() {
    // a green snapshot: develop moved while it ran
    let w = World::new("check-edge-lost");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let other = |_: &Path, _: &Path| {
        git(&w.root, &["update-ref", DEVELOP, STAGING]);
    };
    let e = hooked(&w, &m, &nothing, &other).unwrap_err();
    assert!(e.contains("while snapshot check-1 ran"), "{e}");
    // a green prefix: develop moved while it was bisected
    let w = World::new("check-edge-lost-prefix");
    w.hand_in("a2.txt");
    w.hand_in("bad.txt");
    let prefix_moves = |_: &Path, attempt: &Path| {
        if attempt.to_string_lossy().ends_with("-p1.log") {
            git(&w.root, &["update-ref", DEVELOP, STAGING]);
        }
    };
    let e = hooked(&w, &m, &nothing, &prefix_moves).unwrap_err();
    assert!(e.contains("while snapshot check-1 was bisected"), "{e}");
}

#[test]
fn a_red_the_record_places_on_several_changes_is_bisected_among_them() {
    let w = World::new("check-edge-candidates");
    let mut m = ByFile::new(&["crate_b/bad.rs"]);
    m.phase = Some(("crate_b", w.common.clone()));
    let a = w.hand_in("crate_b/a.rs");
    let b = w.hand_in("crate_b/bad.rs");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let attribute = of(&w, "attribute");
    assert_eq!(attribute[0]["how"], "candidates");
    assert_eq!(attribute[0]["candidates"], serde_json::json!([a, b]));
    assert_eq!(of(&w, "eject")[0]["change"], b.as_str());
}

#[test]
fn a_red_the_base_holds_ejects_nothing_owes_develop_s_repair_and_moves_nothing() {
    // red whatever is taken out: the base holds the bad file
    let w = World::new("check-edge-base-red");
    let m = ByFile::new(&["a.txt"]);
    let before = w.tip(DEVELOP);
    w.hand_in("c.txt");
    hooked(&w, &m, &nothing, &no_make).unwrap();
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    let said = owed_lines(&w);
    let own = said.iter().filter(|l| l.contains("develop's own red"));
    assert_eq!(own.count(), 1, "{said:?}");
    assert_eq!(w.tip(DEVELOP), before);
}

#[test]
fn a_revert_that_cannot_be_made_is_filed_and_develop_stays() {
    let w = World::new("check-edge-cannot");
    let mut m = ByFile::new(&["crate_b/m.rs"]);
    m.phase = Some(("crate_b", w.common.clone()));
    let before = w.tip(DEVELOP);
    let c = w.hand_in("crate_b/m.rs");
    // main's own change to the same file, on top of the change: the merge that takes it is never reverted with it
    git(&w.root, &["merge", "-q", "--ff-only", &c]);
    commit(&w.root, "crate_b/m.rs", "main\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let eject = of(&w, "eject");
    assert_eq!(eject[0]["why"], "revert");
    assert_eq!(eject[0]["change"], c.as_str());
    let said = owed_lines(&w);
    assert!(
        said.iter()
            .any(|l| l.contains("whose revert cannot be made")),
        "{said:?}"
    );
    assert_eq!(w.tip(DEVELOP), before);
}

// A revert that stops on many paths names a few, how many more and the file holding them all: a line naming every one can grow so
// long that the repair brief carrying it cannot start its builder.
#[test]
fn a_revert_that_stops_on_many_paths_is_said_in_a_line_of_bounded_length() {
    let w = World::new("check-edge-cannot-many");
    let mut m = ByFile::new(&["crate_b/m0.rs"]);
    m.phase = Some(("crate_b", w.common.clone()));
    let files: Vec<String> = (0..40).map(|i| format!("crate_b/m{i}.rs")).collect();
    let made: Vec<(&str, &str)> = files.iter().map(|f| (f.as_str(), "x\n")).collect();
    let c = w.hand_in_files(&made);
    // main's own change to every one of its files, on top of the change: no revert of it can be made
    git(&w.root, &["merge", "-q", "--ff-only", &c]);
    for f in &files {
        std::fs::write(w.root.join(f), "main\n").unwrap();
    }
    git(&w.root, &["commit", "-qam", "main's own"]);
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let said = owed_lines(&w);
    let line = said
        .iter()
        .find(|l| l.contains("whose revert cannot be made"))
        .unwrap();
    assert!(line.contains("(+38 more, every one in "), "{line}");
    assert!(line.len() < 2_000, "{}", line.len());
}

// A spec-only filing put onto `develop` at once, as `make file-staged` puts it: a commit of a task line on `develop`'s tip,
// `develop` moved to it and `staging` taking it by a merge - once, however often the hook runs.
fn filing(w: &World, done: &Cell<bool>) {
    if done.replace(true) {
        return;
    }
    let side = w.root.with_file_name("filer");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &side.to_string_lossy(),
            DEVELOP,
        ],
    );
    karo_gate_core::ci::fixtures::tasks(&side, "specs/open/features/468-x", &["T10 filed"]);
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "468: T10 filed"]);
    let f = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", DEVELOP, &f]);
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(&side, &["merge", "-q", "--no-edit", &f]);
    let m = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &m]);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_spec_only_filing_put_onto_develop_during_a_run_or_a_bisection_is_taken_with_the_snapshot() {
    // a green snapshot, a filing put onto develop while it ran - develop moves to both, staging holding it
    let w = World::new("check-edge-filed");
    let m = ByFile::new(&["bad.txt"]);
    let s = w.hand_in("a2.txt");
    let once = Cell::new(false);
    let filed = |_: &Path, _: &Path| filing(&w, &once);
    assert!(hooked(&w, &m, &nothing, &filed).unwrap());
    let d = w.tip(DEVELOP);
    let holds = |a: &str, b: &str| {
        git(&w.root, &["merge-base", "--is-ancestor", a, b]);
    };
    holds(&s, &d);
    holds(&d, STAGING);
    assert!(git(
        &w.root,
        &[
            "show",
            &format!("{d}:specs/open/features/468-x/tasks/F468.T10.md")
        ]
    )
    .contains("title: filed"));
    let moved = of(&w, "moved");
    assert_eq!(moved[0]["to"], d.as_str(), "{moved:?}");
    // a green prefix of a bisection, a filing put onto develop while it ran: taken with the prefix, the bisection going on
    let w = World::new("check-edge-filed-prefix");
    let first = w.hand_in("a2.txt");
    w.hand_in("bad.txt");
    let once = Cell::new(false);
    let prefix_files = |_: &Path, attempt: &Path| {
        if attempt.to_string_lossy().ends_with("-p1.log") {
            filing(&w, &once);
        }
    };
    hooked(&w, &m, &nothing, &prefix_files).unwrap();
    let d = w.tip(DEVELOP);
    git(&w.root, &["merge-base", "--is-ancestor", &first, &d]);
    git(&w.root, &["merge-base", "--is-ancestor", &d, STAGING]);
    assert!(git(
        &w.root,
        &[
            "show",
            &format!("{d}:specs/open/features/468-x/tasks/F468.T10.md")
        ]
    )
    .contains("title: filed"));
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_spec_only_filing_put_onto_develop_before_the_snapshot_is_taken_with_a_green_prefix_and_the_red_is_ejected(
) {
    // the filing made between two hand-ins, so the chain is the first, staging's merge of the filing, the second - and the first
    // prefix, the first hand-in alone, lacks the filing develop stands at: develop takes it merged with the filing, and the red
    // second is ejected
    let w = World::new("check-edge-filed-before");
    let m = ByFile::new(&["bad.txt"]);
    let first = w.hand_in("a2.txt");
    filing(&w, &Cell::new(false));
    let f = w.tip(DEVELOP);
    let bad = w.hand_in("bad.txt");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let moved = of(&w, "moved");
    assert_eq!(moved[0]["ran"], first.as_str(), "{moved:?}");
    assert_ne!(moved[0]["to"], first.as_str(), "{moved:?}");
    let d = w.tip(DEVELOP);
    for (a, b) in [(first.as_str(), d.as_str()), (&f, &d), (&d, STAGING)] {
        git(&w.root, &["merge-base", "--is-ancestor", a, b]);
    }
    assert!(git(
        &w.root,
        &[
            "show",
            &format!("{d}:specs/open/features/468-x/tasks/F468.T10.md")
        ]
    )
    .contains("title: filed"));
    assert_eq!(of(&w, "eject")[0]["change"], bad.as_str());
}

#[test]
fn a_develop_deleted_during_a_run_or_a_bisection_is_the_step_s_error() {
    // develop gone while a green snapshot ran: read as standing where it stood, the swap's error then names the ref
    let w = World::new("check-edge-develop-gone");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    let drop = |_: &Path, _: &Path| {
        git(&w.root, &["update-ref", "-d", DEVELOP]);
    };
    let e = hooked(&w, &m, &nothing, &drop).unwrap_err();
    assert!(e.contains("update-ref refs/heads/develop"), "{e}");
    // develop gone while a bisection's green prefix ran: the same, as the bisection's error
    let w = World::new("check-edge-develop-gone-prefix");
    w.hand_in("a2.txt");
    w.hand_in("bad.txt");
    let prefix_drops = |_: &Path, attempt: &Path| {
        if attempt.to_string_lossy().ends_with("-p1.log") {
            git(&w.root, &["update-ref", "-d", DEVELOP]);
        }
    };
    let e = hooked(&w, &m, &nothing, &prefix_drops).unwrap_err();
    assert!(e.contains("update-ref refs/heads/develop"), "{e}");
}

// `staging`'s first-parent line runs off `develop` - a clone's commit, then its merge of `staging` (the second parent),
// fast-forwarded onto `staging` - so a green prefix lacks `develop`'s own code and `develop`, unmoved, cannot be moved to it. The
// error says so, and not "moved by another writer", which would name `develop`'s own tip as the intruder.
#[test]
fn a_chain_whose_first_parent_line_lacks_develop_is_said_so_not_as_another_writer() {
    let w = World::new("check-edge-off-line");
    let m = ByFile::new(&["bad.txt"]);
    let dev = w.hand_in("dev.txt");
    git(&w.root, &["update-ref", DEVELOP, &dev]);
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", &format!("{dev}^")]);
    commit(&side, "clone.txt", "c\n");
    git(&side, &["merge", "-q", "--no-edit", &dev]);
    let merged = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &merged]);
    w.hand_in("bad.txt");
    let e = hooked(&w, &m, &nothing, &no_make).unwrap_err();
    assert!(!e.contains("another writer"), "{e}");
    assert!(
        e.contains(&format!("develop {} stands unmoved", &dev[..10])),
        "{e}"
    );
    assert!(
        e.contains("staging's first-parent line does not run through develop"),
        "{e}"
    );
}

// A red no change is named for wakes the session as its bisection starts, not when it ends: a single prefix can run for many
// minutes.
#[test]
fn a_red_naming_no_change_is_owed_at_once_before_its_bisection_runs() {
    let w = World::new("check-edge-unnamed");
    let m = ByFile::new(&["bad.txt"]);
    w.hand_in("a2.txt");
    w.hand_in("bad.txt");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let all = crate::log::read(&w.common).to_vec();
    let at = |f: &dyn Fn(&Value) -> bool| all.iter().position(f);
    let said = at(&|l| l["event"] == "owed" && l["unnamed"] == true);
    let prefix = at(&|l| l["event"] == "run" && !l["prefix"].is_null());
    assert!(said.is_some() && said < prefix, "{said:?} {prefix:?}");
    let line = all[said.unwrap_or_default()]["line"].as_str().unwrap();
    for part in ["check-1", "rust-test", "names no change", "check-1.log"] {
        assert!(line.contains(part), "{part}: {line}");
    }
}

// A green the filings cannot be merged with is kept - the conflict said once, nothing run again while `develop` stands, and
// `develop` moved by the kept run once the conflict is gone.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_snapshot_that_cannot_merge_with_a_filing_is_kept_said_and_promoted_later() {
    const NOTE: &str = "specs/open/features/451-x/note.md";
    let w = World::new("check-edge-kept");
    let m = ByFile::new(&["bad.txt"]);
    let before = w.tip(DEVELOP);
    let green = w.hand_in(NOTE);
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, &before],
    );
    let file = |text: &str| {
        commit(&side, NOTE, text);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", DEVELOP, &sha]);
        sha
    };
    let once = Cell::new(false);
    let files = |_: &Path, _: &Path| {
        if !once.replace(true) {
            file("filed\n");
        }
    };
    assert_eq!(hooked(&w, &m, &nothing, &files), Ok(true));
    let said = owed_lines(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains(NOTE) && said[0].contains("green is kept"));
    // nothing is run or said again while develop stands
    let lines_now = lines(&w.common).len();
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(false));
    assert_eq!(lines(&w.common).len(), lines_now);
    // another filing, still in conflict: said again, naming where develop stands
    let again = file("filed twice\n");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    let said = owed_lines(&w);
    assert!(
        said.len() == 2 && said[1].contains(&again[..10]),
        "{said:?}"
    );
    // the filing brought to the hand-in's words: develop moves on the one run
    file("x\n");
    assert_eq!(hooked(&w, &m, &nothing, &no_make), Ok(true));
    assert_eq!(of(&w, "run").len(), 1);
    assert_eq!(of(&w, "moved")[0]["snapshot"], green.as_str());
    git(&w.root, &["merge-base", "--is-ancestor", &green, DEVELOP]);
}

// A green prefix that does not merge with a filing is written down and the bisection goes on to the red change.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_prefix_that_cannot_merge_with_a_filing_leaves_develop_and_the_bisection_goes_on() {
    const NOTE: &str = "specs/open/features/451-x/note.md";
    let w = World::new("check-edge-kept-prefix");
    let m = ByFile::new(&["bad.txt"]);
    let before = w.tip(DEVELOP);
    // code beside the note in one commit: a filing alone would not be run
    w.hand_in("b.txt");
    let both = format!("{}^{{tree}}", w.hand_in(NOTE));
    let first = git(
        &w.root,
        &["commit-tree", &both, "-p", &before, "-m", "a hand-in"],
    );
    git(&w.root, &["update-ref", STAGING, &first]);
    let bad = w.hand_in("bad.txt");
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, &before],
    );
    commit(&side, NOTE, "filed\n");
    let filed = git(&side, &["rev-parse", "HEAD"]);
    let files = |_: &Path, attempt: &Path| {
        if attempt.to_string_lossy().ends_with("-p1.log") {
            git(&w.root, &["update-ref", DEVELOP, &filed]);
        }
    };
    assert_eq!(hooked(&w, &m, &nothing, &files), Ok(true));
    let kept = of(&w, "kept");
    assert_eq!(kept[0]["prefix"], first.as_str());
    assert!(kept[0]["why"].as_str().unwrap().contains(NOTE), "{kept:?}");
    assert_eq!(of(&w, "eject")[0]["change"], bad.as_str());
    assert_eq!(w.tip(DEVELOP), filed);
}
