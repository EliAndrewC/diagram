// The fast track's grounds - which filings hold files under `specs/` alone, each wait said, nothing said where nothing is new - and the correctness tier's move of
// `develop` over a filing put there while it ran: merged and held by `staging`, a move by code still the caller's error.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::{DEVELOP, STAGING};
use super::super::take_main::TAKE_TRIES;
use super::{carried, filed, must, promote, spec_only, under_staging, Track, Unmoved};
use l7r_gate_land_base::testkit::{held, TASKS};

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
const T10: &str = "specs/open/features/451-x/tasks/F451.T10.md";
const S7: &str = "specs/open/standalone-tasks/S7.md";

// The spec of a new feature the GM approved.
const NEW_SPEC: &str = "# A feature\n\n**Status**: Draft\n**Affects**: tooling\n**Approved**: the GM, 2026-12-25, \"yes, file it now\"\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

// The file of the open task `id`.
fn task(id: &str) -> String {
    format!("---\nid: {id}\ntitle: filed\ntype: Lane\nkind: local/tooling\n---\n\nWhy.\n")
}

// One merge's task ids: the base's, ours, theirs and the ids the merge must hold.
type Shape = (
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

// A repository at `start-base` `develop`, `staging` and `develop` at its HEAD, the tree detached.
pub(super) fn tiers(tag: &str) -> (l7r_os::tempdir::TempDir, std::path::PathBuf) {
    tiers_in(held::repo(tag))
}

// The same in the repository `made`.
fn tiers_in(
    (dir, root): (l7r_os::tempdir::TempDir, std::path::PathBuf),
) -> (l7r_os::tempdir::TempDir, std::path::PathBuf) {
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the switch"]);
    git(&root, &["checkout", "-q", "--detach"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    // the develop branch layout: the repository is the coordinator's tree the registry names
    super::super::tests::layout::coordinator(&root);
    (dir, root)
}

// `files` committed on `at`, the commit's id; the tree left there.
pub(super) fn on(root: &Path, at: &str, files: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

fn line(id: &str) -> String {
    TASKS.replace(
        "- [ ] T9 nine\n",
        &format!("- [ ] T9 nine\n- [ ] {id} filed\n"),
    )
}

fn holds(root: &Path, a: &str, b: &str) -> bool {
    l7r_gate_core::spawn::output(std::process::Command::new("git").arg("-C").arg(root).args([
        "merge-base",
        "--is-ancestor",
        a,
        b,
    ]))
    .unwrap()
    .status
    .success()
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn spec_only_is_the_record_of_the_work_and_nothing_beside_it() {
    for p in [
        "specs/open/features/451-x/tasks.md",
        "specs/open/features/451-x/plan.md",
        "docs/process/audits/x.md",
        ".tooling/logs/review-ledger/2026-11.md",
    ] {
        assert!(spec_only(p), "{p}");
    }
    for p in [
        "rust/lib.rs",
        "scripts/x.sh",
        "Makefile",
        "map-data/x.py",
        "docs/settings/switches.json",
    ] {
        assert!(!spec_only(p), "{p}");
    }
}

// The filing of `files` on `tip`, `staging` moved to it: what the fast track said.
fn track(root: &Path, tip: &str, files: &[(&str, &str)]) -> Track {
    let to = on(root, tip, files);
    git(root, &["update-ref", STAGING, &to]);
    filed(root, tip, &to).unwrap()
}

// Each kind of filing that only adds files, on a `staging` a hand-in of code ahead: `develop` takes those files alone.
// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn a_new_task_a_new_standalone_task_and_a_new_feature_are_each_laid_as_they_stand() {
    let (_d, root) = tiers("fast-track-new-files");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let edited = line("T9b");
    let hand_in = [("rust/x.rs", "fn x() {}\n"), (TASKS_MD, edited.as_str())];
    let tip = on(&root, &start, &hand_in);
    let (ten, seven) = (task("F451.T10"), task("S7"));
    let feature = [
        ("specs/open/features/452-y/spec.md", NEW_SPEC),
        ("specs/open/features/452-y/tasks.md", "# Tasks\n"),
        ("specs/open/features/452-y/draw.sh", "echo\n"),
    ];
    for files in [
        &[(T10, ten.as_str())][..],
        &[(S7, seven.as_str())],
        &feature,
    ] {
        git(&root, &["update-ref", DEVELOP, &start]);
        let said = track(&root, &tip, files);
        assert!(matches!(said, Track::Moved { .. }), "{said:?}");
        let mut want: Vec<String> = files.iter().map(|(p, _)| format!("A\t{p}")).collect();
        want.sort();
        let got = git(&root, &["diff", "--name-status", &start, DEVELOP]);
        assert_eq!(got.lines().collect::<Vec<_>>(), want);
        assert!(holds(&root, DEVELOP, STAGING), "staging holds develop");
        assert!(holds(&root, &tip, STAGING));
    }
}

// A file laid as plain text would lose its executable bit. On the real git: the one in memory holds no mode.
// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once.
#[test]
fn a_new_files_mode_goes_onto_develop_with_it() {
    let (_d, root) = tiers_in(l7r_gate_land_base::testkit::repo("fast-track-mode"));
    let start = git(&root, &["rev-parse", DEVELOP]);
    let tip = on(&root, &start, &[("rust/x.rs", "fn x() {}\n")]);
    put(&root, "specs/open/features/453-z/spec.md", NEW_SPEC);
    l7r_gate_core::write_executable(&root.join("specs/open/features/453-z/run.sh"), "echo\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a feature"]);
    let to = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &to]);
    git(&root, &["update-ref", DEVELOP, &start]);
    let said = filed(&root, &tip, &to).unwrap();
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    let entry = git(
        &root,
        &["ls-tree", DEVELOP, "--", "specs/open/features/453-z/run.sh"],
    );
    assert!(entry.starts_with("100755 "), "{entry}");
}

// What check-3995 held: standing task files edited and nothing else, on a `staging` a hand-in of code ahead. An edit goes at once, also in
// a file that the hand-in edited elsewhere, whose own words stay off `develop`; so do a feature's spec, its request and a file of `specs/`
// that belongs to no feature.
// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn edits_of_standing_files_under_specs_are_laid_at_once_without_what_a_hand_in_wrote() {
    let (_d, root) = tiers("fast-track-edits");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let spec = "specs/open/features/451-x/spec.md";
    let long = format!("{}\nThe first.\n\nThe middle.\n\nThe last.\n", task("S7"));
    let old = on(
        &root,
        &start,
        &[(S7, &long), (spec, "# F\n"), ("specs/task-map.tsv", "a\n")],
    );
    git(&root, &["update-ref", DEVELOP, &old]);
    let handed = long.replace("The last.", "The last, built.");
    let tip = on(&root, &old, &[(S7, &handed), ("rust/x.rs", "fn x() {}\n")]);
    let filed = handed.replace("kind: local/tooling", "kind: docs/tooling");
    let files = [
        (S7, filed.as_str()),
        (spec, "# F\n\nmore\n"),
        ("specs/open/features/451-x/request.md", "words\n"),
        ("specs/task-map.tsv", "a\nb\n"),
    ];
    let said = track(&root, &tip, &files);
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    assert!(said
        .said()
        .contains("files under specs/ alone, so put onto develop at once"));
    let got = git(&root, &["diff", "--name-status", &old, DEVELOP]);
    let mut want = vec![
        format!("M\t{S7}"),
        format!("M\t{spec}"),
        "A\tspecs/open/features/451-x/request.md".to_owned(),
        "M\tspecs/task-map.tsv".to_owned(),
    ];
    want.sort();
    let mut got: Vec<&str> = got.lines().collect();
    got.sort_unstable();
    assert_eq!(got, want);
    let show = |rev: &str| git(&root, &["show", &format!("{rev}:{S7}")]);
    let laid = long.replace("kind: local/tooling", "kind: docs/tooling");
    assert_eq!(
        [show(DEVELOP), show(STAGING)],
        [laid.trim_end(), filed.trim_end()]
    );
    assert!(holds(&root, DEVELOP, STAGING), "staging holds develop");
}

// Each edit that would leave `develop` wrong, and each file that is none of `specs/`, beside a new task that would go alone.
// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_filing_that_is_not_specs_alone_or_does_not_lay_cleanly_waits_whole_and_says_why() {
    let (_d, root) = tiers("fast-track-more");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let nine = "specs/open/standalone-tasks/S9.md";
    let six = "specs/open/standalone-tasks/S6.md";
    let texts = [task("S9"), task("F451.T10"), task("S6")];
    let [nine_text, ten, six_text] = texts.each_ref().map(String::as_str);
    let d = on(&root, &start, &[(nine, nine_text)]);
    git(&root, &["update-ref", DEVELOP, &d]);
    // `staging` ahead: a task of its own, another's title changed, a list with a line more
    let ahead = nine_text.replace("title: filed", "title: handed in");
    let list = line("T11");
    let tip = on(
        &root,
        &d,
        &[(six, six_text), (nine, &ahead), (TASKS_MD, &list)],
    );
    let done =
        l7r_records::features::task_file::with_field(&ahead, "verify", "DONE. built").unwrap();
    let retitled = ahead.replace("title: handed in", "title: filed again");
    let ledger = ".tooling/logs/review-ledger/2026-12.md";
    let carries = |p: &str| format!("it carries {p}, and only files under specs/");
    let cases = [
        (ledger, "| a row |\n", carries(ledger)),
        ("rust/x.rs", "fn x() {}\n", carries("rust/x.rs")),
        (
            "specs/closed/standalone-tasks/S5.md",
            "x\n",
            "it adds S5 closed already".to_owned(),
        ),
        (six, "x\n", format!("it edits {six}, which develop lacks")),
        (nine, done.as_str(), "it finishes S9".to_owned()),
        (
            nine,
            retitled.as_str(),
            format!("its edits do not merge with develop's copies cleanly: {nine}"),
        ),
        (
            TASKS_MD,
            "# Tasks\n",
            format!("it edits {TASKS_MD}, a list develop holds with other text"),
        ),
    ];
    for (path, text, want) in cases {
        let said = track(&root, &tip, &[(T10, ten), (path, text)]).said();
        let whole = format!("not put onto develop at once: {want}");
        assert!(said.contains(&whole), "{path}: {said}");
        assert_eq!(git(&root, &["rev-parse", DEVELOP]), d);
    }
    // a file taken away, its feature standing
    git(&root, &["checkout", "-q", "--detach", &tip]);
    git(&root, &["rm", "-q", nine]);
    git(&root, &["commit", "-qm", "S9 gone"]);
    let to = git(&root, &["rev-parse", "HEAD"]);
    let said = filed(&root, &tip, &to).unwrap().said();
    let away = format!("at once: it takes away {nine}");
    assert!(said.contains(&away), "{said}");
}

// A list both branches hold alike: a box added goes, a box ticked waits for what its check reads.
// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_box_added_to_a_list_goes_at_once_and_a_tick_waits() {
    let (_d, root) = tiers("fast-track-list");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let said = track(&root, &start, &[(TASKS_MD, &ticked)]).said();
    let ticks = "it ticks 451 T9";
    assert!(said.contains(ticks), "{said}");
    let said = track(&root, &start, &[(TASKS_MD, &line("T11"))]);
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn each_ground_of_a_wait_is_said_and_nothing_new_is_silent() {
    let (_d, root) = tiers("fast-track-grounds");
    let start = git(&root, &["rev-parse", STAGING]);
    let waits = |tip: &str, files: &[(&str, &str)], want: &str| {
        let said = track(&root, tip, files).said();
        assert!(said.contains(want), "{want}: {said}");
    };
    // nothing new for develop: silent
    assert_eq!(filed(&root, &start, &start).unwrap(), Track::Silent);
    assert_eq!(Track::Silent.said(), "");
    let texts = [task("F451.T10"), task("S7"), task("F452.T1")];
    let [ten, seven, other] = texts.each_ref().map(String::as_str);
    // a develop moved by hand, which staging does not hold
    let aside = on(
        &root,
        &start,
        &[("specs/open/features/451-x/other.md", "x\n")],
    );
    git(&root, &["update-ref", DEVELOP, &aside]);
    waits(&start, &[(T10, ten)], "does not hold develop");
    git(&root, &["update-ref", DEVELOP, &start]);
    // a task of a feature whose own filing waits on staging
    let tip = on(
        &root,
        &start,
        &[("specs/open/features/452-y/spec.md", "# Feature 452\n")],
    );
    let new = "specs/open/features/452-y/tasks/F452.T1.md";
    waits(
        &tip,
        &[(new, other)],
        &format!("develop holds no specs/open/features/452-y for {new}"),
    );
    // a standalone task beside a feature new on staging goes
    let laid = on(
        &root,
        &start,
        &[("specs/open/features/452-y/spec.md", "# F\n")],
    );
    let said = track(&root, &laid, &[(S7, seven)]);
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    // a path staging took away, which develop still holds
    let d = git(&root, &["rev-parse", DEVELOP]);
    git(&root, &["checkout", "-q", "--detach", &d]);
    git(&root, &["rm", "-q", S7]);
    git(&root, &["commit", "-qm", "S7 gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    waits(
        &gone,
        &[(S7, seven)],
        &format!("develop holds {S7} already"),
    );
    // a task finished as it is filed
    let done = l7r_records::features::task_file::with_field(ten, "verify", "DONE. built").unwrap();
    waits(&d, &[(T10, &done)], "it finishes F451.T10");
    // an id develop has on a finished line
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let listed = on(&root, &d, &[(TASKS_MD, &ticked)]);
    git(&root, &["update-ref", DEVELOP, &listed]);
    let nine = task("F451.T9");
    let path = "specs/open/features/451-x/tasks/F451.T9.md";
    waits(&listed, &[(path, &nine)], "a second task line on develop: ");
    // with no develop, and at start-base origin: silent
    let to = on(&root, &d, &[(T10, ten)]);
    git(&root, &["update-ref", "-d", DEVELOP]);
    assert_eq!(filed(&root, &d, &to).unwrap(), Track::Silent);
    git(&root, &["update-ref", DEVELOP, &d]);
    let origin = "{\"hand-in-base\": {\"state\": \"staged\"}}\n";
    put(&root, "docs/settings/switches.json", origin);
    assert_eq!(filed(&root, &d, &to).unwrap(), Track::Silent);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn the_tier_s_move_takes_a_spec_only_filing_develop_took_meanwhile_and_a_move_by_code_is_the_caller_s(
) {
    let (_d, root) = tiers("fast-track-promote");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // the tier froze S, a hand-in on staging, over develop d
    let s = on(&root, &d, &[("rust/x.rs", "fn x() {}\n")]);
    git(&root, &["update-ref", STAGING, &s]);
    // nothing moved develop: develop goes to S
    assert_eq!(promote(&root, &s, &d, &d).unwrap(), Ok(s.clone()));
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), s);
    // a filing put a line onto develop while the next snapshot ran
    let s2 = on(&root, &s, &[("rust/y.rs", "fn y() {}\n")]);
    git(&root, &["update-ref", STAGING, &s2]);
    let f = on(&root, &s, &[(TASKS_MD, &line("T10"))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &s2, &s, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    assert!(holds(&root, &s2, &to) && holds(&root, &f, &to));
    assert!(holds(&root, &to, STAGING), "staging holds develop");
    assert!(git(&root, &["show", &format!("{to}:{TASKS_MD}")]).contains("T10 filed"));
    // develop moved by code: the caller's error, naming where it stands
    let c = on(&root, &to, &[("rust/z.rs", "fn z() {}\n")]);
    git(&root, &["update-ref", DEVELOP, &c]);
    let s3 = on(&root, &to, &[("rust/w.rs", "fn w() {}\n")]);
    assert_eq!(
        promote(&root, &s3, &to, &c).unwrap(),
        Err(Unmoved::Moved(c))
    );
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_prefix_lacking_a_filing_develop_took_before_the_snapshot_is_merged_with_it() {
    // develop d0 took filing f before the snapshot, so base == now == f, and the prefix H1 (over d0) lacks it
    let (_d, root) = tiers("fast-track-promote-before");
    let d0 = git(&root, &["rev-parse", DEVELOP]);
    let h1 = on(&root, &d0, &[("rust/x.rs", "fn x() {}\n")]);
    git(&root, &["update-ref", STAGING, &h1]);
    let f = on(&root, &d0, &[(TASKS_MD, &line("T10"))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &h1, &f, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    assert!(holds(&root, &h1, &to) && holds(&root, &f, &to));
    assert!(holds(&root, &to, STAGING), "staging holds develop");
    // the next prefix over H1, develop at that merge: a criss-cross whose merge adds the filing alone, so taken too
    let h2 = on(&root, &h1, &[("rust/y.rs", "fn y() {}\n")]);
    let to2 = promote(&root, &h2, &h1, &to).unwrap().unwrap();
    assert!(holds(&root, &h2, &to2) && holds(&root, &to, &to2));
    // develop unmoved and held by the prefix: develop goes to it as it stands
    let h3 = on(&root, &to2, &[("rust/z.rs", "fn z() {}\n")]);
    assert_eq!(promote(&root, &h3, &to2, &to2).unwrap(), Ok(h3.clone()));
    // develop put aside, off the base: the caller's error
    let aside = on(&root, &d0, &[("specs/open/features/451-x/aside.md", "a\n")]);
    git(&root, &["update-ref", DEVELOP, &aside]);
    let h4 = on(&root, &h3, &[("rust/w.rs", "fn w() {}\n")]);
    assert_eq!(
        promote(&root, &h4, &h3, &aside).unwrap(),
        Err(Unmoved::Moved(aside))
    );
    // develop unmoved at code the prefix lacks: what the merge would add is not spec-only, the caller's error
    let code = on(&root, &d0, &[("rust/v.rs", "fn v() {}\n")]);
    git(&root, &["update-ref", DEVELOP, &code]);
    let h5 = on(&root, &d0, &[("rust/u.rs", "fn u() {}\n")]);
    assert_eq!(
        promote(&root, &h5, &code, &code).unwrap(),
        Err(Unmoved::Moved(code))
    );
}

#[test]
fn a_git_call_that_fails_is_said_and_a_commit_staging_holds_is_taken_as_it_stands() {
    let (_d, root) = tiers("fast-track-helpers");
    let failed = must(&root, &["rev-parse", "--verify", "no-such"]).unwrap_err();
    let said = failed.starts_with("git rev-parse --verify no-such failed: ");
    assert!(said, "{failed}");
    let tip = git(&root, &["rev-parse", STAGING]);
    assert_eq!(under_staging(&root, &tip, &[]).unwrap(), Ok(tip.clone()));
    assert_eq!(git(&root, &["rev-parse", STAGING]), tip);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break, FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once.
#[test]
fn a_filing_whose_swap_is_lost_is_laid_on_the_tip_that_stands_and_waits_where_every_one_is() {
    let (_d, root) = tiers("fast-track-staging");
    let tip = git(&root, &["rev-parse", STAGING]);
    let ten = task("F451.T10");
    let to = on(&root, &tip, &[(T10, &ten)]);
    // staging moved by a hand-in that wrote the same file otherwise: develop's commit does not merge under it
    let x = on(&root, &tip, &[(T10, "handed in\n")]);
    git(&root, &["update-ref", STAGING, &x]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(said.contains(" does not merge with "), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tip);
    // every swap of staging lost to another writer: given up after its tries
    git(&root, &["update-ref", STAGING, &tip]);
    let y = on(&root, &tip, &[("rust/y.rs", "fn y() {}\n")]);
    held::rival(STAGING, [&tip, &y], usize::MAX);
    let said = filed(&root, &tip, &to).unwrap().said();
    held::answered();
    let lost = |of: &str| format!("the swap of {of} was lost {} times running", TAKE_TRIES + 1);
    assert!(said.contains(&lost(STAGING)), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tip);
    // another filing, S7, which staging holds, wins the swap of develop: this one is laid on it
    let seven = on(&root, &tip, &[(S7, &task("S7"))]);
    let both = on(&root, &seven, &[(T10, &ten)]);
    git(&root, &["update-ref", STAGING, &both]);
    held::rival(DEVELOP, [&tip, &seven], 1);
    let track = filed(&root, &tip, &to).unwrap();
    held::answered();
    let on_it = matches!(&track, Track::Moved { from, .. } if *from == seven);
    assert!(on_it, "{track:?}");
    let added = git(&root, &["diff", "--name-only", &tip, DEVELOP]);
    assert_eq!(added, format!("{T10}\n{S7}"));
    assert!(holds(&root, DEVELOP, STAGING), "staging holds develop");
    // every swap of develop lost: the filing waits
    git(&root, &["update-ref", DEVELOP, &tip]);
    git(&root, &["update-ref", STAGING, &both]);
    held::rival(DEVELOP, [&tip, &seven], usize::MAX);
    let said = filed(&root, &tip, &to).unwrap().said();
    held::answered();
    assert!(said.contains(&lost(DEVELOP)), "{said}");
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_move_over_a_filing_it_cannot_merge_or_whose_swaps_are_lost_is_the_caller_s_error() {
    let (_d, root) = tiers("fast-track-promote-edges");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // each conflict said with its path and where develop stands
    let conflicts = |green: &str, now: &str, path: &str| {
        let got = promote(&root, green, &d, now).unwrap();
        let named = matches!(&got, Err(Unmoved::Conflict { stands, why }) if stands == now && why.contains(path));
        assert!(named, "{got:?}");
    };
    // the snapshot and the filing wrote the same line: no merge
    let green = on(&root, &d, &[("specs/open/features/451-x/a.md", "green\n")]);
    let now = on(&root, &d, &[("specs/open/features/451-x/a.md", "filed\n")]);
    git(&root, &["update-ref", DEVELOP, &now]);
    conflicts(&green, &now, "specs/open/features/451-x/a.md");
    // the merge made, but staging will not take it
    let green = on(&root, &d, &[("rust/g.rs", "fn g() {}\n")]);
    let now = on(&root, &d, &[("specs/open/features/451-x/b.md", "filed\n")]);
    let staged = on(
        &root,
        &d,
        &[("specs/open/features/451-x/b.md", "handed in\n")],
    );
    git(&root, &["update-ref", DEVELOP, &now]);
    git(&root, &["update-ref", STAGING, &staged]);
    conflicts(&green, &now, "specs/open/features/451-x/b.md");
    // every swap of develop lost to another spec-only filing: given up after its tries, naming where develop stands
    git(&root, &["update-ref", STAGING, &d]);
    let filed_p = on(&root, &d, &[("specs/open/features/451-x/p.md", "p\n")]);
    let filed_q = on(&root, &d, &[("specs/open/features/451-x/q.md", "q\n")]);
    git(&root, &["update-ref", DEVELOP, &filed_p]);
    held::rival(DEVELOP, [&filed_p, &filed_q], usize::MAX);
    let promoted = promote(&root, &green, &d, &filed_p).unwrap();
    held::answered();
    let stands = git(&root, &["rev-parse", DEVELOP]);
    assert_eq!(promoted, Err(Unmoved::Moved(stands)));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
// A snapshot and a filing that each add an entry to the task map merge, with no driver set in the repository; two that change one entry do not.
#[test]
fn a_promotion_merges_a_map_both_sides_added_to_and_stops_on_one_entry_both_changed() {
    let (_d, root) = tiers("fast-track-keyed");
    let map = "specs/task-map.tsv";
    let d = git(&root, &["rev-parse", DEVELOP]);
    let d = on(&root, &d, &[(map, "T1\tfix\n")]);
    let green = on(&root, &d, &[(map, "T1\tfix\nT2\tfix\n")]);
    let now = on(&root, &d, &[(map, "T1\tfix\nT3\tfix\n")]);
    git(&root, &["update-ref", DEVELOP, &now]);
    git(&root, &["update-ref", STAGING, &d]);
    promote(&root, &green, &d, &now).unwrap().unwrap();
    let held = git(&root, &["show", &format!("{DEVELOP}:{map}")]);
    let mut entries: Vec<&str> = held.lines().collect();
    entries.sort_unstable();
    assert_eq!(entries, ["T1\tfix", "T2\tfix", "T3\tfix"]);
    let green = on(&root, &d, &[(map, "T1\tbuild\n")]);
    let now = on(&root, &d, &[(map, "T1\tmeasure\n")]);
    git(&root, &["update-ref", DEVELOP, &now]);
    let got = promote(&root, &green, &d, &now).unwrap();
    let why = "specs/task-map.tsv (both sides changed a record differently: T1)";
    let named = matches!(&got, Err(Unmoved::Conflict { why: said, .. }) if said.contains(why));
    assert!(named, "{got:?}");
}

// The direct route's tick made on develop's tip goes onto develop under staging. One carrying more than the record, one staging will
// not take and a swap of develop lost are each said, develop left where it stood.
#[test]
fn a_tick_made_on_develop_goes_onto_it_under_staging_and_each_refusal_is_said() {
    let (_d, root) = tiers("fast-track-carried");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // staging a hand-in ahead of develop: it takes the tick by a merge
    let s = on(&root, &d, &[("rust/s.rs", "fn s() {}\n")]);
    git(&root, &["update-ref", STAGING, &s]);
    let code = on(&root, &d, &[("rust/t.rs", "fn t() {}\n")]);
    let said = carried(&root, &d, &code).unwrap_err();
    let code_said = said.ends_with(" carries rust/t.rs, not spec-only");
    assert!(code_said, "{said}");
    let tick = on(&root, &d, &[(TASKS_MD, &line("T10"))]);
    // staging wrote the same line of a file no rule merges otherwise: no merge, develop unmoved
    let clash = on(&root, &d, &[("specs/open/features/451-x/a.md", "ticked\n")]);
    let x = on(
        &root,
        &s,
        &[("specs/open/features/451-x/a.md", "handed in\n")],
    );
    git(&root, &["update-ref", STAGING, &x]);
    let said = carried(&root, &d, &clash).unwrap_err();
    let named = said.ends_with(" cleanly: specs/open/features/451-x/a.md (no rule merges it)");
    assert!(named && said.contains(" does not merge with "), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), d);
    // develop moved by another writer as its swap is made
    git(&root, &["update-ref", STAGING, &s]);
    let z = on(&root, &d, &[("specs/open/features/451-x/z.md", "z\n")]);
    held::rival(DEVELOP, [&d, &z], 1);
    let said = carried(&root, &d, &tick).unwrap_err();
    held::answered();
    assert_eq!(
        said,
        format!("develop was moved meanwhile (to {})", &z[..10])
    );
    // the tick goes: develop on it, staging holding it beside its hand-in
    git(&root, &["update-ref", DEVELOP, &d]);
    carried(&root, &d, &tick).unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tick);
    let staging = git(&root, &["rev-parse", STAGING]);
    assert!(holds(&root, &tick, &staging) && holds(&root, &s, &staging));
}

// The tick made on `develop`'s tip archived its tasks' boxes and plan sections, while `staging` filed a task after the last of them: a
// text conflict in tasks.md and plan.md each, at which a plain git merge would leave the promoted tasks unticked. The carry's own rules
// merge the two files under `staging`: tasks.md by the union, plan.md by section, the tick standing as the clone whose archive markers
// it writes.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_tick_staging_filed_beside_goes_under_staging_by_the_spec_files_rules() {
    let (_d, root) = tiers("fast-track-tick-beside");
    let plan_md = "specs/open/features/451-x/plan.md";
    let box_of = |id: &str| format!("- [ ] {id} filed\n      research: rendering\n");
    let section = |id: &str| format!("### {id} (why)\n\n- **Approach**: {id}'s words.\n\n");
    let marker =
        "<!-- plan-archive: T8 to T8 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->\n";
    let start = git(&root, &["rev-parse", DEVELOP]);
    let d = on(
        &root,
        &start,
        &[
            (
                TASKS_MD,
                &format!("# Tasks\n\n{}{}", box_of("T7"), box_of("T8")),
            ),
            (
                plan_md,
                &format!("# Plan\n\n{}{}", section("T7"), section("T8")),
            ),
        ],
    );
    git(&root, &["update-ref", DEVELOP, &d]);
    // staging: T9 filed after T8, its box and its stub
    let s = on(
        &root,
        &d,
        &[
            (
                TASKS_MD,
                &format!(
                    "# Tasks\n\n{}{}{}",
                    box_of("T7"),
                    box_of("T8"),
                    box_of("T9")
                ),
            ),
            (
                plan_md,
                &format!(
                    "# Plan\n\n{}{}{}",
                    section("T7"),
                    section("T8"),
                    section("T9")
                ),
            ),
        ],
    );
    git(&root, &["update-ref", STAGING, &s]);
    // the tick on develop's tip: T8's box and section archived
    let tick = on(
        &root,
        &d,
        &[
            (TASKS_MD, &format!("# Tasks\n\n{}", box_of("T7"))),
            (plan_md, &format!("# Plan\n\n{}{marker}", section("T7"))),
        ],
    );
    carried(&root, &d, &tick).unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tick);
    let staging = git(&root, &["rev-parse", STAGING]);
    assert!(holds(&root, &tick, &staging) && holds(&root, &s, &staging));
    let tasks = git(&root, &["show", &format!("{STAGING}:{TASKS_MD}")]);
    assert_eq!(
        tasks,
        format!("# Tasks\n\n{}{}", box_of("T7"), box_of("T9")).trim_end()
    );
    let plan = git(&root, &["show", &format!("{STAGING}:{plan_md}")]);
    let archived = !plan.contains("### T8") && plan.contains(marker.trim_end());
    let kept = plan.contains("### T9 (why)") && plan.contains("### T7 (why)");
    assert!(archived && kept, "{plan}");
}

// What the spec files' rules leave is said with its path - a tasks.md one side deleted, two edits of one box (the union's own stop) -
// and a merge git cannot run names the git call that failed.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_spec_file_conflict_no_rule_settles_is_said_with_its_path() {
    let (_d, root) = tiers("fast-track-spec-files");
    let d = git(&root, &["rev-parse", DEVELOP]);
    let base = on(&root, &d, &[(TASKS_MD, &line("T10"))]);
    // two edits of T10's box
    let ours = on(
        &root,
        &base,
        &[(
            TASKS_MD,
            &line("T10").replace("T10 filed", "T10 filed, mine"),
        )],
    );
    let theirs = on(
        &root,
        &base,
        &[(
            TASKS_MD,
            &line("T10").replace("T10 filed", "T10 filed, theirs"),
        )],
    );
    let why = super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap_err();
    assert!(why.starts_with("specs/open/features/451-x/tasks.md ("),);
    // the tasks.md deleted on one side
    git(&root, &["checkout", "-q", "--detach", &base]);
    git(&root, &["rm", "-q", TASKS_MD]);
    git(&root, &["commit", "-qm", "gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    let why = super::spec_files::merged(&root, &gone, &theirs)
        .unwrap()
        .unwrap_err();
    assert_eq!(why, "specs/open/features/451-x/tasks.md (a side lacks it)");
    // no such commit: the scratch index cannot read what git wrote
    let why = super::spec_files::merged(&root, "no-such", &theirs)
        .unwrap()
        .unwrap_err();
    assert!(why.starts_with("git read-tree "), "{why}");
}

// Two-line task blocks under a fixed head, the closing line after them, as a feature's tasks.md has them.
fn blocks(ids: &[&str]) -> String {
    let each = ids.iter().fold(String::new(), |mut out, id| {
        let _ = write!(out, "- [ ] {id} filed\n      research: rendering\n");
        out
    });
    format!("# Tasks\n\n## Dependencies\n\n{each}")
}

// The correctness tier's merge of a snapshot with a filing laid onto develop goes under `staging` once. `staging` holds both the
// snapshot and develop's tip, so the tip's own tree stands, and a later hand-in's replacement of a block beside the filing's is kept.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_merge_with_a_filing_goes_under_staging_without_laying_its_block_twice() {
    let (_d, root) = tiers("fast-track-promote-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let dev = on(&root, &start, &[(TASKS_MD, &blocks(&["T7", "T8"]))]);
    git(&root, &["update-ref", DEVELOP, &dev]);
    // the snapshot frozen at a hand-in that replaced T8 by T9, then T10 on staging and on develop, staging holding both
    let snap = on(
        &root,
        &dev,
        &[
            ("rust/x.rs", "fn x() {}\n"),
            (TASKS_MD, &blocks(&["T7", "T9"])),
        ],
    );
    let to = on(&root, &snap, &[(TASKS_MD, &blocks(&["T7", "T9", "T10"]))]);
    let f = on(&root, &dev, &[(TASKS_MD, &blocks(&["T7", "T8", "T10"]))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    git(&root, &["update-ref", STAGING, &to]);
    under_staging(&root, &f, &[&to]).unwrap().unwrap();
    // a later hand-in on staging replaced T9 by T11 beside the filed block
    let tip = git(&root, &["rev-parse", STAGING]);
    let later = blocks(&["T7", "T11", "T10"]);
    let s2 = on(
        &root,
        &tip,
        &[("rust/y.rs", "fn y() {}\n"), (TASKS_MD, &later)],
    );
    git(&root, &["update-ref", STAGING, &s2]);
    let moved = promote(&root, &snap, &dev, &f).unwrap().unwrap();
    let develop = git(&root, &["show", &format!("{moved}:{TASKS_MD}")]);
    assert_eq!(develop, blocks(&["T7", "T9", "T10"]).trim_end());
    let staging = git(&root, &["show", &format!("{STAGING}:{TASKS_MD}")]);
    assert_eq!(staging, later.trim_end());
    assert!(holds(&root, &moved, STAGING), "staging holds develop");
}

// A block both sides hold and the base lacks, one side having archived the box before it, is put under `staging` as commits. git's
// merge-tree can lay the block twice with no conflict in the tasks.md, and then `tasks_union` never runs. Would catch the doubled
// block going under `staging` as it stood.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_block_both_sides_hold_goes_under_staging_once_when_git_merges_it_cleanly() {
    let (_d, root) = tiers("fast-track-clean-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let shapes: [Shape; 6] = [
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T10"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10", "T11"],
            &["T7", "T10"],
            &["T7", "T10", "T11"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T10", "T7"],
            &["T10", "T7"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T9", "T10"],
            &["T6", "T8", "T10"],
            &["T6", "T8", "T9", "T10"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T10"],
            &["T8", "T10"],
            &["T8", "T10"],
        ),
    ];
    let (mut clean, mut got_all, mut want_all) = (0, Vec::new(), Vec::new());
    for (base, ours, theirs, want) in shapes {
        let b = on(&root, &start, &[(TASKS_MD, &blocks(base))]);
        let o = on(&root, &b, &[(TASKS_MD, &blocks(ours))]);
        let t = on(&root, &b, &[(TASKS_MD, &blocks(theirs))]);
        let rc = super::super::unfinished::git(&root, &["merge-tree", "--write-tree", &o, &t]);
        clean += usize::from(rc.unwrap().0 == 0);
        let of = super::spec_files::merged(&root, &o, &t).unwrap().unwrap();
        let got = git(&root, &["show", &format!("{of}:{TASKS_MD}")]);
        got_all.push(format!("{ours:?} with {theirs:?}: {got}"));
        let want = blocks(want);
        want_all.push(format!("{ours:?} with {theirs:?}: {}", want.trim_end()));
    }
    assert!(clean > 0, "no shape merged cleanly");
    assert_eq!(got_all, want_all);
    // the two copies different (one side restated its copy): a choice between the sides, said with the path
    let b = on(&root, &start, &[(TASKS_MD, &blocks(&["T7", "T8"]))]);
    let o = on(&root, &b, &[(TASKS_MD, &blocks(&["T7", "T8", "T10"]))]);
    let restated = blocks(&["T7", "T10"]).replace("T10 filed", "T10 filed, restated");
    let t = on(&root, &b, &[(TASKS_MD, &restated)]);
    let why = super::spec_files::merged(&root, &o, &t)
        .unwrap()
        .unwrap_err();
    let stop = "specs/open/features/451-x/tasks.md (the merge laid task";
    assert!(why.starts_with(stop), "{why}");
}

// Two shapes of a block both sides hold, on which git conflicts, through the correctness tier's move of `develop` over a filing it took
// meanwhile: merged by `tasks_union`, not returned as the caller's error.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_move_over_a_filing_that_conflicts_in_a_tasks_md_merges_it_by_the_union() {
    let (_d, root) = tiers("fast-track-promote-ruled");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let shapes: [Shape; 2] = [
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T10", "T7"],
            &["T10", "T7"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T9", "T10"],
            &["T6", "T8", "T10"],
            &["T6", "T8", "T9", "T10"],
        ),
    ];
    let (mut got_all, mut want_all) = (Vec::new(), Vec::new());
    for (base, ours, theirs, want) in shapes {
        let b = on(&root, &start, &[(TASKS_MD, &blocks(base))]);
        let green = on(
            &root,
            &b,
            &[("rust/g.rs", "fn g() {}\n"), (TASKS_MD, &blocks(ours))],
        );
        let now = on(&root, &b, &[(TASKS_MD, &blocks(theirs))]);
        git(&root, &["update-ref", DEVELOP, &now]);
        git(&root, &["update-ref", STAGING, &green]);
        let merge = ["merge-tree", "--write-tree", &green, &now];
        let rc = super::super::unfinished::git(&root, &merge).unwrap().0;
        assert_eq!(rc, 1, "git conflicts");
        // not the caller's error: only a filing moved develop
        let promoted = promote(&root, &green, &b, &now).unwrap();
        assert!(promoted.is_ok(), "{promoted:?}");
        let to = promoted.unwrap_or_default();
        assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
        assert!(holds(&root, &to, STAGING));
        let got = git(&root, &["show", &format!("{to}:{TASKS_MD}")]);
        got_all.push(format!("{ours:?} with {theirs:?}: {got}"));
        let want = blocks(want);
        want_all.push(format!("{ours:?} with {theirs:?}: {}", want.trim_end()));
    }
    assert_eq!(got_all, want_all);
}

// The archive index and note under `staging`.
mod archive;
mod archived_box;
mod archived_section;
// A criss-cross's plan read against its real bases.
mod crossed;
mod done_files;
mod moves;
mod refs;
// A box develop rolled into a part.
