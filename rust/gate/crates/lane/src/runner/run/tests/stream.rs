//! THE GATE READ AS IT RUNS (feature 468 T18; the GM 2026-12-01: "we have to wait for everything to be finished before beginning
//! work fixing lint errors"): a red that one pass fixes, placed on a change of the set, owes the batch's one fix-up while the gate
//! still runs - its `fixup` and `owed` lines written before the attempt's `run` line - and the attempt's end writes no second
//! entry or wake; a red of another kind owes nothing early.

use super::super::fixup;
use super::super::stream::KNOB;
use super::*;

/// The landing's stand-in, put first in its recipe: where the common directory holds `stream-red` and the tree no `fixed.txt` (the
/// file the fix-up adds), the red's Phase line written to the feature's event log as a check writes its own, then the gate goes on
/// "running" - up to 10 s - until the lane's log holds a `fixup` line; `seen` says whether it did (`early`) or not (`late`); red.
const STREAM: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/stream-red\" ] && [ ! -f fixed.txt ]; then mkdir -p \"$$c/l7r-events\"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; sed \"s|@TREE@|$$(pwd)|; s|@T@|$$now|g\" \"$$c/stream-red\" >> \"$$c/l7r-events/$$SPECIFY_FEATURE.jsonl\"; i=0; while [ $$i -lt 100 ] && ! grep -q '\"event\":\"fixup\"' \"$$c/l7r-lane/lane.jsonl\"; do sleep 0.1; i=$$((i+1)); done; if grep -q '\"event\":\"fixup\"' \"$$c/l7r-lane/lane.jsonl\"; then echo early > \"$$c/seen\"; else echo late > \"$$c/seen\"; fi; exit 1; fi\n";

/// A red Phase line of `step` over the crate `lib` (`@T@` and `@TREE@` the stand-in's).
fn phase(step: &str) -> String {
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"@T@\",\"t1\":\"@T@\",\"code\":101,\"clone\":\"@TREE@\",\"crates\":[\"lib\"]}}\n"
    )
}

/// A world whose landing streams the red `phase`.
fn streaming(tag: &str, phase: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replacen("land:\n", STREAM, 1),
    );
    git(&w.clone, &["commit", "-qam", "the streaming landing"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("stream-red"), phase).unwrap();
    w
}

/// The lane's environment: the gate read every 0.1 s.
fn fast(key: &str) -> Option<String> {
    (key == KNOB).then(|| "0.1".to_owned())
}

fn seen(w: &World) -> String {
    std::fs::read_to_string(w.common.join("seen"))
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
fn a_lint_red_owes_the_fix_up_while_the_gate_still_runs_and_its_end_owes_nothing_again() {
    let w = streaming("lane-stream-lint", &phase("lint"));
    let one = w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    // the gate saw the fix-up owed before it ended
    assert_eq!(seen(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "run", "fixup"]
    );
    let lines = w.lane();
    let name = "refs/l7r/batch/lane-1";
    let base = git(&w.clone, &["rev-parse", name]);
    let attempt = lines[4]["attempt"].as_str().unwrap().to_owned();
    assert_eq!(
        lines[2],
        json!({"utc": lines[2]["utc"], "event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "base": base, "ref": name,
            "units": ["lib lint"], "carried": [one], "early": true})
    );
    assert_eq!(
        lines[3]["line"],
        format!("lane: batch lane-1 red at attempt 1 in what one pass fixes (lib lint), its gate still running - nothing ejected, the batch open with its 1 change(s) carried at {name}: ONE fix-up builder is owed now (repair r1, kind fixup), its one commit on top of that ref the batch's next attempt, taken once this attempt ends: {attempt} - brief it: make builder-brief T=T01 F=461 KIND=fixup CRATE=\"lib\" REPAIR=r1")
    );
    assert_eq!(lines[4]["red"], json!(["lib lint"]));
    // the attempt's end: the batch read as awaiting its fix-up again, no second entry, no second wake
    assert_eq!(lines[5]["repair"], "r1");
    assert_eq!(lines[5]["ended"], true);
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert_eq!(step(&l), Ok(false));
    // the fix-up's one commit on the ref is the next attempt, and the batch lands whole
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &sha]);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(lines.last().unwrap()["event"], "owed");
    assert!(lines
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"] == json!([one])));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(git(&w.clone, &["for-each-ref", fixup::REF]).is_empty());
}

#[test]
fn a_test_red_owes_nothing_while_the_gate_runs_and_is_ejected_at_its_end_as_before() {
    let w = streaming("lane-stream-test", &phase("test"));
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "late");
    let events = w.events();
    assert!(!events.contains(&"fixup".to_owned()), "{events:?}");
    assert_eq!(events[..3], ["batch", "carry", "run"]);
    assert!(events.contains(&"eject".to_owned()), "{events:?}");
}
