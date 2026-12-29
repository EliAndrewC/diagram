// The held-back reading's own failure paths and a delta that removes a feature directory.

use karo_gate_core::ci::fixtures::{commit, git, put, scratch, settings_moved};

use crate::held::bare as repo;

use karo_records::features::archive::size_row::BASELINE;
use karo_text::settings_dir::others;

use super::super::super::unfinished::asked;
use super::{held, stood_at, without, write_at, written_before, Held};

#[test]
fn a_write_whose_directory_or_file_cannot_be_made_says_which_path() {
    let dir = scratch("held-write-at");
    put(&dir, "a-file", "x\n");
    // under a file: its directory cannot be made
    let under = dir.join("a-file/specs/x.md");
    let err = write_at(&under, "t\n").unwrap_err();
    let named = err.starts_with(&format!("{}: ", dir.join("a-file/specs").display()));
    assert!(named, "{err}");
    // at a directory: the file cannot be written
    std::fs::create_dir_all(dir.join("specs/open/features/9-a/spec.md")).unwrap();
    let at = dir.join("specs/open/features/9-a/spec.md");
    let err = write_at(&at, "t\n").unwrap_err();
    let named = err.starts_with(&format!("{}: ", at.display()));
    assert!(named, "{err}");
    write_at(&dir.join("new/deep/f.md"), "t\n").unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("new/deep/f.md")).unwrap(),
        "t\n"
    );
}

// Catches directories written by a git call or more for each of them, one the commit has in the other folder or in neither misplaced, and a
// commit git lacks read as one that holds nothing.
#[test]
fn many_directories_are_found_and_written_by_as_many_git_calls_as_one() {
    let dir = repo("held-written");
    put(&dir, "specs/open/features/7-a/spec.md", "seven\n");
    put(&dir, "specs/closed/features/8-b/deep/x.md", "eight\n");
    commit(&dir, "specs/closed/features/9-c/spec.md", "nine\n");
    let at = git(&dir, &["rev-parse", "HEAD"]);
    let closed = |n: &str| format!("specs/closed/features/{n}");
    let all = [closed("7-a"), closed("8-b"), closed("9-c"), closed("10-d")];
    assert_eq!(
        stood_at(dir.path(), &at, &all),
        [
            "specs/open/features/7-a".to_owned(),
            closed("8-b"),
            closed("9-c"),
            closed("10-d")
        ]
    );
    let write = |dirs: &[String]| {
        let into = scratch("held-written-into");
        let (done, asked) = asked(|| written_before(dir.path(), &at, dirs, &[], into.path()));
        done.unwrap();
        (into, asked.len())
    };
    let (into, many) = write(&all);
    let read = |p: &str| std::fs::read_to_string(into.join(p)).unwrap();
    assert_eq!(read("specs/closed/features/7-a/spec.md"), "seven\n");
    assert_eq!(read("specs/closed/features/8-b/deep/x.md"), "eight\n");
    assert!(!into.join("specs/open/features/7-a").exists());
    assert_eq!(write(&all[..1]).1, many);
    assert_eq!(write(&[]).1, 0);
    let into = scratch("held-written-none");
    let err = written_before(dir.path(), "0123abc", &all, &[], into.path()).unwrap_err();
    assert!(err.starts_with("git ls-tree "), "{err}");
}

#[test]
fn a_feature_directory_the_delta_removes_holds_nothing_back() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let dir = repo("held-removed");
    commit(&dir, "specs/open/features/9-a/spec.md", "# Spec\n");
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["rm", "-rq", "specs/open/features/9-a"]);
    git(&dir, &["commit", "-qm", "9 removed"]);
    let to = git(&dir, &["rev-parse", "HEAD"]);
    assert_eq!(held(dir.path(), &tip, &to).unwrap(), Vec::new());
    // and a git call that fails is said
    let err = held(dir.path(), "no-such-rev", &to).unwrap_err();
    assert!(err.starts_with("git diff "), "{err}");
}

// A clone's `head` off `tip` with a held draft and a filed task list, the filing's own commit `own` (`tip` with the task list
// alone), and `staging`'s final tip: `own` and a hand-in on it, `hand_in` its one file - as the fast track reads it again.
fn filed_then_handed_in(
    tag: &str,
    hand_in: (&str, &str),
) -> (karo_os::tempdir::TempDir, [String; 3]) {
    let dir = repo(tag);
    commit(&dir, "rust/a.rs", "fn a() {}\n");
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "specs/open/features/9-a/draft.md", "# Draft\n");
    karo_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/8-b", &["T1 filed"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "c"]);
    let head = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &tip]);
    karo_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/8-b", &["T1 filed"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "c"]);
    let own = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, hand_in.0, hand_in.1);
    let last = git(&dir, &["rev-parse", "HEAD"]);
    (dir, [head, own, last])
}

#[test]
fn a_hand_in_on_the_tip_the_fast_track_read_stays_in_the_clone_s_commit() {
    // the hand-in moved staging between the filing's swap and the fast track's read of its tip
    let (dir, [head, own, last]) =
        filed_then_handed_in("held-kept-handed", ("rust/handed.rs", "fn h() {}\n"));
    let at = super::kept(dir.path(), &head, &head, &last, &own).unwrap();
    let files = git(&dir, &["ls-tree", "-r", "--name-only", &at]);
    for f in [
        "rust/handed.rs",
        "specs/open/features/9-a/draft.md",
        "specs/open/features/8-b/tasks/F8.T1.md",
    ] {
        assert!(files.lines().any(|l| l == f), "{f} missing: {files}");
    }
    assert_eq!(git(&dir, &["rev-parse", &format!("{at}^1")]), head);
    assert_eq!(git(&dir, &["rev-parse", &format!("{at}^2")]), last);
}

#[test]
fn a_hand_in_that_conflicts_with_a_held_draft_leaves_the_clone_beside_its_own_filing() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    // the hand-in wrote the path the held draft writes: no clean merge, so the clone stands beside the filing's own commit, its tree
    // its own, and the hand-in is merged at the next filing - never a parent whose change its tree lacks
    let (dir, [head, own, last]) = filed_then_handed_in(
        "held-kept-conflict",
        ("specs/open/features/9-a/draft.md", "# Theirs\n"),
    );
    let at = super::kept(dir.path(), &head, &head, &last, &own).unwrap();
    let tree_of = |c: &str| git(&dir, &["rev-parse", &format!("{c}^{{tree}}")]);
    assert_eq!(tree_of(&at), tree_of(&head));
    assert_eq!(git(&dir, &["rev-parse", &format!("{at}^2")]), own);
    let said = git(&dir, &["log", "-1", "--format=%s", &at]);
    let want = format!("beside staging {}, keeping", &own[..10]);
    assert!(said.contains(&want), "{said}");
}

#[test]
fn a_held_file_whose_filed_copy_differs_from_both_the_working_file_and_head_is_still_held_back() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    // `to` holds a held directory's file at content neither the clone's working file nor its HEAD has: unless the scratch index's
    // unstaging is forced, git refuses it ("staged content different from both the file and the HEAD") and every filing stops
    let dir = repo("held-without-forced");
    commit(&dir, "specs/open/features/9-a/arbiter.jsonl", "tip\n");
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, "specs/open/features/9-a/arbiter.jsonl", "to\n");
    let to = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["reset", "-q", "--hard", &tip]);
    put(&dir, "specs/open/features/9-a/arbiter.jsonl", "working\n");
    let held = [super::Held {
        dir: "specs/open/features/9-a".to_owned(),
        why: "owes".to_owned(),
    }];
    let at = super::without(dir.path(), &tip, &to, &held, "file it").unwrap();
    // `to`'s tree with the held directory as `tip` has it: nothing new, so no commit
    assert_eq!(at, None);
}

// A filing that holds a directory back keeps the size baseline's row of each file standing there, which the roll-over of that directory
// took out, in its place. A row taken out for a filed directory stays out, and a baseline that lost no held row is `to`'s own.
// The baseline is read and written by the name the commit holds it by, before its folder moves and after.
#[test]
fn a_held_directory_keeps_the_size_rows_of_the_files_it_keeps() {
    for (tag, moved) in [("held-size-rows", false), ("held-size-rows-moved", true)] {
        held_size_rows(tag, moved);
    }
}

fn held_size_rows(tag: &str, moved: bool) {
    let dir = repo(tag);
    let new = others(BASELINE).swap_remove(0);
    let at = if moved { new.as_str() } else { BASELINE };
    if moved {
        settings_moved(&dir);
    }
    let row = |file: &str| format!("{{\"file\":\"{file}\",\"bytes\":90000}}\n");
    let (a, b, c) = (
        row("specs/open/features/9-a/plan-done.md"),
        row("docs/b.md"),
        row("specs/open/features/8-c/plan-done.md"),
    );
    put(&dir, "specs/open/features/9-a/plan-done.md", "long\n");
    commit(&dir, at, &format!("{a}{b}{c}"));
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["rm", "-q", "specs/open/features/9-a/plan-done.md"]);
    commit(&dir, at, &b);
    let to = git(&dir, &["rev-parse", "HEAD"]);
    let hold = |of: &str| {
        let held = [Held {
            dir: of.to_owned(),
            why: "its spec".to_owned(),
        }];
        let filed = without(dir.path(), &tip, &to, &held, "filed")
            .unwrap()
            .unwrap();
        git(&dir, &["show", &format!("{filed}:{at}")]) + "\n"
    };
    assert_eq!(hold("specs/open/features/9-a"), format!("{a}{b}"));
    assert_eq!(hold("specs/open/features/7-d"), b);
}

// What a batch turned to closed is read by commit: the feature named with its last closing and its reasons, one that also moved to the
// closed features' folder read as one directory, one closed before the batch or paid left out, and a commit git lacks an error.
// Its number is above 374: a feature below 375 in the closed folder is taken as closed before the report existed, and owes none (503 T61).
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_batch_s_newly_closed_features_that_owe_are_named_with_the_commit_that_closed_each() {
    use super::super::{turned, Turned};
    let dir = repo("held-turned");
    let spec = |status: &str| format!("# F\n\n**Status**: {status}\n");
    let head = || git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "specs/open/features/407-a/spec.md", &spec("Open"));
    put(&dir, "specs/open/features/408-b/spec.md", &spec("Done"));
    commit(&dir, "specs/open/features/409-c/spec.md", &spec("Open"));
    let from = head();
    commit(
        &dir,
        "specs/open/features/408-b/notes.md",
        "closed before the batch\n",
    );
    let noted = head();
    let moved = "specs/closed/features";
    git(&dir, &["rm", "-q", "specs/open/features/407-a/spec.md"]);
    commit(&dir, &format!("{moved}/407-a/spec.md"), &spec("Done"));
    let closing = head();
    put(&dir, "specs/open/features/409-c/report.md", "# Report\n");
    commit(&dir, "specs/open/features/409-c/spec.md", &spec("Done"));
    let to = head();
    let chain = [noted.clone(), closing.clone(), to.clone()];
    let found = turned(dir.path(), &from, &to, &chain).unwrap();
    let [Turned {
        dir: named,
        change,
        reasons,
    }] = found.as_slice()
    else {
        panic!("{found:?}")
    };
    assert_eq!(
        (named.as_str(), change),
        ("specs/closed/features/407-a", &closing)
    );
    assert!(reasons[0].contains("407-a has no report.md"), "{reasons:?}");
    // closed already at the batch's start, moved again or not: nothing asked
    assert_eq!(turned(dir.path(), &closing, &to, &[to.clone()]), Ok(vec![]));
    assert!(turned(dir.path(), "0123abc", &to, &chain).is_err());
}

// What the project asks of a closing is asked by its list, in the tree of the commit judged; one that cannot answer is an error. Would
// catch a feature filed closed with its implementation check owed.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_closing_owes_what_the_project_s_program_says() {
    use super::super::turned;
    let dir = repo("held-close-owed");
    let spec = |status: &str| format!("# F\n\n**Status**: {status}\n");
    let head = || git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "specs/open/features/409-c/spec.md", &spec("Open"));
    put(&dir, "specs/open/features/409-c/report.md", "# Report\n");
    put(&dir, "owed.sh", "echo '[[\"its check is owed\"]]'\n");
    let list = "close-owed = \"sh owed.sh\"\n";
    commit(&dir, ".settings/project/tasks.toml", list);
    let from = head();
    commit(&dir, "specs/open/features/409-c/spec.md", &spec("Done"));
    let to = head();
    let found = turned(dir.path(), &from, &to, std::slice::from_ref(&to)).unwrap();
    assert_eq!(found[0].reasons, ["its check is owed"]);
    commit(&dir, "owed.sh", "exit 1\n");
    let to = head();
    assert!(turned(dir.path(), &from, &to, std::slice::from_ref(&to)).is_err());
}
