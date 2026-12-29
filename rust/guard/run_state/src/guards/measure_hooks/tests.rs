// The guard against a temporary tree with its run log and a stand-in gate wrapper; `tests/hooks/test-measure-hooks.sh` runs the
// binary.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{greedy_command, judge, last_gate, parse_utc, standing, tree_of, Seams};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

// A tree with a `.git`, its streak file and seams; the clock at 1,000,000 s.
fn tree(tag: &str) -> (karo_os::tempdir::TempDir, Seams) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-measure-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("scripts/gates")).unwrap();
    karo_os::testkit::write_executable(
        &d.join("scripts/gates/karo-gate.sh"),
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

// The answers to `e` where every other guard passes it: the writes kept for that are made, and left out.
fn run(e: &Event, s: &Seams) -> Vec<Answer> {
    let mut answers = judge(e, &Session::from_input(&json!({})), s);
    answers.retain(|a| match a {
        Answer::OnPass(w) => {
            (w.apply)(&w.with);
            false
        }
        _ => true,
    });
    answers
}

// Catches a first run that another guard refused counted all the same: its reminder is dropped with it, and the run sent again would
// be refused as the streak's second.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
#[test]
fn a_run_another_guard_refused_is_not_counted_and_its_reminder_is_said_again() {
    let (root, s) = tree("refused");
    let event = bash("make done FULL=1", &root);
    let answers = judge(&event, &Session::from_input(&json!({})), &s);
    assert!(matches!(
        answers[..],
        [Answer::Notice(_), Answer::OnPass(_)]
    ));
    assert_eq!(super::count(&s.streak), 0);
    assert!(matches!(run(&event, &s)[..], [Answer::Notice(_)]));
    assert_eq!(super::count(&s.streak), 1);
}

// A run record of `target`, begun at `start`, made in the tree at `d`.
fn record(d: &Path, name: &str, target: &str, start: &str, seconds: &Value, result: &str) {
    let month = karo_records::records::log_dir(d, "run-log").join("2026-11");
    std::fs::create_dir_all(&month).unwrap();
    let tree = std::fs::canonicalize(d).unwrap();
    let r =
        json!({"target": target, "utc": start, "seconds": seconds, "result": result, "tree": tree});
    std::fs::write(month.join(name), r.to_string()).unwrap();
}

// Catches a branch logged under its event's name, so that its entry named no rule.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn each_branch_is_logged_under_its_rule() {
    let (root, s) = tree("rules");
    let rows = karo_os::testkit::logged(|| {
        run(&bash("make done FULL=1", &root), &s);
        run(&bash("make done FULL=1", &root), &s);
        let start = "1970-01-12T13:00:00Z";
        record(&root, "a.json", "done", start, &json!(60), "green");
        run(&bash("make done", &root), &s);
    });
    assert_eq!(
        rows,
        [
            "measure blocked streak-refused-once",
            "measure blocked-cadence green-gate-cadence",
            "measure reminded first-run-reminded",
        ]
    );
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
    karo_os::testkit::write_executable(
        &root.join("scripts/gates/karo-gate.sh"),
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
        run(&edit("/r/tests/karo/test_x.py"), &s).is_empty()
            && std::fs::read_to_string(&s.streak).unwrap() == "1"
    );
    for test in [
        "/r/rust/phases/src/ways/tests.rs",
        "/r/rust/phases/src/ways/tests/bends.rs",
        "/r/docs/rust/x.md",
        "/r/x.rs",
    ] {
        assert!(run(&edit(test), &s).is_empty());
        assert_eq!(super::count(&s.streak), 1, "{test}");
    }
    for engine in [
        "/r/rust/phases/src/ways.rs",
        "/r/rust/building_maps/Cargo.toml",
    ] {
        std::fs::write(&s.streak, "1").unwrap();
        assert!(run(&edit(engine), &s).is_empty());
        assert_eq!(super::count(&s.streak), 0, "{engine}");
    }
    // the same edit made from the shell
    for (cmd, left) in [
        ("sed -i s/a/b/ rust/phases/src/ways.rs", 0),
        ("sed -i s/a/b/ rust/phases/src/ways/tests.rs", 1),
        ("cat rust/phases/src/ways.rs", 1),
    ] {
        std::fs::write(&s.streak, "1").unwrap();
        assert!(run(&bash(cmd, &root), &s).is_empty());
        assert_eq!(super::count(&s.streak), left, "{cmd}");
    }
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
        karo_records::records::log_dir(&root, "run-log").join("2026-11/bad.json"),
        "not json",
    )
    .unwrap();
    record(&root, "c.json", "done", "not a time", &json!(1), "green");
    let refused = run(&bash("make done", &root), &s);
    assert!(matches!(&refused[..], [Answer::Refuse(r)] if r.contains("GREEN 45 min ago")));
    assert!(run(&bash("make done", &root), &s).is_empty());
    assert!(run(&bash("make -n done", &root), &s).is_empty());
}

// The gate is a `make done` the command runs (`karo_base::make::invoked`), not the words: a comment naming it and `make
// done-precheck` are none, and `make --no-print-directory done` is one.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
#[test]
fn the_gate_is_a_make_done_the_command_runs() {
    // a fresh tree each, since the cadence refuses once a green run
    let first = |cmd: &str| {
        let (root, s) = tree("cadence-call");
        std::fs::create_dir_all(root.join("wt")).unwrap();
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
        "make -C /karo -n done",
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

// In the develop branch layout the coordinator's tree is a worktree, its `.git` a file. Its last full gate is read from the one
// store under the common directory, and its red preflight from its own git directory, where the Makefile's `git rev-parse
// --absolute-git-dir` writes it, so the main checkout's red marker does not let the coordinator's gate through.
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
    assert!(karo_records::records::log_dir(&root, "run-log")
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
    // a target the Makefile does not have is neither reminded of nor counted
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
    assert_eq!(standing(&no_cwd), std::env::current_dir().unwrap());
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

// The median is asked of the launcher by `bash`, not through its `#!/usr/bin/env bash`, whose `env` costs a few milliseconds a
// call, so a launcher with no shebang and no exec bit still answers.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
#[test]
fn the_median_is_asked_of_the_launcher_by_bash_not_its_shebang() {
    let (root, s) = tree("bash");
    std::fs::remove_file(root.join("scripts/gates/karo-gate.sh")).unwrap();
    std::fs::write(root.join("scripts/gates/karo-gate.sh"), "echo 71\n").unwrap();
    assert!(
        matches!(&run(&bash("make done FULL=1", &root), &s)[..], [Answer::Notice(n)] if n.contains("median of 71 s"))
    );
}

// The streak is told by the calls the command runs: a dry run is no measurement, and `FULL=1` counts on either side of the goal and
// before the make.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
#[test]
fn the_streak_counts_the_full_gates_a_command_runs_however_they_are_spelled() {
    for (cmd, counted) in [
        ("make -n done FULL=1", 0),
        ("make done FULL=1 --dry-run", 0),
        ("make done FULL=", 0),
        ("make done; echo FULL=1", 0),
        ("make quick FULL=1 && make done", 0),
        ("make FULL=1 done", 1),
        ("FULL=1 make done", 1),
        ("make --no-print-directory done INCREMENTAL=0 FULL=1", 1),
        ("make -n done FULL=1 && make done FULL=1", 1),
        ("bash -c 'make done FULL=1'", 1),
        ("bash -c 'make -n done FULL=1'", 0),
    ] {
        let (root, s) = tree("spelled");
        run(&bash(cmd, &root), &s);
        assert_eq!(super::count(&s.streak), counted, "{cmd}");
    }
}

// Two trees of one repository, each with its own git directory and one store between them: the first gated green 45 minutes ago.
fn two_trees(tag: &str) -> (karo_os::tempdir::TempDir, Seams, PathBuf, PathBuf) {
    let (d, s) = tree(tag);
    let root = std::fs::canonicalize(d.path()).unwrap();
    let made = ["a", "b"].map(|name| {
        let (at, private) = (
            root.join(".worktrees").join(name),
            root.join(".git/worktrees").join(name),
        );
        std::fs::create_dir_all(&at).unwrap();
        std::fs::create_dir_all(&private).unwrap();
        std::fs::write(private.join("commondir"), "../..\n").unwrap();
        std::fs::write(at.join(".git"), format!("gitdir: {}\n", private.display())).unwrap();
        at
    });
    let [a, b] = made;
    record(
        &a,
        "a.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    (d, s, a, b)
}

fn held(answers: &[Answer]) -> bool {
    matches!(answers, [Answer::Refuse(r)] if r.contains("GREEN 45 min ago"))
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn the_green_gate_that_holds_is_the_gated_trees_own() {
    let from = |tag: &str, cmd: &dyn Fn(&Path, &Path) -> String, in_a: bool| {
        let (_d, s, a, b) = two_trees(tag);
        held(&run(&bash(&cmd(&a, &b), if in_a { &a } else { &b }), &s))
    };
    assert!(from("own", &|_, _| "make done".to_owned(), true));
    assert!(!from("other", &|_, _| "make done".to_owned(), false));
    // the tree is the one the call gates, not the one the session stands in
    let into_a = |a: &Path, _: &Path| format!("make -C {} done", a.display());
    assert!(from("into", &into_a, false));
    let out_of_a = |_: &Path, b: &Path| format!("cd {} && make done", b.display());
    assert!(!from("out", &out_of_a, true));
    // a tree the command does not tell is held for no gate
    assert!(!from(
        "untold",
        &|_, _| "make -C $WHERE done".to_owned(),
        true
    ));
    let quoted = |_: &Path, _: &Path| "make -C \"$WHERE\" done".to_owned();
    assert!(!from("untold-quoted", &quoted, true));
    // each call of a command is judged in its own tree
    let both = |a: &Path, _: &Path| format!("make done && make -C {} done", a.display());
    assert!(from("both", &both, false));
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn two_trees_gated_by_turns_are_refused_once_each() {
    let (_d, s, a, b) = two_trees("turns");
    record(
        &b,
        "b.json",
        "done",
        "1970-01-12T13:00:00Z",
        &json!(60),
        "green",
    );
    let gate = |t: &Path| held(&run(&bash("make done", t), &s));
    assert!(gate(&a) && gate(&b));
    assert!(!gate(&a) && !gate(&b));
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
#[test]
fn a_reused_verdict_neither_lifts_the_hold_nor_makes_one_and_a_record_naming_no_tree_is_no_trees() {
    let (_d, s, a, b) = two_trees("reused");
    for t in [&a, &b] {
        record(
            t,
            &format!("{}-later.json", t.file_name().unwrap().to_string_lossy()),
            "done",
            "1970-01-12T13:40:00Z",
            &json!(0),
            "already-verified",
        );
    }
    let month = karo_records::records::log_dir(&a, "run-log").join("2026-11");
    let old =
        json!({"target": "done", "utc": "1970-01-12T13:41:00Z", "seconds": 1, "result": "green"});
    std::fs::write(month.join("old.json"), old.to_string()).unwrap();
    assert!(!held(&run(&bash("make done", &b), &s)));
    assert!(held(&run(&bash("make done", &a), &s)));
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free.
#[test]
fn a_red_preflight_is_looked_for_in_the_tree_the_command_gates() {
    let (_d, s, a, b) = two_trees("red-gated");
    let cmd = format!("make -C {} done", a.display());
    std::fs::write(tree_of(&b).1.join("gate-preflight-red"), "").unwrap();
    assert!(held(&run(&bash(&cmd, &b), &s)));
    let (_d, s, a, b) = two_trees("red-gated-own");
    let cmd = format!("cd {} && make done", a.display());
    std::fs::write(tree_of(&a).1.join("gate-preflight-red"), "").unwrap();
    assert!(run(&bash(&cmd, &b), &s).is_empty());
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
#[test]
fn a_dry_run_frees_itself_alone_and_not_the_gate_beside_it() {
    for (cmd, refused) in [
        ("make -n done && make done", true),
        ("make -n static; make done", true),
        ("make done && make -n done", true),
        ("make -n done && make --dry-run done", false),
    ] {
        let (_d, s, a, _b) = two_trees("dry-beside");
        assert_eq!(held(&run(&bash(cmd, &a), &s)), refused, "{cmd}");
    }
}
