// The due rule, and the open items due at a moment.

use serde_json::json;

use super::{due, due_open, gm_utc_offset_hours, stamp, AtWork, FILE};
use l7r_os::tempdir::TempDir;

#[test]
fn a_date_is_the_gm_s_and_a_time_is_utc() {
    assert_eq!(gm_utc_offset_hours(), -5);
    let day = json!({"when": "1970-01-02"});
    assert!(!due(&day, 86_400 + 4 * 3600) && due(&day, 86_400 + 5 * 3600));
    let timed = json!({"when": "1970-01-02T00:30"});
    assert!(due(&timed, 86_400 + 1800) && !due(&timed, 86_400 + 1799));
    assert!(!due(&json!({"when": "after T12 lands"}), 9_999_999_999));
    assert_eq!(stamp(86_400 + 61), "1970-01-02T00:01:01Z");
}

// The knob `L7R_OWED_UTC_OFFSET_HOURS` moves the GM's clock; a value that is no number leaves the convention's -5.
#[test]
fn the_offset_knob_overrides_and_a_bad_value_keeps_the_convention() {
    l7r_text::env::set("L7R_OWED_UTC_OFFSET_HOURS", "0");
    assert_eq!(gm_utc_offset_hours(), 0);
    assert!(due(&json!({"when": "1970-01-02"}), 86_400));
    l7r_text::env::set("L7R_OWED_UTC_OFFSET_HOURS", "east");
    assert_eq!(gm_utc_offset_hours(), -5);
}

#[test]
fn the_open_due_items_by_their_line_numbers() {
    let t = TempDir::new("owed-due-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        "not json".to_owned(),
        json!({"note": "b", "when": "1970-01-01T00:10", "state": "done"}).to_string(),
        json!({"note": "c", "when": "1970-01-01T00:30", "state": "open"}).to_string(),
        json!({"note": "d", "when": "when the lane lands", "state": "open"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    assert_eq!(
        due_open(t.path(), 600),
        vec![(1, "#1 a (when: 1970-01-01T00:10)".to_owned())]
    );
    let ids: Vec<usize> = due_open(t.path(), 1800)
        .into_iter()
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ids, vec![1, 4]);
    assert!(due_open(&t.path().join("none"), 1800).is_empty());
    // every open item, due or waiting on an event
    assert_eq!(super::open_ids(t.path()), vec![1, 4, 5]);
    assert!(super::open_ids(&t.path().join("none")).is_empty());
}

// The watchdog's reading - an item due by its date, its line alone, or by a condition that holds, its evidence said.
#[test]
fn the_held_items_by_date_or_by_a_condition_that_holds() {
    let t = TempDir::new("owed-held-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        json!({"note": "b", "when": "batch:lane-584", "state": "open"}).to_string(),
        json!({"note": "c", "when": "batch:lane-585", "state": "open"}).to_string(),
        json!({"note": "d", "when": "batch:lane-584", "state": "done"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    let lane = l7r_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&lane).unwrap();
    let landed = json!({"event": "landed", "batch": "lane-584", "utc": "2026-12-18T13:49:48Z", "landed": ["x"], "ejected": []});
    std::fs::write(lane.join(l7r_text::names::LANE_LOG), format!("{landed}\n")).unwrap();
    let b = "#2 b (when: batch:lane-584) - batch lane-584 landed at 2026-12-18T13:49:48Z (1 landed, 0 ejected)";
    let want = vec![
        (1, "#1 a (when: 1970-01-01T00:10)".to_owned()),
        (2, b.to_owned()),
    ];
    assert_eq!(super::held_open(t.path(), 600, &Vec::new), want);
    // the lane-wait's own step asks the dates alone
    assert_eq!(due_open(t.path(), 600), want[..1]);
}

// Would catch a reminder said while the job or the helper that does it runs (#576 and #580, 2026-12-26), and one left unsaid for another's
// number, for a task's name in work that closes nothing, or for a note that opens with no task.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn work_takes_on_the_item_it_names() {
    let note = "503 T54: once it stands run part 2";
    let job = "O=$(make -s owed | grep \"503 T54\")\nmake -s owed-done ID=$O";
    let at = |script: &str, brief: &str| AtWork {
        scripts: vec![script.to_owned()],
        briefs: vec![brief.to_owned()],
    };
    for (text, id, note, script, brief) in [
        (job, 576, note, true, false),
        (
            "(#580) The GM returns",
            580,
            "10:45 PM ET, the figures",
            true,
            true,
        ),
        ("make owed-done ID=580", 580, "the figures", true, true),
        ("(#5801) and ID=5801", 580, "the figures", false, false),
        ("build 503 T54", 576, note, false, false),
        ("503 T541 then owed-done", 576, note, false, false),
        (
            "owed-done ID=9, the figures",
            580,
            "the figures: all",
            false,
            false,
        ),
        ("owed-done", 580, "T: all", false, false),
    ] {
        assert_eq!(at(text, "").takes(id, note), script, "{text}");
        assert_eq!(at("", text).takes(id, note), brief, "{text}");
    }
}

// Would catch an agent's item said while it runs, by either reader, one the wait has at its start read as new once the agent ends, and the
// briefs read where nothing is due.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_agent_s_item_waits_for_it() {
    let t = TempDir::new("owed-due-helper");
    let row =
        |note: &str| json!({"note": note, "when": "1970-01-01T00:10", "state": "open"}).to_string();
    std::fs::write(t.path().join(FILE), [row("a"), row("b")].join("\n") + "\n").unwrap();
    let briefs = || vec!["(#1) gather".to_owned()];
    let left = vec![(2, "#2 b (when: 1970-01-01T00:10)".to_owned())];
    assert_eq!(super::held_open(t.path(), 700, &briefs), left);
    assert_eq!(super::due_idle(t.path(), 700, &briefs), left);
    assert_eq!(due_open(t.path(), 700).len(), 2);
    assert!(super::due_idle(t.path(), 1, &|| unreachable!()).is_empty());
}
