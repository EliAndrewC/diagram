// The hourly checkpoint on scratch repositories: the switch, the clock, the waits and idle gaps, the hold, the dispatch refusal, the
// opening and the close.

use std::path::Path;

use serde_json::{json, Value};

use super::super::readings::tests::{stub, HAMLET};
use super::super::tests::{bare, events, feature, linked_files, map, put};
use super::*;

// Worked from `secs` ago to a minute ago, an event every ten minutes: no idle gap.
fn worked(root: &Path, secs: i64) {
    let mut rows: Vec<(i64, &str, bool)> = Vec::new();
    let mut ago = secs;
    while ago > 60 {
        rows.push((ago, "PreToolUse", false));
        ago -= 600;
    }
    rows.push((60, "PreToolUse", false));
    events(root, "900-x", &rows);
}

fn clock_of(root: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(".git").join(CLOCK)).unwrap()).unwrap()
}

fn cp(root: &Path, a: &[&str]) -> Reply {
    let mut all: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
    all.extend(["--root".to_owned(), root.to_string_lossy().into_owned()]);
    cli_by(&all, &own(Path::new(".")), &|r| stub(r))
}

// Each test reads an environment of its own, never the session's exports: the readers below shadow the crate's and are handed a root
// that carries an empty one.
fn own(root: &Path) -> Rooted {
    Rooted::with(root, &[])
}

fn state(root: &Path, at: Option<f64>) -> Map<String, Value> {
    super::state_by(&own(root), at, &stub(root))
}

fn hold(root: &Path, at: Option<f64>) -> String {
    super::hold_by(&own(root), at, &stub(root))
}

fn due(root: &Path, tool: &str, atype: &str, at: f64) -> String {
    super::due(&own(root), tool, atype, at, &stub(root))
}

fn open_checkpoint(root: &Path, at: f64, exported: &str) -> Result<String, String> {
    super::open_checkpoint(&own(root), at, exported, &stub(root))
}

#[test]
fn the_process_readers_answer_as_their_own_on_a_tree_with_no_feature() {
    let d = super::super::tests::dir("process-readers");
    assert_eq!(super::state(&d, None), state(&d, None));
    assert_eq!(super::hold(&d, None), hold(&d, None));
    assert_eq!(super::cli(&["status".to_owned(), "bad".to_owned()]).code, 2);
}

// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
#[test]
fn the_switch_suspends_and_resumes_with_a_reason() {
    let r = bare("switch");
    assert!(suspended(&r).is_empty());
    let off = cp(&r, &["switch", "off", "--why", "a test reason"]);
    assert_eq!(
        (off.code, off.stdout.as_str()),
        (0, "step-back: suspended - a test reason\n")
    );
    let sw = suspended(&r);
    assert_eq!(
        (sw["who"].clone(), sw["why"].clone()),
        (json!("unknown"), json!("a test reason"))
    );
    let on = cp(&r, &["switch", "on", "--why", "  resume it  "]);
    assert_eq!(on.stdout, "step-back: resumed - resume it\n");
    assert!(suspended(&r).is_empty());
    for why in ["one", "go on"] {
        let short = cp(&r, &["switch", "off", "--why", why]);
        assert_eq!(
            (short.code, short.stderr.as_str()),
            (
                2,
                "step-back: make step-back-off|step-back-on REASON=\"<why, two words and eight characters or more>\"\n"
            )
        );
    }
    assert_eq!(cp(&r, &["switch", "--why", "two words"]).code, 2);
    let nogit = super::super::tests::dir("who");
    let by = Readings {
        user: Box::new(|| "T Tester".to_owned()),
        ..stub(&nogit)
    };
    let thrown = throw(&nogit, ("on", "two words"), 0.0, &by).unwrap();
    assert_eq!(thrown["utc"], json!("1970-01-01T00:00:00Z"));
    assert_eq!(thrown["who"], json!("T Tester"));
}

// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn the_state_counts_the_hour_less_the_waits_and_the_idle_gaps() {
    let r = bare("state");
    assert_eq!(
        Value::Object(state(&r, None)),
        json!({"feature": "", "due": false})
    );
    feature(&r, "900-x", "- [ ] T1\n");
    assert_eq!(state(&r, None)["due"], json!(false), "no event log");
    events(
        &r,
        "900-x",
        &[(7200, "PreToolUse", false), (60, "PreToolUse", false)],
    );
    let st = state(&r, None);
    assert_eq!(
        (st["due"].clone(), st["hour"].clone(), st["open"].clone()),
        (json!(false), json!(1), json!(""))
    );
    worked(&r, 7200);
    assert_eq!(state(&r, None)["due"], json!(true));
    // a wait on the GM: from a Stop to his next prompt; a background agent's stop does not end it, the session's own act does
    events(
        &r,
        "900-x",
        &[
            (7200, "PreToolUse", false),
            (6000, "Stop", false),
            (5000, "SubagentStop", false),
            (4000, "Stop", false),
            (3000, "UserPromptSubmit", true),
            (2900, "PreToolUse", false),
            (2800, "Stop", false),
            (2700, "UserPromptSubmit", false),
            (2000, "UserPromptSubmit", true),
            (1900, "Stop", false),
            (1800, "PreToolUse", false),
            (60, "Other", false),
        ],
    );
    put(
        &r,
        ".git/l7r-events/900-x.jsonl",
        &(std::fs::read_to_string(r.join(".git/l7r-events/900-x.jsonl")).unwrap()
            + "not json\n[1]\n"),
    );
    let st = state(&r, None);
    assert_eq!(st["due"], json!(true));
    assert!((gm_waits(&events_log(&r, "900-x"), 0.0, now()) - 3000.0).abs() < 2.0);
    assert!((idle(&events_log(&r, "900-x"), 0.0, now()) - 540.0).abs() < 2.0);
    assert!(
        gm_waits(&events_log(&r, "nolog"), 0.0, 1.0).abs() < 1e-9
            && idle(&events_log(&r, "nolog"), 0.0, 1.0).abs() < 1e-9
    );
    let nogit = super::super::tests::dir("events");
    assert!(events_of(&nogit).is_empty());
    // the clock's own fields
    put(
        &r,
        ".git/glyph-clock.json",
        r#"{"900-x": {"checkpoint_at": 5, "checkpoints": 2, "checkpoint_trigger": "hour:900-x@3", "checkpoint_units": ["u"], "units_since": 7}}"#,
    );
    let st = state(&r, None);
    assert_eq!(
        (
            st["hour"].clone(),
            st["open"].clone(),
            st["units"].clone(),
            st["units_since"].clone()
        ),
        (json!(3), json!("hour:900-x@3"), json!(["u"]), json!(7.0))
    );
    put(
        &r,
        STEP_BACK,
        "state = \"off\"\nwhy = \"w w\"\nwho = \"x\"\nutc = \"u\"\n",
    );
    let st = state(&r, None);
    assert_eq!(
        (st["suspended"].clone(), st["open"].clone()),
        (json!(true), json!(""))
    );
    put(&r, ".git/glyph-clock.json", r#"{"900-x": 4}"#);
    assert_eq!(state(&r, None)["hour"], json!(1));
}

// Not every line of the log is an event of the session. A `Phase` line, or a background run's `BgEnd`, inside an idle stretch leaves the
// stretch whole: 2940 s between the two tool calls, 1740 s of it idle. Read as an event it would split the stretch in two and leave
// 540 s of idle time.
// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn a_phase_or_a_bgend_line_never_splits_an_idle_stretch() {
    let r = bare("idle-aside");
    events(
        &r,
        "900-x",
        &[
            (3000, "PreToolUse", false),
            (1500, "Phase", false),
            (1400, "BgEnd", false),
            (60, "PreToolUse", false),
        ],
    );
    assert!((idle(&events_log(&r, "900-x"), 0.0, now()) - 1740.0).abs() < 2.0);
    let kinds: Vec<String> = events_log(&r, "900-x")
        .iter()
        .map(|(_, e)| ev(e).to_owned())
        .collect();
    assert_eq!(kinds, ["PreToolUse", "PreToolUse"]);
}

// With the step-back on, the state reads the feature's event log once for the waits and the idle gaps together: the log can be tens of
// megabytes.
#[test]
fn the_state_reads_the_event_log_once() {
    let r = bare("one-read");
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    READS.with(|c| c.set(0));
    assert_eq!(state(&r, None)["due"], json!(true));
    assert_eq!(READS.with(std::cell::Cell::get), 1);
}

// The readings of `root`, each ask of the feature's reopening - the start's read - counted in `asked`.
fn counting<'a>(root: &'a Path, asked: &'a std::cell::Cell<u32>) -> Readings<'a> {
    Readings {
        reopened: Box::new(|_, _| {
            asked.set(asked.get() + 1);
            None
        }),
        ..stub(root)
    }
}

fn events_of(root: &Path) -> Vec<(f64, Value)> {
    events_log(root, "x")
}

fn events_log(root: &Path, feature: &str) -> Vec<(f64, Value)> {
    super::events(root, feature)
}

// Asserts SESSION_STEPS_BACK_HOURLY.tick_held.
#[test]
fn the_hold_names_what_the_checkpoint_owes() {
    let r = bare("hold");
    assert_eq!(hold(&r, None), "");
    map(&r, "pool", "m", &["well"]);
    put(&r, ".git/owed", HAMLET);
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    assert!(hold(&r, None).starts_with("the feature has run an hour since its last checkpoint"));
    put(&r, STEP_BACK, "state = \"off\"\n");
    assert_eq!(hold(&r, None), "");
    std::fs::remove_file(r.join(STEP_BACK)).unwrap();
    put(
        &r,
        ".git/glyph-clock.json",
        r#"{"900-x": {"checkpoint_trigger": "hour:900-x@2"}}"#,
    );
    assert!(hold(&r, None).contains("(/tmp/l7r-check/step-back-900-x-2/MANIFEST.md)"));
}

// The units the last checkpoint owed hold until each is answered or dispatched. A test of its own because its holds together are slow.
// Asserts SESSION_STEPS_BACK_HOURLY.tick_held.
#[test]
fn the_hold_names_the_units_the_last_checkpoint_owed_until_each_is_answered_or_dispatched() {
    let r = bare("hold-units");
    map(&r, "pool", "m", &["well"]);
    put(&r, ".git/owed", HAMLET);
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    let t = int_of(now());
    put(&r, ".git/glyph-clock.json", &json!({"900-x": {"checkpoint_at": t, "checkpoint_units": ["settlement-review--m", "gone"], "units_since": t - 60}}).to_string());
    assert_eq!(hold(&r, None), "the last checkpoint owed 1 review unit(s) not yet dispatched: settlement-review--m - `make verify` writes one prompt per unit; on a green gate dispatch one agent per unit, all in one message, as the line it prints says (feature 383)");
    put(&r, ".git/key", "K");
    put(
        &r,
        ".git/review-verdicts/settlement-review--m.json",
        r#"{"verdict": "PASS", "engine_key": "K"}"#,
    );
    assert_eq!(hold(&r, None), "", "answered at the tree's engine key");
    std::fs::remove_file(r.join(".git/review-verdicts/settlement-review--m.json")).unwrap();
    put(
        &r,
        ".git/pairing-state.json",
        &json!({"dispatched": {"settlement-review--m": {"at": t}}}).to_string(),
    );
    assert_eq!(hold(&r, None), "", "dispatched since it opened");
    put(
        &r,
        ".git/glyph-clock.json",
        &json!({"900-x": {"checkpoint_at": t, "checkpoint_units": [], "units_since": t}})
            .to_string(),
    );
    assert_eq!(hold(&r, None), "");
    assert_eq!(cp(&r, &["hold"]).code, 0);
}

// A verdict is written at the engine key, which covers every pool sheet, so any one sheet's edit moves it. A PASS or NEEDS-WORK at an
// older key still answers while its own sheet's drawing and notes hash as the review read them (`content_key`); with a moved sheet, or
// no hash recorded, it does not.
// Asserts SESSION_STEPS_BACK_HOURLY.tick_held.
#[test]
fn a_verdict_at_an_older_key_answers_while_its_sheet_hashes_as_reviewed() {
    let r = bare("hold-carried");
    map(&r, "pool", "m", &["well"]);
    put(&r, ".git/owed", HAMLET);
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    let t = int_of(now());
    put(&r, ".git/glyph-clock.json", &json!({"900-x": {"checkpoint_at": t, "checkpoint_units": ["settlement-review--m"], "units_since": t - 60}}).to_string());
    put(&r, ".git/key", "K1");
    let at = |verdict: &str, content: &str| {
        put(
            &r,
            ".git/review-verdicts/settlement-review--m.json",
            &json!({"verdict": verdict, "engine_key": "K0", "content_key": content}).to_string(),
        );
        hold(&r, None)
    };
    let reviewed = super::super::prereq::content_key(&r, "m");
    assert_eq!(reviewed.len(), 16);
    // the sheet hashes as the review read it
    assert_eq!(at("PASS", &reviewed), "");
    assert_eq!(at("NEEDS-WORK", &reviewed), "");
    let held = "the last checkpoint owed 1 review unit(s) not yet dispatched: settlement-review--m";
    assert!(at("NOT-REVIEWABLE", &reviewed).starts_with(held));
    // the sheet moved, and no content key recorded
    assert!(at("PASS", "0123456789abcdef").starts_with(held));
    assert!(at("PASS", "").starts_with(held));
}

// Asserts SESSION_STEPS_BACK_HOURLY.opened_past_hour.
#[test]
fn past_the_hour_a_gate_or_a_dispatch_is_refused_until_the_step_back() {
    let r = bare("due");
    feature(&r, "900-x", "- [ ] T1\n");
    let t = now();
    assert_eq!(due(&r, "Agent", "x", t), "");
    assert!(r.join(".git").join(ADMITTED).is_file());
    worked(&r, 7200);
    assert_eq!(due(&r, "Agent", "round-arbiter", t), "");
    assert_eq!(due(&r, "Agent", "x", t + 1.0), "");
    assert!(due(&r, "Agent", "x", t + 60.0).starts_with("the feature's hour is up"));
    assert!(due(&r, "Bash", "", t).starts_with("the feature's hour is up"));
    put(&r, ".git/checkpoint-admitted", "nonsense\n");
    assert!(due(&r, "Agent", "x", t).starts_with("the feature's hour is up"));
    let refused = cp(&r, &["due", "--tool", "Bash"]);
    assert_eq!(refused.code, 1);
    put(
        &r,
        ".git/glyph-clock.json",
        r#"{"900-x": {"checkpoint_trigger": "hour:900-x@1"}}"#,
    );
    assert_eq!(due(&r, "Bash", "", t), "", "the step-back is open");
    let nogit = super::super::tests::dir("due-nogit");
    assert_eq!(due(&nogit, "Agent", "x", t), "");
}

// An off switch answers "not due" before the feature's start is read, since that read is slow and every Agent call would pay for it.
// The stub counts the asks for the feature's reopening, which only the start makes. A dispatch is still admitted (its mark written), as
// when not due.
// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
#[test]
fn an_off_switch_answers_not_due_without_reading_the_start() {
    let r = bare("due-off");
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    put(&r, STEP_BACK, "state = \"off\"\n");
    let (t, asked) = (now(), std::cell::Cell::new(0));
    let by = counting(&r, &asked);
    let due = |tool: &str, atype: &str| super::due(&own(&r), tool, atype, t, &by);
    assert_eq!(due("Bash", ""), "");
    assert_eq!(due("Agent", "x"), "");
    assert!(r.join(".git").join(ADMITTED).is_file());
    assert_eq!(asked.get(), 0);
    // switched on, the same tree is due, and the start was read
    std::fs::remove_file(r.join(STEP_BACK)).unwrap();
    assert!(due("Bash", "").starts_with("the feature's hour is up"));
    assert_eq!(asked.get(), 1);
}

// An off switch holds nothing before the feature's start is read: every hand-in's tick asks the hold, and the walk of the feature's
// commits that finds the start has taken over five minutes. The stub counts the asks for the reopening, which only the start makes.
// Asserts SESSION_STEPS_BACK_HOURLY.tick_held.
#[test]
fn an_off_switch_holds_nothing_without_reading_the_start() {
    let r = bare("hold-off");
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    put(&r, STEP_BACK, "state = \"off\"\n");
    let asked = std::cell::Cell::new(0);
    let by = counting(&r, &asked);
    let hold = || super::hold_by(&own(&r), None, &by);
    assert_eq!(hold(), "");
    assert_eq!(asked.get(), 0);
    // switched on, the same tree holds, and the start was read
    std::fs::remove_file(r.join(STEP_BACK)).unwrap();
    assert!(hold().starts_with("the feature has run an hour since its last checkpoint"));
    assert_eq!(asked.get(), 1);
}

// Asserts SESSION_STEPS_BACK_HOURLY.ruling_restarts_hour.
#[test]
fn the_hour_opens_once_and_its_ruling_closes_it() {
    let r = bare("open");
    map(&r, "pool", "m", &["well"]);
    put(&r, ".git/owed", HAMLET);
    let opened = |exported: &str| open_checkpoint(&r, now(), exported);
    assert_eq!(opened("").unwrap_err(), "the checkpoint is not due - the feature's next hour is up at never (no feature or event log)");
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(600, "PreToolUse", false)]);
    let not = opened("").unwrap_err();
    assert!(
        not.starts_with("the checkpoint is not due - the feature's next hour is up at ")
            && not.ends_with(" s")
    );
    put(&r, "specs/open/features/901-y/x", "");
    assert_eq!(opened("901-y/").unwrap_err(), ".tooling/feature.json names 900-x but this session works 901-y: run `make use-feature F=901` first");
    assert_eq!(misaligned(&r, "999-none"), "");
    assert_eq!(misaligned(&r, "900-x"), "");
    put(
        &r,
        STEP_BACK,
        "state = \"off\"\nwhy = \"w w\"\nutc = \"u\"\n",
    );
    assert_eq!(opened("").unwrap_err(), "the hourly step-back is suspended (None, u: w w) - make step-back-on REASON=\"<why>\" resumes it (feature 405 T43)");
    std::fs::remove_file(r.join(STEP_BACK)).unwrap();
    worked(&r, 7200);
    assert_eq!(opened("").unwrap(), "hour:900-x@1");
    let mine = clock_of(&r)["900-x"].clone();
    assert_eq!(
        (
            mine["checkpoint_trigger"].clone(),
            mine["checkpoint_units"].clone()
        ),
        (
            json!("hour:900-x@1"),
            json!(["settlement-review--m", "glyph-check--well--m"])
        )
    );
    let owed: Value =
        serde_json::from_str(&std::fs::read_to_string(r.join(".git/arbiter-owed.json")).unwrap())
            .unwrap();
    assert!(owed.get("hour:900-x@1").is_some());
    assert_eq!(opened("").unwrap(), "hour:900-x@1", "opened once");
    assert_eq!(cp(&r, &["open"]).stdout, "hour:900-x@1\n");
    let at = mine["checkpoint_open_at"].clone();
    close_checkpoint(&r, "hour:900-x@1");
    let mine = clock_of(&r)["900-x"].clone();
    assert_eq!(
        (
            mine["checkpoint_at"].clone(),
            mine["checkpoints"].clone(),
            mine.get("checkpoint_trigger").is_none()
        ),
        (at, json!(1), true)
    );
    // a second close of a trigger nothing holds changes nothing; with no open time it closes at now
    put(
        &r,
        ".git/glyph-clock.json",
        r#"{"900-x": {"checkpoint_trigger": "hour:900-x@2", "checkpoints": 1}, "other": 3, "y": {"checkpoint_trigger": "z"}}"#,
    );
    close_checkpoint(&r, "hour:900-x@2");
    assert!(clock_of(&r)["900-x"]["checkpoint_at"].as_i64().unwrap() > 1_000_000_000);
    let no = cp(&r, &["open"]);
    assert_eq!(no.code, 1);
    let nogit = super::super::tests::dir("close-nogit");
    close_checkpoint(&nogit, "x");
}

#[test]
fn the_command_line_reads_as_argparse_did() {
    let r = bare("cli");
    assert_eq!(cp(&r, &["nope"]).code, 2);
    assert_eq!(cp(&r, &["switch", "maybe"]).code, 2);
    assert_eq!(cli(&[]).code, 2);
    let status = cp(&r, &["status"]);
    assert_eq!(
        status.stdout,
        "{\n \"feature\": \"\",\n \"due\": false\n}\n"
    );
    let elsewhere = cli(&["status".to_owned(), "--root".to_owned(), "/".to_owned()]);
    assert_eq!(elsewhere.code, 0);
}

// In a linked worktree (a builder's pool tree, the landing worktree) the checkpoint reads the event log, the clock, the pairing and the
// verdicts from the common git directory, where the hooks and the review write them. Read from the tree's own, a verdict the review
// recorded would leave its unit unanswered.
#[test]
fn a_linked_worktree_reads_the_clones_checkpoint_state() {
    let r = bare("linked-checkpoint");
    worked(&r, 7200);
    put(
        &r,
        ".git/glyph-clock.json",
        r#"{"900-x": {"checkpoint_at": 5}}"#,
    );
    put(
        &r,
        ".git/review-verdicts/settlement-review--m.json",
        r#"{"verdict": "PASS", "engine_key": "K"}"#,
    );
    let wt = linked_files(&r);
    assert!(!events_log(&wt, "900-x").is_empty());
    assert_eq!(clock(&wt).1["900-x"]["checkpoint_at"], json!(5));
    assert!(answered(&wt, "settlement-review--m", "m", "K"));
}

// A switch missing from a tree of this project is said, not read as on in silence: "the feature's hour is up" alone would hide that the
// tree's layout has moved the switch from the path this build reads.
// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
// Asserts MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile.
#[test]
fn a_switch_missing_from_a_tree_of_this_project_leads_the_refusal() {
    let r = bare("due-moved");
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    put(&r, "rust/Cargo.toml", "");
    let got = due(&r, "Bash", "", now());
    let head = format!("{} is missing", r.join(STEP_BACK).display());
    assert!(got.starts_with(&head), "{got}");
    assert!(got.contains("the feature's hour is up"), "{got}");
}

// `root`'s target holding a gate binary that prints `said` for any question, written by a child shell so no file of this test's
// process is open for writing when another test's child starts (ETXTBSY); the root read with that target.
fn built(root: &Path, said: &str) -> Rooted {
    built_as(root, "l7r-gate", said)
}

// [`built`], the binary named `name`.
fn built_as(root: &Path, name: &str, said: &str) -> Rooted {
    let target = root.join("target");
    let bin = target.join("tool").join(name);
    let script = format!("#!/bin/sh\necho '{said}'\n");
    let wrote = std::process::Command::new("sh")
        .args([
            "-c",
            "mkdir -p \"${1%/*}\" && printf '%s' \"$2\" > \"$1\" && chmod 755 \"$1\"",
            "-",
        ])
        .arg(&bin)
        .arg(script)
        .status()
        .unwrap();
    assert!(wrote.success());
    Rooted::with(root, &[("L7R_GATE_TARGET", &target.to_string_lossy())])
}

// The judged tree's own build is asked: with the switch not at the path this build reads, the tree's own gate says the step-back is
// suspended and no dispatch is refused. One that says it runs, or a tree with no build, keeps the refusal.
// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
#[test]
fn a_moved_switch_is_read_by_the_judged_trees_own_build() {
    let r = bare("due-own-build");
    feature(&r, "900-x", "- [ ] T1\n");
    worked(&r, 7200);
    put(&r, "rust/Cargo.toml", "");
    let off = built(&r, r#"{"suspended": true}"#);
    assert_eq!(super::due(&off, "Bash", "", now(), &stub(&r)), "");
    let on = built(&r, r#"{"suspended": false}"#);
    let got = super::due(&on, "Bash", "", now(), &stub(&r));
    let said = got.contains("is missing") && got.contains("the feature's hour is up");
    assert!(said, "{got}");
    let none = Rooted::with(
        &*r,
        &[("L7R_GATE_TARGET", &r.join("absent").to_string_lossy())],
    );
    assert!(super::due(&none, "Bash", "", now(), &stub(&r)).contains("is missing"));
}

// A tree may have built only `l7r-gate-reviews` for this verb, so that program is asked where the tree has no `l7r-gate`, and before an
// older one.
// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
#[test]
fn the_judged_trees_reviews_program_is_asked() {
    let r = bare("due-own-program");
    let own = built_as(&r, "l7r-gate-reviews", r#"{"suspended": true}"#);
    assert!(own_build_suspends(&own));
    let both = built(&r, r#"{"suspended": false}"#);
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    let gate = std::fs::File::open(r.join("target/tool/l7r-gate")).unwrap();
    gate.set_modified(old).unwrap();
    assert!(own_build_suspends(&both));
}

// This build is never asked as the tree's own: it would read the same missing path again.
// Asserts SESSION_STEPS_BACK_HOURLY.switch_suspends.
#[test]
fn this_build_is_not_asked_as_the_trees_own() {
    let r = bare("due-own-self");
    let target = r.join("target");
    std::fs::create_dir_all(target.join("tool")).unwrap();
    std::os::unix::fs::symlink(
        std::env::current_exe().unwrap(),
        target.join("tool/l7r-gate"),
    )
    .unwrap();
    let me = Rooted::with(&*r, &[("L7R_GATE_TARGET", &target.to_string_lossy())]);
    assert!(!own_build_suspends(&me));
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
// Catches a mistyped root answered as a feature with nothing due; and a refusal on stdout, which `pair-hooks` would read as a
// step-back that is due.
#[test]
fn a_root_that_is_not_there_is_refused_on_stderr_alone() {
    for verb in ["status", "due", "hold", "open"] {
        let said = cp(Path::new("/nonexistent/at/all"), &[verb]);
        assert_eq!((said.code, said.stdout.as_str()), (1, ""), "{verb}");
        assert!(said.stderr.starts_with("FileNotFoundError"), "{verb}");
    }
}
