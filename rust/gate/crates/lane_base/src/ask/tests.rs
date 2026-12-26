// The lane's `make`: its environment, its outcome, and what an owed line says of each end of the arbiter's ask.

use std::collections::BTreeMap;

use l7r_gate_core::ci::fixtures::{put, scratch};

use super::*;

// Asserts WORK_COMPARED_WITH_DEVELOP.landing_from_main.
#[test]
fn a_make_in_the_tree_drops_the_caller_s_words_and_takes_the_critical_slot() {
    let c = in_tree(Path::new("/t"), &["land", "T=T1"], &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(c.get_program(), "make");
    assert_eq!(c.get_args().collect::<Vec<_>>(), ["land", "T=T1"]);
    assert_eq!(c.get_current_dir(), Some(Path::new("/t")));
    let env: BTreeMap<String, Option<String>> = c
        .get_envs()
        .map(|(k, v)| {
            let v = v.map(|v| v.to_string_lossy().into_owned());
            (k.to_string_lossy().into_owned(), v)
        })
        .collect();
    let set = [
        (ATTEMPT, "lane-1-1"),
        ("LINT_OWN", branches::MAIN),
        (l7r_gate_core::delta_base::VAR, ""),
        (l7r_gate_rustc_base::BUILD_CRITICAL, "1"),
    ];
    for (k, v) in set {
        assert_eq!(env[k].as_deref(), Some(v), "{k}");
    }
    for &k in STRIPPED {
        let ours = set.iter().any(|(s, _)| *s == k);
        assert!(ours || env[k].is_none(), "{k}");
    }
}

// What a `make task-add` hands down and an escape are no runner's, whatever their names; its settings and the machine's are.
#[test]
fn a_caller_s_words_are_taken_off_by_rule_and_what_a_runner_needs_is_kept() {
    let words = [
        "PROCEDURE",
        "KIND",
        "TITLE",
        "BLOCKING",
        "PRIORITY",
        "TASK_KIND",
        "SPECIFY_FEATURE",
        "COORDINATOR_EDIT_OK",
        "TIER",
        "A_TARGET_S_NEXT_WORD",
        "MAKEFLAGS",
        "L7R_MAKE_GOAL",
    ];
    let kept = [
        "PATH",
        "HOME",
        "CLAUDE_CONFIG_DIR",
        "GIT_CONFIG_COUNT",
        "LANE_IDLE_S",
        "L7R_BUILD_SLOT_DIR",
        "HAND_IN_BASE",
        "DELIBERATE_STOP_REMIND_S",
        "GUARD_LOG_DIR",
        "HTTPS_PROXY",
        "no_proxy",
    ];
    let mut c = Command::new("make");
    no_words_of(&mut c, words.iter().chain(&kept).map(Into::into));
    let removed = |k: &str| c.get_envs().any(|(n, v)| n == k && v.is_none());
    for k in words {
        assert!(removed(k), "{k}");
    }
    for k in kept {
        assert!(!removed(k), "{k}");
    }
}

#[test]
fn an_outcome_is_the_exit_and_both_streams_and_a_start_that_failed_its_error() {
    let ran = Command::new("sh")
        .args(["-c", "echo out; echo err >&2; exit 3"])
        .output();
    assert_eq!(outcome(ran), (3, "out\n".into(), "err\n".into()));
    let (code, out, err) = outcome(Command::new("/no/such/program").output());
    assert_eq!((code, out.as_str()), (-1, ""));
    assert!(err.contains("No such file"), "{err}");
}

// The ask run by a Makefile of the case's own: the bundle it names, one that names none, and a refusal.
#[test]
fn the_arbiter_s_ask_is_said_by_its_bundle_its_kept_output_or_its_refusal() {
    let dir = scratch("lane-ask");
    let attempt = dir.path().join("lane-1-1").to_string_lossy().into_owned();
    let kept = format!("{attempt}.arbiter.log");
    let ask = |recipe: &str| {
        put(&dir, "Makefile", &format!("arbiter-ask:\n\t{recipe}\n"));
        ask_in(&dir, "477-x", "lane-1", "red twice", "a.rs", &attempt)
    };
    assert_eq!(
        ask("@echo \"$(SUBJECT) $$SPECIFY_FEATURE_DIRECTORY: /b/MANIFEST.md\""),
        "dispatch round-arbiter on /b/MANIFEST.md"
    );
    let text = std::fs::read_to_string(&kept).unwrap();
    assert_eq!(text, "lane-1 specs/open/features/477-x: /b/MANIFEST.md\n");
    assert_eq!(
        ask("@echo \"$(WHY)\""),
        format!("dispatch round-arbiter on the bundle its output names ({kept})")
    );
    let said = ask("@echo refused: $(FILES) >&2; exit 1");
    let held = said.starts_with(
        "make arbiter-ask SUBJECT=lane-1 FILES=\"a.rs\" failed (exit 2: refused: a.rs), its output",
    );
    assert!(held, "{said}");
}

// A command's output lands in the files it is given, and its exit is said; so does an answer given in its place, with nothing started. One
// that cannot start, and one whose files cannot be written, has no exit.
#[test]
fn a_command_ends_in_its_files_and_its_exit_whether_it_ran_or_was_answered() {
    let dir = scratch("lane-ended");
    let at = dir.path().join("said");
    let run = |cmd: Command| {
        let file = std::fs::File::create(&at).unwrap();
        let err = file.try_clone().unwrap();
        (
            ended(cmd, (file, err)),
            std::fs::read_to_string(&at).unwrap(),
        )
    };
    let mut sh = Command::new("sh");
    sh.args(["-c", "echo out; echo err >&2; exit 3"]);
    assert_eq!(run(sh), (3, "out\nerr\n".to_owned()));
    assert_eq!(run(Command::new("/no/such/program")), (-1, String::new()));
    let given = |_: &Command, _: &str| {
        Some(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(2 << 8),
            stdout: b"told\n".to_vec(),
            stderr: b"why\n".to_vec(),
        })
    };
    let was = l7r_os::spawn::answering(Some(std::rc::Rc::new(given)));
    let told = run(Command::new("/no/such/program"));
    let read_only = || std::fs::File::open(&at).unwrap();
    let unwritten = ended(Command::new("make"), (read_only(), read_only()));
    l7r_os::spawn::answering(was);
    assert_eq!(told, (2, "told\nwhy\n".to_owned()));
    assert_eq!(unwritten, -1);
}
