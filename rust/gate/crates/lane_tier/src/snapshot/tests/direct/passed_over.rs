// A blocking change main cannot take alone does not keep back the ones after it: one that does not apply is named `stuck` and not tried
// again while main stands where the route saw or put it, and one the audit register refuses is named `refused` (S2458).

use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use super::*;
use crate::log;

const AGENT: &str = ".claude/agents/new-check.md";

// One promotion of all `staging` holds, the route's push the real one; its `direct` line.
fn promoted(w: &World) -> Value {
    assert!(stepped(w, &|_, _| 0, &direct::push, &|_| Ok(())));
    of(w, direct::EVENT).last().unwrap().clone()
}

fn main_files(origin: &Path) -> String {
    git(origin, &["ls-tree", "-r", "--name-only", "main"])
}

// It would catch one change that cannot be picked alone keeping back every later one, as dc0dc5015e did from 2026-12-22 to 12-28.
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_blocking_change_that_does_not_apply_keeps_back_no_later_one() {
    let (w, origin) = world("direct-passed-over");
    handed_in_to(&w, "78-y", "T02", "T02 an ordinary task", "both.txt");
    put(&hand(&w), "both.txt", "x\ny\n");
    let built_on = handed_in_to(&w, "78-y", "T01", BLOCKING, "");
    let l = promoted(&w);
    assert_eq!(l["pushed"], false, "{l}");
    assert_eq!(l["stuck"], json!([built_on]));
    for (task, file) in [("T05", "fix.txt"), ("T06", "more.txt")] {
        handed_in(&w, task, &format!("{task} [blocking] again"), file);
        let l = promoted(&w);
        assert_eq!(l["pushed"], true, "{l}");
        assert_eq!(l["picked"], bare_main(&origin));
        // still named, so that the next move knows it
        assert_eq!(l["stuck"], json!([built_on]));
        let files = main_files(&origin);
        assert!(files.contains(file) && !files.contains("both.txt"));
    }
}

// It would catch a change already found not to apply being tried at each promotion, 356 s for 74 of them, or never again once main moved.
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_change_known_not_to_apply_is_tried_again_only_once_main_has_moved() {
    let line = |event: &str, pushed: bool| json!({"event": event, "main": "m1", "picked": "m2", "pushed": pushed, "stuck": ["c1"]});
    let pushed = [line("direct", true), line("moved", false)];
    assert_eq!(direct::known(&pushed, "m1"), ["c1"]);
    assert_eq!(direct::known(&pushed, "m2"), ["c1"]);
    assert!(direct::known(&pushed, "m3").is_empty());
    // a pick that was not pushed is no main of the route's
    assert!(direct::known(&[line("direct", false)], "m2").is_empty());
    // a line from before this, and no line
    let old = json!({"event": "direct", "main": "m1", "pushed": false});
    assert!(direct::known(&[old], "m1").is_empty());
    assert!(direct::known(&[], "m1").is_empty());

    // a known change is passed over untried: this one would apply
    let (w, _origin) = world("direct-known");
    let main = git(&w.root, &["rev-parse", "HEAD"]);
    let s = handed_in(&w, "T01", BLOCKING, "fix.txt");
    let hand_ins = log::hand_ins(&log::pool(&w.common));
    let picks: Vec<&log::HandIn> = hand_ins.iter().collect();
    let tree = brought(&w.common, "").unwrap();
    let made = direct::pick(&tree, &main, &picks, std::slice::from_ref(&s));
    assert_eq!((made.head, made.stuck), (main.clone(), vec![s]));
    assert!(made.took.is_empty());
    let made = direct::pick(&tree, &main, &picks, &[]);
    assert!(made.head != main && made.took.len() == 1 && made.stuck.is_empty());
}

// It would catch one change with a mechanism no entry names keeping back the others, or one built on it pushed without it.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_blocking_change_the_register_refuses_keeps_back_no_other() {
    let (w, origin) = world("direct-refused-one");
    let before = bare_main(&origin);
    handed_in_to(&w, "78-y", "T02", "T02 an ordinary task", "ahead.txt");
    put(&hand(&w), AGENT, "---\nname: new-check\n---\n");
    handed_in(&w, "T01", BLOCKING, "");
    put(&hand(&w), AGENT, "---\nname: new-check\n---\nmore\n");
    handed_in(&w, "T05", "T05 [blocking] built on it", "");
    // neither passes: nothing is pushed, and each is named
    let l = promoted(&w);
    assert_eq!(l["pushed"], false, "{l}");
    let why = l["why"].as_str().unwrap();
    for part in [
        "77 T01: audit-register: REFUSED",
        AGENT,
        "; 77 T05: built on a refused change - left to the batch",
    ] {
        assert!(why.contains(part), "{part}: {why}");
    }
    assert_eq!(bare_main(&origin), before);
    // one that passes goes, and the two are named again
    handed_in(&w, "T06", "T06 [blocking] another", "fix.txt");
    let l = promoted(&w);
    assert_eq!(l["pushed"], true, "{l}");
    assert_eq!(l["picked"], bare_main(&origin));
    assert_eq!(l["refused"].as_array().unwrap().len(), 2, "{l}");
    let files = main_files(&origin);
    assert!(
        files.contains("fix.txt") && !files.contains(AGENT),
        "{files}"
    );
}
