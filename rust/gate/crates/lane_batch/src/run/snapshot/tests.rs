// The snapshot batch's hold and its quiet rule on a bare directory's log (491 T05, plan D1, D4): no git answers there.

use l7r_base::tempdir::TempDir;

use super::*;
use crate::run::fixup::tests::{lane, lane_at, of, strings};

const D: &str = "0123456789abcdef";

fn change(task: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: strings(&[task]),
        commit: format!("c-{task}"),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn held() -> Held {
    Held {
        rows: strings(&["held by T09"]),
        commands: strings(&["make land F=461 T=T09"]),
        changes: vec![change("T01"), change("T02")],
        attempt: "at".to_owned(),
    }
}

// Batch `id` over [`D`], every change of it held, ended at `at` in the directory's lane.
fn ended(dir: &TempDir, id: &str, at: f64, h: &Held) {
    let now = move || at;
    let l = lane_at(dir.path(), &now);
    l.append("batch", &json!({"batch": id, "mode": MODE, "snapshot": D}))
        .unwrap();
    ended_by_hold(&l, id, D, dir.path(), h, 1).unwrap();
}

// A hold on the batch's every change: ONE owed line a hold, its row asked again once the recheck is due, filed ONCE past the bound.
#[test]
fn a_hold_is_owed_once_rechecked_after_its_wait_and_filed_once_past_the_bound() {
    let dir = TempDir::new("lane-hold");
    let common = dir.path();
    std::fs::create_dir_all(common.join("specs/461-x")).unwrap();
    ended(&dir, "lane-1", 1000.0, &held());
    let hold = &of(common, "landed")[0]["hold"];
    assert_eq!(hold["held"], json!(["c-T01", "c-T02"]));
    assert_eq!(
        (&hold["since"], &hold["snapshot"]),
        (&json!(1000.0), &json!(D))
    );
    let owed = of(common, "owed");
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line.contains("its first change, 461 T01"), "{line}");
    assert!(line.contains("(held by T09)") && line.contains("(make land F=461 T=T09)"));
    // the quiet rule: not asked again under the recheck's wait while develop stands there
    let lines = log::read(common);
    let asked = |at: f64, d: &str| quiet(&lane_at(common, &|| at), &lines, d);
    assert!(asked(1000.0 + HOLD_RECHECK_S - 1.0, D)
        .unwrap()
        .contains("a hold ended"));
    assert_eq!(asked(1000.0 + HOLD_RECHECK_S, D), None);
    assert_eq!(asked(1000.0, "another"), None);
    // the same hold at the bound: its landed line alone
    ended(&dir, "lane-2", 1000.0 + HOLD_WAIT_S, &held());
    assert_eq!(of(common, "owed").len(), 1);
    assert!(repairs::read(common).is_empty());
    // past it: one integrate entry, once
    ended(&dir, "lane-3", 1001.0 + HOLD_WAIT_S, &held());
    ended(&dir, "lane-4", 1002.0 + HOLD_WAIT_S, &held());
    let entries = repairs::read(common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    let e = &entries[0];
    assert_eq!(
        (&e["why"], &e["batch"]),
        (&json!(WHY_HOLD), &json!("hold-lane-1"))
    );
    assert_eq!(
        (&e["tasks"], &e["ejected"]),
        (&json!(["T01"]), &json!(["c-T01"]))
    );
    assert_eq!(e["units"], json!(["held by T09", "make land F=461 T=T09"]));
    assert_eq!(of(common, "owed").len(), 2);
    // another row is another hold
    let other = Held {
        rows: strings(&["held by T10"]),
        commands: Vec::new(),
        ..held()
    };
    ended(&dir, "lane-5", 1003.0 + HOLD_WAIT_S, &other);
    assert_eq!(of(common, "owed").len(), 3);
}

// A hold made before the gate keeps its rows in an attempt file of its own; one that cannot be written stops the step, naming it.
#[test]
fn a_pending_hold_writes_its_rows_to_a_file_of_its_own_or_names_the_one_it_cannot() {
    let waits = [(0, "461 T01: tick held".to_owned())];
    let dir = TempDir::new("lane-pending-hold");
    let l = lane(dir.path());
    for k in 1..=2 {
        let h = pending_hold(&l, "lane-1", &waits).unwrap();
        assert!(h.attempt.ends_with(&format!("lane-1.pending-{k}.log")));
        let text = std::fs::read_to_string(&h.attempt).unwrap();
        assert_eq!(text, "461 T01: tick held\n");
        assert_eq!((h.rows.len(), h.commands.len()), (1, 0));
    }
    let bare = TempDir::new("lane-pending-unwritable");
    let at = bare.path().join(log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "").unwrap();
    let err = pending_hold(&lane(bare.path()), "lane-1", &waits)
        .err()
        .unwrap();
    assert!(err.contains("lane-1.pending-1.log"), "{err}");
}
