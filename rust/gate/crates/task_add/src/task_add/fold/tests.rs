// A filing whose title or `FILES=` names a path that an open task of its feature names, by its box line or its queue entry, is told of
// that task and the way to fold it there, and is never refused.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::super::tests::{landed, quick_repo, words};
use crate::held::one_check;
use crate::tests::env_of;

const TASKS: &str = "- [x] T01 done in rust/gate/crates/task_tick/src/tick.rs\n\
                     - [ ] T02 the tick's wording, rust/gate/crates/task_tick/src/tick/text.rs\n\
                     - [ ] T03 a lane step\n\
                     - [ ] T04 a page of docs/other.md\n\
                     - [ ] GM review (make gm-reviewed F=9001)\n";
const QUEUE: &str = "T03 fix crates=- files=scripts/gates\n";

// Asserts SMALL_FILING_TOLD_TO_FOLD.told_never_refused.
#[test]
fn a_filing_naming_an_open_task_s_files_is_told_that_task_and_filed() {
    let (_dir, root) = quick_repo("task-add-fold");
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    landed(&root);
    let file = |title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(env))
    };
    // the title's path is in the crate T02's line names; T01 is ticked, so it is never named
    let said = file(
        "tick.rs drops a note in rust/gate/crates/task_tick/src/tick.rs",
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
        !said.stdout.contains("task-add: archived"),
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
    // `FILES=` alone, which the third task's queue entry names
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
    // each filed: three open boxes beside the fixture's three
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert_eq!(tasks.matches("- [ ] T").count(), 6, "{tasks}");
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.told_never_refused.
#[test]
fn a_refused_filing_or_one_naming_no_path_is_said_as_before_and_a_long_list_is_cut() {
    let dir = crate::held::repo("task-add-fold-told");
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

// `FOLD_INTO=` writes the finding as a note under the open task's box, after the box's own lines, and files no box, no plan section and
// no id. It is refused, nothing written, where the task it names is no open box of the feature.
// Asserts SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task.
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
    // the ticked box stays where it stands: only the writer onto `staging` archives
    let open = tasks.to_owned();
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

// A note goes through `make quick`'s checks as a box does: withdrawn and refused where they newly fail on it, kept under `QUICK_OK` or
// where they were red before it. And where the file's last line has no line end, the note still goes on a line of its own.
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

// A note that another writer took out while quick ran is raised, not lost silently; one whose box went meanwhile is not put back, and
// that is said.
#[test]
fn a_note_or_a_box_gone_while_quick_ran_is_said() {
    let without = |text: &str, word: &str| {
        let left = text.lines().filter(|l| !l.contains(word));
        left.map(|l| format!("{l}\n")).collect::<String>()
    };
    for (gone, said_) in [("folded in", "cannot be taken out"), ("T02", "box is gone")] {
        let (_dir, root) = quick_repo("task-add-fold-gone");
        // the note goes in the run with it, the box in the run without it
        one_check("edit", move |at| {
            let path = at.join("specs/9001-x/tasks.md");
            let text = std::fs::read_to_string(&path).unwrap();
            if gone == "folded in" || !text.contains("folded in") {
                std::fs::write(&path, without(&text, gone)).unwrap();
            }
            (1, "red\n".to_owned())
        });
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

// Where the task is a file of its own the note goes into that file's text, before what a plan review judges; a red `make quick` takes it
// out again, and a finished task or one whose file cannot be read takes none.
// Asserts SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task.
#[test]
fn a_finding_is_folded_into_a_task_s_own_file() {
    let (_dir, root) = quick_repo("task-add-fold-file");
    let own = |id: &str| format!("---\nid: F9001.{id}\ntitle: a step\n---\n\nWhy.\n");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 one\n");
    put(&root, "specs/9001-x/tasks/F9001.T02.md", &own("T02"));
    put(&root, "specs/9001-x/tasks/closed/F9001.T03.md", &own("T03"));
    put(&root, "specs/9001-x/tasks/F9001.T04.md", "no header\n");
    landed(&root);
    let fold = |title: &str, into: &str, more: &[(&str, &str)]| {
        let env = [&[("TASK_FOLD_INTO", into)], more].concat();
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let read = |name: &str| std::fs::read_to_string(root.join("specs/9001-x").join(name)).unwrap();
    let said = fold("a quote", "T02", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let told = "folded into T02 - a note in its file specs/9001-x/tasks/F9001.T02.md";
    assert!(said.stdout.contains(told), "{}", said.stdout);
    let noted = own("T02").replace("Why.", "      folded in: a quote\n\nWhy.");
    assert_eq!(read("tasks/F9001.T02.md"), noted);
    assert_eq!(read("tasks.md"), "- [ ] T01 one\n");
    let said = fold("late", "T03", &[]);
    assert!(
        said.stderr.contains("T03 is no open box"),
        "{}",
        said.stderr
    );
    let said = fold("lost", "T04", &[]);
    assert!(
        said.stderr.contains("its first line is not"),
        "{}",
        said.stderr
    );

    crate::held::one_check("specs", |at| {
        let text = std::fs::read_to_string(at.join("specs/9001-x/tasks/F9001.T02.md")).unwrap();
        let red = text.contains("a red one");
        (
            i32::from(red),
            if red { "red: a red one\n" } else { "" }.to_owned(),
        )
    });
    let said = fold("a red one", "T02", &[]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let again = "the note withdrawn, taken out of its task's file";
    assert!(said.stderr.contains(again), "{}", said.stderr);
    assert!(said.stderr.contains("make task-add F=9001 FOLD_INTO=T02"));
    assert_eq!(read("tasks/F9001.T02.md"), noted);
    let ok = [("QUICK_OK", "the red is another's")];
    let said = fold("a red one", "T02", &ok);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(read("tasks/F9001.T02.md").contains("folded in: a quote\n      folded in: a red one\n"));
}

// A standalone task takes a note with no feature named, and what a kept note wrote is named, so that the lane commits it from the
// coordinator's tree: a file changed whole, or the text put under a box.
// Asserts SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task.
#[test]
fn a_standalone_task_takes_a_note_and_what_a_note_wrote_is_named() {
    let (_dir, root) = quick_repo("task-add-fold-alone");
    let home = "specs/open/standalone-tasks";
    let own = "---\nid: S1\ntitle: a step\n---\n\nWhy.\n";
    let s1 = root.join(home).join("S1.md");
    put(&root, &format!("{home}/S1.md"), own);
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 one\n");
    landed(&root);
    let fold = |of: &[&str], into: &str| {
        let env = [("TASK_FOLD_INTO", into)];
        super::super::cli_wrote_with(&words(of), &root, "a quote", &env_of(&env))
    };
    let mut had = own.to_owned();
    for of in [&[][..], &["standalone"]] {
        let (said, wrote) = fold(of, "S1");
        assert_eq!(said.code, 0, "{}", said.stderr);
        let told = format!("folded into S1 - a note in its file {home}/S1.md");
        assert!(said.stdout.contains(&told), "{}", said.stdout);
        let now = std::fs::read_to_string(&s1).unwrap();
        assert!(now.len() > had.len() && now.contains("folded in: a quote\n"));
        let moved = &wrote.moved[0];
        assert_eq!((&moved.path, moved.before.as_ref()), (&s1, Some(&had)));
        assert_eq!((moved.after.as_ref(), wrote.moved.len()), (Some(&now), 1));
        assert!(wrote.inserted.is_empty());
        had = now;
    }
    let (said, wrote) = fold(&["9001"], "T01");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let (path, text) = &wrote.inserted[0];
    assert_eq!(path, &root.join("specs/9001-x/tasks.md"));
    assert!(text.contains("folded in: a quote"), "{text}");
    // no such task open, no id, and a feature's task with no feature named: nothing written and nothing named
    for (of, into, why) in [
        (&[][..], "S9", "S9 is no open standalone task"),
        (&["9001"], "S1", "S1 is no open standalone task"),
        (&["9001"], "S", "is no task id"),
        (&[], "S", "usage: make task-add"),
        (&[], "T01", "usage: make task-add"),
    ] {
        let (said, wrote) = fold(of, into);
        assert_eq!(said.code, 2, "{into}: {}", said.stdout);
        assert!(said.stderr.contains(why), "{into}: {}", said.stderr);
        assert_eq!(wrote, super::super::wrote::Wrote::default());
    }
    assert_eq!(std::fs::read_to_string(&s1).unwrap(), had);
}
