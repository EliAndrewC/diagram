// EVERY CHANGE A REFUSAL NAMES, EJECTED IN ONE ATTEMPT (501 T15; `run/snapshot/rows_again.rs`'s doc), over the stand-in landing and a
// stand-in launcher: a refusal two ejections deep costs one attempt, and rows naming no change leave the next attempt to read them.

use super::*;

// The candidate's launcher: `f/t2.md` stands wrong once `f/t3.md`, which hid it, is gone (lane-634's archived plan line); a note named
// `loose` is refused on a row naming no file.
const LAUNCHER: &str = "#!/bin/sh
echo \"$*\" >> \"$(git rev-parse --git-common-dir)/rows-asked\"
if [ -f f/t2.md ] && [ ! -f f/t3.md ]; then
  echo 'sync-with-main: a pointer does not resolve (above) - it said: f/t2.md:1: no such page' >&2; exit 1
fi
if [ -f f/loose ] && [ ! -f f/t3.md ]; then
  echo 'sync-with-main: a review is owed (above)' >&2; exit 1
fi
";

// The world whose main holds [`LAUNCHER`] and the stand-in `gates` beside it, T03 refused by the landing on its own file.
fn launched(tag: &str, gates: &[(&str, &str)]) -> World {
    use std::os::unix::fs::PermissionsExt as _;
    let w = world(tag);
    for (name, text) in [&[("l7r-gate.sh", LAUNCHER)], gates].concat() {
        let rel = format!("scripts/gates/{name}");
        put(&w.clone, &rel, text);
        let exec = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(w.clone.join(&rel), exec).unwrap();
    }
    git(&w.clone, &["add", "scripts"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let row = crate::run::bare::row("push-checks: f/t3.md:1: no such page");
    std::fs::write(w.common.join("refuse-T03"), row).unwrap();
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    let lines = w.lane().into_iter();
    lines.filter(|x| x["event"] == event).collect()
}

#[test]
fn a_change_an_ejection_brings_to_light_is_ejected_in_the_same_attempt() {
    let w = launched("lane-rows-again", &[]);
    let one = w.on_develop("T01", "f/t1.md", "1\n");
    let two = w.on_develop("T02", "f/t2.md", "2\n");
    let three = w.on_develop("T03", "f/t3.md", "3\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:#?}", w.lane());
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(three), json!(two)]);
    assert!(of(&w, "eject").iter().all(|x| x["why"] == "refusal"));
    // the refused attempt and the green one: none between them
    let codes: Vec<Value> = of(&w, "run").iter().map(|x| x["code"].clone()).collect();
    assert_eq!(codes, [json!(2), json!(0)], "{:#?}", w.lane());
    let again = of(&w, "rows-again");
    let sets: Vec<usize> = again
        .iter()
        .map(|x| x["set"].as_array().unwrap().len())
        .collect();
    assert_eq!(sets, [2, 1], "{again:?}");
    let unit = again[0]["red"][0].as_str().unwrap_or_default();
    assert!(
        unit.starts_with("first-pass push-checks: sync-with-main: a pointer"),
        "{unit}"
    );
    assert_eq!(again[1]["red"], json!([]));
    // the refusal kept in a file of its own, the ejection's repair naming it
    let at = again[0]["attempt"].as_str().unwrap();
    assert!(at.ends_with("lane-1-1-rows-2.log"), "{at}");
    assert!(std::fs::read_to_string(at).unwrap().contains("f/t2.md:1"));
    // the first pass's own rows, asked of the candidate's tree
    let asked = std::fs::read_to_string(w.common.join("rows-asked")).unwrap();
    let first = asked.lines().next().unwrap_or_default();
    assert!(first.starts_with("push-checks /"), "{first}");
    assert!(
        first.ends_with("--every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed"),
        "{first}"
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

// The rows naming no change end nothing: the next attempt runs, and reads what it meets.
#[test]
fn rows_naming_no_change_are_left_to_the_next_attempt() {
    let w = launched("lane-rows-again-loose", &[]);
    let one = w.on_develop("T01", "f/loose", "1\n");
    let three = w.on_develop("T03", "f/t3.md", "3\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:#?}", w.lane());
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(three)]);
    let again = of(&w, "rows-again");
    assert_eq!(again.len(), 1);
    assert_eq!(again[0]["red"].as_array().unwrap().len(), 1, "{again:?}");
    assert_eq!(of(&w, "run").len(), 2);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

// The first pass's other gates are asked beside the rows: the plan gate's change goes in the same attempt, and the change a claims
// check is owed on is held out in it, not ejected; a gate that passes says nothing.
#[test]
fn a_change_another_gate_names_goes_or_waits_in_the_same_attempt() {
    let plan = "#!/bin/sh
if [ -f f/plan.md ]; then echo \"f/plan.md:1: no CLEAR review of $L7R_LAND_TICKS\" >&2; exit 1; fi
";
    let claims = "#!/bin/sh
if [ -f f/claim.md ] && [ ! -f f/plan.md ]; then echo 'owed (code changed): f/claim.md::one'; exit 1; fi
";
    let gates = [
        ("plan-gate.sh", plan),
        ("claims-gate.sh", claims),
        ("entry-gate.sh", "#!/bin/sh\n"),
    ];
    let w = launched("lane-rows-again-gates", &gates);
    let one = w.on_develop("T01", "f/t1.md", "1\n");
    let two = w.on_develop("T02", "f/plan.md", "2\n");
    let three = w.on_develop("T03", "f/t3.md", "3\n");
    let four = w.on_develop("T04", "f/claim.md", "4\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:#?}", w.lane());
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(three), json!(two)], "{:#?}", w.lane());
    assert_eq!(of(&w, "run").len(), 2, "{:#?}", w.lane());
    let again = of(&w, "rows-again");
    let units: Vec<&str> = again
        .iter()
        .map(|x| x["red"][0].as_str().unwrap_or_default())
        .collect();
    assert_eq!(units.len(), 3, "{again:?}");
    assert!(units[0].contains("review of T01 T02 T04"), "{units:?}");
    assert!(units[1].contains("a claim is owed a check"), "{units:?}");
    assert_eq!(units[2], "");
    let held = of(&w, "held-out");
    assert!(held.iter().any(|x| x["held"] == json!([four])), "{held:?}");
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}
