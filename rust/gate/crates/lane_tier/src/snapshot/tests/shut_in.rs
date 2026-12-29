// Promotion shut in by its own tool (`snapshot/red/shut_in.rs`), told with the command that ends it.

use karo_gate_land_base::branches;
use serde_json::json;

use super::*;
use crate::tier::line;

const TOOL: &str = "rust/gate/crates/rustc/src/list.rs";

fn told(w: &World) -> Vec<Value> {
    let mut owed = of(w, "owed");
    owed.retain(|l| l["shut_in"] == true);
    owed
}

fn text(l: &Value) -> &str {
    l["line"].as_str().unwrap()
}

// The snapshot `id` of the log before, red in the crate `unit` with `changes`.
fn red_before(w: &World, id: &str, unit: &str, changes: &[&str]) {
    let rows = [
        (
            "snapshot",
            json!({"id": id, "snapshot": "0", "changes": changes}),
        ),
        (
            "red-units",
            json!({"id": id, "units": [unit], "changes": changes}),
        ),
        (
            "run",
            json!({"id": id, "snapshot": "0", "code": 2, "red": ["rust-test"]}),
        ),
    ];
    for (event, fields) in rows {
        line(&w.common, event, &fields).unwrap();
    }
}

// The tier's one step over a crate red in the file `bad`.
fn step_red(w: &World, bad: &'static str) {
    let mut m = ByFile::new(&[bad]);
    m.phase = Some(("rust/c", w.common.clone()));
    step_by(w, &m, &mut None);
}

// The tier's one step over the one check `builder-steps`, red on the snapshot alone and saying `said`.
fn steps_red(w: &World, said: &str) {
    let checks = ["builder-steps".to_owned()];
    let t = |c: &str| brought(&w.common, c);
    let make = |_: &Path, target: &str, attempt: &Path| {
        let had = std::fs::read_to_string(attempt).unwrap_or_default();
        std::fs::write(
            attempt,
            format!("{had}== make check-tier {target} ==\n{said}"),
        )
        .unwrap();
        2
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
}

// Would catch the red of 2026-12-28 (check-4460) told only as a search begun: the tool that judged is changed by the snapshot itself, and
// `develop`'s build of it judges every later one.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_red_that_the_snapshot_s_own_change_of_the_tool_may_mend_is_told_with_its_command() {
    let w = World::new("shut-in-tool");
    w.hand_in("rust/c/src/bad.rs");
    let mend = w.hand_in(TOOL);
    step_red(&w, "rust/c/src/bad.rs");
    let told = told(&w);
    assert_eq!(told[0]["mends"], json!([mend]));
    let want = format!(
        "make develop-fix C={} CRATE=\"rust/gate/crates/rustc\" BATCH=\"check-1\" SKIP_CHECK=rust-test REASON=",
        branches::short(&mend)
    );
    assert!(text(&told[0]).contains(&want), "{}", text(&told[0]));
    // said before anything else is run for the red
    let own = lines(&w.common);
    let at = |f: &dyn Fn(&Value) -> bool| own.iter().position(f).unwrap();
    assert!(at(&|l| l["shut_in"] == true) < at(&|l| l["event"] == "attribute"));
}

// Would catch a unit red in two snapshots running not told, a mend named that the first already held, and an ordinary first red told.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_red_that_stood_in_the_snapshot_before_is_told_with_what_is_new_since() {
    let w = World::new("shut-in-twice");
    let old = w.hand_in("rust/c/src/bad.rs");
    red_before(&w, "check-1", "rust/c test", &[&old]);
    let new = w.hand_in("rust/c/src/mend.rs");
    step_red(&w, "rust/c/src/bad.rs");
    let first = told(&w).remove(0);
    assert_eq!(first["mends"], json!([new]));
    assert!(text(&first).contains("CRATE=\"rust/c\" BATCH=\"check-1 check-2\" REASON="));

    let w = World::new("shut-in-no-mend");
    let old = w.hand_in("rust/c/src/bad.rs");
    red_before(&w, "check-1", "rust/c test", &[&old]);
    step_red(&w, "rust/c/src/bad.rs");
    assert!(text(&told(&w)[0]).contains("C=<the fix's commit on staging>"));

    let w = World::new("shut-in-first");
    w.hand_in("rust/c/src/bad.rs");
    step_red(&w, "rust/c/src/bad.rs");
    assert_eq!(told(&w), Vec::<Value>::new());
}

// Would catch a second word of a red whose repair of `develop`'s is open: its builder is at work.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_red_with_a_repair_of_develop_s_open_is_not_told() {
    let w = World::new("shut-in-owned");
    let old = w.hand_in("rust/c/src/bad.rs");
    red_before(&w, "check-1", "rust/c test", &[&old]);
    let entry = json!({"utc": "2026-12-20T09:30:00Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [], "batch": "check-1", "why": "develop", "units": ["rust/c test"], "attempt": "/a"});
    let queue = w.common.join("karo-lane/repairs.jsonl");
    std::fs::write(queue, format!("{entry}\n")).unwrap();
    step_red(&w, "rust/c/src/bad.rs");
    assert_eq!(told(&w), Vec::<Value>::new());
    assert_eq!(of(&w, "red-units").len(), 2);
}

// A red in no crate the tier can name is told by its check, the crates left to the reader.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_red_that_names_no_crate_asks_for_the_crates() {
    let w = World::new("shut-in-check");
    w.hand_in("bad.txt");
    red_before(&w, "check-1", "rust-test", &[]);
    step_by(&w, &ByFile::new(&["bad.txt"]), &mut None);
    let first = told(&w).remove(0);
    assert!(text(&first).contains("is red in rust-test: check-1"));
    assert!(text(&first).contains("CRATE=\"<the crates whose tests cover the fix>\""));
}

// Replays check-4134 and check-4310: `develop`'s build of `builder-steps` looks for a page where the snapshot, which moves it and mends the
// check, no longer has it. Would catch that first red not told, its command short of the `SKIP_CHECK=` without which it is red again, and a
// step that its reader refused offered a way round that verdict.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_builders_steps_check_older_than_the_move_it_judges_is_told_and_a_refused_step_is_not() {
    let missing = "docs/page.md: No such file or directory (os error 2)\n";
    let verdict =
        "check-builder-steps: 1 problem(s) with the list that stop promotion. First ask whether\n";
    for (said, told_of) in [(missing, 1), (verdict, 0)] {
        let w = World::new("shut-in-steps");
        let mend = w.hand_in("rust/gate/crates/checks/src/ran.rs");
        steps_red(&w, said);
        let told = told(&w);
        assert_eq!(told.len(), told_of, "{told:?}");
        if let Some(one) = told.first() {
            let want = format!("C={} CRATE=\"rust/gate/crates/checks\" BATCH=\"check-1\" SKIP_CHECK=builder-steps REASON=", branches::short(&mend));
            assert!(text(one).contains(&want), "{}", text(one));
        }
    }
}
