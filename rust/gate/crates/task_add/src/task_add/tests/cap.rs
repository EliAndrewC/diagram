// `make task-add` refuses a feature's 100th task, counting every id it holds, and any task in a Closed feature, nothing written. It
// names the feature's successors or, with none, the claim of one; a feature at its cap is said to stay open, and no close-out is
// asked of it.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use std::fmt::Write as _;

use super::asks::{by_hand, laid, last, ANSWERS};
use super::env_of;
use super::own_file::changed;
use super::{landed, quick_repo, words};

// A feature 9001 whose tasks.md holds `n` boxes T01.. (every other one ticked) and whose spec reads `spec`, committed.
fn feature_of(
    tag: &str,
    n: usize,
    spec: &str,
) -> (karo_gate_task_tree::told::Told, std::path::PathBuf) {
    let (dir, root) = quick_repo(tag);
    let mut boxes = String::new();
    for i in 1..=n {
        let mark = if i % 2 == 0 { "x" } else { " " };
        let _ = writeln!(boxes, "- [{mark}] T{i:02} task {i}");
    }
    task_files(&root.join("specs/open/features/9001-x"), &boxes);
    put(&root, "specs/open/features/9001-x/plan.md", "");
    put(&root, "specs/open/features/9001-x/spec.md", spec);
    landed(&root);
    (dir, root)
}

fn add(root: &std::path::Path, title: &str) -> crate::Reply {
    super::super::cli_with(&words(&["9001"]), root, title, &env_of(&[]))
}

fn tasks(root: &std::path::Path) -> String {
    super::listed(&root)
}

// Asserts FEATURE_TASK_CAP.task_cap.
// Asserts FEATURE_TASK_CAP.full_left_open.
#[test]
fn a_feature_of_99_tasks_is_refused_its_100th_its_successors_named() {
    let (_dir, root) = feature_of(
        "task-add-cap-99",
        99,
        "# X\n\n**Status**: Open\n**Successors**: 9002, 9003\n",
    );
    let before = tasks(&root);
    let said = add(&root, "one too many");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(said.stderr, "task-add: refused, nothing written - 9001-x holds 99 tasks (every id it has filed, open, done or withdrawn), so this would be its 100th: TASK_CAP is 100 (489 D2, FR-001). File it in a successor its spec's **Successors**: line names - 9002, 9003 - `make task-add F=9003` (the last one whose spec is not Closed, 489 D1). 9001-x stays open: it takes no more tasks and closes when its own are done (the GM, 2026-12-19)\n");
    assert!(
        !said.stderr.contains("task-move") && !said.stderr.contains("close 9001-x"),
        "{}",
        said.stderr
    );
    assert_eq!(tasks(&root), before);
}

// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_feature_of_98_tasks_files_its_99th() {
    let (_dir, root) = feature_of("task-add-cap-98", 98, "# X\n\n**Status**: Open\n");
    let said = add(&root, "the last one");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(tasks(&root).contains("- [ ] T99 [rule: unsettled] the last one\n"));
}

// Asserts FEATURE_TASK_CAP.task_cap.
// Asserts FEATURE_TASK_CAP.full_left_open.
#[test]
fn at_the_cap_with_no_successor_the_claim_of_one_is_the_route() {
    let (_dir, root) = feature_of("task-add-cap-none", 120, "# X\n\n**Status**: Open\n");
    let said = add(&root, "one too many");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(said.stderr, "task-add: refused, nothing written - 9001-x holds 120 tasks (every id it has filed, open, done or withdrawn), so this would be its 121st: TASK_CAP is 100 (489 D2, FR-001). Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there. 9001-x stays open: it takes no more tasks and closes when its own are done (the GM, 2026-12-19)\n");
    assert!(
        !said.stderr.contains("task-move") && !said.stderr.contains("preferred"),
        "{}",
        said.stderr
    );
}

// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_reserved_id_counts_toward_the_cap() {
    let (_dir, root) = feature_of(
        "task-add-cap-reserved",
        98,
        "# X\n\n**Status**: Open\n**Successors**: 9002\n",
    );
    let common = super::common_of(&root);
    std::fs::write(common.join(super::super::id::RESERVED), "9001-x T99\n").unwrap();
    let said = add(&root, "one too many");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains(" holds 99 tasks "), "{}", said.stderr);
}

// The ids the task map records as moved out of a feature are not counted: its 99 boxes, two of them moved out, let a 100th be
// filed. A map line of another feature, or one moving a task into it, subtracts nothing.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_task_moved_out_does_not_count_toward_the_cap() {
    let (_dir, root) = feature_of(
        "task-add-cap-moved",
        99,
        "# X\n\n**Status**: Open\n**Successors**: 9002\n",
    );
    let map = "9001 T03\t9002 T01\t2026-12-17\n9001 T05a\t9002 T02\t2026-12-17\n9003 T07\t9001 T40\t2026-12-17\n";
    put(&root, karo_records::features::moved::MAP, map);
    let said = add(&root, "room again");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(tasks(&root).contains("- [ ] T100 [rule: unsettled] room again\n"));
}

// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_closed_successor_is_passed_over_for_the_last_open_one() {
    let (_dir, root) = feature_of(
        "task-add-cap-closed-succ",
        99,
        "# X\n\n**Status**: Open\n**Successors**: 9002, 9003\n",
    );
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put(
        &root,
        "specs/open/features/9003-z/spec.md",
        "# Z\n\n**Status**: Done 2026-12-17\n",
    );
    let said = add(&root, "one too many");
    assert!(said.stderr.ends_with(" - 9002, 9003 - `make task-add F=9002` (the last one whose spec is not Closed, 489 D1). 9001-x stays open: it takes no more tasks and closes when its own are done (the GM, 2026-12-19)\n"), "{}", said.stderr);
    // every successor closed: the line named, no command
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Withdrawn\n",
    );
    let said = add(&root, "one too many");
    assert!(said.stderr.ends_with(" - 9002, 9003 - every one of them Closed: claim a further successor (`make claim SLUG=<slug>`) and record it on that line by a spec amendment (489 D3). 9001-x stays open: it takes no more tasks and closes when its own are done (the GM, 2026-12-19)\n"), "{}", said.stderr);
}

// The cap moved and nothing else: a feature of 98 is refused its 99th at a cap of 99 and files it at 100.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_changed_cap_is_the_cap() {
    let (_dir, root) = feature_of("task-add-cap-moved", 98, "# X\n\n**Status**: Open\n");
    let d = root.join("specs/open/features/9001-x");
    let said = super::super::cap::refusal_at(&d, 99).unwrap();
    assert!(said.stderr.contains("holds 98 tasks (every id it has filed, open, done or withdrawn), so this would be its 99th: TASK_CAP is 99 "), "{}", said.stderr);
    assert!(super::super::cap::refusal_at(&d, 100).is_none());
}

#[test]
fn ordinals_read_as_english_writes_them() {
    let ordinal = super::super::cap::ordinal;
    let got: Vec<String> = [100, 101, 102, 103, 111, 112, 113, 121, 122, 123]
        .into_iter()
        .map(ordinal)
        .collect();
    assert_eq!(
        got,
        [
            "100th", "101st", "102nd", "103rd", "111th", "112th", "113th", "121st", "122nd",
            "123rd"
        ]
    );
}

// A conversion's close-out counts toward the cap as any task does. It is filed in its feature while there is room, else in the last
// successor with room, and once only; with room in none it is refused, nothing written, the claim of a successor named.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_close_out_is_filed_under_the_cap_or_in_the_last_successor_with_room() {
    let spec = "# X\n\n**Status**: Open\n**Successors**: 9002, 9003\n";
    let file = |root: &std::path::Path| {
        let of = ("9001", "T01", "X_Y");
        let utc = "2026-12-22T06:00:00Z";
        let d = root.join("specs/open/features/9001-x");
        super::super::close_out::filed((root, &d), of, utc, &env_of(&[]))
    };
    let (_dir, root) = feature_of("close-out-room", 98, spec);
    let own = file(&root).unwrap().0;
    assert_eq!(own, ("9001".to_owned(), "T99".to_owned()));

    let (_dir, root) = feature_of("close-out-full", 99, spec);
    let before = tasks(&root);
    let why = file(&root).unwrap_err();
    assert!(why.starts_with("the close-out of 9001 T01 has nowhere to be filed - task-add: refused, nothing written"), "{why}");
    put(&root, "specs/open/features/9002-y/spec.md", "# Y\n");
    task_files(&root.join("specs/open/features/9002-y"), "- [ ] T01 one\n");
    put(
        &root,
        "specs/open/features/9003-z/spec.md",
        "# Z\n\n**Status**: Withdrawn\n",
    );
    put(&root, "specs/open/features/9003-z/tasks.md", "");
    let (own, said) = file(&root).unwrap();
    assert_eq!(own, ("9002".to_owned(), "T02".to_owned()));
    let task = std::fs::read_to_string(root.join("specs/open/features/9002-y/tasks/F9002.T02.md"))
        .unwrap();
    let fields = "kind: docs/tooling\nprocedure: close-out\nresearch: rendering\n";
    let whole = task.contains(fields) && task.contains("title: the close-out of 9001 T01, ");
    assert!(whole, "{task}");
    assert!(
        said.contains("9002 T02 filed, the close-out of 9001 T01"),
        "{said}"
    );
    assert_eq!(file(&root).unwrap(), (own, String::new()));
    assert_eq!(tasks(&root), before);
}

// Would catch: a feature that takes no task leaving its filer with no command to run, one that loses a word given, and one refused in its
// turn for the bare wait of its title.
// Asserts FEATURE_TASK_CAP.standalone_named.
#[test]
fn a_feature_that_takes_no_task_prints_the_standalone_filing_and_it_files() {
    let (_dir, root) = laid("asks-full");
    let mut boxes = String::new();
    for i in 1..=99 {
        boxes += &format!("- [ ] T{i:02} task {i}\n");
    }
    let spec = "# Z\n\n**Status**: Open\n";
    put(&root, "specs/open/features/9003-z/spec.md", spec);
    task_files(&root.join("specs/open/features/9003-z"), &boxes);
    landed(&root);
    let before = changed(&root);
    let title = "(waits: T07 lands) mend the hook's refusal";
    let env = [
        &ANSWERS[..],
        &[
            ("TASK_WAITS", "F9002.T01"),
            ("TASK_BUGFIX", "minor 2026-12-01"),
        ],
    ]
    .concat();
    let said = by_hand(&root, &["9003", "--bugfix"], title, &env);
    assert_eq!(said.code, 2);
    let whole = "make task-add FORM='file' KIND='local/tooling' PRIORITY='no' BLOCKING='0' BUGFIX='minor 2026-12-01' RESEARCH='rendering' LANDS_CODE='the hook'\\''s code' DOCS_MINUTES='0' TYPE='Hook' SORT='changed' SPEEDUP='no: it tells what a fault cost' RULE='none: a test'\\''s own task' WAITS='F9003.T07 F9002.T01' TITLE='mend the hook'\\''s refusal'";
    assert_eq!(last(&said), whole);
    let tail = format!("Or file it as a standalone task, which no cap counts:\n{whole}\n");
    assert!(said.stderr.contains("claim one first") && said.stderr.ends_with(&tail));
    // with no wait in its title the title and WAITS= stand as given
    let plain = by_hand(&root, &["9003"], "mend a hook", &env);
    assert!(last(&plain).ends_with(" WAITS='F9002.T01' TITLE='mend a hook'"));
    // a closed feature is answered alike, and a program, which has no one to run it, is given no line
    let program = super::super::cli_with(
        &words(&["9003"]),
        &root,
        "mend a hook",
        &crate::tests::env_of(&env),
    );
    assert!(program.stderr.contains("TASK_CAP is 100") && !program.stderr.contains("FORM="));
    let done = "# Z\n\n**Status**: Done 2026-12-17\n";
    put(&root, "specs/open/features/9003-z/spec.md", done);
    let closed = by_hand(&root, &["9003"], "mend a hook", &env);
    assert!(closed.stderr.contains("a Closed feature takes no task"));
    assert!(last(&closed).starts_with("make task-add FORM='file' KIND='local/tooling' "));
    put(&root, "specs/open/features/9003-z/spec.md", spec);
    assert_eq!(changed(&root), before);
    // the line as it was printed, run
    let waits = [
        ("TASK_WAITS", "F9003.T07 F9002.T01"),
        ("TASK_BUGFIX", "minor 2026-12-01"),
    ];
    let env = [&ANSWERS[..], &waits].concat();
    let title = "mend the hook's refusal";
    let filed = by_hand(&root, &["--form", "file", "--bugfix"], title, &env);
    assert_eq!(filed.code, 0, "{}", filed.stderr);
    assert!(filed.stdout.starts_with("task-add: S"), "{}", filed.stdout);
}
