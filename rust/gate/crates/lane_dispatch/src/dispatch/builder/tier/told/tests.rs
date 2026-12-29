// A repair of a task in work: its builder told, no second one started.

use karo_lane::tiers::{set, LANE_DISPATCH};
use karo_queue::builder_queue::repairs;
use serde_json::{json, Value};

use super::super::tests::{env_of, living, pool, repo, shell, BY};
use super::super::{brief_of, owe};
use crate::log;

// Would catch: a brief sent, and refused, for a repair whose task's builder is at work and was never told (r729); and that builder told of a
// repair it cannot take up in its tree.
// Asserts REPAIR_TREE_AT_ITS_REF.told_at_next_call.
#[test]
fn a_repair_of_a_task_in_work_is_told_to_its_builder_and_no_other_is_started() {
    let (t, common) = repo("s1884-told");
    let tree = t.path().join("b2");
    std::fs::create_dir_all(&tree).unwrap();
    let asked = t.path().join("asked");
    let env = env_of(living(t.path()), shell(t.path(), &asked, &tree));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let held = json!({"trees": [{"tree": tree, "feature": "468", "tasks": ["T5"], "since": "2026-12-03T09:00:00Z"}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), held.to_string()).unwrap();
    pool(
        &common,
        &[
            json!({"utc": "2026-12-03T09:00:01Z", "event": "brief", "tree": tree, "detail": "468 T5"}),
        ],
    );
    let sent =
        json!({"move": "run-dispatch", "task": "468 T5", "agent_log": "/l/a.log", "builder": tree});
    log::append(&common, "2026-12-03T09:00:02Z", "move", &sent).unwrap();
    let at = t.proc().join("4242");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("environ"), "KARO_LANE_AGENT=run-468-T5\0").unwrap();
    std::fs::write(at.join("stat"), "4242 (claude) S 1 4242 0").unwrap();
    let launched =
        json!({"tree": tree, "pid": 4242, "marker": "run-468-T5", "agent_log": "/l/a.log"});
    let record = karo_lane_facts::launched::path(&common);
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(&record, format!("{launched}\n")).unwrap();
    let fields =
        json!({"id": "check-7", "why": "check-red", "repair": "r1", "line": "lane: check-7 red"});
    assert_eq!(owe(&common, &env, &fields), Ok(None));
    assert!(!asked.exists());
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last[karo_lane::lane_wake::INFO], true, "{last}");
    let line = last["line"].as_str().unwrap();
    assert!(line.starts_with("lane: check-7 red - the run list's builder of 468 T5 (pid 4242, output /l/a.log) is at work"), "{line}");
    let note = karo_lane_facts::repair_note::file(&common, "468 T5");
    let note: Value = serde_json::from_str(&std::fs::read_to_string(note).unwrap()).unwrap();
    assert_eq!(note["marker"], "run-468-T5");
    assert_eq!(note["brief"], brief_of(&common, "r1").unwrap());
    // the step cut short after the note and run again: one note still, no brief
    assert_eq!(owe(&common, &env, &fields), Ok(None));
    let told = karo_lane_facts::repair_note::file(&common, "468 T5");
    assert_eq!(
        std::fs::read_dir(told.parent().unwrap()).unwrap().count(),
        1
    );
    assert!(!asked.exists());
    // one that merges, reverts or is a batch's fix-up is not taken up in place
    let of = |kind: &str, why: &str| {
        super::in_place(&repairs::Repair {
            kind: kind.to_owned(),
            why: why.to_owned(),
            ..repairs::Repair::default()
        })
    };
    assert!(of("integrate", "on-top") && of("fix", "red"));
    assert!(!of("integrate", "revert") && !of("integrate", "main") && !of("fixup", "red"));
}
