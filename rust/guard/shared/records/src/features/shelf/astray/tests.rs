// What stands in the wrong folder, found over a whole scratch tree and moved.

use super::super::super::archive::size_row::BASELINE;
use super::super::tests::{git, put, staged, tree, CLOSED, NAME, OPEN};
use super::*;

const S_OPEN: &str = "specs/open/standalone-tasks";
const S_CLOSED: &str = "specs/closed/standalone-tasks";

fn task(id: &str, field: &str) -> String {
    format!("---\nid: {id}\ntitle: a task\ntype: Map\n{field}---\n\ntext\n")
}

fn found(root: &Path) -> Vec<Stray> {
    all(root, &features(&root.join("specs")).unwrap()).unwrap()
}

fn stray(at: &str, why: &str, to: &str) -> Stray {
    Stray {
        at: at.to_owned(),
        why: why.to_owned(),
        to: Some(to.to_owned()),
    }
}

// A feature whose files nobody touched since its state turned is found in either folder and moved; then nothing is astray.
#[test]
fn a_feature_in_the_other_folder_is_found_and_moved_with_no_change_named() {
    // Asserts FEATURE_NAMED_BY_NUMBER.wrong_folder_refused.
    for (home, mark, why, to) in [
        (OPEN, "x", "closed: every task ticked", CLOSED),
        (CLOSED, " ", "planned", OPEN),
    ] {
        let t = tree(home, mark);
        let folder = to.trim_end_matches(&format!("/{NAME}"));
        assert_eq!(found(t.path()), [stray(home, why, folder)]);
        let done = settle(t.path()).unwrap();
        assert_eq!(done.moved, [format!("{home} moved to {folder}/ ({why})")]);
        assert_eq!(done.left, []);
        assert!(t.path().join(to).join("spec.md").is_file());
        assert!(staged(&t).contains(&format!("{to}/spec.md")));
        assert_eq!(found(t.path()), []);
        assert_eq!(settle(t.path()), Ok(Settled::default()));
    }
}

// A task's file is held to its header, a standalone one and a feature's, and the feature closed by its last task's move follows it. One
// whose header agrees with its folder, an open one that says what to run, and a file that is no task's are left.
#[test]
fn a_task_file_that_its_header_puts_elsewhere_is_moved_and_its_feature_after_it() {
    // Asserts FEATURE_NAMED_BY_NUMBER.wrong_folder_refused.
    let t = tree(OPEN, "x");
    let own = format!("{OPEN}/tasks");
    for (at, id, field) in [
        (S_OPEN, "S1", "withdrawn: 2026-12-24: no need\n"),
        (S_OPEN, "S2", "verify: make done\n"),
        (S_CLOSED, "S3", ""),
        (S_CLOSED, "S4", "verify: DONE. seen\n"),
        (S_CLOSED, "S5", "built-inside: S4\n"),
        (own.as_str(), "F498.T02", "verify: DONE. seen\n"),
    ] {
        put(&t, &format!("{at}/{id}.md"), &task(id, field));
    }
    put(&t, &format!("{S_OPEN}/S9.md"), "no header\n");
    let row = |at: &str| format!("{{\"file\":\"{at}/S1.md\",\"bytes\":3}}\n");
    put(&t, BASELINE, &row(S_OPEN));
    git(&t, &["add", "."]);
    let (done, open) = (
        "finished, as its header says",
        "open: its header has no `verify` or `withdrawn`",
    );
    let within = format!("{own}/closed");
    assert_eq!(
        found(t.path()),
        [
            stray(&format!("{S_OPEN}/S1.md"), done, S_CLOSED),
            stray(&format!("{S_CLOSED}/S3.md"), open, S_OPEN),
            stray(&format!("{own}/F498.T02.md"), done, &within),
        ]
    );
    assert_eq!(settle(t.path()).unwrap().moved.len(), 4);
    for at in [
        format!("{S_CLOSED}/S1.md"),
        format!("{S_OPEN}/S3.md"),
        format!("{CLOSED}/tasks/closed/F498.T02.md"),
    ] {
        assert!(t.path().join(&at).is_file(), "{at}");
    }
    // the size row of a file goes with it
    let held = std::fs::read_to_string(t.path().join(BASELINE)).unwrap();
    assert_eq!(held, row(S_CLOSED));
    assert_eq!(found(t.path()), []);
    // and a feature's task among the finished ones with nothing that says so goes back
    let at = format!("{CLOSED}/tasks/closed/F498.T03.md");
    put(&t, &at, &task("F498.T03", ""));
    let tasks = format!("{CLOSED}/tasks");
    assert_eq!(found(t.path()), [stray(&at, open, &tasks)]);
}

// What stands in both folders is named at each place and never moved; a move git refuses gives git's words.
#[test]
fn what_stands_in_both_folders_is_left_and_a_refused_move_is_said() {
    // Asserts FEATURE_NAMED_BY_NUMBER.wrong_folder_refused.
    let t = tree(OPEN, "x");
    put(&t, &format!("{CLOSED}/spec.md"), "# X\n");
    for at in [S_OPEN, S_CLOSED] {
        put(&t, &format!("{at}/S1.md"), &task("S1", ""));
    }
    let done = settle(t.path()).unwrap();
    assert_eq!(done.moved, Vec::<String>::new());
    let at: Vec<&str> = done.left.iter().map(|s| s.at.as_str()).collect();
    let (open, closed) = (format!("{S_OPEN}/S1.md"), format!("{S_CLOSED}/S1.md"));
    assert_eq!(at.len(), 4, "{at:?}");
    for place in [OPEN, CLOSED, &open, &closed] {
        assert!(at.contains(&place), "{at:?}");
    }
    std::fs::remove_dir_all(t.path().join("specs/closed")).unwrap();
    git(&t, &["rm", "-rq", "--cached", "specs"]);
    let why = settle(t.path()).unwrap_err();
    assert!(why.starts_with(&format!("git mv {OPEN} ")), "{why}");
}

// The flat layout has no folder to be wrong about.
#[test]
fn a_feature_in_the_flat_layout_is_never_astray() {
    // Asserts FEATURE_NAMED_BY_NUMBER.wrong_folder_refused.
    let t = tree("specs/498-x", "x");
    assert_eq!(found(t.path()), []);
}
