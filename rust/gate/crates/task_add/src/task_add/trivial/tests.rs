// A trivial finding is no task (468 T152): two of the 14 trivial filings since 2026-12-03 02:00Z replayed - 468 T96 (a clippy
// `doc_markdown` red) and 472 T36 (an unused `#[must_use]` return) - each refused through `make task-add`, nothing written; a real
// defect naming a lint past its head (468 T109) filed; the escape files one.

use l7r_gate_core::ci::fixtures::put;

use super::{class, refusal, ESCAPE};
use crate::tests::{env_of, repo, root_of};

const T96: &str = "clippy doc_markdown red in rust/guard/shared/queue/src/builder_queue/gm.rs lines 19 and 118 (GUARD_EDIT_OK unbackticked in doc comments, from T90 f341a4eae2)";
const T36: &str = "unused #[must_use] return of marks::end_in at rust/gate/crates/task_brief/src/builder_done/withdrawn.rs:26 (468 T104, ba9424f8a6) warns at every build of the task crate";
const T109: &str = "a gate's lint list understates a batch: lane-124's gate (lane-124.beside-1.log) named ~40 crates 'could not compile' because l7r_shared's own clippy denials (gm.rs doc_markdown, lane.rs match_same_arms/format_collect) stopped every dependent crate's clippy";
const T152: &str = "[bugfix] trivial findings still become tasks of their own: 14 of 103 filed since 2026-12-03 02:00Z were lint, wording, doc or test nits (468 T96, T101, T102, T112, T113, T125)";
const T87: &str = "`plan_gate.archivable` reads a block by its exact digest while the decide guard forgives a typo-scale change (T81), so T81's own ticked sections stayed in plan.md";
const T113: &str = "the tier review of batch lane-125: the fix-up 48c4a2da2d's own finding f183 (prose, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - a doc line misplaced";

#[test]
fn a_title_opening_on_a_lint_a_wording_or_a_prose_finding_is_trivial_and_one_naming_a_lint_past_its_head_is_not(
) {
    assert_eq!(class(T96).as_deref(), Some("clippy"));
    assert_eq!(class(T36).as_deref(), Some("must_use"));
    assert_eq!(class(T113).as_deref(), Some("prose"));
    assert_eq!(
        class(&format!("[bugfix] [blocking] {T96}")).as_deref(),
        Some("clippy")
    );
    let usage = "make pool-hold's usage line says TASKS=\"<feature> T<n> ...\"";
    assert_eq!(class(usage).as_deref(), Some("usage line"));
    assert_eq!(class(T109), None);
    assert_eq!(
        class("the lane's lint head start hangs on a crate with no lint"),
        None
    );
    assert_eq!(class("a typology of repairs"), None);
    assert_eq!(class(T152), None);
    assert_eq!(class(T87), None);
    assert_eq!(
        class("A typo in the lane runner's stop line").as_deref(),
        Some("A typo in")
    );
    assert_eq!(
        class("the wording of make lane's owed line").as_deref(),
        Some("the wording of")
    );
}

#[test]
fn make_task_add_refuses_a_trivial_title_writing_nothing_and_its_escape_files_it() {
    let dir = repo("trivial-refusal");
    let root = root_of(&dir);
    put(&root, "specs/468-x/tasks.md", "- [ ] T01 a\n");
    let words = vec!["468".to_owned()];
    let none = env_of(&[]);
    for title in [T96, T36] {
        let r = super::super::cli_with(&words, &root, title, &none);
        let out = format!("{}{}", r.stdout, r.stderr);
        assert_eq!(r.code, 2, "{out}");
        assert!(r.stderr.contains("reads as a trivial finding"), "{out}");
        assert!(r.stderr.contains("TRIVIAL_TASK_OK=\"<why>\""), "{out}");
    }
    let tasks = std::fs::read_to_string(root.join("specs/468-x/tasks.md")).unwrap();
    assert_eq!(tasks, "- [ ] T01 a\n");
    let short = env_of(&[(ESCAPE, "x")]);
    assert!(refusal(T96, &short).is_some());
    let given = env_of(&[(ESCAPE, "the lint sits in another feature's frozen file")]);
    assert!(refusal(T96, &given).is_none());
    assert!(refusal(T109, &none).is_none());
}
