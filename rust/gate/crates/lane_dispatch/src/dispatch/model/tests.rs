// The model a run-list builder is started on, by the setting, its task's own file and the builders it had, and that a start passes
// it and keeps it.

use std::path::Path;

use serde_json::{json, Value};

use super::{of, ARM, FIELD, KNOB};
use crate::dispatch::effort;
use crate::dispatch::run::{next, stop, DISPATCHED};
use crate::dispatch::stand::{self, repo};
use crate::dispatch::PROGRAM;
use crate::moves;

// Lists the setting in the clone at `root`, its value there `state`.
fn set(root: &Path, state: &str) {
    let row = json!({KNOB: {"takes": ["session", "measurements-on-sonnet", "small-by-turns", "small-on-sonnet"], "default": state, "sets": "x"}});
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
    let on = |name: &str| of(&common, tree, &[], name).model;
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
    let on = |lines: &[Value]| of(&common, tree, lines, "standalone S1").model;
    assert_eq!(on(&lines), Some("sonnet"));
    lines.push(sent("standalone S1,S2", json!("sonnet"), "f"));
    assert_eq!(on(&lines), None);
}

// Files the standalone task `id` in `tree` as a small change to tooling, `more` its other header lines, `rule` and `title` among them.
fn small(tree: &Path, id: &str, (types, kind, more): (&str, &str, &str)) {
    let dir = tree.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    let text = format!("---\nid: {id}\ntype: {types}\nkind: {kind}\n{more}\n---\n\n### {id}\n");
    std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
}

const SMALL: (&str, &str, &str) = (
    "Hook",
    "local/tooling",
    "title: a wrong word\nrule: serves A.b",
);

// Catches a task built on Sonnet whose filing does not show it small, an arm that follows the effort trial's digit, and a trial that
// its setting does not start or end.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_small_change_is_on_sonnet_by_its_second_binary_digit() {
    let (t, common) = repo("s2596-small");
    let tree = t.path();
    let on = |name: &str| {
        let s = of(&common, tree, &[], name);
        (s.model, s.arm)
    };
    let (none, sonnet, session) = (
        (None, None),
        (Some("sonnet"), Some("sonnet")),
        (None, Some("session")),
    );
    for id in ["S5", "S10", "S11", "S20", "S21"] {
        small(tree, id, SMALL);
    }
    file(tree, "S30", PLAIN);
    for (state, odd, even) in [
        ("session", none, none),
        ("measurements-on-sonnet", none, none),
        ("small-by-turns", sonnet, session),
        ("small-on-sonnet", sonnet, sonnet),
    ] {
        set(tree, state);
        for id in ["S10", "S11", "S11,S20"] {
            assert_eq!(on(&format!("standalone {id}")), odd, "{state} {id}");
        }
        for id in ["S5", "S20", "S21", "S20,S11"] {
            assert_eq!(on(&format!("standalone {id}")), even, "{state} {id}");
        }
        assert_eq!(on("standalone S10 (repair r9)"), none);
        // a plain measurement is in no arm, and one beside a small change is neither
        let plain = if state == "session" {
            None
        } else {
            Some("sonnet")
        };
        assert_eq!(on("standalone S30"), (plain, None), "{state}");
        assert_eq!(on("standalone S30,S10"), none, "{state}");
    }
    set(tree, "small-by-turns");
    let local = "local/tooling";
    let rows = [
        (("Lane", local, "title: a\nrule: none: no rule"), sonnet),
        (("Lane", local, "title: a\nrule: changes A.b"), none),
        (("Lane", local, "title: a\nrule: adds A.b"), none),
        (("Lane", local, "title: a\nrule: unsettled"), none),
        (("Lane", local, "title: a"), none),
        (("Lane", "mechanism/tooling", SMALL.2), none),
        (("Lane", "local/map", SMALL.2), none),
        (("Measurement, Lane", local, SMALL.2), none),
        (
            ("Lane", local, "title: a\nrule: serves A.b\nblocking: yes"),
            none,
        ),
        (
            (
                "Check",
                local,
                "title: check x is red on staging\nrule: serves A.b",
            ),
            none,
        ),
    ];
    for (row, want) in rows {
        small(tree, "S10", row);
        assert_eq!(on("standalone S10"), want, "{row:?}");
    }
}

// Catches a small change that a second Sonnet builder is sent to, and one begun on the session's model that a later start puts on
// Sonnet, its price then in neither arm.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_small_change_one_builder_stopped_on_stays_on_the_session_s_model() {
    let (t, common) = repo("s2596-stops");
    let tree = t.path();
    set(tree, "small-by-turns");
    small(tree, "S10", SMALL);
    let on = |lines: &[Value]| of(&common, tree, lines, "standalone S10");
    for model in [json!("sonnet"), Value::Null] {
        let mut lines = vec![
            json!({"event": moves::MOVE, "move": DISPATCHED, "task": "standalone S10", FIELD: model, "agent_log": "a"}),
        ];
        assert_eq!(on(&lines), super::Start::default(), "{model}");
        // one the session stopped is no stop of its own
        lines.push(json!({"event": moves::MOVE, "move": stop::STOPPED, "agent_log": "a"}));
        assert_eq!(on(&lines).model, Some("sonnet"), "{model}");
    }
}

// Catches a marked task built on the session's model, one put in the small changes' trial, a repair of one on Sonnet, a second builder
// on Sonnet after a stop, and a task unmarked or marked by another word that is on Sonnet.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_task_marked_mechanical_is_on_sonnet_until_a_builder_stops_on_it() {
    let (t, common) = repo("s2864-mechanical");
    let tree = t.path();
    let on = |lines: &[Value], name: &str| of(&common, tree, lines, name);
    let marked = super::Start {
        model: Some("sonnet"),
        arm: None,
        mends: false,
    };
    let none = super::Start::default();
    let rule = "title: a\nrule: changes A.b";
    // S20 and S21 would be the session's arm of the trial, were they not marked
    for (id, kind, more) in [
        ("S20", SMALL.1, format!("{}\nmechanical: yes", SMALL.2)),
        ("S21", "structural/map", format!("{rule}\nmechanical: yes")),
        ("S22", "structural/map", rule.to_owned()),
        ("S23", "structural/map", format!("{rule}\nmechanical: no")),
    ] {
        small(tree, id, ("Move", kind, &more));
    }
    for state in [
        "measurements-on-sonnet",
        "small-by-turns",
        "small-on-sonnet",
    ] {
        set(tree, state);
        for id in ["S20", "S21", "S20,S21"] {
            assert_eq!(on(&[], &format!("standalone {id}")), marked, "{state} {id}");
        }
        for id in ["S22", "S23", "S21,S22", "S21 (repair r9)"] {
            assert_eq!(on(&[], &format!("standalone {id}")), none, "{state} {id}");
        }
    }
    let mut lines = vec![
        json!({"event": moves::MOVE, "move": DISPATCHED, "task": "standalone S20", FIELD: "sonnet", "agent_log": "a"}),
    ];
    assert_eq!(on(&lines, "standalone S20"), none);
    assert_eq!(on(&lines, "standalone S21"), marked);
    // one the session stopped is no stop of its own
    lines.push(json!({"event": moves::MOVE, "move": stop::STOPPED, "agent_log": "a"}));
    assert_eq!(on(&lines, "standalone S20"), marked);
    set(tree, "session");
    assert_eq!(on(&[], "standalone S20"), none);
}

// Catches a model or an arm read and not passed to the builder or kept for the reading after, and a Sonnet builder at the effort
// trial's low.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_start_passes_the_model_and_its_dispatch_line_keeps_it() {
    let (t, common) = repo("s2591-start");
    let knobs = json!({
        KNOB: {"takes": ["session", "small-by-turns"], "default": "small-by-turns", "sets": "x"},
        effort::KNOB: {"takes": ["session", "low"], "default": "low", "sets": "x"},
        super::mends::KNOB: {"takes": ["sonnet"], "default": "sonnet", "sets": "x"},
        super::mends::EFFORT_KNOB: {"takes": ["high"], "default": "high", "sets": "x"},
    });
    std::fs::create_dir_all(t.path().join(".settings")).unwrap();
    std::fs::write(t.path().join(".settings/knobs.json"), knobs.to_string()).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"given $* $(cat)\"\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let list = [
        "standalone S1",
        "standalone S10",
        "standalone S20",
        "standalone S30",
    ]
    .map(|n| (n.to_owned(), None));
    let set_at = ("the GM's run", "2026-12-28T17:00:00Z");
    karo_lane::pool_hold::run::set(&common, &list, set_at, (false, 2, 10)).unwrap();
    let start = |id: &str| {
        let tree = t.path().join(id);
        if id == "S1" {
            file(&tree, id, PLAIN);
        } else if id == "S30" {
            small(
                &tree,
                id,
                (
                    "Check",
                    "local/tooling",
                    "title: a test of a is red\nrule: unsettled",
                ),
            );
        } else {
            small(&tree, id, SMALL);
        }
        let brief = format!(
            "printf 'BUILDER-BRIEF standalone {id} KIND=fix JOBS=1 TREE={}\\n'",
            tree.display()
        );
        let pick = Some((format!("standalone {id}"), brief));
        let made = next(&common, &env, "2026-12-28T17:01:00Z", pick);
        let said = std::fs::read_to_string(made[0]["agent_log"].as_str().unwrap()).unwrap();
        (made[0].clone(), said)
    };
    for (id, model, arm, at) in [
        ("S1", Some("sonnet"), None, "medium"),
        ("S10", Some("sonnet"), Some("sonnet"), "medium"),
        ("S20", None, Some("session"), "low"),
        ("S30", Some("sonnet"), None, "high"),
    ] {
        let (line, said) = start(id);
        let told = said.contains("THIS RED IS READ AS ONE OF TESTS");
        assert_eq!(line.get(FIELD).and_then(Value::as_str), model, "{id}");
        assert_eq!(line.get(ARM).and_then(Value::as_str), arm, "{id}");
        assert_eq!(line[effort::FIELD], at, "{id}");
        assert!(said.contains(&format!(" --effort {at}")), "{said}");
        assert_eq!(said.contains(" --model sonnet"), model.is_some(), "{said}");
        assert_eq!(told, id == "S30", "{id}");
    }
}

// Catches a Sonnet builder's effort that does not follow its setting, or a word no start takes passed on.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_sonnet_builder_s_effort_is_its_setting() {
    let (t, common) = repo("s2655-effort");
    assert_eq!(super::effort(&common), "medium");
    let row = |state: &str| {
        let knob = json!({"takes": ["low", "high", "none"], "default": state, "sets": "x"});
        let rows = json!({super::EFFORT_KNOB: knob});
        std::fs::create_dir_all(t.path().join(".settings")).unwrap();
        std::fs::write(t.path().join(".settings/knobs.json"), rows.to_string()).unwrap();
    };
    for (set, want) in [("high", "high"), ("low", "low"), ("none", "medium")] {
        row(set);
        assert_eq!(super::effort(&common), want);
    }
}
