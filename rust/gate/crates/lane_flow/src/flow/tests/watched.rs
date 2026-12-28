// WHAT THE WATCHDOG FOUND THAT ONLY HAS TO BE FILED, THROUGH THE FLOW: the watch leaves a slow hook for the runner and wakes nobody, T01's
// hand-in is promoted, and the hook's task stands on `staging`; found again, its figures are a note in that task. The filing program is
// `again.rs`'s stand-in.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_lane_watch::watchdog::{filing, Finding};
use l7r_lane_facts::watch_filing::{waiting, Filing};
use serde_json::json;

use super::again::{another, file, TASK};
use super::{handed, World, STAGING};

// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_slow_hook_goes_from_the_watch_to_a_task_on_staging_and_then_a_note_in_it() {
    let w = World::new("flow-watched");
    let gate = w.root.parent().unwrap().join("gate.sh");
    l7r_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    l7r_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        l7r_os::testkit::says(said.code, &said.stdout)
    });
    std::fs::create_dir_all(w.common.join("l7r-lane")).unwrap();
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
}
