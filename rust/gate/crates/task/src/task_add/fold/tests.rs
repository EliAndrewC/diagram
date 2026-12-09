//! 477 T25: a filing whose title (or `FILES=`) names paths an open task of its feature names - by its box line or its queue entry -
//! is told that task and the way to fold it there; never refused.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::super::tests::{landed, quick_repo, words};
use crate::tests::env_of;

const TASKS: &str = "- [x] T01 done in rust/gate/crates/task/src/tick.rs\n\
                     - [ ] T02 the tick's wording, rust/gate/crates/task/src/tick/text.rs\n\
                     - [ ] T03 a lane step\n\
                     - [ ] T04 a page of docs/other.md\n\
                     - [ ] GM review (make gm-reviewed F=9001)\n";
const QUEUE: &str = "T03 fix crates=- files=scripts/gates\n";

#[test]
fn a_filing_naming_an_open_task_s_files_is_told_that_task_and_filed() {
    let (_dir, root) = quick_repo("task-add-fold");
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    landed(&root);
    let file = |title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(env))
    };
    // the title's path under T02's crate: T02 named by its line, the closed T01 never (archived first, 484 T59)
    let said = file(
        "tick.rs drops a note in rust/gate/crates/task/src/tick.rs",
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("open T02 (its line) both name rust/gate/crates/task"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout
            .contains("task-add: archived the ticked task(s) T01 to tasks-done.md\n"),
        "{}",
        said.stdout
    );
    let told: String = said
        .stdout
        .lines()
        .filter(|l| !l.starts_with("task-add: archived "))
        .collect();
    assert!(
        !told.contains("T01") && !told.contains("T04"),
        "{}",
        said.stdout
    );
    // FILES= alone: T03 by its queue entry
    let said = file(
        "a script's exit",
        &[("TASK_FILES", "scripts/gates/l7r-gate.sh Makefile")],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("open T03 (its queue entry) both name scripts/gates"),
        "{}",
        said.stdout
    );
    // a filing that touches no open task's files: as before
    let said = file("something in research/other.md", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("open T0"), "{}", said.stdout);
    // each filed: three boxes past the fixture's four
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert_eq!(tasks.matches("- [ ] T").count(), 6, "{tasks}");
}

#[test]
fn a_refused_filing_or_one_naming_no_path_is_said_as_before_and_a_long_list_is_cut() {
    let dir = crate::tests::repo("task-add-fold-told");
    let root = crate::tests::root_of(&dir);
    let d = root.join("specs/9001-x");
    let mut boxes = String::new();
    for n in 1..=7 {
        let _ = writeln!(boxes, "- [ ] T0{n} edits scripts/gates/a.sh");
    }
    put(&root, "specs/9001-x/tasks.md", &boxes);
    let said = |code| crate::reply("filed\n".to_owned(), String::new(), code);
    let told = |title: &str, code| super::told(&root, &d, "T07", title, &env_of(&[]), said(code));
    assert_eq!(told("edits scripts/gates/a.sh", 2).stdout, "filed\n");
    assert_eq!(told("names no path at all", 0).stdout, "filed\n");
    let long = told("edits scripts/gates", 0).stdout;
    assert_eq!(long.matches("and open T0").count(), 5, "{long}");
    let more = "task-add: and 1 more open task(s) of 9001-x name the same files\n";
    let fold = "make task-withdraw F=9001 T=T07 WHY=\"folded into T01\"";
    let (ok, l) = (
        !long.contains("open T07") && long.ends_with(more) && long.contains(fold),
        &long,
    );
    assert!(ok, "{l}");
}

/// 477 T26, RED FIRST: `FOLD_INTO=T<n>` writes the finding as a note under open T<n>'s box - after its own lines - and files no box,
/// no plan section and no id; refused, nothing written, where T<n> is no open box of the feature.
#[test]
fn fold_into_writes_a_note_under_the_open_task_s_box_and_files_no_box() {
    let (_dir, root) = quick_repo("task-add-fold-into");
    let tasks = "- [x] T01 done\n- [ ] T02 the tick's wording\n      research: rendering\n- [ ] T03 a lane step\n- [ ] GM review (make gm-reviewed F=9001)\n";
    put(&root, "specs/9001-x/tasks.md", tasks);
    landed(&root);
    let path = root.join("specs/9001-x/tasks.md");
    let plan = std::fs::read(root.join("specs/9001-x/plan.md")).ok();
    let fold = |title: &str, into: &str| {
        super::super::cli_with(
            &words(&["9001"]),
            &root,
            title,
            &env_of(&[("TASK_FOLD_INTO", into)]),
        )
    };
    let said = fold("the tick's note drops a quote", "T02");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("folded into T02"), "{}", said.stdout);
    // the ticked T01 archived first, as every filing's first step does (484 T59)
    let (open, _, _) = l7r_shared::speckit::tasks::archive_text(tasks, "", "9001-x").unwrap();
    let want = open.replace(
        "rendering\n",
        "rendering\n      folded in: the tick's note drops a quote\n",
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), want);
    assert_eq!(std::fs::read(root.join("specs/9001-x/plan.md")).ok(), plan);
    // a ticked task, an unknown one, and a word that is no task id: refused, nothing written
    for into in ["T01", "T09", "2"] {
        let said = fold("another finding", into);
        assert_eq!(said.code, 2, "{into}: {}", said.stdout);
        assert!(said.stderr.contains("nothing written"), "{}", said.stderr);
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), want);
}

/// 477 T26: a note goes through `make quick`'s checks as a box does - withdrawn and refused where they newly fail on it, kept under
/// `QUICK_OK` or where they were red before it - and a box with no line end at the file's end takes it on a line of its own.
#[test]
fn a_folded_note_is_checked_as_a_box_is() {
    let (_dir, root) = quick_repo("task-add-fold-quick");
    let path = root.join("specs/9001-x/tasks.md");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T02 two");
    landed(&root);
    let fold = |title: &str, env: &[(&str, &str)]| {
        let mut env = env.to_vec();
        env.push(("TASK_FOLD_INTO", "T02"));
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let said = fold("cite FR-404 bare", &[]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("the note under T02 withdrawn"),
        "{}",
        said.stderr
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [ ] T02 two");
    let said = fold(
        "cite FR-405 bare",
        &[("QUICK_OK", "the bare id is the finding")],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stderr.contains("QUICK_OK taken"), "{}", said.stderr);
    let said = fold("a clean one", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("already red, and not by the note under T02"),
        "{}",
        said.stderr
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "- [ ] T02 two\n      folded in: cite FR-405 bare\n      folded in: a clean one\n"
    );
    // a note has no plan section and no research boxes
    let said = super::super::cli_with(
        &words(&["9001", "--physical"]),
        &root,
        "x",
        &env_of(&[("TASK_FOLD_INTO", "T02")]),
    );
    assert!(
        said.code == 2 && said.stderr.contains("takes no SECTION="),
        "{}",
        said.stderr
    );
    // a tasks.md that cannot be read is raised
    std::fs::write(&path, b"- [ ] T02 \xff\n").unwrap();
    let said = fold("y", &[]);
    assert_ne!(said.code, 0);
    assert!(said.stderr.contains("tasks.md"), "{}", said.stderr);
}

/// 477 T26: a note another writer took out while quick ran is raised, not lost silently; one whose box went while quick ran is
/// not put back, and says so.
#[test]
fn a_note_or_a_box_gone_while_quick_ran_is_said() {
    for (edit, said_) in [
        (
            "sed -i '/folded in/d' specs/9001-x/tasks.md",
            "cannot be taken out",
        ),
        (
            "grep -q 'folded in' specs/9001-x/tasks.md || sed -i '/T02/d' specs/9001-x/tasks.md",
            "box is gone",
        ),
    ] {
        let (_dir, root) = quick_repo("task-add-fold-gone");
        put(&root, "Makefile", "quick:\n\t@sh edit.sh\n");
        put(&root, "edit.sh", &format!("{edit}\necho red\nexit 1\n"));
        put(&root, "specs/9001-x/tasks.md", "- [ ] T02 two\n");
        landed(&root);
        let said = super::super::cli_with(
            &words(&["9001"]),
            &root,
            "a note",
            &env_of(&[("TASK_FOLD_INTO", "T02")]),
        );
        assert_ne!(said.code, 0);
        assert!(said.stderr.contains(said_), "{}", said.stderr);
    }
}
