// A FIX MADE BY HAND, from its landing to its task: its first look lays it down, the watchdog's step starts the reviewer and notes its end,
// and what the reviewer blocked waits for promotion's runner to file.

use karo_gate_lane_watch::watchdog::looks::asked;
use karo_gate_process_checks::checks::process_idents::looks::take::World as Looks;
use karo_gate_process_checks::checks::process_idents::looks::{asking, kept};

use super::{World, DEVELOP};

// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_hand_fix_goes_from_its_landing_to_a_task() {
    let w = World::new("flow-hand-fix");
    let tip = w.tip(DEVELOP);
    let lane = karo_text::names::lane_dir(&w.common);
    std::fs::create_dir_all(&lane).unwrap();
    let line = format!(
        "{{\"utc\":\"2026-12-01T00:00:00Z\",\"event\":\"promoted\",\"develop\":\"{tip}\"}}\n"
    );
    std::fs::write(lane.join(karo_text::names::LANE_LOG), line).unwrap();
    let fixes = w.common.join("karo-hand-fixes");
    std::fs::create_dir_all(&fixes).unwrap();
    let keep = |verdict: &str| {
        let row = format!(
            r#"{{"commit": "{tip}", "kept": "2026-12-01T00:00:00Z", "subject": "a fix", "rule": "none: a slip", "verdict": {verdict}}}"#
        );
        std::fs::write(fixes.join("fix.json"), row).unwrap();
    };
    keep("null");
    let now = karo_os::iso::epoch("2026-12-01T04:00:00Z");
    let looks = Looks {
        tree: &w.coordinator,
        common: &w.common,
        now,
        before: None,
        run: &|target| Some(target.to_owned()),
        file: &|_| Ok(()),
    };
    assert!(asking::step(&looks).unwrap().contains("1 hand fix(es)"));
    let proc = w.common.join("no-proc");
    let start = |agent: &str, prompt: &str| {
        assert_eq!(agent, "rule-check");
        assert!(prompt.contains(&tip));
        // the reviewer records its verdict as it works
        keep(
            r#"{"verdict": "BLOCKED", "process_rule": [{"rule": "SOME_RULE.one"}], "decisions": [{"summary": "the rule", "ruling": "NOT LEGITIMATE", "why": "it fits"}]}"#,
        );
        Ok(karo_gate_lane_dispatch::dispatch::Sent {
            pid: 3_000_000_000,
            log: proc.clone(),
        })
    };
    asked::step(&w.common, &proc, now, &start);
    asked::step(&w.common, &proc, now, &start);
    assert_eq!(kept::read(&w.common, kept::HAND)["state"], kept::ENDED);
    assert_eq!(asking::step(&looks).unwrap(), "");
    let filed = karo_lane_facts::watch_filing::waiting(&w.common);
    assert_eq!(filed.len(), 1);
    assert_eq!(filed[0].rule, "changes SOME_RULE.one");
}
