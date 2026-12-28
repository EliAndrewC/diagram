// The model a run-list builder is started on, by the setting, its task's own file and the builders it had, and that a start passes
// it and keeps it.

use std::path::Path;

use serde_json::{json, Value};

use super::{of, FIELD, KNOB};
use crate::dispatch::run::{next, stop, DISPATCHED};
use crate::dispatch::stand::{self, repo};
use crate::dispatch::PROGRAM;
use crate::moves;

// Lists the setting in the clone at `root`, its value there `state`.
fn set(root: &Path, state: &str) {
    let row = json!({KNOB: {"takes": ["session", "measurements-on-sonnet"], "default": state, "sets": "x"}});
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), row.to_string()).unwrap();
}

// Files the standalone task `id` in `tree`, of the types `types`, the kind `kind` and the sort `sort`.
fn file(tree: &Path, id: &str, (types, kind, sort): (&str, &str, &str)) {
    let dir = tree.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    let text = format!("---\nid: {id}\ntitle: a count\ntype: {types}\nkind: {kind}/tooling\n---\n\n### {id} Questions: Aim, any work (x)\n\n### {id} Questions: Measurement, {sort} (docs/process/question-lists/measurements.md)\n");
    std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
}

const PLAIN: (&str, &str, &str) = ("Measurement", "docs", "one figure");

// Catches an analysis, a comparison, a tool, a repair or work of another type built on Sonnet, and a plain count that is not.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_plain_measurement_alone_is_on_sonnet() {
    let (t, common) = repo("s2591-plain");
    let tree = t.path();
    let on = |name: &str| of(&common, tree, &[], name);
    file(tree, "S1", PLAIN);
    // a clone that does not list the setting passes no model
    assert_eq!(on("standalone S1"), None);
    set(tree, "session");
    assert_eq!(on("standalone S1"), None);
    set(tree, "measurements-on-sonnet");
    assert_eq!(on("standalone S1"), Some("sonnet"));
    for (n, (row, want)) in [
        (("Measurement", "docs", "quick count: 11"), Some("sonnet")),
        (
            ("Measurement, Check", "docs", "quick count"),
            Some("sonnet"),
        ),
        (("Check, Measurement", "docs", "one figure"), None),
        (("Measurement", "local", "one figure"), None),
        (("Measurement", "docs", "an analysis"), None),
        (("Measurement", "docs", "two compared"), None),
        (("Measurement", "docs", "a tool"), None),
        (("Measurement", "docs", "one figure and a tool"), None),
        (("Measurement", "docs", "sort not said"), None),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("S{}", n + 10);
        file(tree, &id, row);
        assert_eq!(on(&format!("standalone {id}")), want, "{row:?}");
    }
    // tasks built together are on Sonnet only where each is plain
    assert_eq!(on("standalone S1,S10"), Some("sonnet"));
    assert_eq!(on("standalone S1,S12"), None);
    // a repair, and a task with no file of its own
    assert_eq!(on("standalone S1 (repair r9)"), None);
    assert_eq!(on("standalone S99"), None);
}

// Catches a task that Sonnet stops on again and again, and one put on the session's model for builders that were not Sonnet's, not
// its own, or ended by the session.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_task_two_sonnet_builders_stopped_on_goes_to_the_session_s_model() {
    let (t, common) = repo("s2591-stops");
    let tree = t.path();
    set(tree, "measurements-on-sonnet");
    file(tree, "S1", PLAIN);
    let sent = |task: &str, model: Value, log: &str| json!({"event": moves::MOVE, "move": DISPATCHED, "task": task, FIELD: model, "agent_log": log});
    let mut lines = vec![
        sent("standalone S1", json!("sonnet"), "a"),
        sent("standalone S1", Value::Null, "b"),
        sent("standalone S2", json!("sonnet"), "c"),
        sent("499 S1", json!("sonnet"), "d"),
        sent("standalone S1", json!("sonnet"), "e"),
        json!({"event": moves::MOVE, "move": stop::STOPPED, "agent_log": "e"}),
    ];
    let on = |lines: &[Value]| of(&common, tree, lines, "standalone S1");
    assert_eq!(on(&lines), Some("sonnet"));
    lines.push(sent("standalone S1,S2", json!("sonnet"), "f"));
    assert_eq!(on(&lines), None);
}

// Catches a model read and not passed to the builder, or passed and not kept for the reading after.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_start_passes_the_model_and_its_dispatch_line_keeps_it() {
    let (t, common) = repo("s2591-start");
    set(t.path(), "measurements-on-sonnet");
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"given $*\"\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let list = ["standalone S1", "standalone S2"].map(|n| (n.to_owned(), None));
    let set_at = ("the GM's run", "2026-12-28T17:00:00Z");
    l7r_lane::pool_hold::run::set(&common, &list, set_at, (false, 2, 10)).unwrap();
    let start = |id: &str, row| {
        let tree = t.path().join(id);
        file(&tree, id, row);
        let brief = format!(
            "printf 'BUILDER-BRIEF standalone {id} KIND=fix JOBS=1 TREE={}\\n'",
            tree.display()
        );
        let pick = Some((format!("standalone {id}"), brief));
        let made = next(&common, &env, "2026-12-28T17:01:00Z", pick);
        let said = std::fs::read_to_string(made[0]["agent_log"].as_str().unwrap()).unwrap();
        (made[0].clone(), said)
    };
    let (line, said) = start("S1", PLAIN);
    assert_eq!(line[FIELD], "sonnet");
    assert!(said.contains(" --model sonnet"), "{said}");
    let (line, said) = start("S2", ("Lane", "docs", "one figure"));
    assert!(line.get(FIELD).is_none() && !said.contains("--model"));
}
