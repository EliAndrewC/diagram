// Which boxes of a research task are refused, answered and ticked.

use karo_gate_core::ci::fixtures::put;
use serde_json::{json, Value};

use super::boxes;
use crate::tests::{held_repo, root_of};

// What is answered of the block `text` of T03, whose lines but the first two hold its boxes, by the state of the research switch.
fn asked(text: &str, state: &str) -> Value {
    let dir = held_repo("boxes");
    let root = root_of(&dir);
    let switch = format!("[research]\nstate = \"{state}\"\nwhy = \"w\"\nwho = \"x\"\nutc = \"2026-12-25T00:00:00Z\"\n");
    put(&root, ".settings/switches.toml", &switch);
    let lines: Vec<&str> = text.lines().skip(2).collect();
    let input = json!({"task": "T03", "text": text, "lines": lines}).to_string();
    let said = boxes(&root, &mut input.as_bytes());
    assert_eq!(said.code, 0, "{}", said.stderr);
    serde_json::from_str(&said.stdout).unwrap()
}

fn physical(boxes: &str) -> String {
    format!("- [ ] T03 p\n      research: physical\n{boxes}")
}

fn has(said: &Value, key: &str, words: &str) -> bool {
    said[key].as_str().unwrap().contains(words)
}

// Asserts RESEARCH_WAITS_ON_SWITCH.boxes_answered.
// Catches a drawing task ticked with a box open, or refused where the tick ticks them.
#[test]
fn an_open_research_box_refuses_a_physical_task_unless_this_tick_ticks_it() {
    let said = asked(&physical("      - [ ] research pass"), "open");
    let why = "T03 is a `research: physical` task with a research box unticked";
    assert!(has(&said, "open", why), "{said}");
    assert!(!has(&said, "open", "deferred: UNRESEARCHED"), "{said}");
    assert_eq!(said["held"], "");
    assert_eq!(said["lines"], json!(["      - [x] research pass"]));
    assert_eq!(said["answered"], false);
    // while research is deferred the refusal offers the answer
    let said = asked(&physical("      - [ ] research pass"), "deferred");
    assert!(has(&said, "open", "deferred: UNRESEARCHED"), "{said}");
    for none in [
        physical("      - [x] research pass"),
        "- [ ] T03 r\n      research: rendering\n      - [ ] a box".to_owned(),
    ] {
        let said = asked(&none, "open");
        assert_eq!((&said["open"], &said["held"]), (&json!(""), &json!("")));
    }
    let root = held_repo("boxes-untold");
    let said = boxes(&root_of(&root), &mut "{}".as_bytes());
    assert!(said.stderr.contains("names no `lines`"), "{}", said.stderr);
}

// Asserts RESEARCH_WAITS_ON_SWITCH.boxes_answered.
// While the research switch is deferred, a box answered `deferred: UNRESEARCHED` on its own line is no refusal and is not ticked by
// `BOXES=1` (a tick would say a pass ran); while it is open, the answer is refused, `BOXES=1` or not, naming the switch.
#[test]
fn a_box_answered_deferred_lands_only_while_research_is_deferred() {
    let first = "      - [ ] research pass  - [ ] source-reader confirmed  deferred: UNRESEARCHED (the ford's width, on make research-backlog)";
    let text = physical(&format!("{first}\n      - [x] recorded and cited"));
    let said = asked(&text, "deferred");
    assert_eq!((&said["open"], &said["held"]), (&json!(""), &json!("")));
    let said = asked(&text, "open");
    for key in ["open", "held"] {
        assert!(has(&said, key, "the research switch is open"), "{said}");
        assert!(has(&said, key, "make research-deferred"), "{said}");
    }
    // the answered line's boxes stay open and the rest are ticked
    let said = asked(&text.replace("[x]", "[ ]"), "deferred");
    let rest = "      - [x] recorded and cited";
    assert_eq!(said["lines"], json!([first, rest]));
    assert_eq!(said["answered"], true);
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.box_none_owed.
// Catches a tick refused over a check answered `none owed: <why>`, whatever the switch says, the answered box ticked by `BOXES=1`, or
// `BOXES=1` refused where every box is ticked or answered.
#[test]
fn a_check_answered_none_owed_is_neither_refused_nor_ticked() {
    let line = "      - [x] research pass  - [ ] source-reader confirmed  none owed: no note was added or changed";
    for state in ["open", "deferred"] {
        let said = asked(&physical(line), state);
        assert_eq!(said["open"], "", "{state}");
        assert_eq!(said["lines"], json!([line]));
        assert_eq!(said["answered"], true);
    }
    let owing = line.replace("[x] research pass", "[ ] research pass");
    let said = asked(&physical(&owing), "open");
    let form = "`- [ ] <check> confirmed  none owed: <why>`";
    assert!(has(&said, "open", form), "{said}");
    assert_eq!(said["lines"], json!([line]));
}
