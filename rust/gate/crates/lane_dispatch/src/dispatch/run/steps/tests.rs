// The steps that the runner takes of an ended builder's report: which words name one, that the session is woken only for one it could not
// take, and that a light task turned back wakes nobody and is not held off.

use std::path::Path;

use karo_lane::lane_wake::take_unread;
use karo_queue::builder_queue::policy::early::EARLY;
use serde_json::{json, Value};

use super::super::tests::moves_named;
use super::super::{ended, DISPATCHED};
use super::{of, Step, BACK, RUST};
use crate::dispatch::builder::{FIELD, SHELL};
use crate::dispatch::stand::{git, repo};
use crate::{log, moves};

const SENT: &str = "2026-12-25T12:00:00Z";
const NOW: &str = "2026-12-25T13:00:00Z";

// Would catch a report's words run as a command: an escape, another target, a value or a note that a shell or make would read.
// Asserts COORDINATOR_KEPT_AWAKE.runner_takes_step.
#[test]
fn a_step_is_its_own_words_and_nothing_else() {
    let make = |s: &str| Some(Step::Make(s.to_owned()));
    assert_eq!(of(" `a Rust builder takes it` "), Some(Step::Rust));
    assert_eq!(
        of("`make builder-tree-release F=527 T=T77,T78`"),
        make("make builder-tree-release T=T77,T78 F=527")
    );
    let tick = "make tick F=494 T=T13 NOTE=\"built by eb6520e754, its test green\"";
    assert_eq!(of(tick), make(tick));
    for no in [
        "",
        "tick 494 T13",
        "make",
        "make land F=1 T=T1",
        "make tick F=1 T=T1",
        "make tick F=1 T=T1 NOTE=\" \"",
        "make tick F=1 T=T1 NOTE=\"$(ls)\"",
        "make tick F=1 T=T1 NOTE=\"a\" PLAN_REVIEW_OK=\"b\"",
        "make tick F=1 T=T1 NOTE=\"a",
        "make tick F=1 F=2 T=T1 NOTE=\"a\"",
        "make tick F=1 NOTE=\"a\"",
        "make tick T=T1 NOTE=\"a\"",
        "make builder-tree-release F=1 T=T1;ls",
        "make builder-tree-release F=1 T=",
        "make builder-tree-release F=1 T=T1 NOTE=\"a\"",
        "make builder-tree-release F=1 T=T1 RELEASE_OK=gone",
        "make builder-tree-release F=1 T=T1 once it lands",
    ] {
        assert_eq!(of(no), None, "{no}");
    }
}

// What the session is told of the end of a builder in `tree` with `report`, the runner's shell the script `shell`, and the runner's moves
// that hold its task off. `back`: when its hand-in was turned back.
fn end(
    tag: &str,
    tree: &str,
    report: &str,
    shell: &str,
    back: Option<&str>,
) -> (Vec<String>, usize, Vec<Value>) {
    let (t, common) = repo(tag);
    let at = common.join("karo-reports/standalone-S9.md");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, report).unwrap();
    let mv = json!({"move": DISPATCHED, "task": "standalone S9", "run": "u", "pid": 4242, "agent_log": "/a/9.log", FIELD: tree, "marker": "run-x", "report": at});
    log::append(&common, SENT, moves::MOVE, &mv).unwrap();
    if let Some(utc) = back {
        let line = json!({"utc": utc, "event": BACK, "tree": tree, "feature": "standalone", "tasks": ["S9"]});
        karo_gate_task_tree::builder_tree::log_in(&common, &line);
    }
    let sh = t.path().join("shell");
    karo_gate_core::write_executable(&sh, &format!("#!/bin/sh\n{shell}\n"));
    let env = |k: &str| (k == SHELL).then(|| sh.to_string_lossy().into_owned());
    assert!(!ended(&common, &env, NOW, Path::new("/no/proc")).is_empty());
    let pool =
        karo_lane::lane_log::lines_with(&common.join(karo_text::names::POOL_LOG), &["light-back"]);
    (
        take_unread(&common),
        moves_named(&common, EARLY).len(),
        pool,
    )
}

// Asserts COORDINATOR_KEPT_AWAKE.runner_takes_step.
#[test]
fn only_a_step_the_runner_could_not_take_wakes_the_session() {
    let release = "RUNNER: make builder-tree-release T=S9 F=standalone";
    let one = format!("STATE: S9; handed in: x\nFOR THE SESSION: {release}\n");
    let args = "[ \"$2\" = 'make builder-tree-release T=S9 F=standalone' ]";
    assert!(end("s1509-took", "/pool/b1", &one, args, None).0.is_empty());
    // under the heading, beside a note
    let two = format!("STATE: S9; handed in: x\nFOR THE SESSION:\n- NOTE: a\n- {release}\n");
    assert!(end("s1509-two", "/pool/b1", &two, args, None).0.is_empty());
    // refused, or no step: said with why; an act beside a step taken is said alone
    let (said, _, _) = end(
        "s1509-no",
        "/pool/b1",
        &one,
        "echo 'refused: at work'; exit 1",
        None,
    );
    assert!(said[0].contains(&format!(
        "FOR THE SESSION: {release} (the runner could not: refused: at work)"
    )));
    let odd = "STATE: S9; handed in: x\nFOR THE SESSION: RUNNER: make land\n";
    let (said, _, _) = end("s1509-odd", "/pool/b1", odd, "exit 0", None);
    assert!(said[0].contains("RUNNER: make land (the runner could not: no step the runner takes)"));
    let beside = format!("STATE: S9; handed in: x\nFOR THE SESSION: {release} | decide S8\n");
    let (said, _, _) = end("s1509-beside", "/pool/b1", &beside, args, None);
    assert!(said[0].contains("FOR THE SESSION: decide S8 (its report"));
    // not done: its task may be briefed again, so nothing is taken
    let open = format!("STATE: S9; NOT met: the review\nFOR THE SESSION: {release}\n");
    let (said, _, _) = end("s1509-open", "/pool/b1", &open, "exit 1", None);
    assert!(said[0].contains(release) && !said[0].contains("could not"));
}

// Asserts COORDINATOR_KEPT_AWAKE.runner_takes_step.
#[test]
fn a_light_task_turned_back_wakes_nobody() {
    let light = "/pool/light1";
    let report = "STATE: S9; STOP POINT NOT met: turned back\nFOR THE SESSION: nothing owed\n";
    let turned = Some("2026-12-25T12:30:00Z");
    assert!(end("s1509-back", light, report, "exit 1", turned)
        .0
        .is_empty());
    // a turn back from before this builder began is another's
    let old = Some("2026-12-25T11:30:00Z");
    assert_eq!(end("s1509-old", light, report, "exit 1", old).0.len(), 1);
    // one with nothing to hand in: the runner makes it a Rust builder's, not held off as one that stopped early
    let none = format!(
        "STATE: S9; stopped before building: it compiles\nFOR THE SESSION: RUNNER: {RUST}\n"
    );
    let (said, held, pool) = end("s1509-rust", light, &none, "exit 1", None);
    assert!(said.is_empty());
    assert_eq!((held, pool.len()), (0, 1));
    assert_eq!(
        (&pool[0]["feature"], &pool[0]["tasks"]),
        (&json!("standalone"), &json!(["S9"]))
    );
    // whatever its STATE says, or where it has none, and beside an ask, which is said alone
    for (i, state) in [
        "STATE: S9; STOP POINT NOT met: it is code\n",
        "STATE: S9; turned back\n",
        "",
    ]
    .iter()
    .enumerate()
    {
        let any = format!("{state}FOR THE SESSION: RUNNER: {RUST}\n");
        let (said, held, pool) = end(&format!("s1785-{i}"), light, &any, "exit 1", None);
        assert_eq!((said.len(), held, pool.len()), (0, 0, 1), "{state}");
    }
    let ask = format!("STATE: S9; NOT met: code\nFOR THE SESSION: RUNNER: {RUST} | decide S8\n");
    let (said, _, pool) = end("s1785-ask", light, &ask, "exit 1", None);
    assert!(said[0].contains("decide S8") && !said[0].contains("RUNNER"));
    assert_eq!(pool.len(), 1);
    // a Rust builder's own tree: refused, and held off as before
    let (said, held, pool) = end("s1509-b1", "/pool/b1", &none, "exit 1", None);
    assert!(said[0].contains("/pool/b1 is no light tree"));
    assert_eq!((held, pool.len()), (1, 0));
}

// A light builder's fix-up given back by its report's step is briefed again in a Rust tree, no silence needed.
// Asserts COORDINATOR_KEPT_AWAKE.runner_takes_step.
#[test]
fn a_fix_up_its_light_builder_gives_back_is_briefed_again() {
    let (t, common) = repo("s1785-fixup");
    let base = git(t.path(), &["rev-parse", "HEAD"]);
    let at_ref = "refs/karo/batch/lane-9";
    git(t.path(), &["update-ref", at_ref, &base]);
    let env = crate::dispatch::tests::no_env;
    let at = "2026-12-14T04:00:00Z";
    let e = karo_lane::lane_log::write::Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T5".to_owned()],
        kind: "fixup".to_owned(),
        ejected: Vec::new(),
        batch: "lane-9".to_owned(),
        why: "red".to_owned(),
        units: Vec::new(),
        attempt: "a.log".to_owned(),
    };
    let id = karo_lane::lane_log::write::file(&common, at, &e).unwrap();
    for (event, f) in [
        ("batch", json!({"batch": "lane-9"})),
        (
            "fixup",
            json!({"batch": "lane-9", "repair": id, "ref": at_ref, "base": base}),
        ),
        (
            "owed",
            json!({"batch": "lane-9", "repair": id, "line": "batch lane-9 red", "moved": true, "pid": 1_999_999_999u32, "agent_log": "/a/2.log", FIELD: "/pool/light4"}),
        ),
        (
            moves::MOVE,
            json!({"move": crate::dispatch::DISPATCH, "batch": "lane-9", "repair": id, crate::dispatch::silent::BRIEF: "make builder-brief REPAIR=r1", "agent_log": "/a/2.log"}),
        ),
    ] {
        log::append(&common, at, event, &f).unwrap();
    }
    let report = common.join(format!("karo-reports/468-T5-{id}.md"));
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    let step = "STATE: x\nFOR THE SESSION: RUNNER: a Rust builder takes it\n";
    std::fs::write(&report, step).unwrap();
    let made = crate::dispatch::silent::restart_fixups(
        &common,
        &env,
        "2026-12-14T05:00:00Z",
        &crate::dispatch::proc(),
    );
    assert_eq!(made.len(), 1, "{made:?}");
    let line = made[0]["line"].as_str().unwrap();
    let why = "was a light one and gave its work to a Rust builder";
    assert!(line.contains(why), "{line}");
    assert!(line.ends_with("batch lane-9 red"), "{line}");
}
