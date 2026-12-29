// When a held tree counts as left by the run list's builder, and when it does not.

use serde_json::{json, Value};

use super::super::tests::{brief, moved, process, restart, tree};
use super::super::{DISPATCHED, ENDED, REVIEW};
use super::*;
use karo_os::tempdir::TempDir;

// Would catch: a tree taken from a builder still at work in it, from the session's own hand brief, or from the repair's own builder; and one
// kept from the repair because its ended builder's restart is under review.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_tree_is_left_by_the_run_list_once_its_builder_s_end_is_logged_and_no_other_brief_or_builder_has_it(
) {
    let dir = TempDir::new("handout-left");
    let common = dir.path().join(".git");
    let proc = dir.path().join("proc");
    let t = tree("/p/b2", &["T656"], "2026-12-17T11:12:23Z");
    let sent = moved(
        DISPATCHED,
        "2026-12-17T11:15:32Z",
        "477 T656",
        "/l/a.log",
        "/p/b2",
    );
    let end = json!({"utc": "2026-12-17T12:25:04Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"});
    let plain = brief("2026-12-17T11:12:24Z", "/p/b2");
    let left = |lane: &[&Value], pool: &[&Value]| {
        let text = |ls: &[&Value]| ls.iter().map(|l| format!("{l}\n")).collect::<String>();
        let log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        std::fs::write(&log, text(lane)).unwrap();
        std::fs::write(common.join(karo_text::names::POOL_LOG), text(pool)).unwrap();
        left_by_run_list(&common, &proc, &t)
    };
    assert!(left(&[&sent, &end], &[&plain]));
    let review = restart(REVIEW, "2026-12-17T12:26:00Z", None);
    assert!(left(&[&sent, &end, &review], &[&plain]));
    assert!(!left(&[&sent], &[&plain]));
    assert!(!left(&[&sent, &end], &[]));
    assert!(!left(
        &[&sent, &end],
        &[&plain, &brief("2026-12-17T12:30:00Z", "/p/b2")]
    ));
    for (field, of) in [
        ("hand", json!(true)),
        ("runner", json!(true)),
        ("repair", json!("r1")),
    ] {
        let mut other = plain.clone();
        other[field] = of;
        assert!(!left(&[&sent, &end], &[&other]), "{field}");
    }
    process(&proc, 41, "run-477-T656");
    let record = karo_lane_facts::launched::path(&common);
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        "{\"tree\":\"/p/b2\",\"pid\":41,\"marker\":\"run-477-T656\"}\n",
    )
    .unwrap();
    assert!(!left(&[&sent, &end], &[&plain]));
}

// Would catch: a repair called in work while its task's builder has never heard of it; a word left for a builder that cannot take the repair
// up (the session's, the repair's own, one that is gone); and the tree of another task, or a free one, read as the repair's.
// Asserts REPAIR_TREE_AT_ITS_REF.told_at_next_call.
#[test]
fn a_repair_waits_behind_a_brief_that_does_not_name_it_and_only_a_living_run_list_builder_can_take_it_up(
) {
    let dir = TempDir::new("handout-behind");
    let common = dir.path().join(".git");
    let proc = dir.path().join("proc");
    let r = Repair {
        id: "r1".to_owned(),
        key: "477".to_owned(),
        tasks: vec!["T656".to_owned()],
        ..Repair::default()
    };
    let put = |file: &Path, text: String| {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    let hold = |task: &str| {
        let held = json!({"trees": [{"tree": "/p/b2", "feature": "477", "tasks": [task], "since": "2026-12-17T11:12:23Z"}]});
        put(
            &common.join(karo_text::builder_pool::FILE),
            held.to_string(),
        );
    };
    let log = |l: &Value| put(&common.join(karo_text::names::POOL_LOG), format!("{l}\n"));
    let sent = moved(
        DISPATCHED,
        "2026-12-17T11:15:32Z",
        "477 T656",
        "/l/a.log",
        "/p/b2",
    );
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    put(&lane, format!("{sent}\n"));
    process(&proc, 41, "run-477-T656");
    let launched = json!({"tree": "/p/b2", "pid": 41, "marker": "run-477-T656"});
    put(
        &karo_lane_facts::launched::path(&common),
        format!("{launched}\n"),
    );
    let plain = brief("2026-12-17T11:12:24Z", "/p/b2");
    log(&plain);
    hold("T9");
    assert_eq!(waits_behind(&common, &r), None);
    assert!(can_take_up(&common, &proc, &r).is_none());
    hold("T656");
    assert!(waits_behind(&common, &r).is_some());
    let (t, by) = can_take_up(&common, &proc, &r).unwrap();
    assert_eq!((t.holder().as_str(), by.pid), ("477 T656", 41));
    assert!(can_take_up(&common, &dir.path().join("none"), &r).is_none());
    for (field, of, behind) in [
        ("hand", json!(true), true),
        ("repair", json!("r2"), true),
        ("repair", json!("r1"), false),
    ] {
        let mut other = plain.clone();
        other[field] = of;
        log(&other);
        assert_eq!(waits_behind(&common, &r).is_some(), behind, "{other}");
        assert!(can_take_up(&common, &proc, &r).is_none(), "{other}");
    }
}
