// What the map project answers of a task's start, its unstart and a set-down.

use karo_gate_core::ci::fixtures::put;
use serde_json::{json, Value};

use super::{all_wait, may_start, parked_openings, started, unstarted};
use crate::tests::{held_repo, root_of};
use crate::Reply;

fn told(tasks: &[(&str, &str)]) -> String {
    let tasks = tasks
        .iter()
        .map(|(id, text)| json!({"id": id, "text": text}));
    json!({"feature": "9001-x", "tasks": tasks.collect::<Vec<Value>>()}).to_string()
}

const PARKED: (&str, &str) = (
    "T30",
    "- [ ] T30 phase: homesteads - every household seated\n",
);

// Catches a parked stage's task started without the GM's words, or refused still once he has resumed it.
#[test]
fn a_parked_stage_s_task_is_refused_until_the_gm_s_words_resume_it() {
    let dir = held_repo("start-parked");
    let root = root_of(&dir);
    put(&root, "rust/parked/src/homesteads.rs", "");
    let ask = |task, words: Option<&str>| -> Reply {
        let env = |k: &str| words.filter(|_| k == "GM_RESUMED").map(str::to_owned);
        may_start(&root, &mut told(&[task]).as_bytes(), &env)
    };
    let refused = ask(PARKED, None);
    let err = refused.stderr.as_str();
    assert_eq!(refused.code, 2, "{err}");
    for part in [
        "make task-start of 9001-x T30 (homesteads)",
        "2026-11-21, stop before the parked hamlet stages (T244)",
        "GM_RESUMED=\"<the GM's words resuming it>\"",
    ] {
        assert!(err.contains(part), "{err}");
    }
    // a stage that is not parked is no part of it
    assert_eq!(
        ask(("T29", "- [ ] T29 phase: seat - the seat\n"), None).code,
        0
    );
    // one word resumes nothing
    let short = ask(PARKED, Some("yes"));
    assert!(short.code == 2 && short.stderr.contains("GM_RESUMED needs the GM's words"));
    // a record that cannot be kept is raised, naming it
    let record = root.join(".git/parked-resumed.jsonl");
    std::fs::create_dir_all(&record).unwrap();
    let words = Some("go ahead with homesteads now");
    let unkept = ask(PARKED, words);
    assert!(unkept.code == 1 && unkept.stderr.contains("parked-resumed.jsonl"));
    std::fs::remove_dir(&record).unwrap();
    assert_eq!(ask(PARKED, words).code, 0);
    let row = std::fs::read_to_string(&record).unwrap();
    assert!(row.contains("\"stage\": \"homesteads\""), "{row}");
    // resumed, its next task starts with no words
    assert_eq!(ask(PARKED, None).code, 0);
}

// Catches a phase task started in a bundle, where nothing would hold its stage's old code.
#[test]
fn a_bundle_holds_no_phase_task() {
    let dir = held_repo("start-bundle");
    let root = root_of(&dir);
    let input = told(&[
        ("T02", "- [ ] T02 other\n"),
        ("T01", "- [ ] T01 a\n  phase: water_frame\n"),
    ]);
    let said = may_start(&root, &mut input.as_bytes(), &|_| None);
    assert_eq!(said.code, 2);
    assert_eq!(said.stderr, "T01 is a phase task (phase: water_frame): its stage's old code is held for it alone - start it by itself, make task-start F=9001 T=T01\n");
}

// Catches a phase task's old code left open to it, or held on after another start or its own unstart.
#[test]
fn a_phase_task_holds_its_old_code_and_another_start_or_its_unstart_clears_it() {
    let dir = held_repo("start-phase");
    let root = root_of(&dir);
    let state = root.join(".git/phase-sources.json");
    let phase = (
        "T01",
        "- [ ] T01 a\n  phase: nothing_here\n  old-code: scripts/*.py\n",
    );
    let start = |tasks: &[(&str, &str)]| started(&root, &mut told(tasks).as_bytes());
    let line = start(&[phase]).stdout;
    let held = "phase-sources: T01 rebuilds `nothing_here` from its derivation - ";
    assert!(line.starts_with(held) && line.ends_with('\n'), "{line}");
    assert!(std::fs::read_to_string(&state)
        .unwrap()
        .contains("\"scripts/a.py\""));
    assert_eq!(start(&[phase, ("T02", "b")]).stdout, "");
    assert!(!state.exists());
    let stop = |id: &str| unstarted(&root, &mut told(&[(id, "")]).as_bytes()).stdout;
    start(&[phase]);
    assert_eq!(stop("T02"), "");
    assert!(state.exists());
    assert_eq!(stop("T01"), "its hold on its stage's old code is lifted\n");
    assert!(!state.exists());
    let bad = ("T01", "- [ ] T01 a\n  phase: x\n  old-code: /abs\n");
    assert_eq!(start(&[bad]).code, 1);
}

// Catches the set-down let through past the cap with other work open, or a resumed stage's.
#[test]
fn only_parked_stages_left_is_the_stop_the_gm_asked_for() {
    let dir = held_repo("start-waits");
    let root = root_of(&dir);
    put(&root, "rust/parked/src/homesteads.rs", "");
    let ask = |tasks: &[(&str, &str)]| all_wait(&root, &mut told(tasks).as_bytes()).stdout;
    let title = ("T30", "phase: homesteads - every household");
    let said = ask(&[title]);
    let (ruling, rest) = said.split_once('\n').unwrap();
    assert!(ruling.starts_with("the GM, F449/request.md"), "{ruling}");
    let held = rest.starts_with("every open task is a parked hamlet stage");
    assert!(held, "{rest}");
    assert_eq!(ask(&[title, ("T34", "the port switch")]), "");
    assert_eq!(ask(&[]), "");
    put(
        &root,
        ".git/parked-resumed.jsonl",
        "{\"stage\": \"homesteads\"}\n",
    );
    assert_eq!(ask(&[title]), "");
}

// Catches a parked stage left out of what the queue passes over, one held on after the GM resumed it, or a line the queue cannot read.
#[test]
fn each_parked_stage_is_told_by_how_its_task_opens_until_it_is_resumed() {
    let dir = held_repo("start-openings");
    let root = root_of(&dir);
    let said = || parked_openings(&root).stdout;
    assert_eq!(said(), "");
    put(&root, "rust/parked/src/homesteads.rs", "");
    put(&root, "rust/parked/src/ways/a.rs", "");
    let line = |s: &str| format!("phase: {s}\tits stage {s} is parked, which waits for the GM\n");
    assert_eq!(said(), line("homesteads") + &line("ways"));
    let resumed = "{\"stage\": \"homesteads\"}\n";
    put(&root, ".git/parked-resumed.jsonl", resumed);
    assert_eq!(said(), line("ways"));
}
