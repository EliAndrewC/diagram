// The hand-in of 449-x T1, asked from the pool tree the registry holds for T1, is refused on T1's own plan review and never on the
// session's escalation-check (a pass naming no task). A hand landing in the clone, the push from that tree, and a tree the registry
// does not hold for that task each still refuse on the session's pass.

use karo_gate_core::ci::fixtures::task_files;
use serde_json::json;

use super::super::super::super::tests::put;
use super::super::super::cli;
use super::super::super::tests::{args, pass, world};
use super::super::Landing;
use super::{held, note};

const L: [&str; 2] = ["--ledger", ".tooling/logs/review-ledger.md"];
const OWN: &str = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T1 (a decision";
const SESSION: &str =
    "Judge this draft item for the GM (KEEP / CUT / MERGE). Context: the GM asked why";
const SAID: &str = "ledger-owed: the hand-in of 449-x T1: 1 pass(es) tied to none of its tasks left to the session's own filing (make file-staged), which refuses them once a day old (461 T124)\n";

type World = (
    karo_os::tempdir::Held<std::path::PathBuf>,
    super::super::super::Env,
);

// The world: 449-x with T1, T2 and T3 open, T1's plan review, T2's and the session's escalation-check owed; the repository a tree
// of the pool's registry (or `tree`, where given) held by `feature` and `tasks`, or no registry at all where `tasks` is None.
fn pool_world(tag: &str, tree: Option<&str>, feature: &str, tasks: Option<&[&str]>) -> World {
    let log = [
        pass("spec-fidelity", "o1", OWN, &json!({})),
        pass("escalation-check", "s1", SESSION, &json!({})),
        // another open task's plan review: left to its own landing
        pass(
            "spec-fidelity",
            "t1",
            &OWN.replace("T1 (a decision", "T2 (a decision"),
            &json!({}),
        ),
    ];
    let (d, env) = world(tag, &log);
    task_files(
        &env.cwd.join("specs/open/features/449-x"),
        "- [ ] T1 one\n- [ ] T2 two\n- [ ] T3 three\n",
    );
    if let Some(tasks) = tasks {
        let tree = tree.map_or_else(|| env.cwd.display().to_string(), str::to_owned);
        put(
            &env.cwd,
            ".git/builder-pool.json",
            &json!({"trees": [{"tree": tree, "feature": feature, "tasks": tasks, "since": "x"}]})
                .to_string(),
        );
    }
    (d, env)
}

// `--refuse` asked as the hand-in's first pass asks it (`--landing 449-x --tasks <tasks>`), or as the push (no tasks): its exit,
// whether it named T1's own pass and the session's, and its stdout.
fn refused(env: &super::super::super::Env, tasks: &str) -> (i32, bool, bool, String) {
    let landing: &[&str] = if tasks.is_empty() {
        &["--refuse"]
    } else {
        &["--refuse", "--landing", "449-x", "--tasks", tasks]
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
fn a_hand_in_is_refused_on_its_own_tasks_passes_and_leaves_the_session_s_to_its_push() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    // T1's own plan review refuses, T2's is left to its landing, the session's escalation-check is left and said
    let (_d, env) = pool_world("hand-in", None, "449", Some(&["T1"]));
    let left = "ledger-owed: the passes of 1 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2\n";
    assert_eq!(
        refused(&env, "T1"),
        (1, true, false, format!("{left}{SAID}"))
    );
    // a bundle's tree (T1 and T3) handing in T1 alone is its hand-in too
    let (_e, bundle) = pool_world("hand-in-bundle", None, "449", Some(&["T1", "T3"]));
    assert!(!refused(&bundle, "T1").2);
    // ...and a hand-in whose own passes have their rows is not refused on the session's
    let (_f, only) = pool_world("hand-in-only", None, "449", Some(&["T1"]));
    let log = pass("escalation-check", "s1", SESSION, &json!({}));
    put(&only.cwd, ".git/check-passes.jsonl", &(log + "\n"));
    assert_eq!(refused(&only, "T1"), (0, false, false, SAID.to_owned()));
}

#[test]
fn a_run_not_a_hand_in_still_refuses_on_the_session_s_pass() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    // a hand landing in the session's clone: no registry, or a registry that does not name the clone
    let (_a, clone) = pool_world("clone", None, "449", None);
    let (_b, elsewhere) = pool_world("elsewhere", Some("/nowhere/pool"), "449", Some(&["T1"]));
    // a tree the registry holds for another task, for another feature's task of that id, for nobody, or as the lane's
    let (_c, other) = pool_world("other-task", None, "449", Some(&["T2"]));
    let (_d, feature) = pool_world("other-feature", None, "450", Some(&["T1"]));
    let (_e, free) = pool_world("free", None, "", Some(&[]));
    let (_f, lane) = pool_world("lane", None, "", Some(&["lane"]));
    for env in [&clone, &elsewhere, &other, &feature, &free, &lane] {
        let (code, _, session, out) = refused(env, "T1");
        assert_eq!(
            (code, session, out.contains("the hand-in of")),
            (1, true, false)
        );
    }
    // the tree held for T1: a landing of more than it holds, and the push (no landing named), are not its hand-in
    let (_g, held) = pool_world("held", None, "449", Some(&["T1"]));
    for tasks in ["T1 T2", ""] {
        let (code, _, session, out) = refused(&held, tasks);
        assert_eq!(
            (code, session, out.contains("the hand-in of")),
            (1, true, false)
        );
    }
}

#[test]
fn a_landing_naming_no_feature_or_no_task_is_no_hand_in_and_nothing_left_says_nothing() {
    let (_d, env) = pool_world("unnamed", None, "", Some(&["T1"]));
    let asked = |feature: &'static str, tasks: Vec<&'static str>| Landing { feature, tasks };
    assert!(!held(&env.cwd, &asked("", vec!["T1"])));
    assert!(!held(&env.cwd, &asked("449-x", vec![])));
    assert_eq!(note(&asked("449-x", vec!["T1"]), 0), "");
    assert_eq!(
        note(&asked("449-x", vec!["T1", "T3"]), 2),
        SAID.replace("T1: 1", "T1,T3: 2")
    );
}
