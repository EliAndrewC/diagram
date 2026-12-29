// A lane batch landing 449-x T1 is refused on T1's own plan review and never on the session's escalation-check (a pass naming no
// task). A hand landing, a push not the lane's, the variable set outside the lane's tree and a batch no longer open each still
// refuse on the session's pass.

use karo_gate_core::ci::fixtures::task_files;
use serde_json::json;

use super::super::super::super::tests::put;
use super::super::super::cli;
use super::super::super::tests::{args, pass, world};
use super::{note, Lane};

const L: [&str; 2] = ["--ledger", ".tooling/logs/review-ledger.md"];
const OWN: &str = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T1 (a decision";
const SESSION: &str =
    "Judge this draft item for the GM (KEEP / CUT / MERGE). Context: the GM asked why";

// The world: 449-x with T1 open, its plan review and the session's escalation-check owed; the repository the lane's tree in the
// pool's registry (or `lane_tree`, where given) and the batch `449-1` opened in the lane's log, then `closing` (`landed`, or none).
fn lane_world(
    tag: &str,
    lane_tree: Option<&str>,
    closing: Option<&str>,
) -> (
    karo_os::tempdir::Held<std::path::PathBuf>,
    super::super::super::Env,
) {
    let log = [
        pass("spec-fidelity", "o1", OWN, &json!({})),
        pass("escalation-check", "s1", SESSION, &json!({})),
        // another open task's plan review, twice: left to its own landing, named once
        pass(
            "spec-fidelity",
            "t1",
            &OWN.replace("T1 (a decision", "T2 (a decision"),
            &json!({}),
        ),
        pass(
            "spec-fidelity",
            "t2",
            &OWN.replace("T1 (a decision", "T2 (round 2"),
            &json!({}),
        ),
    ];
    let (d, mut env) = world(tag, &log);
    task_files(
        &env.cwd.join("specs/open/features/449-x"),
        "- [ ] T1 one\n- [ ] T2 two\n",
    );
    let tree = lane_tree.map_or_else(|| env.cwd.display().to_string(), str::to_owned);
    put(
        &env.cwd,
        ".git/builder-pool.json",
        &json!({"trees": [{"tree": tree, "feature": "", "tasks": ["lane"], "since": "x"}]})
            .to_string(),
    );
    let mut lines =
        json!({"event": "batch", "batch": "449-1", "changes": ["abc"]}).to_string() + "\n";
    if let Some(event) = closing {
        lines += &(json!({"event": event, "batch": "449-1"}).to_string() + "\n");
    }
    put(&env.cwd, ".git/karo-lane/lane.jsonl", &lines);
    env.lane = Lane {
        batch: "449-1".to_owned(),
        feature: "449-x".to_owned(),
        ticks: "T1".to_owned(),
    };
    (d, env)
}

// `--refuse` asked as the first pass (`--landing 449-x --tasks T1`) or as the push (no landing): its exit, whether it named the
// batch's own pass and the session's, and its stdout.
fn refused(env: &super::super::super::Env, first_pass: bool) -> (i32, bool, bool, String) {
    let landing: &[&str] = if first_pass {
        &["--refuse", "--landing", "449-x", "--tasks", "T1"]
    } else {
        &["--refuse"]
    };
    let got = cli(&args(&[&L[..], landing].concat()), env);
    (
        got.code,
        got.stderr.contains("task T1"),
        got.stderr.contains("Judge this draft"),
        got.stdout,
    )
}

#[test]
fn a_lane_batch_is_refused_on_its_own_tasks_passes_and_leaves_the_session_s_to_its_push() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let (_d, env) = lane_world("lane", None, None);
    let said = "ledger-owed: lane batch 449-1: 1 pass(es) tied to none of its tasks left to the session's own filing (make file-staged), which refuses them once a day old (461 T122)\n";
    // the first pass and the lane's push: T1's own plan review refuses, T2's is left to its landing, the session's escalation-check
    // is left and said
    let left = "ledger-owed: the passes of 1 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2\n";
    for first_pass in [true, false] {
        assert_eq!(
            refused(&env, first_pass),
            (1, true, false, format!("{left}{said}"))
        );
    }
    // ...and a batch whose own passes have their rows is not refused on the session's
    let (_e, only) = lane_world("lane-only", None, Some("carry"));
    let log = pass("escalation-check", "s1", SESSION, &json!({}));
    put(&only.cwd, ".git/check-passes.jsonl", &(log + "\n"));
    assert_eq!(refused(&only, true), (0, false, false, said.to_owned()));
}

#[test]
fn a_run_not_the_lane_s_still_refuses_on_the_session_s_pass() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    // a hand landing and a push outside the lane: the variable unset
    let (_d, mut env) = lane_world("hand", None, None);
    env.lane = Lane::default();
    for first_pass in [true, false] {
        let (code, _, session, out) = refused(&env, first_pass);
        assert_eq!(
            (code, session, out.contains("lane batch")),
            (1, true, false)
        );
    }
    // the variable set, but the repository not the lane's tree, or the batch landed or stopped: refused on the session's pass
    let (_e, elsewhere) = lane_world("elsewhere", Some("/nowhere/land"), None);
    let (_f, landed) = lane_world("landed", None, Some("landed"));
    let (_g, stopped) = lane_world("stopped", None, Some("stop"));
    for env in [&elsewhere, &landed, &stopped] {
        assert!(refused(env, true).2);
    }
}

#[test]
fn the_lane_reads_the_process_and_says_nothing_where_nothing_was_left() {
    let mine = Lane::of_process();
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    assert_eq!(
        (mine.batch, mine.feature, mine.ticks),
        (
            var("KARO_LANE_BATCH"),
            var("SPECIFY_FEATURE"),
            var("KARO_LAND_TICKS")
        )
    );
    assert_eq!(note("449-1", 0), "");
    assert!(!Lane::default().runs(std::path::Path::new("/")));
}
