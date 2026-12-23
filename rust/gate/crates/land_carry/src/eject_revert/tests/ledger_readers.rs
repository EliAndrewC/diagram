// The review ledger's readers pinned (461 T136, plan D21 step 3's rule (v); split out of `tests.rs` at the 1,000-line bar, 477
// T23).

use std::path::Path;

// 461 T136, plan D21 step 3's rule (v): A LEDGER ROW IS THE HISTORY OF A PASS THAT RAN, read by no check as a task's state - so the
// kept rows of an ejected change stay that history and nothing more. Pinned over the ledger's readers: every non-test source under
// `rust/` naming `review-ledger` (the file's own name, how each reader finds it; read 2026-11-28) or, since 484 T04, the folder's
// accessors `ledger::folder`, each with what it reads the rows
// for, none of them a task's state (ticked, landed, carried, on `develop`). A new reader fails this test until its reading is
// written here - and a reader that would take a row as a task's state is the rule broken, not a line to add.
const LEDGER_READERS: &[(&str, &str)] = &[
    (
        "rust/guard/shared/records/src/ledger/folder.rs",
        "the folder itself (484 T04): a row appended to its month's file, the month files joined and linted as rows, the newest moved to the next part past the bar (500 T97) - passes, not tasks",
    ),
    (
        "rust/gate/crates/land_filing/src/file_staged.rs",
        "no row read: a month file a write started filed with the coordinator's own files (484 T04)",
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/repairs/staged.rs",
        "a change's paths of the record left out of its deletions-only test, no row read (lane-85's tier review, f135)",
    ),
    (
        "rust/guard/tree_rules/src/guards/spec_commit_hooks.rs",
        "a spec-cycle commit's own paths: the ledger one it may carry, no row read (467 T32)",
    ),
    (
        "rust/guard/shared/records/src/features/touch.rs",
        "the started tasks whose edits a delta carries: the ledger a rider no task owns",
    ),
    (
        "rust/guard/tree_rules/src/guards/ledger_hooks.rs",
        "a commit's row short of a cell refused: the row's form",
    ),
    (
        "rust/guard/questions/src/guards/escalation_hooks.rs",
        "an escalation-check pass recorded: the pass's own row",
    ),
    (
        "rust/guard/session/src/guards/coordinator_hooks.rs",
        "no row read: the ledger named as one of the files the coordinator may write (461 T255)",
    ),
    (
        "rust/guard/shared/lane/src/coordinator.rs",
        "no row read: the ledger named in the coordinator's kept files, which make file-staged commits alone (462 T626)",
    ),
    (
        "rust/gate/crates/cohort/src/push.rs",
        "the push table's ledger-owed row: a check's pass with no row",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/census.rs",
        "the review census: rows counted by class",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/calibration.rs",
        "each reviewer's calibration: its runs' rows counted by class and acted-on line - runs, not tasks (479 T13)",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger.rs",
        "the ledger's lint, its rows written and read as rows",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger_passes.rs",
        "each pass's row owed or written: passes, not tasks",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger_passes/own_commit.rs",
        "the rows a cycle wrote committed alone onto HEAD's ledger: passes, not tasks (467 T42)",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger_passes/on_staging.rs",
        "staging's rows read beside a landing's own, answering its passes: passes, not tasks (486 T09)",
    ),
    (
        "rust/gate/crates/land_run/src/testkit.rs",
        "no row read: the landing's test clone is given a ledger file to carry (497 T92 moved it out of `tests.rs`)",
    ),
    (
        "rust/gate/crates/land_hand_in/src/hand_in/rows.rs",
        "a hand-in's passes' rows written into its tree: passes, not tasks (486 T09)",
    ),
    (
        "rust/gate/crates/land_run/src/rows_filed.rs",
        "a landing's owed rows written and filed onto staging: passes, not tasks (486 T09)",
    ),
    (
        "rust/gate/crates/land_filing/src/file_staged/plan_rows.rs",
        "the session's plan reviews' rows written into its filing: passes, not tasks (486 T09)",
    ),
    (
        "rust/gate/crates/land_filing/src/file_staged/replay.rs",
        "no row read: a part a merge rule wrote left out of the replay's dropped-change check by its name (500 T97)",
    ),
    (
        "rust/gate/crates/land_filing/src/file_staged/settled.rs",
        "no row read: a part a filing brings past the size bar, found by its name and bytes and handed to the roll-over (500 T97)",
    ),
    (
        "rust/gate/crates/arbiter/src/arbiter/bundle/reviews.rs",
        "the arbiter's bundle: the rows of a review's rounds, as history",
    ),
    (
        "rust/gate/crates/land_carry/src/eject_revert.rs",
        "the record kept by a revert: the file put back, never read",
    ),
    (
        "rust/gate/crates/task_tree/src/builder_tree/settled.rs",
        "no row read: the ledger's move named in a comment on following a renamed path to staging's name for it",
    ),
    (
        "rust/gate/crates/plan/src/plan/procedure/close/scope.rs",
        "a conversion's close-out: a commit's added lines held to the form of whole rows (490 T79); no row read for what it says of a task",
    ),
    (
        "rust/gate/crates/land_carry/src/take_main.rs",
        "the taking of main: the file merged by its rows",
    ),
    (
        "rust/gate/crates/land_run/src/take_tip.rs",
        "take-tip.sh's tests: a fixture's ledger, merged by its rows",
    ),
    (
        "rust/gate/crates/land_run/src/inproc.rs",
        "the landing's in-process fixture: a file written",
    ),
    (
        "rust/gate/crates/land_run/src/cheap.rs",
        "the first pass's ledger refusal: a check's pass with no row, and the file dirty",
    ),
    (
        "rust/gate/crates/land_carry/src/carry.rs",
        "the carry: the file merged by its rows",
    ),
    (
        "rust/gate/crates/land_carry/src/carry/ledger.rs",
        "the carry's row merge and its roll-over past the bar (500 T97): rows as lines",
    ),
    (
        "rust/gate/crates/land_carry/src/carry/overlap.rs",
        "a conflicted path's class (468 T42): its name only, no row read",
    ),
    (
        "rust/gate/crates/measure/src/preflight.rs",
        "the preflight's list of files a run reads",
    ),
    (
        "rust/gate/crates/measure_session/src/measure/review_yield.rs",
        "the review yield: rows counted for what passes found",
    ),
    (
        "rust/gate/crates/pages/src/runner/work.rs",
        "a page session's passes, each given its row",
    ),
    (
        "rust/gate/crates/measure_session/src/measure/tool_yield/records.rs",
        "the tool yield: rows counted",
    ),
    (
        "rust/gate/crates/pages/src/coord.rs",
        "a row linted before it is appended",
    ),
    (
        "rust/gate/crates/task_tick/src/tick/refusal.rs",
        "the tick's riders: the file never compared with main",
    ),
    (
        "rust/gate/crates/task_add/src/task_withdraw.rs",
        "no row read: a commit changing only the ledger (with specs/ and docs/process/audits/) is a record, never a task's code (464 T156)",
    ),
];

#[test]
fn no_reader_of_the_review_ledger_takes_a_row_as_a_task_s_state() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut found = Vec::new();
    let mut todo = vec![root.join("rust")];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && name != "tests" {
                    todo.push(path);
                }
                continue;
            }
            let is_test = name == "tests.rs" || name.ends_with("_tests.rs");
            if is_test || path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            // 484 T04: the ledger is a folder, which a reader finds through `l7r_records::ledger::folder`
            if text.contains("review-ledger") || text.contains("ledger::folder") {
                let rel = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                found.push(rel);
            }
        }
    }
    found.sort();
    let mut pinned: Vec<String> = LEDGER_READERS
        .iter()
        .map(|(f, _)| (*f).to_owned())
        .collect();
    pinned.sort();
    assert_eq!(found, pinned, "a reader of the review ledger (docs/records/review-ledger/) was added or removed: write what it reads the rows for in LEDGER_READERS - never a task's state (D21 step 3's rule (v))");
}
