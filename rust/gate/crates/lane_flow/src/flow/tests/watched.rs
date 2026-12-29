// WHAT THE WATCHDOG FOUND THAT ONLY HAS TO BE FILED, THROUGH THE FLOW: the watch leaves a slow hook for the runner and wakes nobody, T01's
// hand-in is promoted, and the hook's task stands on `staging`; found again, its figures are a note in that task. The filing program is
// `again.rs`'s stand-in.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_lane_watch::watchdog::{filing, Finding};
use karo_lane_facts::watch_filing::{waiting, Filing};
use serde_json::json;

use super::again::{another, file, TASK};
use super::{handed, World, DEVELOP, STAGING};

// The filing program: `again.rs`'s stand-in.
fn filing_program(w: &World) {
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    karo_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        karo_os::testkit::says(said.code, &said.stdout)
    });
}

// A CRATE PAST ITS NUMBER OF TESTS ON THE REAL GIT: its batch is promoted, and the crate is one task on `staging` though the next says it too.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_crate_with_too_many_tests_on_the_real_git_is_promoted_and_filed_once() {
    let w = World::new("flow-git-tests");
    filing_program(&w);
    let line = "rust-checks: GIT TESTS {\"crate\":\"notes\",\"modules\":[[\"m::tests\",6,5]]}\n";
    let run = |_: &Path, _: &str| (0, line.to_owned());
    handed(&w.hand_in());
    assert!(w.promote_saying(&run));
    for name in ["two", "three"] {
        another(&w, name);
        assert!(w.promote_saying(&run));
    }
    let task = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(task.contains("\nwatch: git-tests notes\n"), "{task}");
    assert!(!task.contains("folded in:"), "{task}");
    assert_eq!(waiting(&w.common), Vec::new());
}

// A BUILDERS' STEP ITS LIST DOES NOT COVER, over two hand-ins in one snapshot: both reach `develop`, and the step is one task on `staging`.
// Would catch every finished change held for a row nobody has read, as check-4461 held 90.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_builders_step_with_no_verdict_is_promoted_with_all_beside_it_and_filed_once() {
    let w = World::new("flow-builders-step");
    filing_program(&w);
    let line =
        "check-builder-steps: TO FILE {\"step\":\"brief\",\"what\":\"no reader has adopted it\"}\n";
    let run = |_: &Path, _: &str| (0, line.to_owned());
    handed(&w.hand_in());
    another(&w, "two");
    assert!(w.promote_check("builder-steps", &run));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    for name in ["three", "four"] {
        another(&w, name);
        assert!(w.promote_check("builder-steps", &run));
    }
    let task = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(task.contains("\nwatch: builders-step brief\n"), "{task}");
    // Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
    assert!(task.contains("\ntype: Lane, Token-efficiency\n"), "{task}");
    assert!(!task.contains("folded in:"), "{task}");
    assert_eq!(waiting(&w.common), Vec::new());
}

// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_slow_hook_goes_from_the_watch_to_a_task_on_staging_and_then_a_note_in_it() {
    let w = World::new("flow-watched");
    filing_program(&w);
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    let left = |note: &str| {
        let one = Filing {
            key: "slow-hook Stop a-hooks".to_owned(),
            mark: "slow-hook a-hooks".to_owned(),
            hook: "a-hooks".to_owned(),
            title: "a-hooks ends in under 3 s".to_owned(),
            note: note.to_owned(),
            asks: "Find it.".to_owned(),
            benefit: "1.0 min/day, counted".to_owned(),
            ..Filing::default()
        };
        let found = Finding {
            kind: "slow-hook",
            line: "watchdog: slow".to_owned(),
            evidence: filing::with(json!({}), &[one]),
        };
        assert_eq!(filing::left(&w.common, 1.0, vec![found]).unwrap(), []);
        assert_eq!(waiting(&w.common).len(), 1);
    };
    left("3 of 9");
    handed(&w.hand_in());
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    let task = || git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(
        task().contains("\nwatch: slow-hook a-hooks\n"),
        "{}",
        task()
    );
    left("8 of 20");
    another(&w, "two");
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    assert!(task().contains("folded in: 8 of 20"), "{}", task());
    let status = git(&w.coordinator, &["status", "--porcelain", "--", "specs"]);
    assert_eq!((status.as_str(), waiting(&w.common)), ("", Vec::new()));
    // the task is closed by hand, and a finding that had waited since before it was filed is settled by it, no second task filed
    // Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(lane.join("specs/closed/standalone-tasks")).unwrap();
    git(&lane, &["mv", TASK, "specs/closed/standalone-tasks/S5.md"]);
    git(&lane, &["commit", "-qm", "900: S5 closed"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    left("9 of 30");
    let kept = w
        .common
        .join("karo-lane/to-file/slow-hook-Stop-a-hooks.json");
    let mut held: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&kept).unwrap()).unwrap();
    held["kept"] = 0.into();
    std::fs::write(&kept, held.to_string()).unwrap();
    another(&w, "three");
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    let open = git(&w.root, &["ls-tree", "--name-only", STAGING, TASK]);
    assert_eq!((open.as_str(), waiting(&w.common)), ("", Vec::new()));
}
