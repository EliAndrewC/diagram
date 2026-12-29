// A feature that a filing closes or reopens goes onto `develop` at once, its folder whole with what `staging` held of it beyond `develop`.
// Would catch a close held back by a file that `develop` lacks or holds in an older state, a hand-in's words laid without its code, and
// one close that waits holding back the others or the rest of the filing.

use std::cell::Cell;
use std::ffi::OsStr;
use std::path::Path;
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::{held, TASKS};

use super::super::super::branches::{DEVELOP, STAGING};
use super::super::handed_in;
use super::{filed, promote, task, tiers_in, Track};

const X: &str = "451-x";
const S7: &str = "specs/open/standalone-tasks/S7.md";

fn open(name: &str) -> String {
    format!("specs/open/features/{name}")
}

fn closed(name: &str) -> String {
    format!("specs/closed/features/{name}")
}

// A repository, both branches at one commit: 451 with one open task, and 460 and 461, closed by their Status in the
// filing of a test.
fn laid(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = held::repo(tag);
    for name in ["460-a", "461-b"] {
        put(
            &root,
            &format!("{}/spec.md", open(name)),
            "# Feature\n\n**Status**: Draft\n",
        );
        put(&root, &format!("{}/notes.md", open(name)), "one\n");
    }
    tiers_in((dir, root))
}

// `files` written, `moves` made as `[from, into]`, all of it one commit named `subject` on `at`, and `staging` moved there.
fn commit(
    root: &Path,
    at: &str,
    subject: &str,
    files: &[(&str, &str)],
    moves: &[[&str; 2]],
) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (path, text) in files {
        put(root, path, text);
    }
    git(root, &["add", "-A"]);
    for [from, into] in moves {
        let parent = Path::new(into).parent().unwrap();
        std::fs::create_dir_all(root.join(parent)).unwrap();
        git(root, &["mv", from, into]);
    }
    git(root, &["commit", "-qm", subject]);
    git(root, &["update-ref", STAGING, "HEAD"]);
    git(root, &["rev-parse", "HEAD"])
}

// The files `rev` holds under `dir`.
fn under(root: &Path, rev: &str, dir: &str) -> String {
    git(root, &["ls-tree", "-r", rev, "--", &format!("{dir}/")])
}

// Asserts that `develop` has the feature `name` in `into` alone, each file as `staging` has it.
fn stands(root: &Path, name: &str, [from, into]: [&str; 2]) {
    assert_eq!(under(root, DEVELOP, from), "", "{name}");
    let there = under(root, DEVELOP, into);
    assert!(!there.is_empty(), "{name}");
    assert_eq!(there, under(root, STAGING, into), "{name}");
}

// [`filed`], and how many times it laid the filing on `develop` to judge it.
fn filed_in(root: &Path, tip: &str, to: &str) -> (Track, usize) {
    let lays = Rc::new(Cell::new(0));
    let before = karo_os::spawn::answering(None);
    let (count, held) = (Rc::clone(&lays), before.clone());
    karo_os::spawn::answering(Some(Rc::new(move |cmd, input| {
        let laid = |a: &OsStr| a.to_string_lossy().contains(" laid onto develop ");
        count.set(count.get() + usize::from(cmd.get_args().any(laid)));
        held.as_ref().and_then(|h| h(cmd, input))
    })));
    let said = filed(root, tip, to).unwrap();
    karo_os::spawn::answering(before);
    (said, lays.get())
}

// A close over a file `develop` lacks, one it holds in an older state and a row of the ledger beside them; then the feature opened again.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_close_goes_at_once_with_the_earlier_commits_of_its_folder_and_so_does_a_reopening() {
    let (_d, root) = laid("fast-track-close");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let (home, shut) = (open("460-a"), closed("460-a"));
    let (new, old) = (format!("{home}/report.md"), format!("{home}/notes.md"));
    let ledger = ".tooling/logs/review-ledger/2026-12.md";
    let one = commit(
        &root,
        &start,
        "a report",
        &[(&new, "# Report\n"), (ledger, "| a row |\n")],
        &[],
    );
    let two = commit(&root, &one, "a note", &[(&old, "two\n")], &[]);
    // a hand-in of another feature's, whose code and words stay where they are
    let theirs = format!("{}/plan.md", open(X));
    let tip = commit(
        &root,
        &two,
        "a hand-in",
        &[("rust/x.rs", "fn x() {}\n"), (&theirs, "# Plan\n\nx\n")],
        &[],
    );
    let to = commit(&root, &tip, "460 closed", &[], &[[&home, &shut]]);
    let said = filed(&root, &tip, &to).unwrap();
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.is_empty()),
        "{said:?}"
    );
    stands(&root, "460-a", [&home, &shut]);
    let changed = git(
        &root,
        &["diff", "--no-renames", "--name-only", &start, DEVELOP],
    );
    assert!(
        changed.lines().all(|p| p.contains("/features/460-a/")),
        "{changed}"
    );
    // `staging` holds `develop`, and lost nothing by taking it
    assert_eq!(git(&root, &["diff", "--name-only", &to, STAGING]), "");
    let tip = git(&root, &["rev-parse", STAGING]);
    let to = commit(&root, &tip, "460 open again", &[], &[[&shut, &home]]);
    let said = filed(&root, &tip, &to).unwrap();
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    stands(&root, "460-a", [&shut, &home]);
}

// Two closes and a new task in one filing, a hand-in's code in the commit that last wrote one of the two.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_close_whose_folder_a_commit_with_code_changed_waits_alone_and_the_commit_is_named() {
    let (_d, root) = laid("fast-track-close-code");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let [a, b] = ["460-a", "461-b"].map(|n| [open(n), closed(n)]);
    let note = format!("{}/notes.md", a[0]);
    let hand_in = commit(
        &root,
        &start,
        "460 T1: built",
        &[("rust/x.rs", "fn x() {}\n"), (&note, "two\n")],
        &[],
    );
    let tip = commit(&root, &hand_in, "a note", &[(&note, "three\n")], &[]);
    let seven = task("S7");
    let both = [
        [a[0].as_str(), a[1].as_str()],
        [b[0].as_str(), b[1].as_str()],
    ];
    let to = commit(&root, &tip, "closed", &[(S7, &seven)], &both);
    let said = filed(&root, &tip, &to).unwrap();
    let why = format!(
        "file-staged: not put onto develop with them: the move of {} to {}: {} (460 T1: built) changed it together with rust/x.rs, and develop lacks that commit - it waits",
        a[0], a[1], &hand_in[..10]
    );
    assert!(said.said().contains(&why), "{}", said.said());
    stands(&root, "461-b", both[1]);
    assert!(!under(&root, DEVELOP, "specs/open/standalone-tasks").is_empty());
    assert_eq!(under(&root, DEVELOP, &a[0]), under(&root, &start, &a[0]));
    assert_eq!(under(&root, DEVELOP, &a[1]), "");
    // the same close filed alone waits, and develop stands
    git(&root, &["update-ref", DEVELOP, &start]);
    let to = commit(&root, &tip, "460 closed", &[], &both[..1]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(
        said.contains("not put onto develop at once: the move of"),
        "{said}"
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
    // the hand-in promoted, the close filed after it goes
    git(&root, &["update-ref", DEVELOP, &hand_in]);
    let said = filed(&root, &tip, &to).unwrap();
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    stands(&root, "460-a", both[0]);
}

// The rest of a filing that waits, by its paths or by its merge, holds no close back.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_close_goes_though_the_rest_of_its_filing_waits() {
    let (_d, root) = laid("fast-track-close-rest");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let plan = format!("{}/plan.md", open(X));
    let note = format!("{}/notes.md", open("461-b"));
    let tip = commit(&root, &start, "a hand-in", &[(&note, "two\n")], &[]);
    let homes = [open("460-a"), closed("460-a")];
    let homes = [homes[0].as_str(), homes[1].as_str()];
    for (path, text, want) in [
        ("rust/y.rs", "fn y() {}\n", "it carries rust/y.rs"),
        (
            note.as_str(),
            "three\n",
            "do not merge with develop's copies cleanly",
        ),
    ] {
        git(&root, &["update-ref", DEVELOP, &start]);
        let one = commit(&root, &tip, "the rest", &[(path, text)], &[]);
        let to = commit(&root, &one, "460 closed", &[], &[homes]);
        let said = filed(&root, &tip, &to).unwrap();
        assert!(
            matches!(&said, Track::Moved { held, .. } if held.len() == 1 && held[0].contains(want)),
            "{said:?}"
        );
        stands(&root, "460-a", homes);
        assert_eq!(under(&root, DEVELOP, &plan), under(&root, &start, &plan));
    }
}

// The other grounds a move has of its own: `develop` with the feature in neither folder, and with a newer word on it.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_move_waits_where_develop_lacks_the_feature_or_changed_it_meanwhile() {
    let (_d, root) = laid("fast-track-close-grounds");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let spec = format!("{}/spec.md", open("462-c"));
    let tip = commit(&root, &start, "462", &[(&spec, "# Feature\n")], &[]);
    let to = commit(
        &root,
        &tip,
        "462 closed",
        &[],
        &[[&open("462-c"), &closed("462-c")]],
    );
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(said.contains("develop holds it in neither"), "{said}");
    // another filing reached both branches after this one was read
    let homes = [open("460-a"), closed("460-a")];
    let to = commit(&root, &start, "460 closed", &[], &[[&homes[0], &homes[1]]]);
    let note = format!("{}/notes.md", homes[0]);
    let newer = commit(&root, &start, "a note", &[(&note, "two\n")], &[]);
    git(&root, &["update-ref", DEVELOP, &newer]);
    let said = filed(&root, &start, &to).unwrap().said();
    assert!(
        said.contains(&format!(
            "develop changed it meanwhile, in {}",
            &newer[..10]
        )),
        "{said}"
    );
}

// Refused together, each part is asked alone: the one that the landing would refuse waits, whichever it is.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole, FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_part_the_landing_would_refuse_waits_and_the_others_go() {
    let (_d, root) = laid("fast-track-close-refused");
    let before = git(&root, &["rev-parse", DEVELOP]);
    // T9 of 451 and of 461 on a finished line, on both branches
    let lists = [X, "461-b"].map(|n| format!("{}/tasks.md", open(n)));
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let done = lists.each_ref().map(|l| (l.as_str(), ticked.as_str()));
    let start = commit(&root, &before, "T9 done", &done, &[]);
    git(&root, &["update-ref", DEVELOP, &start]);
    let [a, x] = ["460-a", X].map(|n| [open(n), closed(n)]);
    let [a, x] = [
        [a[0].as_str(), a[1].as_str()],
        [x[0].as_str(), x[1].as_str()],
    ];
    // an id twice on develop's lists: in the rest of the filing, then in a feature's folder
    let nine = task("F451.T9");
    let twice = format!("{}/tasks/F451.T9.md", x[0]);
    let to = commit(&root, &start, "460 closed", &[(&twice, &nine)], &[a]);
    let said = filed(&root, &start, &to).unwrap();
    let second = "a second task line on develop";
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.len() == 1 && held[0].contains(second)),
        "{said:?}"
    );
    stands(&root, "460-a", a);
    assert_eq!(under(&root, DEVELOP, x[0]), under(&root, &start, x[0]));
    git(&root, &["update-ref", DEVELOP, &start]);
    let to = commit(&root, &start, "both closed", &[(&twice, &nine)], &[a, x]);
    let (said, lays) = filed_in(&root, &start, &to);
    // together, each by itself, and the one that stands not laid again
    assert_eq!(lays, 3);
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.len() == 1 && held[0].contains(second)),
        "{said:?}"
    );
    stands(&root, "460-a", a);
    assert_eq!(under(&root, DEVELOP, x[0]), under(&root, &start, x[0]));
    // both parts refused: nothing goes, each said
    git(&root, &["update-ref", DEVELOP, &start]);
    let other = format!("{}/tasks/F461.T9.md", open("461-b"));
    let other_nine = task("F461.T9");
    let to = commit(
        &root,
        &start,
        "both wrong",
        &[(&twice, &nine), (&other, &other_nine)],
        &[x],
    );
    let said = filed(&root, &start, &to).unwrap();
    assert!(
        matches!(&said, Track::Waits(why) if why.matches(second).count() == 2),
        "{said:?}"
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
}

// Two of three closes that the first pass refuses by name, and the rest of the filing: both wait, each with its own why, and what is left
// is laid once more. Would catch each part laid and judged by itself again, which was most of the time of a filing of five closes.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole, FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn the_closes_a_refusal_names_wait_together_and_the_others_are_laid_once_more() {
    let (_d, root) = laid("fast-track-close-named");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let homes = ["460-a", X, "461-b"].map(|n| [open(n), closed(n)]);
    let [a, x, b] = [&homes[0], &homes[1], &homes[2]].map(|[o, c]| [o.as_str(), c.as_str()]);
    // two features left with no spec
    for name in ["460-a", "461-b"] {
        git(&root, &["rm", "-q", &format!("{}/spec.md", open(name))]);
    }
    git(&root, &["commit", "-qm", "their specs gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    let to = commit(&root, &gone, "all closed", &[(S7, &task("S7"))], &[a, x, b]);
    let (said, lays) = filed_in(&root, &start, &to);
    let Track::Moved { held, .. } = &said else {
        panic!("{said:?}")
    };
    assert_eq!((held.len(), lays), (2, 2), "{said:?}");
    for (why, [from, into]) in held.iter().zip([a, b]) {
        assert!(
            why.starts_with(&format!("the move of {from} to {into}: ")),
            "{why}"
        );
        assert!(why.contains(&format!("{into} (no spec.md yet")), "{why}");
        assert_eq!(why.matches("no spec.md yet").count(), 1, "{why}");
        assert_eq!(under(&root, DEVELOP, from), under(&root, &start, from));
    }
    stands(&root, X, x);
    assert!(!git(&root, &["show", &format!("{DEVELOP}:{S7}")]).is_empty());
    // nothing left once those named are set aside
    git(&root, &["update-ref", DEVELOP, &start]);
    let to = commit(&root, &gone, "two closed", &[], &[a, b]);
    let (said, lays) = filed_in(&root, &start, &to);
    assert!(
        matches!(&said, Track::Waits(why) if why.matches("no spec.md yet").count() == 2),
        "{said:?}"
    );
    assert_eq!((lays, git(&root, &["rev-parse", DEVELOP])), (1, start));
}

// A snapshot taken before a close, which holds the earlier commits that the close carried onto `develop` while it ran. Git reads those as
// one side's edits of files the other side moved, and stops. Would catch its green thrown away for the close.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings, FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_green_snapshot_from_before_a_close_is_promoted_over_it() {
    let (_d, root) = laid("fast-track-close-promoted");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let homes = [open("460-a"), closed("460-a")];
    let (report, note) = (
        format!("{}/report.md", homes[0]),
        format!("{}/notes.md", homes[0]),
    );
    let tip = commit(
        &root,
        &start,
        "a report",
        &[(&report, "# Report\n"), (&note, "all of it other words\n")],
        &[],
    );
    let green = commit(
        &root,
        &tip,
        "a hand-in",
        &[("rust/x.rs", "fn x() {}\n")],
        &[],
    );
    let to = commit(&root, &green, "460 closed", &[], &[[&homes[0], &homes[1]]]);
    assert!(matches!(
        filed(&root, &green, &to).unwrap(),
        Track::Moved { .. }
    ));
    let now = git(&root, &["rev-parse", DEVELOP]);
    let moved = promote(&root, &green, &start, &now).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), moved);
    stands(&root, "460-a", [&homes[0], &homes[1]]);
    assert_eq!(
        git(&root, &["show", &format!("{DEVELOP}:rust/x.rs")]),
        "fn x() {}"
    );
    assert_eq!(git(&root, &["diff", "--name-only", DEVELOP, STAGING]), "");
}

// A feature closed with one task of its own left, which the closing commit files as a standalone task: `develop` has the task in one place at
// every moment. The commit is a hand-in's, which holds a ledger row and no code, and what else it did stays off `develop`.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn a_hand_in_with_no_code_that_closes_a_feature_puts_it_on_develop_with_the_task_it_leaves() {
    let (_d, root) = laid("fast-track-close-handed");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let homes = [open("460-a"), closed("460-a")];
    let homes = [homes[0].as_str(), homes[1].as_str()];
    let seven = task("S7");
    let plan = format!("{}/plan.md", open(X));
    let files = [
        (S7, seven.as_str()),
        (".tooling/logs/review-ledger/2026-12.md", "| a row |\n"),
        (plan.as_str(), "# Plan\n\nwords\n"),
    ];
    let to = commit(&root, &start, "S5: 460 closes", &files, &[homes]);
    let said = handed_in(&root, &start, &to).unwrap();
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.is_empty()),
        "{said:?}"
    );
    stands(&root, "460-a", homes);
    let changed = git(
        &root,
        &["diff", "--no-renames", "--name-only", &start, DEVELOP],
    );
    let others: Vec<&str> = changed
        .lines()
        .filter(|p| !p.contains("/features/460-a/"))
        .collect();
    assert_eq!(others, [S7]);
    // the task changed since by a commit with code: the close would put that commit's words there, so it waits
    git(&root, &["update-ref", DEVELOP, &start]);
    let words = seven.replace("Why.", "Half built.");
    let built = commit(
        &root,
        &to,
        "S7: half",
        &[(S7, &words), ("rust/x.rs", "fn x() {}\n")],
        &[],
    );
    let back = commit(&root, &built, "460 open", &[], &[[homes[1], homes[0]]]);
    let said = handed_in(&root, &built, &back).unwrap().said();
    let why = format!(
        "{} (S7: half) changed a task it leaves together with rust/x.rs",
        &built[..10]
    );
    assert!(said.contains(&why), "{said}");
    // a hand-in that moves no feature says nothing
    assert_eq!(handed_in(&root, &to, &built).unwrap(), Track::Silent);
}

// The size baseline names a file of the feature by its path: the move waits, by whichever name `develop` holds the baseline.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole.
#[test]
fn a_move_waits_where_the_size_baseline_names_a_file_of_it() {
    for (tag, at) in [
        (
            "fast-track-sized",
            "rust/gate/crates/checks/md-size-baseline.jsonl",
        ),
        (
            "fast-track-sized-before",
            ".settings/md-size-baseline.jsonl",
        ),
        (
            "fast-track-sized-first",
            "docs/settings/md-size-baseline.jsonl",
        ),
    ] {
        let (_d, root) = laid(tag);
        let homes = [open("460-a"), closed("460-a")];
        let row = format!("{{\"file\":\"{}/notes.md\",\"bytes\":90000}}\n", homes[0]);
        put(&root, at, &row);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "a row"]);
        let start = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["update-ref", DEVELOP, &start]);
        let to = commit(&root, &start, "460 closed", &[], &[[&homes[0], &homes[1]]]);
        let said = filed(&root, &start, &to).unwrap().said();
        assert!(said.contains("names a file of it there"), "{said}");
    }
}
