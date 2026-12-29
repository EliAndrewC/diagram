// The second run of a red in the hook suites alone, over a lane with no repository: `make hooks-test` is a `sh` that says what the
// suites would, the tree's content a word. No git, no `make`.

use super::super::bare::{bare, hand_in, hand_ins, Bare, ID};
use super::super::fixup::tests::{changes as files, redden, reds, strings};
use super::*;
use crate::attribute::Verdict;

// A real red attempt's output, cut, its colors kept: one suite, its whole log kept, and the gate's line naming `hooks-test` alone.
const RED: &str = "\n\u{1b}[1m== hooks-test ==\u{1b}[0m\n\n\u{1b}[1mHOOK TESTS FAILED: karo-guard.sh (whole log kept: /c/.git/karo-hooks-failed/karo-guard.sh-p4096908.log)\u{1b}[0m\n  FAIL: slow: one build tried: wanted [1], got [0]\n\n\u{1b}[1mhooks-test FAILED: karo-guard.sh\u{1b}[0m\n\n\u{1b}[1mGATE FAILED: hooks-test\u{1b}[0m (every phase ran - fix them together, then re-run once)\nland: make done is red - nothing landed; fix it and run make land again\n";

// A shard of another suite red beside it.
const SHARD: &str = "\u{1b}[1mHOOK TESTS FAILED: set-down-hooks.sh.2 (whole log kept: /c/x-set-down-hooks.sh.2-p1.log)\u{1b}[0m\n";

// The two suites' own changes, the guard's first.
const OF: [&str; 2] = [
    "tests/hooks/test-karo-guard.sh",
    "scripts/hooks/set-down-hooks.sh",
];

// Attempt `n` of `todo` red with `text`, run again on `content`, the suites then printing `again` (green where it is none): what the
// red came to, the red as it then stands, and the environment each re-run was given.
fn asked(
    b: &Bare,
    n: usize,
    todo: &[&HandIn],
    text: &str,
    (content, again): (&str, Option<&str>),
) -> (bool, Redden, Vec<String>) {
    let attempt = b.dir.path().join(format!("{ID}-{n}.log"));
    std::fs::write(&attempt, text).unwrap();
    std::fs::create_dir_all(b.common.join("karo-lane/attempts")).unwrap();
    let changes = files(&OF[..todo.len()]);
    let mut out = redden(&reds(&[], text), &changes);
    out.n = n;
    out.attempt = attempt.to_string_lossy().into_owned();
    let ran = std::cell::RefCell::new(Vec::new());
    let make = |env: &[(&str, &str)]| {
        let one = |(k, v): &(&str, &str)| format!("{k}={v}");
        let env: Vec<String> = env.iter().map(one).collect();
        ran.borrow_mut().push(env.join(" "));
        let mut c = Command::new("sh");
        let said = again.unwrap_or("hooks-test: 1 guard suites green\n");
        let code = if again.is_some() { "1" } else { "0" };
        c.args(["-c", "printf '%s' \"$1\"; exit \"$2\"", "sh", said, code]);
        c
    };
    let calls = Calls {
        content: content.to_owned(),
        make: &make,
        changes: &|| files(&OF[..todo.len()]),
    };
    let runs = alone_on(&b.lane(), ID, (&b.tree, todo), &mut out, &calls).unwrap();
    (runs, out, ran.into_inner())
}

#[test]
fn a_suite_green_alone_is_filed_flaky_with_its_kept_log_and_the_set_runs_again() {
    let b = bare("lane-flaky-green");
    let one = hand_in("461", &["T01"], "a");
    let (again, _, ran) = asked(&b, 1, &[&one], RED, ("t1", None));
    assert!(again);
    let env = "SPECIFY_FEATURE=461-x SPECIFY_FEATURE_DIRECTORY=specs/open/features/461-x KARO_LANE_BATCH=lane-1";
    assert_eq!(ran, [env]);
    assert_eq!(b.events(), ["flaky"]);
    let line = &b.lines()[0];
    let rerun = b.common.join("karo-lane/attempts/lane-1-1-hooks.log");
    assert_eq!(
        *line,
        json!({"utc": line["utc"], "event": "flaky", "batch": ID, "n": 1, "suites": ["karo-guard.sh"],
            "logs": ["/c/.git/karo-hooks-failed/karo-guard.sh-p4096908.log"], "rerun": rerun, "tree": "t1", "again": true})
    );
    let kept = std::fs::read_to_string(rerun).unwrap();
    assert_eq!(kept, "hooks-test: 1 guard suites green\n");
    // the batch's owed line counts the suites filed flaky
    let said = log::flaky_said(&b.lines());
    let flaky = "1 suite(s) flaky, green alone: karo-guard.sh";
    assert!(said.contains(flaky), "{said}");
}

// Once on one content: red there again it is a red, with no re-run; on other content the batch has its own.
#[test]
fn a_set_runs_again_once_on_one_content_and_once_more_on_another() {
    let b = bare("lane-flaky-once");
    let one = hand_in("461", &["T01"], "a");
    assert!(asked(&b, 1, &[&one], RED, ("t1", None)).0);
    let (again, out, ran) = asked(&b, 2, &[&one], RED, ("t1", None));
    assert_eq!((again, ran.len()), (false, 0));
    assert_eq!(out.units, ["hooks karo-guard.sh"]);
    assert!(asked(&b, 3, &[&one], RED, ("t2", None)).0);
    assert_eq!(b.events(), ["flaky", "flaky"]);
}

#[test]
fn a_rerun_red_in_every_suite_again_or_naming_none_leaves_the_red_as_it_was() {
    let b = bare("lane-flaky-red");
    let one = hand_in("461", &["T01"], "a");
    for said in [RED, "hooks-test: the guard does not build\n"] {
        let (again, out, ran) = asked(&b, 1, &[&one], RED, ("t1", Some(said)));
        assert_eq!((again, ran.len()), (false, 1), "{said}");
        assert_eq!(out.units, ["hooks karo-guard.sh"]);
        assert!(matches!(out.verdict, Verdict::Placed(on) if on[0].0 == 0));
    }
    assert!(b.lines().is_empty());
}

// The shard that passed alone is filed, the red narrowed to the other suite's change; of a set of two features the second run is
// given the first's spec.
#[test]
fn a_shard_green_alone_beside_a_suite_red_again_is_filed_and_the_red_narrowed_to_the_other_s_change(
) {
    let b = bare("lane-flaky-some");
    let two = [hand_in("461", &["T01"], "a"), hand_in("462", &["T01"], "b")];
    let todo: Vec<&HandIn> = two.iter().collect();
    let text = format!("{SHARD}{RED}");
    let (again, out, ran) = asked(&b, 1, &todo, &text, ("t1", Some(RED)));
    assert!(!again);
    assert!(ran[0].starts_with("SPECIFY_FEATURE=461-x "), "{ran:?}");
    let line = &b.lines()[0];
    assert_eq!(
        (&line["suites"], &line["logs"], &line["again"]),
        (
            &json!(["set-down-hooks.sh"]),
            &json!(["/c/x-set-down-hooks.sh.2-p1.log"]),
            &json!(false)
        )
    );
    assert_eq!(out.units, ["hooks karo-guard.sh"]);
    let on = Verdict::Placed(vec![(0, strings(&["hooks karo-guard.sh"]))]);
    assert_eq!(out.verdict, on);
}

#[test]
fn a_gate_red_in_another_phase_too_or_naming_no_suite_runs_nothing_again() {
    let b = bare("lane-flaky-other");
    let one = hand_in("461", &["T01"], "a");
    for text in [
        RED.replace("GATE FAILED: hooks-test", "GATE FAILED: static hooks-test"),
        RED.replace("HOOK TESTS FAILED: karo-guard.sh", "hooks: guard-messages"),
        RED.replace("GATE FAILED:", "gate:"),
    ] {
        let (again, _, ran) = asked(&b, 1, &[&one], &text, ("t1", None));
        assert_eq!((again, ran.len()), (false, 0), "{text}");
    }
    assert!(b.lines().is_empty());
}

#[test]
fn the_gate_s_stale_stamp_path_is_red_in_the_suites_alone() {
    let stale = "make done: ...but the hooks stamp is stale (a scripts/ or tests/hooks/ change) - running make hooks-test first\n";
    assert!(only_hooks(stale));
    assert!(only_hooks(RED));
    assert!(!only_hooks("red\n"));
}

#[test]
fn a_rerun_whose_file_cannot_be_written_goes_on_as_the_red_it_was() {
    let b = bare("lane-flaky-file");
    std::fs::create_dir_all(b.common.join("karo-lane/attempts/lane-1-1-hooks.log")).unwrap();
    let one = hand_in("461", &["T01"], "a");
    let (again, _, ran) = asked(&b, 1, &[&one], RED, ("t1", None));
    assert_eq!((again, ran.len()), (false, 0));
    assert!(b.lines().is_empty());
}

// The wrapper's own reading: a red outside the suites asks nothing of a tree.
#[test]
fn a_red_outside_the_suites_is_left_as_it_is() {
    let b = bare("lane-flaky-none");
    let one = hand_ins("a");
    let mut out = redden(&reds(&[], "red\n"), &files(&["a.txt"]));
    assert_eq!(
        alone(&b.lane(), ID, &b.tree, &[&one[0]], &mut out),
        Ok(false)
    );
}

// The wrapper's own call: the second run is `make hooks-test` in the lane's tree under the set's environment. The command is asked
// of [`rerun`] and none run; what it prints is read by [`alone_on`]'s tests above.
#[test]
fn the_tree_s_own_make_is_run_again_under_the_set_s_environment() {
    let tree = Path::new("/lane/tree");
    let c = rerun(tree, &[("SPECIFY_FEATURE", "461-x")]);
    let args: Vec<&str> = c.get_args().filter_map(|a| a.to_str()).collect();
    assert_eq!(
        (c.get_program().to_str(), &args[..]),
        (Some("make"), &["--no-print-directory", PHASE][..])
    );
    assert_eq!(c.get_current_dir(), Some(tree));
    let set = |(k, v): (&std::ffi::OsStr, Option<&std::ffi::OsStr>)| {
        k == "SPECIFY_FEATURE" && v.is_some_and(|v| v == "461-x")
    };
    assert!(c.get_envs().any(set));
}

// The wrapper over a real `make`: the suite its tree's `hooks-test` names red again is the red that stands, the set's changes read
// from that tree for it.
#[test]
fn the_wrapper_narrows_the_red_by_the_tree_s_own_run() {
    let b = bare("lane-flaky-make");
    let two = [hand_in("461", &["T01"], "a"), hand_in("462", &["T01"], "b")];
    let todo: Vec<&HandIn> = two.iter().collect();
    std::fs::create_dir_all(b.common.join("karo-lane/attempts")).unwrap();
    let attempt = b.dir.path().join("attempt.log");
    let text = format!("{SHARD}{RED}");
    std::fs::write(&attempt, &text).unwrap();
    let mut out = redden(&reds(&[], &text), &files(&OF));
    out.attempt = attempt.to_string_lossy().into_owned();
    // the tree's `make hooks-test` as it would answer, git asked of a tree that is no repository
    let said = |cmd: &Command, _: &str| {
        let make = cmd.get_program() == "make" && cmd.get_args().any(|a| a == "hooks-test");
        let (code, stdout) = if make { (2, RED) } else { (128, "") };
        Some(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(code << 8),
            stdout: stdout.into(),
            stderr: Vec::new(),
        })
    };
    let was = karo_os::spawn::answering(Some(std::rc::Rc::new(said)));
    assert_eq!(alone(&b.lane(), ID, &b.tree, &todo, &mut out), Ok(false));
    karo_os::spawn::answering(was);
    assert_eq!(out.units, ["hooks karo-guard.sh"]);
    assert_eq!(b.lines()[0]["suites"], json!(["set-down-hooks.sh"]));
}

// Only this batch's own second run on this content spends it: another batch's, or one that settled no red, does not.
#[test]
fn another_batch_s_second_run_or_one_that_cleared_nothing_does_not_spend_this_one_s() {
    let b = bare("lane-flaky-near");
    let one = hand_in("461", &["T01"], "a");
    b.append(
        "flaky",
        &json!({"batch": "lane-2", "again": true, "tree": "t1"}),
    );
    b.append("flaky", &json!({"batch": ID, "again": false, "tree": "t1"}));
    let (again, _, ran) = asked(&b, 1, &[&one], RED, ("t1", None));
    assert_eq!((again, ran.len()), (true, 1));
}
