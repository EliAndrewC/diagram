// A filing whose title or `FILES=` names a path that an open task of its feature names, by its box line, is told of
// that task and the way to fold it there, and is never refused.

use karo_gate_core::ci::fixtures::task_files;
use std::fmt::Write as _;

use karo_gate_core::ci::fixtures::put;

use super::super::tests::env_of;
use super::super::tests::{landed, quick_repo, words};
use crate::held::one_check;

const TASKS: &str = "- [x] T01 done in rust/gate/crates/task_tick/src/tick.rs\n\
                     - [ ] T02 [touches: rust/gate/crates/task_tick/src/tick/text.rs] the tick's wording, rust/gate/crates/task_tick/src/tick/text.rs\n\
                     - [ ] T03 [touches: scripts/gates] a lane step, scripts/gates\n\
                     - [ ] T04 [touches: docs/other.md] a page of docs/other.md\n\
                     - [ ] GM review (make gm-reviewed F=9001)\n";

// Asserts SMALL_FILING_TOLD_TO_FOLD.told_never_refused.
#[test]
fn a_filing_naming_an_open_task_s_files_is_told_that_task_and_filed() {
    let (_dir, root) = quick_repo("task-add-fold");
    task_files(&root.join("specs/open/features/9001-x"), TASKS);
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
            .contains("open T02 both name rust/gate/crates/task"),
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
    // `FILES=` alone, which the third task's header names
    let said = file(
        "a script's exit",
        &[("TASK_FILES", "scripts/gates/karo-gate.sh Makefile")],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("open T03 both name scripts/gates"),
        "{}",
        said.stdout
    );
    // a filing that touches no open task's files: as before
    let said = file("something in research/other.md", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("open T0"), "{}", said.stdout);
    // each filed: three open boxes beside the fixture's three
    let tasks = super::super::tests::listed(&root);
    assert_eq!(tasks.matches("- [ ] T").count(), 6, "{tasks}");
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.told_never_refused.
#[test]
fn a_refused_filing_or_one_naming_no_path_is_said_as_before_and_a_long_list_is_cut() {
    let dir = crate::held::repo("task-add-fold-told");
    let root = crate::tests::root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let mut boxes = String::new();
    for n in 1..=7 {
        let _ = writeln!(
            boxes,
            "- [ ] T0{n} [touches: scripts/gates/a.sh] edits scripts/gates/a.sh"
        );
    }
    task_files(&root.join("specs/open/features/9001-x"), &boxes);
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

// A note takes no SECTION= and no RESEARCH=physical, and a task's file gone while quick ran is raised, not made again.
#[test]
fn a_note_takes_no_section_and_a_file_gone_while_quick_ran_is_said() {
    let (_dir, root) = quick_repo("task-add-fold-gone");
    let own = "specs/open/features/9001-x/tasks/F9001.T02.md";
    put(
        &root,
        own,
        "---\nid: F9001.T02\ntitle: two\ntype: Lane\n---\n",
    );
    put(&root, "section.md", "x\n");
    landed(&root);
    let fold = |args: &[&str]| {
        let env = env_of(&[("TASK_FOLD_INTO", "T02")]);
        super::super::cli_with(&words(args), &root, "a note", &env)
    };
    let (sectioned, physical) = (
        &["9001", "--section", "section.md"],
        &["9001", "--physical"],
    );
    for args in [&sectioned[..], &physical[..]] {
        let said = fold(args);
        let why = "takes no SECTION= and no RESEARCH=physical";
        assert!(
            said.code == 2 && said.stderr.contains(why),
            "{}",
            said.stderr
        );
    }
    one_check("gone", move |at| {
        std::fs::remove_file(at.join(own)).unwrap();
        (1, "red\n".to_owned())
    });
    let said = fold(&["9001"]);
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(said.stderr.contains("F9001.T02.md"), "{}", said.stderr);
}

// Where the task is a file of its own the note goes into that file's text, before what a plan review judges; a red `make quick` takes it
// out again, and a finished task or one whose file cannot be read takes none.
// Asserts SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task.
#[test]
fn a_finding_is_folded_into_a_task_s_own_file() {
    let (_dir, root) = quick_repo("task-add-fold-file");
    let own = |id: &str| format!("---\nid: F9001.{id}\ntitle: a step\ntype: Lane\n---\n\nWhy.\n");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 one\n");
    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T02.md",
        &own("T02"),
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks/closed/F9001.T03.md",
        &own("T03"),
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T04.md",
        "no header\n",
    );
    landed(&root);
    let fold = |title: &str, into: &str, more: &[(&str, &str)]| {
        let env = [&[("TASK_FOLD_INTO", into)], more].concat();
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let read = |name: &str| {
        std::fs::read_to_string(root.join("specs/open/features/9001-x").join(name)).unwrap()
    };
    let said = fold("a quote", "T02", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let told = "folded into T02 - a note in its file specs/open/features/9001-x/tasks/F9001.T02.md";
    assert!(said.stdout.contains(told), "{}", said.stdout);
    let noted = own("T02").replace("Why.", "      folded in: a quote\n\nWhy.");
    assert_eq!(read("tasks/F9001.T02.md"), noted);
    assert!(!root.join("specs/open/features/9001-x/tasks.md").exists());
    // a finished task and an unknown one
    for into in ["T03", "T09"] {
        let said = fold("late", into, &[]);
        let why = format!("{into} is no open task of 9001-x");
        assert!(
            said.code == 2 && said.stderr.contains(&why),
            "{}",
            said.stderr
        );
    }
    assert!(!root.join("specs/open/features/9001-x/tasks.md").exists());
    let said = fold("lost", "T04", &[]);
    assert!(
        said.stderr.contains("its first line is not"),
        "{}",
        said.stderr
    );

    crate::held::one_check("specs", |at| {
        let text =
            std::fs::read_to_string(at.join("specs/open/features/9001-x/tasks/F9001.T02.md"))
                .unwrap();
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
// coordinator's tree: a file changed whole.
// Asserts SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task.
#[test]
fn a_standalone_task_takes_a_note_and_what_a_note_wrote_is_named() {
    let (_dir, root) = quick_repo("task-add-fold-alone");
    let home = "specs/open/standalone-tasks";
    let own = "---\nid: S1\ntitle: a step\ntype: Lane\n---\n\nWhy.\n";
    let s1 = root.join(home).join("S1.md");
    put(&root, &format!("{home}/S1.md"), own);
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 one\n");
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
        had = now;
    }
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
