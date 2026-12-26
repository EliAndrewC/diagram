// `make tick` of a feature's last building task, where what is left only looks something up.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::tick::tick;
use super::{World, STAGED};

const LOOKUP: &str = "specs/open/features/451-x/tasks/F451.T12.md";

// A clone at `knob` whose feature 451 has T9 its one building task left and T12 a lookup, its report written where `reported`.
fn looking(tag: &str, knob: &str, reported: bool) -> World {
    let w = World::new(tag, knob);
    let lookup = "---\nid: F451.T12\ntitle: how long a hut ran\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    put(&w.root, LOOKUP, lookup);
    put(&w.root, "specs/task-map.tsv", "");
    put(
        &w.root,
        "specs/open/standalone-tasks/S1.md",
        "---\nid: S1\ntitle: a task\ntype: Lane\n---\n\nWhy.\n",
    );
    if reported {
        put(&w.root, "specs/open/features/451-x/report.md", "# r\n");
    }
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451: T12 filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    w
}

// The hand tick of a feature's last building task makes its lookup standalone in the tick's own commit, and leaves the session's edit of
// another task's file where it stands.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_that_leaves_only_lookups_files_them_as_standalone_in_its_commit() {
    let w = looking("tick-lookups", STAGED, true);
    let mine = "specs/open/standalone-tasks/S1.md";
    put(
        &w.root,
        mine,
        "---\nid: S1\ntitle: a task\ntype: Lane\n---\n\nWhy, edited.\n",
    );
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let all = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING, "specs"]);
    assert!(!all.contains(LOOKUP), "{all}");
    let of = |path: &str| git(&w.root, &["show", &format!("{STAGING}:{path}")]);
    let moved = of("specs/open/standalone-tasks/S2.md");
    assert!(moved.contains("moved-from: F451.T12"), "{moved}");
    let map = of("specs/task-map.tsv");
    assert!(map.contains("451 T12"), "{map}");
    assert!(!of(mine).contains("edited"), "{}", of(mine));
    let left = format!("tick: left uncommitted, not the tick's own: {mine}");
    assert!(said.stdout.contains(&left), "{}", said.stdout);
}

// Off `staged` the move is made too, and left uncommitted as the tick is. A feature that owes a measurement refuses the tick, with every
// file, the index and `staging` as they were, the report written for it among them.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_off_staged_lets_them_go_and_a_refused_one_writes_nothing() {
    let origin = "{\"hand-in-base\": {\"state\": \"origin\"}}\n";
    let w = looking("tick-lookups-origin", origin, true);
    let head = w.rev("HEAD");
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(w.root.join("specs/open/standalone-tasks/S2.md").is_file());
    assert!(!w.root.join(LOOKUP).exists());
    assert_eq!(w.rev("HEAD"), head);

    let w = looking("tick-lookups-refused", STAGED, false);
    let carries = "# Y\n\n`Carried: SC-001 -> 451 speed`\n";
    put(&w.root, "specs/open/features/452-y/spec.md", carries);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "452: a measurement carried"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let (head, was) = (w.rev("HEAD"), w.rev(STAGING));
    let clean = git(&w.root, &["status", "--porcelain"]);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr.contains("452-y's SC-001 is carried here"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&w.root, &["status", "--porcelain"]), clean);
    assert_eq!((w.rev("HEAD"), w.rev(STAGING)), (head, was));
}

// The hand tick of a feature's last task writes the report its close asks for, and the tick's own commit takes it to `staging`; one that
// cannot be written refuses the tick with nothing left behind.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_last_tick_writes_the_report_and_files_it() {
    let w = looking("tick-report", STAGED, false);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let all = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING, "specs"]);
    assert!(
        all.contains("specs/closed/features/451-x/report.md"),
        "{all}"
    );
    // a directory where the report's parts are named
    let w = looking("tick-report-refused", STAGED, false);
    std::fs::create_dir_all(w.root.join("specs/open/features/451-x/report.md")).unwrap();
    let was = w.rev(STAGING);
    let said = tick(&w.root, "T9");
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr
            .contains("T9 is 451's last open task, and its report could not be written"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), was);
}
