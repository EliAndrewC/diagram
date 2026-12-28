// A task rightly put aside, whose minutes are no time lost between two builders.

use serde_json::{json, Value};

use super::super::git;
use super::super::held_off::UNNAMED_S;
use super::super::minutes::{BETWEEN, HELD_OFF};
use super::{keep_at, line, World, T0};

fn at(clock: &str) -> String {
    format!("2026-12-26T{clock}:00Z")
}

// A world on `staging`, beside a `develop`, where the task `id` of `feature` finished with `between` minutes between its builders.
fn world(tag: &str, tasks: &[(&str, &str, f64)]) -> World {
    let w = World::new(tag);
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    for (feature, id, between) in tasks {
        let by = json!({"compile": 5.0, "idle: between two builders": between});
        w.add("usage/usage.jsonl", &json!({"utc": at("07:50"), "feature": feature, "tasks": [id], "turns": 9,
            "parts": [{"type": "builder", "activity": {}}], "minutes": {"wall": between + 5.0, "by": by, "unattributed": 0.0}}));
    }
    w
}

fn early(w: &World, clock: &str, task: &str, more: &Value) {
    let mut v = json!({"move": "run-early", "task": task});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    w.lane(&at(clock), "move", &v);
}

fn brief(w: &World, clock: &str, detail: &str, repair: &Value) {
    let v = json!({"utc": at(clock), "event": "brief", "detail": detail, "repair": repair});
    keep_at(&w.place.common.join("builder-pool.log"), &v);
}

// The minutes lost and those held off of each task of the look `row`.
fn split(row: &Value) -> Vec<(f64, f64)> {
    let of = |t: &Value, k: &str| t["figures"][k].as_f64().unwrap().round();
    let all = row["tasks"].as_array().unwrap();
    all.iter()
        .map(|t| (of(t, BETWEEN), of(t, HELD_OFF)))
        .collect()
}

// Catches S1092's three days told as lost, S2465's real wait hidden or taken for a hold, the wait for a builder after the time a hold names
// left out too, a hold that goes on past the brief or the lift that ended it, and a repair's brief taken for the task's own.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_held_off_is_not_lost_between_two_builders() {
    let all = ["S1", "S2", "S3", "S4", "S5", "S6"].map(|id| ("standalone", id, 300.0));
    let w = world("pace-held-off", &all);
    let until = |clock: &str| json!({"until": at(clock)});
    early(&w, "01:00", "standalone S1", &until("05:00"));
    brief(&w, "02:00", "standalone S1", &json!("r7"));
    brief(&w, "06:00", "standalone S1", &Value::Null);
    // S2 was never held; S3 was briefed while its hold stood
    early(&w, "01:00", "standalone S3", &until("23:00"));
    brief(&w, "02:00", "standalone S3,S9", &Value::Null);
    // one that names nothing stands for its bound
    early(&w, "01:00", "standalone S4", &json!({}));
    early(
        &w,
        "01:00",
        "standalone S5",
        &json!({"after": "standalone S99"}),
    );
    early(&w, "01:30", "standalone S5", &until("01:30"));
    // no more than lay between its builders, and none after its hand-in
    early(&w, "01:00", "standalone S6", &until("23:00"));
    let look = w.look(T0);
    let bound = UNNAMED_S / 60.0;
    let held = [240.0, 0.0, 60.0, bound, 30.0, 300.0];
    assert_eq!(split(&look), held.map(|h| (300.0 - h, h)));
    assert!(
        line(&look).contains("held-off-min 145.0"),
        "{}",
        line(&look)
    );
    let page = w.page(T0);
    let has = "- left out of it: standalone S1 was held off for 240.0\n";
    assert!(page.contains(has), "{page}");
    assert!(!page.contains("standalone S2 was held off"), "{page}");
}

// Catches a hold ended as its task is closed on `staging`, before a builder can use it, one that names two ended by the first, and a wait
// written by a hand-in left unseen.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_for_a_task_ends_once_develop_holds_it() {
    let w = world(
        "pace-held-for",
        &[("standalone", "S1", 400.0), ("523-x", "T45", 400.0)],
    );
    let base = w.lands(
        "specs/open/standalone-tasks/S7.md",
        "S7 filed",
        &at("00:10"),
    );
    w.lands(
        "specs/open/features/523-x/tasks/F523.T20.md",
        "T20 filed",
        &at("00:20"),
    );
    early(
        &w,
        "01:00",
        "standalone S1",
        &json!({"after": "standalone S7, 523 T20"}),
    );
    w.lands(
        "a.md",
        "waits: 523 T45 on T20, its tree freed",
        &at("01:30"),
    );
    let closes = |path: &str, clock: &str| {
        std::fs::remove_file(w.place.tree.join(path)).unwrap();
        w.lands(&format!("{clock}.md"), "closed", &at(clock))
    };
    let one = closes("specs/open/standalone-tasks/S7.md", "02:00");
    let two = closes("specs/open/features/523-x/tasks/F523.T20.md", "03:00");
    w.moves(&at("00:15"), &base, &base);
    w.moves(&at("02:30"), &base, &one);
    w.moves(&at("04:00"), &one, &two);
    git(&w.place.tree, &["branch", "-f", "develop", &two]).unwrap();
    assert_eq!(split(&w.look(T0)), [(220.0, 180.0), (250.0, 150.0)]);
}

// Catches a hold told on past a change of the task's text, which lifts it in the queue, one ended by a note folded into the text or by a change
// that its move kept nothing to tell by, and one that waits for a lane repair told on past the repair's landing, its moot
// close, or for as long as no log says what became of it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_hold_ends_where_the_queue_would_end_it() {
    let tasks = ["S1", "S2", "S3", "S4", "S5"].map(|id| ("standalone", id, 400.0));
    let w = world(
        "pace-held-ends",
        &[&tasks[..], &[("523-x", "T45", 400.0)]].concat(),
    );
    let own = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let theirs = "specs/open/features/523-x/tasks/F523.T45.md";
    let base = w.lands(&own("S1"), "S1 filed", &at("00:10"));
    w.lands(&own("S2"), "S2 filed", &at("00:11"));
    w.lands(theirs, "T45 filed", &at("00:12"));
    let kept = |on: &str| json!({"until": at("23:00"), "reads": on});
    early(&w, "01:00", "standalone S1", &kept("a"));
    early(&w, "01:00", "standalone S2", &json!({"until": at("05:00")}));
    early(&w, "01:00", "standalone S3", &json!({"after": "r7"}));
    early(&w, "01:00", "standalone S4", &json!({"after": "r8"}));
    early(&w, "01:00", "standalone S5", &json!({"after": "r9"}));
    early(&w, "01:00", "523 T45", &kept("b"));
    let moot = json!({"utc": at("01:45"), "event": "moot", "repair_of": "r8", "moot": "on main"});
    keep_at(&w.place.common.join("builder-pool.log"), &moot);
    w.file(&own("S1"), "      folded in: a note\n// S1 filed\n");
    let note = w.lands("b.md", "S1 noted", &at("02:00"));
    w.lands(&own("S1"), "S1 reworded", &at("03:00"));
    w.lands(&own("S2"), "S2 reworded", &at("03:00"));
    w.lands(
        "specs/open/features/523-x/tasks/F523.T46.md",
        "T46 filed",
        &at("03:10"),
    );
    w.lands(theirs, "T45 reworded", &at("04:00"));
    // the first commit handed in for the repair was not its last
    for commit in [&base, &note] {
        let v = json!({"utc": at("02:10"), "event": "done", "repair_of": "r7", "commit": commit});
        keep_at(&w.place.common.join("builder-pool.log"), &v);
    }
    w.moves(&at("01:30"), &base, &base);
    w.moves(&at("02:30"), &base, &note);
    let held = [120.0, 240.0, 90.0, 45.0, 0.0, 180.0];
    assert_eq!(split(&w.look(T0)), held.map(|h| (400.0 - h, h)));
}

// Catches the bound of a hold that names nothing moved in the queue and not here.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_bound_is_the_queue_s_own() {
    let at = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../guard/shared/queue/src/builder_queue/policy/early.rs"
    );
    let text = std::fs::read_to_string(at).unwrap();
    assert!(text.contains("pub const EARLY_S: f64 = 4.0 * 3600.0;"));
    assert!((UNNAMED_S - 14_400.0).abs() < 0.1);
}
