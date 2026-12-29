// Whether a compile compiled: each `build`, `cover-build` and `lint` line carries `compiled`, the crates cargo's JSON
// names built afresh, so `make task-time` tells a no-op check from real work by cargo's word and not by its span (`NOOP_BELOW_S`, a
// GUESS knob). A cargo that names no artifact, or exits non-zero, leaves the field out.

use serde_json::{json, Value};

use super::super::phase::{compiled, counted};
use super::super::run::Ran;
use super::phases::phases;
use super::{answer, fakes, kept_crates, world_with, World};

// A fake cargo printing, on a call that asks for JSON, one artifact built afresh and one found fresh, each of another crate - and
// on a clippy call one more built afresh, so two passes sum to four.
fn json_cargo(c: &fakes::Call) -> Ran {
    if !c.is("", &["message-format=json"]) {
        return fakes::says(0, "");
    }
    let built = |id: &str, fresh: bool| {
        format!(
            "{{\"reason\":\"compiler-artifact\",\"package_id\":\"{id} 0.1\",\"fresh\":{fresh}}}\n"
        )
    };
    let mut said = built("dep", true) + &built("a", false) + &built("a", false);
    if c.opens("clippy") {
        said += &built("b", false);
    }
    said += "{\"reason\":\"build-finished\",\"success\":true}\n";
    fakes::says(0, &said)
}

// Asserts GATE_TIME_ATTRIBUTED.noop_told.
#[test]
fn a_builds_json_says_how_many_crates_it_compiled_and_none_where_it_names_no_artifact() {
    let line = |id: &str, fresh: bool| {
        format!(r#"{{"reason":"compiler-artifact","package_id":"{id}","fresh":{fresh}}}"#)
    };
    let text = [
        line("a", false),
        line("a", false),
        line("b", true),
        "plain".to_owned(),
    ]
    .join("\n");
    assert_eq!(compiled(&text), Some(1));
    assert_eq!(compiled(&line("b", true)), Some(0));
    assert_eq!(
        compiled("{\"reason\":\"build-finished\"}\nwarning: x\n"),
        None
    );
    // the answer shown keeps cargo's own words and drops its JSON; a failed build counts nothing
    let ran = |code| Ran {
        code,
        stdout: format!("{}\nnot json\n{{\"other\": 1}}\n", line("a", false)),
        stderr: "error: x\n".to_owned(),
    };
    let (shown, count) = counted(ran(0));
    assert_eq!(
        (shown.stdout.as_str(), count.count),
        ("not json\n{\"other\": 1}\n", Some(1))
    );
    assert_eq!(shown.stderr, "error: x\n");
    assert_eq!(counted(ran(101)).1.count, None);
}

// The `compiled` field of each new line of `step`.
fn counts(root: &std::path::Path, step: &str) -> Vec<Value> {
    phases(root)
        .into_iter()
        .filter(|l| l["step"] == step)
        .map(|l| l["compiled"].clone())
        .collect()
}

// Asserts GATE_TIME_ATTRIBUTED.noop_told.
#[test]
fn a_test_build_and_a_lint_write_the_crates_cargo_compiled() {
    let (root, ..) = kept_crates();
    let world = fakes::world_of(&root, json_cargo);
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    assert_eq!(counts(&root, "build"), [Value::from(1)]);
    // two passes, each compiling two crates
    assert_eq!(
        answer(&world, "lint", &["rust/a".to_owned()], false).code,
        0
    );
    assert_eq!(counts(&root, "lint"), [Value::from(4)]);
    // a fresh run's build, asked apart from its run, is counted too
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    assert_eq!(
        answer(&fresh, "test", &["rust/b".to_owned()], false).code,
        0
    );
    assert_eq!(counts(&root, "build")[1..], [Value::from(1)]);
    // a cargo that says nothing leaves the field out, and so does a failed pass
    let quiet = world_with(&root, "exit 0");
    assert_eq!(
        answer(&quiet, "lint", &["rust/b".to_owned()], false).code,
        0
    );
    // its source moved, so the kept green result does not stand
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! moved\n").unwrap();
    let red = fakes::world_of(&root, |c| {
        fakes::says(if c.opens("clippy ") { 101 } else { 0 }, "")
    });
    assert_eq!(answer(&red, "lint", &["rust/a".to_owned()], false).code, 1);
    assert_eq!(counts(&root, "lint")[1..], [Value::Null, Value::Null]);
}

// Asserts GATE_TIME_ATTRIBUTED.units_named. Catches a red build's units left out of its line, and a line that names none given a field.
#[test]
fn a_build_line_names_its_units_a_red_one_s_too() {
    let (root, ..) = kept_crates();
    let why =
        json!({"reason": "karo-why", "package": "a", "target": "a", "test": true, "why": "dep b"});
    let world = fakes::world_of(&root, move |c| {
        let said = if c.is("", &["message-format=json"]) {
            why.to_string()
        } else {
            String::new()
        };
        fakes::says(101, &said)
    });
    assert_ne!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    let line = phases(&root)
        .into_iter()
        .find(|l| l["step"] == "build")
        .unwrap();
    assert_eq!(
        line["units"],
        json!([{"crate": "a", "kind": "test", "why": "dep b", "made": false}])
    );
    assert!(line.get("compiled").is_none());
}
