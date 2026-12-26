// A filing that closes or reopens a feature takes its directory to the folder of its state, in the settled commit on `staging` (498
// FR-012): the coordinator's last tick, a Status line, a task filed on a closed feature. A closing that is held back leaves the feature
// where `staging` has it, once.

use l7r_gate_core::ci::fixtures::{git, put, task_file, tasks, tasks_done, tick};
use l7r_records::features::archive::size_row::BASELINE;

use super::super::super::branches::{DEVELOP, STAGING};
use super::super::file;
use super::{World, FAITHFUL_SPEC, STAGED};

const OPEN: &str = "specs/open/features/451-x";
const CLOSED: &str = "specs/closed/features/451-x";

// The size baseline's row of the feature's plan, at `home`.
fn row(home: &str) -> String {
    format!("{{\"file\":\"{home}/plan.md\",\"bytes\":3}}\n")
}

// The clone, 451 open with T2 its one open task, its report written where `report` says so.
fn world(tag: &str, knob: &str, report: bool) -> World {
    let w = World::new(tag, knob);
    std::fs::remove_file(w.root.join(task_file(OPEN, "T9"))).unwrap();
    tasks_done(&w.root, OPEN, &["T1 one"]);
    tasks(&w.root, OPEN, &["T2 two"]);
    put(&w.root, &format!("{OPEN}/plan.md"), "# Plan\n");
    put(&w.root, BASELINE, &row(OPEN));
    if report {
        put(&w.root, &format!("{OPEN}/report.md"), "# Report\n");
    }
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451 open"]);
    for branch in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", branch, "HEAD"]);
    }
    w
}

// What stands in the clone committed and filed; what the filing said.
fn filed(w: &World) -> String {
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451: the filing"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

// The folder `staging` has the feature in, the one place it stands, and the size row there.
fn stands(w: &World, home: &str) {
    let all = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", STAGING, "specs/"],
    );
    assert!(all.lines().all(|l| l.starts_with(home)), "{all}");
    assert!(all.contains(&format!("{home}/spec.md")), "{all}");
    let rows = git(&w.root, &["show", &format!("{STAGING}:{BASELINE}")]);
    assert_eq!(rows.trim(), row(home).trim());
}

#[test]
fn a_last_tick_filed_closes_the_feature_and_a_task_filed_on_it_opens_it_again() {
    let w = world("file-staged-shelf", STAGED, true);
    tick(&w.root, OPEN, &["T2"]);
    let said = filed(&w);
    let moved = "451-x is closed, so moved to specs/closed/features/";
    assert!(said.contains(moved), "{said}");
    stands(&w, CLOSED);
    let subject = git(&w.root, &["log", "-1", "--format=%s", STAGING]);
    assert!(subject.contains(moved), "{subject}");
    // the clone is on it, and a task filed there goes back with the feature
    tasks(&w.root, CLOSED, &["T3 three"]);
    let said = filed(&w);
    let moved = "451-x is open, so moved to specs/open/features/";
    assert!(said.contains(moved), "{said}");
    stands(&w, OPEN);
}

#[test]
fn a_status_line_that_closes_moves_the_feature_and_waits_for_the_promotion() {
    let knob =
        "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n";
    let w = world("file-staged-shelf-status", knob, true);
    let was = w.rev(DEVELOP);
    let spec = FAITHFUL_SPEC.replace("**Status**: Draft", "**Status**: Withdrawn - no need");
    put(&w.root, &format!("{OPEN}/spec.md"), &spec);
    let said = filed(&w);
    stands(&w, CLOSED);
    assert_eq!(w.rev(DEVELOP), was);
    let waits = "to specs/closed/features/451-x: docs/settings/md-size-baseline.jsonl names a file of it there";
    assert!(said.contains(waits), "{said}");
}

// Closed with no report.md, the feature is held back: `staging` keeps it in the open folder, its row with it, and nothing in the closed one.
#[test]
fn a_closing_held_back_leaves_the_feature_where_it_stood_once() {
    let w = world("file-staged-shelf-held", STAGED, false);
    tick(&w.root, OPEN, &["T2"]);
    let said = filed(&w);
    assert!(said.contains("held back"), "{said}");
    stands(&w, OPEN);
    assert!(super::holds_task(&w.root, STAGING, "T2"));
}
