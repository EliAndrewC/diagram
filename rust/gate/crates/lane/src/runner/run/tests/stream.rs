//! THE GATE READ AS IT RUNS (feature 468 T18; the GM 2026-12-01: "we have to wait for everything to be finished before beginning
//! work fixing lint errors"): a red that one pass fixes, placed on a change of the set, owes the batch's one fix-up while the gate
//! still runs - its `fixup` and `owed` lines written before the attempt's `run` line - and the attempt's end writes no second
//! entry or wake; a red of another kind owes nothing early.

use super::super::fixup;
use super::super::stream::{KNOB, WAKE_KNOB};
use super::*;

/// The landing's stand-in, put first in its recipe: where the common directory holds `stream-red` and the tree no `fixed.txt` (the
/// file the fix-up adds), the red's Phase line written to the feature's event log as a check writes its own, then the gate goes on
/// "running" - up to 10 s - until the lane's log holds a `fixup` line; `seen` says whether it did (`early`) or not (`late`); red.
const STREAM: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/stream-red\" ] && [ ! -f fixed.txt ]; then mkdir -p \"$$c/l7r-events\"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; sed \"s|@TREE@|$$(pwd)|; s|@T@|$$now|g\" \"$$c/stream-red\" >> \"$$c/l7r-events/$$SPECIFY_FEATURE.jsonl\"; i=0; while [ $$i -lt 100 ] && ! grep -q '\"event\":\"fixup\"' \"$$c/l7r-lane/lane.jsonl\"; do sleep 0.1; i=$$((i+1)); done; if grep -q '\"event\":\"fixup\"' \"$$c/l7r-lane/lane.jsonl\"; then echo early > \"$$c/seen\"; else echo late > \"$$c/seen\"; fi; exit 1; fi\n";

/// A red Phase line of `step` over the crate `lib` (`@T@` and `@TREE@` the stand-in's).
fn phase(step: &str) -> String {
    phase_of("lib", step)
}

/// A red Phase line of `step` over the crate `dir`.
fn phase_of(dir: &str, step: &str) -> String {
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"@T@\",\"t1\":\"@T@\",\"code\":101,\"clone\":\"@TREE@\",\"crates\":[\"{dir}\"]}}\n"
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

/// The lane's environment: the gate read every 0.1 s, each appended red's wake said at once (468 T37's hold at 0).
fn fast(key: &str) -> Option<String> {
    match key {
        KNOB => Some("0.1".to_owned()),
        WAKE_KNOB => Some("0".to_owned()),
        _ => None,
    }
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
            "units": ["lib lint"], "carried": [one], "early": true, "attempt": attempt, "t0": lines[2]["t0"], "folded": ""})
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

/// THE GATE READ AS IT RUNS IN THE LANE'S OWN MODE (468 T25, lane-71's review finding f110): a snapshot batch at `review-tier`
/// `develop-to-main` gates first beside its owed tier review (`review::beside_if`) and, where no such gate stands, alone at the reply
/// (`review::gated`) - neither by `make land` - so T18's reading never ran there. A world whose `make done` streams the red
/// `phase` (the [`STREAM`] recipe, as the landing's), its `stream-red` written by the caller.
fn reviewed_streaming(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let body = &STREAM["land:\n".len()..];
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{body}"));
    git(&w.clone, &["commit", "-qam", "the streaming gate"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.reviewed();
    w
}

/// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = crate::review::cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-12-01T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

/// The fix-up builder's one commit on batch `id`'s ref, adding `fixed.txt`: its sha.
fn fix_up(w: &World, id: &str) -> String {
    fix_up_in(w, id, "fixed.txt")
}

/// The fix-up builder's one commit on batch `id`'s ref, adding `file`: its sha.
fn fix_up_in(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &[
            "commit",
            "-qm",
            "the fix-up\n\nDecisions:\n- the lint mended",
        ],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

#[test]
fn a_lint_red_in_the_gate_beside_the_owed_review_owes_the_fix_up_while_that_gate_runs() {
    let w = reviewed_streaming("lane-stream-beside");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    // the gate beside the review saw the fix-up owed before it ended
    assert_eq!(seen(&w), "early");
    assert_eq!(w.events(), ["batch", "owed", "fixup", "owed", "beside"]);
    let lines = w.lane();
    assert_eq!(lines[2]["early"], true);
    assert_eq!(lines[2]["units"], json!(["lib lint"]));
    assert!(["attempt", "t0"].iter().all(|k| lines[2][k] == lines[4][k]));
    assert!(lines[3]["line"]
        .as_str()
        .unwrap()
        .contains("its gate still running"));
    assert_ne!(lines[4]["done"], 0);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert_eq!(step(&l), Ok(false));
    // its commit arrives before the review's reply: held for the reply, nothing run
    fix_up(&w, "lane-1");
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert!(w
        .lane()
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"] == json!([one])));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert_eq!(repairs::read(&w.common).len(), 1);
}

#[test]
fn a_lint_red_in_the_gate_a_red_review_runs_alone_owes_the_fix_up_with_the_findings_while_it_runs()
{
    let w = reviewed_streaming("lane-stream-gated");
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    // the gate beside the review green; then main moves, so the reply's step gates the candidate alone
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "z.txt", "z\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "another route"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let events = w.events();
    assert_eq!(events[3..], ["taken", "fixup", "owed", "run", "fixup"]);
    let lines = w.lane();
    assert_eq!(lines[4]["early"], true);
    assert_eq!(lines[4]["units"], json!(["lib lint", "review f1 scope"]));
    assert_eq!(lines[4]["attempt"], lines[6]["attempt"]);
    assert_eq!(lines[7]["ended"], true);
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["units"], json!(["lib lint", "review f1 scope"]));
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert_eq!(step(&l), Ok(false));
}

/// THE LATER REDS OF THE SAME ATTEMPT (468 T20, T30): put in before [`STREAM`]'s red `exit 1`, once the fix-up is owed - the common
/// directory's `stream-out` printed as the gate's output (a cover step's line), then, where `stream-wait` stands, the gate goes on
/// until the lane's log holds an `appended` wake (`seen2` early or late).
const LATER: &str = "if [ -f \"$$c/stream-out\" ]; then cat \"$$c/stream-out\"; if [ -f \"$$c/stream-wait\" ]; then i=0; while [ $$i -lt 100 ] && ! grep -q '\"appended\"' \"$$c/l7r-lane/lane.jsonl\"; do sleep 0.1; i=$$((i+1)); done; if grep -q '\"appended\"' \"$$c/l7r-lane/lane.jsonl\"; then echo early > \"$$c/seen2\"; else echo late > \"$$c/seen2\"; fi; fi; fi;";

/// [`STREAM`]'s recipe body (after `land:`) with [`LATER`] before its red's `exit 1`.
fn with_later() -> String {
    let body = &STREAM["land:\n".len()..];
    let (head, tail) = body.rsplit_once(" exit 1; fi\n").unwrap();
    format!("{head} {LATER} exit 1; fi\n{tail}")
}

/// The cover step's line for `lib/a.txt`, as `rustc.rs`'s `cover_ran` prints it.
const COVER: &str = "lib/a.txt - lines no test reaches: 3\n";

fn seen2(w: &World) -> String {
    std::fs::read_to_string(w.common.join("seen2"))
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

/// A world whose landing (`target` `land`) or gate (`done`) streams a lint red first and its later reds after the fix-up is owed.
fn streaming_later(tag: &str, target: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let recipe = with_later();
    let makefile = if target == "land" {
        makefile.replacen("land:\n", &format!("land:\n{recipe}"), 1)
    } else {
        format!("{makefile}done:\n{recipe}")
    };
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the streaming gate"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    if target != "land" {
        w.reviewed();
    }
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    std::fs::write(w.common.join("stream-out"), COVER).unwrap();
    w
}

#[test]
fn a_coverage_red_after_the_early_fix_up_is_appended_to_its_one_repair_while_the_gate_still_runs() {
    let w = streaming_later("lane-stream-later", "land");
    std::fs::write(w.common.join("stream-wait"), "").unwrap();
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    // the coverage red reached the repair, and its wake, before the gate ended
    assert_eq!(seen2(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "owed", "run", "fixup"]
    );
    let lines = w.lane();
    assert_eq!(lines[4]["repair"], "r1");
    assert_eq!(lines[4]["appended"], json!(["lib/a.txt cover-run"]));
    let said = lines[4]["line"].as_str().unwrap();
    assert!(said.starts_with("lane: batch lane-1 red again in what one pass fixes (lib/a.txt cover-run), its gate still running - appended to its one fix-up (repair r1)"), "{said}");
    assert!(said.ends_with("REPAIR=r1"), "{said}");
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}

#[test]
fn a_red_written_as_the_gate_ends_is_appended_by_the_reading_at_its_end_once() {
    let w = streaming_later("lane-stream-end", "land");
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let lines = w.lane();
    let wakes: Vec<&Value> = lines.iter().filter(|x| x["appended"].is_array()).collect();
    assert_eq!(wakes.len(), 1, "{lines:?}");
    assert_eq!(wakes[0]["appended"], json!(["lib/a.txt cover-run"]));
    assert_eq!(
        repairs::read(&w.common)[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run"])
    );
}

#[test]
fn a_lint_red_then_a_coverage_red_then_a_red_review_reply_end_in_one_repair_naming_all_three() {
    let w = streaming_later("lane-stream-three", "done");
    std::fs::write(w.common.join("stream-wait"), "").unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    // the gate beside the owed review: lint owes the fix-up, the coverage red joins it while that gate runs
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    assert_eq!(seen2(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "owed", "fixup", "owed", "owed", "beside"]
    );
    // the reply comes in red while the builder works: its finding joins the same repair, with one wake
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(false));
    let lines = w.lane();
    let last = lines.last().unwrap();
    assert_eq!(last["event"], "owed");
    assert_eq!(last["appended"], json!(["review f1 scope"]));
    assert!(last["line"]
        .as_str()
        .unwrap()
        .contains("its tier review's reply recorded red"));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run", "review f1 scope"])
    );
    // the next poll says nothing again, and the batch still awaits its fix-up
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    // the fix-up builder's brief names all three
    let offered = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(offered.len(), 1);
    assert_eq!(
        offered[0].units,
        ["lib lint", "lib/a.txt cover-run", "review f1 scope"]
    );
}

/// ONE WAKE FOR REDS THAT COME TOGETHER (468 T37): put in before [`STREAM`]'s red `exit 1`, once the fix-up is owed - each line of
/// the common directory's `stream-more` (a Phase line) written to the event log 0.3 s after the one before, then the gate goes on
/// until the lane's log holds an `appended` wake (`seen2` early or late).
const MORE: &str = "if [ -f \"$$c/stream-more\" ]; then while IFS= read -r x; do sleep 0.3; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; echo \"$$x\" | sed \"s|@TREE@|$$(pwd)|; s|@T@|$$now|g\" >> \"$$c/l7r-events/$$SPECIFY_FEATURE.jsonl\"; done < \"$$c/stream-more\"; i=0; while [ $$i -lt 100 ] && ! grep -q '\"appended\"' \"$$c/l7r-lane/lane.jsonl\"; do sleep 0.1; i=$$((i+1)); done; if grep -q '\"appended\"' \"$$c/l7r-lane/lane.jsonl\"; then echo early > \"$$c/seen2\"; else echo late > \"$$c/seen2\"; fi; fi;";

/// A world of four crates - `a` building on `lib`, `b` on `a`, `z` on none - whose landing streams `lib`'s lint red first and then
/// `more`, one Phase line each 0.3 s.
fn streaming_more(tag: &str, more: &[String]) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let body = &STREAM["land:\n".len()..];
    let (head, tail) = body.rsplit_once(" exit 1; fi\n").unwrap();
    let recipe = format!("{head} {MORE} exit 1; fi\n{tail}");
    put(
        &w.clone,
        "Makefile",
        &makefile.replacen("land:\n", &format!("land:\n{recipe}"), 1),
    );
    put(&w.clone, "lib/Cargo.toml", "[package]\nname = \"lib\"\n");
    put(
        &w.clone,
        "a/Cargo.toml",
        "[package]\nname = \"a\"\n\n[dependencies]\nlib = { path = \"../lib\" }\n",
    );
    put(
        &w.clone,
        "b/Cargo.toml",
        "[package]\nname = \"b\"\n\n[dependencies]\na = { path = \"../a\" }\n",
    );
    put(&w.clone, "z/Cargo.toml", "[package]\nname = \"z\"\n");
    git(&w.clone, &["add", "-A"]);
    git(
        &w.clone,
        &["commit", "-qm", "four crates and the streaming landing"],
    );
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    std::fs::write(w.common.join("stream-more"), more.concat()).unwrap();
    w
}

/// The lane's environment: the gate read every 0.1 s, an appended red's wake held 1.5 s for another to join it.
fn holding(key: &str) -> Option<String> {
    match key {
        KNOB => Some("0.1".to_owned()),
        WAKE_KNOB => Some("1.5".to_owned()),
        _ => None,
    }
}

/// The lane's `owed` lines that appended reds.
fn wakes(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["appended"].is_array())
        .collect()
}

#[test]
fn crate_after_crate_red_within_the_hold_wakes_once_naming_them_all_and_their_one_root() {
    let w = streaming_more(
        "lane-stream-coalesce",
        &[phase_of("a", "lint"), phase_of("b", "lint")],
    );
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &holding,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    // the one wake was said once the hold passed quiet, before the gate ended
    assert_eq!(seen2(&w), "early");
    let wakes = wakes(&w);
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["appended"], json!(["a lint", "b lint"]));
    assert_eq!(wakes[0]["root"], "lib");
    let said = wakes[0]["line"].as_str().unwrap();
    assert!(said.starts_with("lane: batch lane-1 red again in what one pass fixes (a lint, b lint), its gate still running; likely one root: lib (every other red crate builds on it - mend it first) - appended to its one fix-up (repair r1)"), "{said}");
    assert!(said.ends_with("REPAIR=r1"), "{said}");
    assert_eq!(
        repairs::read(&w.common)[0]["units"],
        json!(["lib lint", "a lint", "b lint"])
    );
}

#[test]
fn reds_farther_apart_than_the_hold_wake_once_each_and_a_red_crate_on_no_shared_root_names_none() {
    let w = streaming_more(
        "lane-stream-apart",
        &[phase_of("a", "lint"), phase_of("z", "lint")],
    );
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let wakes = wakes(&w);
    assert_eq!(wakes.len(), 2, "{wakes:?}");
    assert_eq!(wakes[0]["appended"], json!(["a lint"]));
    // `a` builds on `lib`: the one root of the two red crates so far
    assert_eq!(wakes[0]["root"], "lib");
    // `z` builds on nothing: no root of the three
    assert_eq!(wakes[1]["appended"], json!(["z lint"]));
    assert!(wakes[1]["root"].is_null(), "{:?}", wakes[1]);
    assert!(!wakes[1]["line"]
        .as_str()
        .unwrap()
        .contains("likely one root"));
}

/// A red `make static` step's line (468 T29, `scripts/gates/static-run.sh`): its kept log `log`, its first findings none.
fn static_step(name: &str, log: &str) -> String {
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"static\",\"step\":\"static\",\"name\":\"{name}\",\"t0\":\"@T@\",\"t1\":\"@T@\",\"code\":1,\"clone\":\"@TREE@\",\"log\":\"{log}\"}}\n"
    )
}

#[test]
fn a_cover_red_kept_by_its_static_step_owes_the_fix_up_while_the_gate_runs_though_the_attempt_shows_none_of_it(
) {
    // 468 T29: at rust-only make done keeps static's output until the tests end, so the attempt's file shows no cover line; the
    // step's own line names its kept log, which names the change's file
    let w = streaming(
        "lane-stream-static",
        &static_step("rust cover", "l7r-static-failed/cover.log"),
    );
    let kept = w.common.join("l7r-static-failed");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(
        kept.join("cover.log"),
        "rust-checks: cover FAILED on lib\nlib/a.txt - lines no test reaches: 3\n",
    )
    .unwrap();
    let one = w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let lines = w.lane();
    assert_eq!(lines[2]["event"], "fixup");
    assert_eq!(lines[2]["units"], json!(["lib/a.txt cover-run"]));
    assert_eq!(lines[2]["carried"], json!([one]));
    assert_eq!(lines[2]["early"], true);
}

#[test]
fn a_red_static_step_whose_kept_log_is_gone_is_read_by_its_first_findings() {
    let d = l7r_shared::tempdir::TempDir::new("lane-stream-findings");
    let tree = d.path().to_string_lossy().into_owned();
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        json!({"ev": "Phase", "step": "static", "t0": a, "t1": b, "code": 1, "clone": tree, "log": "l7r-static-failed/gone.log",
            "findings": ["rust-checks: cover FAILED on lib", "lib/a.txt - lines no test reaches: 3"]}),
        json!({"ev": "Phase", "step": "static", "t0": a, "t1": b, "code": 1, "clone": tree, "findings": ["x"]}),
    ];
    let text = super::super::stream::steps(
        d.path(),
        &events,
        ("2026-11-28T03:00:00.000Z", "2026-11-28T03:10:00.000Z"),
        d.path(),
    );
    assert_eq!(
        text,
        "\nrust-checks: cover FAILED on lib\nlib/a.txt - lines no test reaches: 3\nx"
    );
}

/// The pool log's `done` line of the fix-up's hand-in of `sha`, answering repair `r1` (`Found::fixed`).
fn handed(w: &World, sha: &str) {
    let line = json!({"utc": "2026-12-01T00:00:01Z", "event": "done", "repair_of": "r1", "detail": "461 T01", "commit": sha});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{line}\n")).unwrap();
}

#[test]
fn a_red_reply_after_the_fix_up_s_commit_arrived_is_appended_and_owed_again_on_that_commit_then_taken_as_one(
) {
    let w = reviewed_streaming("lane-stream-late-reply");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    // the gate beside the owed review owes the fix-up; its commit arrives before the reply, held for it
    assert_eq!(step(&l), Ok(true));
    let base = w.lane()[2]["base"].as_str().unwrap().to_owned();
    let first = fix_up(&w, "lane-1");
    handed(&w, &first);
    assert_eq!(step(&l), Ok(false));
    // the reply comes in red after that commit: its finding joins the same repair, owed again on the commit, with one wake
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(false));
    let last = w.lane().last().cloned().unwrap();
    assert_eq!(last["event"], "owed");
    assert_eq!(last["appended"], json!(["review f1 scope"]));
    let said = last["line"].as_str().unwrap();
    assert!(said.contains("after its fix-up's commit arrived"), "{said}");
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    let offered = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].units, ["lib lint", "review f1 scope"]);
    assert_eq!(offered[0].base, first);
    // the next poll says nothing again, nothing run
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    // the second commit, on the first, is taken as ONE commit on the batch as carried, and its check asked of both
    let second = fix_up_in(&w, "lane-1", "found.txt");
    handed(&w, &second);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert!(!lines.iter().any(|x| x["event"] == "eject"), "{lines:?}");
    let check = lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x["fixup"].is_string())
        .unwrap();
    let one_commit = check["fixup"].as_str().unwrap();
    assert_eq!(
        git(&w.clone, &["rev-parse", &format!("{one_commit}^")]),
        base
    );
    let files = git(&w.clone, &["ls-tree", "--name-only", one_commit]);
    assert!(
        files.contains("fixed.txt") && files.contains("found.txt"),
        "{files}"
    );
}

/// 468 T40 on a start's resume, and a squash that cannot be made (lane-74's fix-up r118): the red reply after the fix-up's commit is
/// owed again by the resume as by the step, which then passes the batch by; a second commit whose batch as carried names no commit
/// is refused, the batch left open.
#[test]
fn a_resume_owes_the_late_reply_again_and_a_squash_onto_no_commit_is_refused() {
    let w = reviewed_streaming("lane-stream-late-resume");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let first = fix_up(&w, "lane-1");
    handed(&w, &first);
    assert_eq!(step(&l), Ok(false));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    let b = open(&w);
    let before = w.lane().len();
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    let lines = w.lane();
    assert_eq!(lines.len(), before + 2);
    assert_eq!(lines[before]["event"], "fixup");
    assert_eq!(lines[before]["base"].as_str(), Some(first.as_str()));
    assert_eq!(lines[before + 1]["event"], "owed");
    // the second commit arrives, but the re-owed line's batch as carried is no commit: the two cannot be made one
    let second = fix_up_in(&w, "lane-1", "found.txt");
    handed(&w, &second);
    let file = w.common.join("l7r-lane/lane.jsonl");
    let carried = lines[before][fixup::late::AGAIN]
        .as_str()
        .unwrap()
        .to_owned();
    let text = std::fs::read_to_string(&file).unwrap();
    let bad = format!(r#""{}":"{carried}""#, fixup::late::AGAIN);
    assert!(text.contains(&bad), "{text}");
    let none = format!(r#""{}":"{}""#, fixup::late::AGAIN, "0".repeat(40));
    std::fs::write(&file, text.replace(&bad, &none)).unwrap();
    let err = step(&l).unwrap_err();
    assert!(
        err.contains("could not be made one on the batch as carried"),
        "{err}"
    );
}

/// The batch of a late red reply (468 T40) whose lane log reads as nothing once `settle` has written to it: a byte no UTF-8 holds
/// put on the log's end, so `lane_log::lines_of`'s read fails and gives no line, as a log it cannot read does. Its lane, the batch
/// before `settle`, the log's length then and the log's path.
fn unreadable_after_settle(tag: &str) -> (World, Batch, usize, std::path::PathBuf) {
    let w = reviewed_streaming(tag);
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let first = fix_up(&w, "lane-1");
    handed(&w, &first);
    assert_eq!(step(&l), Ok(false));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    let b = open(&w);
    let before = w.lane().len();
    let file = w.common.join("l7r-lane/lane.jsonl");
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\xff\n");
    std::fs::write(&file, bytes).unwrap();
    (w, b, before, file)
}

/// The log read again with the unreadable byte taken out: the lines `settle` and anything after it wrote.
fn after_settle(w: &World, file: &std::path::Path, before: usize) -> Vec<Value> {
    let bytes: Vec<u8> = std::fs::read(file)
        .unwrap()
        .into_iter()
        .filter(|&c| c != 0xff)
        .collect();
    std::fs::write(file, bytes).unwrap();
    w.lane()[before..].to_vec()
}

/// lane-77's tier review finding f125: where the batch cannot be read again after `settle` owed its fix-up again, a resume STOPS -
/// it never runs the attempt from the batch as it was before `settle`, which lacks the re-owed line and reads the first fix-up
/// commit as arrived.
#[test]
fn a_resume_whose_log_reads_as_nothing_after_settle_stops_and_runs_no_attempt() {
    let (w, b, before, file) = unreadable_after_settle("lane-stream-late-unread-resume");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    let events: Vec<Value> = after_settle(&w, &file, before)
        .iter()
        .map(|x| x["event"].clone())
        .collect();
    assert_eq!(events, [json!("fixup"), json!("owed")]);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}

/// f125 on the step's poll: the batch unread after `settle` owed its fix-up again is passed by, nothing taken or run.
#[test]
fn a_poll_whose_log_reads_as_nothing_after_settle_stops_and_takes_nothing() {
    let (w, b, before, file) = unreadable_after_settle("lane-stream-late-unread-poll");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(fixup::poll(&l, &b), Ok(false));
    let events: Vec<Value> = after_settle(&w, &file, before)
        .iter()
        .map(|x| x["event"].clone())
        .collect();
    assert_eq!(events, [json!("fixup"), json!("owed")]);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}

mod head;
mod unbriefed;

/// 468 T87: at the knob's `runner` the fix-up owed while the gate runs wakes no session - its line written moved and deferred -
/// and the runner briefs and starts its builder once the attempt has ended, the one brief holding every red the gate showed.
#[test]
fn at_lane_dispatch_runner_the_early_fix_up_is_held_and_its_builder_started_at_the_gate_s_end() {
    let w = streaming("lane-stream-runner", &phase("lint"));
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T87's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let shell = w.dir.path().join("shell");
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
            pool.display()
        ),
    );
    let claude = w.dir.path().join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\necho started\n");
    let (shell, claude) = (
        shell.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    let env = move |k: &str| match k {
        crate::dispatch::builder::SHELL => Some(shell.clone()),
        crate::dispatch::PROGRAM => Some(claude.clone()),
        _ => fast(k),
    };
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "run", "fixup", "owed", "move"]
    );
    let lines = w.lane();
    assert_eq!(lines[3]["moved"], true);
    assert_eq!(lines[3]["deferred"], true);
    assert!(lines[3].get("pid").is_none());
    assert_eq!(lines[6]["repair"], "r1");
    assert_eq!(lines[6]["builder"], pool.to_string_lossy().as_ref());
    assert!(lines[6]["line"]
        .as_str()
        .unwrap()
        .starts_with("lane: batch lane-1's fix-up (repair r1), its gate ended (lib lint): "));
    // the early line's brief said again, as the line the session reads where the start fails (f168)
    assert!(lines[6]["line"].as_str().unwrap().contains(
        " - ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of refs/l7r/batch/lane-1 the batch's next attempt - brief it: make builder-brief T=T01 F=461 KIND=fixup"
    ));
    assert_eq!(lines[7]["move"], "dispatch");
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// 468 T87: a wake for reds appended before the runner's builder starts is held for its one brief; once it started, said as before.
#[test]
fn at_lane_dispatch_runner_an_appended_red_s_wake_is_held_until_the_builder_starts() {
    let w = world("lane-stream-runner-appended");
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T87's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let l = lane_of(&w);
    let added = ["lib cover-run".to_owned()];
    fixup::wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    let last = w.lane().pop().unwrap();
    assert_eq!(
        (last["moved"].clone(), last["deferred"].clone()),
        (json!(true), json!(true))
    );
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": "/pool/t1"});
    log::append(&w.common, "2026-12-03T12:00:00Z", "owed", &fields).unwrap();
    fixup::wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    assert!(w.lane().pop().unwrap().get("moved").is_none());
    // 468 T92: once the runner's builder started (its line moved, its pid, output and tree) and its hand-in is in - here no `fixup`
    // line names a ref still at its base - a later wake rides its line, no session woken (468 T100: else it restarts, below)
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": "/pool/t1", "moved": true, "pid": 4242, "agent_log": "/a/lane-1.log"});
    log::append(&w.common, "2026-12-03T12:01:00Z", "owed", &fields).unwrap();
    fixup::wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    let last = w.lane().pop().unwrap();
    assert_eq!(
        (
            last["moved"].clone(),
            last["pid"].clone(),
            last["builder"].clone(),
            last.get("deferred").is_none()
        ),
        (json!(true), json!(4242), json!("/pool/t1"), true)
    );
    assert!(last["line"]
        .as_str()
        .unwrap()
        .contains("after the runner's builder handed in or began to"));
    assert_eq!(last["appended"], json!(added));
}

/// 468 T100 (tier review finding f171 of lane-123): reds appended to the repair after the runner's builder started RESTART it - the
/// running builder stopped and one started again in its own tree on the entry as it now stands, its uncommitted edits kept there -
/// so the one fix-up mends them; under ONE FIX-UP A BATCH a red it never learned of ejects its change at the next attempt.
#[test]
fn at_lane_dispatch_runner_an_appended_red_restarts_the_started_builder_in_its_tree() {
    let w = world("lane-stream-runner-restart");
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T100's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let shell = w.dir.path().join("shell");
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
            pool.display()
        ),
    );
    let claude = w.dir.path().join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\necho \"$2\"\nexec sleep 30\n");
    let (shell, claude) = (
        shell.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    // the first builder, as the gate's end started it: alive, in the pool tree, the batch's marker on it
    let old = crate::dispatch::start_in(
        &w.common,
        &pool,
        "lane-1",
        &["sleep".to_owned(), "30".to_owned()],
    )
    .unwrap();
    let asked = json!({"batch": "lane-1", "n": 1, "repair": "r1", "base": "b", "ref": "refs/l7r/batch/lane-1"});
    log::append(&w.common, "2026-12-03T12:00:00Z", "fixup", &asked).unwrap();
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": pool.to_string_lossy(), "moved": true, "pid": old.pid, "agent_log": old.log.to_string_lossy()});
    log::append(&w.common, "2026-12-03T12:01:00Z", "owed", &fields).unwrap();
    let env = move |k: &str| match k {
        crate::dispatch::builder::SHELL => Some(shell.clone()),
        crate::dispatch::PROGRAM => Some(claude.clone()),
        _ => fast(k),
    };
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    let added = ["lib cover-run".to_owned()];
    fixup::wake(
        &l,
        "lane-1",
        "r1",
        (&added, "its tier review's reply"),
        None,
    )
    .unwrap();
    let proc = std::path::Path::new("/proc");
    let gone = (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        !l7r_shared::lane_wake::agent::lives(proc, u64::from(old.pid), "lane-1")
    });
    let lines = w.lane();
    let owed = lines
        .iter()
        .rev()
        .find(|l| l["event"] == "owed")
        .unwrap()
        .clone();
    let new = owed["pid"].as_u64().unwrap_or(0);
    let _ = std::process::Command::new("kill")
        .args(["-KILL", &old.pid.to_string(), &new.to_string()])
        .status();
    assert!(gone, "the builder at work is stopped");
    assert_ne!(new, u64::from(old.pid));
    assert_eq!(owed["builder"], pool.to_string_lossy().as_ref());
    assert_eq!(owed["appended"], json!(added));
    assert!(owed["line"]
        .as_str()
        .unwrap()
        .contains("restarted in its tree"));
    assert_eq!(lines.last().unwrap()["move"], "dispatch");
    // the new builder's prompt is the entry as it now stands: the appended red named
    let out = owed["agent_log"].as_str().unwrap().to_owned();
    assert!(within_s(|| std::fs::read_to_string(&out)
        .unwrap_or_default()
        .contains("lib cover-run")));
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// Whether `done` holds within five seconds, asked every 20 ms.
fn within_s(done: impl Fn() -> bool) -> bool {
    (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        done()
    })
}
