// The decider against a temporary tree with its run log and a fake gate wrapper; the verdicts against today's are the
// suite's (`tests/hooks/test-measure-hooks.sh`, replayed through the shim).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{greedy_command, judge, last_gate, parse_utc, tree_of, Seams};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

// A tree with a `.git`, its streak file and seams; the clock at 1,000,000 s.
fn tree(tag: &str) -> (l7r_base::tempdir::TempDir, Seams) {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-measure-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("scripts/gates")).unwrap();
    l7r_base::testkit::write_executable(
        &d.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\necho 70\n",
    );
    let seams = Seams {
        streak: d.join("s.measures"),
        budget: 1,
        cadence_s: 10_800,
        now: 1_000_000,
        tree: d.to_path_buf(),
    };
    (d, seams)
}

fn bash(cmd: &str, dir: &Path) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": dir.to_string_lossy(), "tool_input": {"command": cmd}}),
    }
}

fn run(e: &Event, s: &Seams) -> Vec<Answer> {
    judge(e, &Session::from_input(&json!({})), s)
}

// A run record of `target` ending at `end` with `result`.
fn record(d: &Path, name: &str, target: &str, start: &str, seconds: &Value, result: &str) {
    let month = l7r_records::records::log_dir(d, "run-log").join("2026-11");
    std::fs::create_dir_all(&month).unwrap();
    let r = json!({"target": target, "utc": start, "seconds": seconds, "result": result});
    std::fs::write(month.join(name), r.to_string()).unwrap();
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
#[test]
fn the_second_expensive_measurement_is_refused_once() {
    let (root, s) = tree("streak");
    assert!(
        matches!(&run(&bash("make done FULL=1", &root), &s)[..], [Answer::Notice(n)] if n.contains("median of 70 s"))
    );
    assert!(
        matches!(&run(&bash("make done FULL=1", &root), &s)[..], [Answer::Refuse(r)] if r.contains("second EXPENSIVE"))
    );
    // the refusal reset the count, so the next run is a first again
    assert!(matches!(
        &run(&bash("make done FULL=1", &root), &s)[..],
        [Answer::Notice(_)]
    ));
    let wide = Seams { budget: 3, ..s };
    assert!(run(&bash("make done FULL=1", &root), &wide).is_empty());
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
#[test]
fn the_reminder_carries_no_median_when_the_tool_answers_none() {
    let (root, s) = tree("nocost");
    l7r_base::testkit::write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\nexit 1\n",
    );
    assert!(
        matches!(&run(&bash("make done FULL=1", &root), &s)[..], [Answer::Notice(n)] if !n.contains("median"))
    );
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_reset.
#[test]
fn an_engine_edit_and_a_commit_reset_the_streak_and_a_test_edit_does_not() {
    let (root, s) = tree("reset");
    let edit = |p: &str| Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": {"file_path": p}}),
    };
    std::fs::write(&s.streak, "1").unwrap();
    assert!(
        run(&edit("/r/tests/l7r/test_x.py"), &s).is_empty()
            && std::fs::read_to_string(&s.streak).unwrap() == "1"
    );
    assert!(
        run(&edit("/r/l7r/diagram/x.py"), &s).is_empty()
            && std::fs::read_to_string(&s.streak).unwrap().is_empty()
    );
    std::fs::write(&s.streak, "1").unwrap();
    assert!(
        run(&bash("git commit -q -F -", &root), &s).is_empty()
            && std::fs::read_to_string(&s.streak).unwrap().is_empty()
    );
    std::fs::write(&s.streak, "1").unwrap();
    let described = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls", "description": "before the git commit"}}),
    };
    assert!(
        run(&described, &s).is_empty() && std::fs::read_to_string(&s.streak).unwrap().is_empty()
    );
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape.
#[test]
fn measure_ok_stands_aside_with_a_reason_and_refuses_without() {
    let (root, s) = tree("escape");
    std::fs::write(&s.streak, "1").unwrap();
    assert!(run(
        &bash("make done FULL=1  # MEASURE_OK: the record needs it", &root),
        &s
    )
    .is_empty());
    assert!(
        matches!(&run(&bash("make done FULL=1  # MEASURE_OK", &root), &s)[..], [Answer::Refuse(r)] if r.contains("MEASURE_OK with no reason"))
    );
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn a_gate_soon_after_a_green_one_is_refused_once_a_green_run() {
    let (root, s) = tree("cadence");
    record(
        &root,
        "a.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    record(
        &root,
        "b.json",
        "quick",
        "1970-01-12T13:40:00Z",
        &json!(60),
        "green",
    );
    std::fs::write(
        l7r_records::records::log_dir(&root, "run-log").join("2026-11/bad.json"),
        "not json",
    )
    .unwrap();
    record(&root, "c.json", "done", "not a time", &json!(1), "green");
    let refused = run(&bash("make done", &root), &s);
    assert!(matches!(&refused[..], [Answer::Refuse(r)] if r.contains("GREEN 45 min ago")));
    assert!(run(&bash("make done", &root), &s).is_empty());
    assert!(run(&bash("make -n done", &root), &s).is_empty());
}

// 467 T03: the gate is a `make done` the command RUNS (`l7r_base::make::invoked`), not the words: of the sessions' transcripts to
// 2026-12-01, a comment naming it (`# DISCARD_OK: ... the green make done`) and `make done-precheck` were read as a gate, and
// `make --no-print-directory done` in a worktree was not.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
#[test]
fn the_gate_is_a_make_done_the_command_runs() {
    // a fresh tree each, since the cadence refuses once a green run
    let first = |cmd: &str| {
        let (root, s) = tree("cadence-call");
        record(
            &root,
            "a.json",
            "done",
            "1970-01-12T13:00:00Z",
            &json!(60),
            "green",
        );
        run(&bash(cmd, &root), &s)
    };
    for not_a_gate in [
        "git checkout -- pool/x  # DISCARD_OK: regenerations from the green make done",
        "make done-precheck >/dev/null 2>&1",
        "make -C /diagram -n done",
        "make -sn done",
    ] {
        assert!(first(not_a_gate).is_empty(), "{not_a_gate}");
    }
    for gate in [
        "(cd wt && make --no-print-directory done > g.log 2>&1)",
        "/usr/bin/time -f \"WALL %e s\" make done > done.log 2>&1",
        "make done",
    ] {
        let refused = matches!(&first(gate)[..], [Answer::Refuse(r)] if r.contains("GREEN"));
        assert!(refused, "{gate}");
    }
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn a_red_gate_an_old_one_and_no_record_let_the_gate_run() {
    let (root, s) = tree("cadence-not");
    assert!(run(&bash("make done", &root), &s).is_empty());
    record(
        &root,
        "r.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!("60"),
        "red",
    );
    assert!(run(&bash("make done", &root), &s).is_empty());
    record(
        &root,
        "r.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    std::fs::write(root.join(".git/gate-preflight-red"), "").unwrap();
    assert!(run(&bash("make done", &root), &s).is_empty());
    let (_late, late) = tree("cadence-late");
    let late = Seams {
        now: 1_000_000 + 20_000,
        ..late
    };
    record(
        &late.tree,
        "o.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    assert!(run(&bash("make done", &late.tree), &late).is_empty());
}

// 463 T020 (FR-008): in the develop branch layout the coordinator's tree is a worktree of `/diagram`, its `.git` a file. Its last
// full gate is read from the ONE store under the common directory (`/diagram/.git/l7r-records`, `records::store` by the layout
// resolver), and its red preflight from its OWN git directory (`/diagram/.git/worktrees/coordinator`), where the Makefile's
// `git rev-parse --absolute-git-dir` writes it - so the main checkout's red marker does not let the coordinator's gate through.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free.
#[test]
fn in_the_develop_branch_layout_the_coordinators_gate_reads_the_common_store_and_its_own_red_marker(
) {
    let (d, s) = tree("layout");
    let root = std::fs::canonicalize(d.path()).unwrap();
    let common = root.join(".git");
    let coordinator = root.join(".worktrees/coordinator");
    let private = common.join("worktrees/coordinator");
    std::fs::create_dir_all(&private).unwrap();
    std::fs::create_dir_all(&coordinator).unwrap();
    std::fs::write(private.join("commondir"), "../..\n").unwrap();
    std::fs::write(
        coordinator.join(".git"),
        format!("gitdir: {}\n", private.display()),
    )
    .unwrap();
    assert_eq!(
        tree_of(&coordinator),
        (coordinator.clone(), private.clone())
    );
    record(
        &coordinator,
        "g.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    assert!(l7r_records::records::log_dir(&root, "run-log")
        .join("2026-11/g.json")
        .is_file());
    std::fs::write(common.join("gate-preflight-red"), "").unwrap();
    let refused = run(&bash("make done", &coordinator), &s);
    assert!(matches!(&refused[..], [Answer::Refuse(r)] if r.contains("GREEN")));
    std::fs::write(private.join("gate-preflight-red"), "").unwrap();
    let (_other, fresh) = tree("layout-fresh");
    let fresh = Seams {
        tree: s.tree.clone(),
        ..fresh
    };
    assert!(run(&bash("make done", &coordinator), &fresh).is_empty());
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
#[test]
fn a_command_with_no_rule_is_not_a_measurement() {
    // `make perf` and `make test-full` left the Makefile (feature 449 T213, T223): the guard neither reminds nor counts them (T225)
    let (root, s) = tree("perf");
    assert!(run(&bash("make perf", &root), &s).is_empty());
    assert!(run(&bash("make test-full", &root), &s).is_empty());
    assert!(run(&bash("make test-full", &root), &s).is_empty());
    assert!(run(&bash("ls", &root), &s).is_empty());
    assert!(run(&bash("", &root), &s).is_empty());
    let no_cwd = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "make done"}}),
    };
    assert!(run(&no_cwd, &s).len() <= 1);
}

#[test]
fn status_prints_the_count() {
    let (_d, s) = tree("status");
    std::fs::write(&s.streak, "1").unwrap();
    let status = Event {
        name: "status".to_owned(),
        input: json!({}),
    };
    assert!(
        matches!(&run(&status, &s)[..], [Answer::Print(p)] if p == "measurements_since_reset=1 budget=1")
    );
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_reset.
#[test]
fn the_command_reads_as_the_shells_sed_and_the_tree_as_git_does() {
    assert_eq!(
        greedy_command(&json!({"tool_input": {"command": "ls", "description": "x"}})),
        "ls\",\"description\":\"x"
    );
    assert_eq!(greedy_command(&json!({"tool_input": {"cmd": "ls"}})), "");
    assert_eq!(greedy_command(&json!({"command": 3})), "");
    assert_eq!(parse_utc("1970-01-01T00:00:01Z"), Some(1));
    assert_eq!(parse_utc("2000-03-01T00:00:00Z"), Some(951_868_800));
    assert_eq!(parse_utc("1970-01-01 00:00:01"), None);
    let (d, _s) = tree("worktree");
    let wt = d.join("wt");
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::write(wt.join(".git"), "gitdir: ../.git/worktrees/wt\n").unwrap();
    assert_eq!(tree_of(&wt), (wt.clone(), wt.join("../.git/worktrees/wt")));
    std::fs::write(wt.join(".git"), "gitdir: /abs/g\n").unwrap();
    assert_eq!(tree_of(&wt).1, PathBuf::from("/abs/g"));
    assert_eq!(tree_of(Path::new("/")).0, PathBuf::from("/"));
    assert!(last_gate(Path::new("/nonexistent")).is_none());
    assert!(
        super::decide(
            &Event {
                name: "status".to_owned(),
                input: json!({})
            },
            &Session::from_input(&json!({}))
        )
        .len()
            == 1
    );
}

// 451 T500: the median is asked of the launcher by `bash`, not by its `#!/usr/bin/env bash` (2.5 ms a call), so a launcher with
// no shebang and no exec bit still answers.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
#[test]
fn the_median_is_asked_of_the_launcher_by_bash_not_its_shebang() {
    let (root, s) = tree("bash");
    std::fs::remove_file(root.join("scripts/gates/l7r-gate.sh")).unwrap();
    std::fs::write(root.join("scripts/gates/l7r-gate.sh"), "echo 71\n").unwrap();
    assert!(
        matches!(&run(&bash("make done FULL=1", &root), &s)[..], [Answer::Notice(n)] if n.contains("median of 71 s"))
    );
}
