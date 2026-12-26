// `l7r-gate own-split`: a bundle's own uncommitted files, a file no task's line names, a sectioned file and another task's, from a world,
// and its command line over a real repository.

use l7r_gate_core::ci::fixtures::put;

use super::{cli, split, World};
use crate::tests::{held_repo, root_of};

const NOW: &str = "2026-11-27T10:00:00Z";

fn edit(path: &str, task: &str) -> String {
    format!("{{\"t\":\"{NOW}\",\"ev\":\"PostToolUse\",\"tool\":\"Edit\",\"cat\":\"edit\",\"path\":\"/c/{path}\",\"task\":\"{task}\"}}\n")
}

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_bundle_s_own_files_are_named_apart_from_another_task_s_and_no_task_s() {
    let dirty = [
        "a.md",
        "b.md",
        "both.md",
        "gen.svg",
        "specs/open/features/461-x/plan.md",
        // a rolled-over part of the plan, sectioned as plan.md is
        "specs/open/features/461-x/plan/01-t1.md",
        // ...and of the open tasks, as tasks.md is
        "specs/open/features/461-x/tasks/01-t1.md",
        "c.md",
        "twice.md",
    ];
    let mine = [
        edit("a.md", "T1"),
        edit("both.md", "T1"),
        edit("both.md", "T2"),
        edit("b.md", "T2"),
        // a bundle of two: T3's line is the bundle's too
        edit("c.md", "T3"),
        // the bundle's line in a sectioned file: no one's
        edit("specs/open/features/461-x/plan.md", "T1"),
        edit("specs/open/features/461-x/plan/01-t1.md", "T1"),
        edit("specs/open/features/461-x/tasks/01-t1.md", "T1"),
        edit("twice.md", "T2"),
    ]
    .concat();
    let w = World {
        root: "/c",
        feature: "461",
        dirty: dirty.iter().map(|s| (*s).to_owned()).collect(),
        log: "",
        events: vec![
            // the same number under another feature is another task's; a task under two features is named once
            (
                "449-y".to_owned(),
                [
                    edit("a.md", "T9"),
                    edit("twice.md", "T2"),
                    edit("c.md", "T1"),
                ]
                .concat(),
            ),
            ("461-x".to_owned(), mine),
        ],
        now: l7r_os::iso::parse(NOW).unwrap(),
    };
    assert_eq!(
        split(&w, "T1,T3"),
        "own\ta.md\nown\tboth.md\nown\tc.md\nunnamed\tgen.svg\nother\tT2: b.md twice.md\n"
    );
}

#[test]
fn the_command_reads_the_clone_and_prints_its_split() {
    let usage = cli(&words(&["only"]));
    assert_eq!(
        (
            usage.code,
            usage.stderr.starts_with("usage: l7r-gate own-split")
        ),
        (2, true)
    );
    let dir = held_repo("own-split");
    let root = root_of(&dir);
    let top = root.to_string_lossy().into_owned();
    put(&root, "mine.md", "x\n");
    put(&root, "made.md", "x\n");
    let events = dir.join("events");
    let line = edit("mine.md", "T5")
        .replace(NOW, &crate::utc_text(crate::now_secs()))
        .replace("/c/", &format!("{top}/"));
    put(&events, "9001-x.jsonl", &line);
    // a dot file and a file of another kind are no event log
    let made = line.replace("mine.md", "made.md");
    put(&events, ".9001-x.jsonl", &made);
    put(&events, "9001-x.txt", &made);
    let ev = events.to_string_lossy().into_owned();
    let got = cli(&words(&[&top, &ev, "9001", "T5"]));
    assert_eq!(
        (got.code, got.stdout.as_str()),
        (0, "own\tmine.md\nunnamed\tmade.md\n")
    );
    // a root that is no repository: exit 1, its failure on stderr
    let bare = dir.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    let b = bare.to_string_lossy().into_owned();
    let nogit = cli(&words(&[&b, &ev, "9001", "T5"]));
    assert_eq!(
        (
            nogit.code,
            nogit.stderr.starts_with("own-split: git status")
        ),
        (1, true)
    );
}
