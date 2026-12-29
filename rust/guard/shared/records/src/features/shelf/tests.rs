// A feature's directory put in the folder of its state, on a scratch repository.

use karo_os::tempdir::TempDir;

use super::*;

pub(super) const NAME: &str = "498-x";
pub(super) const OPEN: &str = "specs/open/features/498-x";
pub(super) const CLOSED: &str = "specs/closed/features/498-x";

pub(super) fn put(t: &TempDir, rel: &str, text: &str) {
    let p = t.path().join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

pub(super) fn git(t: &TempDir, words: &[&str]) -> String {
    let done = karo_os::testkit::git::run(&t.path().to_string_lossy(), words);
    assert!(done.ok(), "{words:?}");
    done.out
}

// The feature at `home` with the box `mark`, committed.
pub(super) fn tree(home: &str, mark: &str) -> TempDir {
    let t = TempDir::new("shelf");
    put(&t, &format!("{home}/spec.md"), "# X\n\n**Status**: Open\n");
    karo_os::testkit::tasks::put(&t.join(&home), &format!("- [{mark}] T01 a task\n"));
    git(&t, &["init", "-q", "-b", "main"]);
    git(&t, &["add", "."]);
    git(
        &t,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "a",
        ],
    );
    t
}

pub(super) fn staged(t: &TempDir) -> String {
    git(t, &["diff", "--cached", "--name-only", "--no-renames"])
}

// Closed and then reopened, it moves over and back, each move staged; in the folder of its state it stays.
#[test]
fn a_feature_moves_to_closed_with_its_last_tick_and_back_when_a_task_is_open_again() {
    // Asserts FEATURE_NAMED_BY_NUMBER.folder_follows_state.
    let t = tree(OPEN, " ");
    let tasks = format!("{OPEN}/tasks/F498.T01.md");
    let baseline = archive::size_row::BASELINE;
    let rows = |home: &str| {
        format!("{{\"file\":\"{home}/plan.md\",\"bytes\":3}}\n{{\"file\":\"specs/open/features/498-xy/a.md\",\"bytes\":4}}\n")
    };
    put(&t, baseline, &rows(OPEN));
    let notes = |home: &str| {
        format!("{{\"id\":\"RN-1\",\"source\":\"{home}/request.md\",\"returns\":[\"{home}/plan.md:3\"]}}\n{{\"id\":\"RN-2\",\"source\":\"specs/open/features/498-xy/a.md\"}}\n")
    };
    put(&t, COVERAGE, &notes(OPEN));
    let covered = || std::fs::read_to_string(t.path().join(COVERAGE)).unwrap();
    let held = || std::fs::read_to_string(t.path().join(baseline)).unwrap();
    assert_eq!(settle(t.path(), [tasks.as_str()]), Ok(Vec::new()));
    karo_os::testkit::tasks::put(&t.join(OPEN), "- [x] T01 a task\n");
    let said = format!("{NAME} is closed, so moved to specs/closed/features/");
    assert_eq!(settle_uncommitted(t.path()), Ok(vec![said]));
    assert!(!t.path().join(OPEN).exists());
    // its paths in the coverage ledger go with it, staged, and those of a feature whose name opens alike stay
    assert_eq!(covered(), notes(CLOSED));
    assert!(staged(&t).contains(COVERAGE));
    // its row in the size baseline goes with it, and no other
    assert_eq!(held(), rows(CLOSED));
    let now = staged(&t);
    for home in [OPEN, CLOSED] {
        assert!(now.contains(&format!("{home}/spec.md")), "{now}");
    }
    let tasks = format!("{CLOSED}/tasks/F498.T02.md");
    karo_os::testkit::tasks::put(&t.join(CLOSED), "- [x] T01 a task\n- [ ] T02 another\n");
    let said = format!("{NAME} is open, so moved to specs/open/features/");
    assert_eq!(settle(t.path(), [tasks.as_str()]), Ok(vec![said]));
    assert!(t.path().join(OPEN).join("spec.md").is_file());
    assert!(!t.path().join(CLOSED).exists());
    assert_eq!(held(), rows(OPEN));
    assert_eq!(covered(), notes(OPEN));
    // a line that is no row stays as it is
    let odd = format!("not a row: {OPEN}/plan.md\n");
    put(&t, baseline, &odd);
    karo_os::testkit::tasks::put(&t.join(OPEN), "- [x] T01 a task\n");
    assert_eq!(settle_uncommitted(t.path()).unwrap().len(), 1);
    assert_eq!(held(), odd);
}

// Its Status line closes it too, whatever its boxes.
#[test]
fn a_status_that_closes_the_feature_moves_it() {
    // Asserts FEATURE_NAMED_BY_NUMBER.folder_follows_state.
    let t = tree(OPEN, " ");
    let spec = format!("{OPEN}/spec.md");
    put(&t, &spec, "# X\n\n**Status**: Withdrawn - no need\n");
    assert_eq!(settle(t.path(), [spec.as_str()]).unwrap().len(), 1);
    assert!(t.path().join(CLOSED).join("tasks/F498.T01.md").is_file());
}

// Nothing is moved in the flat layout, for a path of no feature, a standalone task's, or a feature the change took away.
#[test]
fn what_has_no_folder_to_change_stays() {
    // Asserts FEATURE_NAMED_BY_NUMBER.folder_follows_state.
    let t = tree("specs/498-x", "x");
    let changed = [
        "specs/498-x/tasks/closed/F498.T01.md",
        "docs/a.md",
        "specs/open/standalone-tasks/S2.md",
        "specs/open/features/499-gone/spec.md",
    ];
    assert_eq!(settle(t.path(), changed), Ok(Vec::new()));
    assert!(t
        .path()
        .join("specs/498-x/tasks/closed/F498.T01.md")
        .is_file());
    assert_eq!(staged(&t), "");
}

// One that stands in both folders is named and neither copy touched; a move git refuses gives git's words.
#[test]
fn a_feature_in_both_folders_and_a_move_git_refuses_are_said() {
    // Asserts FEATURE_NAMED_BY_NUMBER.folder_follows_state.
    let t = tree(OPEN, "x");
    let tasks = format!("{OPEN}/tasks/F498.T01.md");
    put(&t, &format!("{CLOSED}/spec.md"), "# X\n");
    let why = settle(t.path(), [tasks.as_str()]).unwrap_err();
    assert_eq!(
        why,
        "feature 498-x is found twice in this tree: 498-x (closed), 498-x (open)"
    );
    std::fs::remove_dir_all(t.path().join(CLOSED)).unwrap();
    git(&t, &["rm", "-rq", "--cached", "specs"]);
    let why = settle(t.path(), [tasks.as_str()]).unwrap_err();
    let refused = format!("git mv {OPEN} {CLOSED}: ");
    assert!(why.starts_with(&refused), "{why}");
}

// A held index lock is said, never passed over: the ledger would stand written and unstaged with nobody told.
// Asserts FEATURE_NAMED_BY_NUMBER.folder_follows_state.
#[test]
fn a_ledger_whose_staging_fails_says_so() {
    let t = tree(OPEN, " ");
    put(&t, COVERAGE, &format!("{OPEN}/plan.md\n"));
    put(&t, ".git/index.lock", "");
    let why = super::covered(t.path(), OPEN, CLOSED).unwrap_err();
    assert!(why.contains("git add") && why.contains("index.lock"));
}
