// `last-run-hooks` (489 T86) on a real linked pool tree, its rewritten command run by a real shell with a counting Makefile.

use serde_json::{json, Value};

use super::{decide, GUARD, SLOW};
use crate::guards::builder_confine_hooks::tests::{put, world, World};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

const CHECK: &str = "make builder-checks CRATE=a";

// A pool tree holding the stand-in and a Makefile whose checks count their runs outside it and end red.
fn built(tag: &str) -> World {
    let w = world(tag, &["T06"], "");
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../scripts/gates");
    for f in ["last-run.sh", "last-run/make"] {
        let text = std::fs::read_to_string(here.join(f)).unwrap();
        let to = w.tree.join("scripts/gates").join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        l7r_base::testkit::write_executable(&to, &text);
    }
    let count = w.base.join("count");
    let recipe = format!(
        "builder-checks rust-test other:\n\t@echo ran >> {}; echo one; echo two FAILED >&2; exit 1\n",
        count.display()
    );
    put(&w.tree.join("Makefile"), &recipe);
    w
}

fn ask(w: &World, name: &str, agent: &str, cmd: &str) -> Vec<Answer> {
    l7r_base::log::quiet();
    let mut input = json!({"tool_name": "Bash", "tool_use_id": "toolu_1-", "cwd": w.tree,
        "tool_input": {"command": cmd, "timeout": 9}, "transcript_path": w.base.join("s.jsonl")});
    if !agent.is_empty() {
        input["agent_id"] = json!(agent);
    }
    let e = Event {
        name: name.to_owned(),
        input,
    };
    decide(&e, &Session::from_input(&e.input))
}

// The command the guard leaves of `cmd`, its other fields as they were.
fn left(w: &World, cmd: &str) -> String {
    let mut ti = Value::Null;
    for a in ask(w, "PreToolUse", "a1", cmd) {
        if let Answer::Rewrite(v) = a {
            ti = v;
        }
    }
    assert_eq!(ti["timeout"], json!(9));
    ti["command"].as_str().unwrap_or_default().to_owned()
}

// `cmd` run as the guard leaves it: its standard output, and the runs counted since the world was made.
fn shell(w: &World, cmd: &str) -> (String, usize) {
    let out = std::process::Command::new("bash")
        .args(["-c", &left(w, cmd)])
        .current_dir(&w.tree)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("MAKEFLAGS")
        .env_remove("MAKELEVEL")
        .output()
        .unwrap();
    let runs = std::fs::read_to_string(w.base.join("count")).unwrap_or_default();
    let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (said, runs.lines().count())
}

#[test]
fn the_guard_takes_a_bash_call_before_and_after() {
    assert_eq!(GUARD.name, "last-run-hooks");
    assert_eq!(GUARD.matcher, "Bash");
    assert!(GUARD.events.contains(&"PostToolUseFailure"));
    let sh = include_str!("../../../../../../scripts/gates/last-run.sh");
    assert!(sh.contains(&format!("GOALS=' {} '", SLOW.join(" "))));
}

// 489 T05's builder, 2026-12-18 00:31Z: the first filter hid the red, and the whole run was asked again to see it.
#[test]
fn a_second_grep_reads_the_first_run_s_output_and_the_session_is_told_once() {
    let w = built("last-run-grep");
    let first = shell(&w, &format!("{CHECK} 2>&1 | grep one"));
    assert_eq!(first, ("one".to_owned(), 1));
    assert!(ask(&w, "PostToolUse", "a1", CHECK).is_empty());
    let again = shell(&w, &format!("{CHECK} 2>&1 | grep FAILED"));
    assert_eq!(again, ("two FAILED".to_owned(), 1));
    let told = format!("{:?}", ask(&w, "PostToolUse", "a1", CHECK));
    assert!(told.contains("Notice") && told.contains("`make builder-checks` (exit 2, run 2"));
    assert!(told.contains("/last-run/") && told.contains("LAST_RUN_OK="));
    assert!(ask(&w, "PostToolUseFailure", "a1", CHECK).is_empty());
    // the exit code is the run's own
    let code = shell(&w, &format!("{CHECK} > o.log 2>&1; echo $?"));
    assert_eq!(code, ("2".to_owned(), 1));
}

#[test]
fn an_edit_other_words_or_the_escape_runs_it() {
    let w = built("last-run-runs");
    assert_eq!(shell(&w, CHECK).1, 1);
    assert_eq!(shell(&w, "make builder-checks CRATE=b").1, 2);
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    assert_eq!(shell(&w, CHECK).1, 3);
    assert_eq!(shell(&w, &format!("BUILDER_COVER=1 {CHECK}")).1, 4);
    let escaped = format!("{CHECK} # LAST_RUN_OK: a flaky test run again");
    assert_eq!(shell(&w, &escaped).1, 5);
    assert_eq!(shell(&w, CHECK).1, 5);
    let fresh = "make rust-test FRESH=1; make rust-test FRESH=1";
    assert_eq!(shell(&w, fresh).1, 7);
}

#[test]
fn a_run_cut_or_whose_tree_moved_is_not_kept() {
    let w = built("last-run-cut");
    let recipe = format!(
        "builder-checks:\n\t@echo ran >> {0}; echo x >> moved.rs\nrust-test:\n\t@echo ran >> {0}; kill -TERM $$$$\n",
        w.base.join("count").display()
    );
    put(&w.tree.join("Makefile"), &recipe);
    assert_eq!(shell(&w, "make rust-test").1, 1);
    assert_eq!(shell(&w, "make rust-test").1, 2);
    assert_eq!(shell(&w, CHECK).1, 3);
    assert_eq!(shell(&w, CHECK).1, 4);
}

// The plan review's four (2026-12-18): the check's own format, a revision, a flag and two checks in one call.
#[test]
fn a_run_its_own_format_moved_is_kept_for_the_code_it_left() {
    let w = built("last-run-format");
    // the checks' own rewrite as `l7r-gate rust format` says it (`own_writes.rs`), then, for `rust-test`, an edit after it
    let own = "s=scripts/gates/last-run.sh; [ \"$$(bash $$s --state)\" = \"$$(cat $$L7R_LAST_RUN_STATE)\" ] && echo x >> made.rs && bash $$s --state > $$L7R_LAST_RUN_STATE";
    let recipe = format!(
        "builder-checks:\n\t@echo ran >> {0}; {own}; echo one\nrust-test:\n\t@echo ran >> {0}; {own}; echo y >> made.rs\n",
        w.base.join("count").display()
    );
    put(&w.tree.join("Makefile"), &recipe);
    assert_eq!(shell(&w, CHECK), ("one".to_owned(), 1));
    assert_eq!(shell(&w, CHECK), ("one".to_owned(), 1));
    assert_eq!(shell(&w, "make rust-test").1, 2);
    assert_eq!(shell(&w, "make rust-test").1, 3);
}

#[test]
fn a_revision_a_flag_and_two_checks_are_answered_too() {
    let w = built("last-run-words");
    let tree = w.tree.display();
    let mut runs = 0;
    for (cmd, each) in [
        ("make rust-test RUST_OWN=HEAD".to_owned(), 1),
        (format!("cd / && make -C {tree} rust-test"), 1),
        (
            format!("make -sk --no-print-directory --directory={tree} -j 2 rust-test"),
            1,
        ),
        ("make -k rust-test builder-checks".to_owned(), 2),
    ] {
        runs += each;
        assert_eq!(shell(&w, &cmd).1, runs, "{cmd}");
        assert_eq!(shell(&w, &cmd).1, runs, "{cmd} again");
    }
    // another goal beside it may write, and a flag that runs nothing or reads other rules is make's own
    for cmd in ["make -k rust-test other", "make -f Makefile rust-test"] {
        let before = shell(&w, cmd).1;
        assert!(shell(&w, cmd).1 > before, "{cmd}");
    }
    let dry = shell(&w, "make -n rust-test");
    assert!(dry.0.contains("echo one") && dry.1 == shell(&w, "make -n rust-test").1);
}

// Two trees' stand-ins on one PATH: a suite that runs this one in a fixture's tree, inside a call of a tree's own (494 T95). Each took
// out itself alone, so the run's make was the other, which followed the run it was in.
#[test]
fn another_tree_s_stand_in_on_the_path_is_no_make() {
    let w = built("last-run-two");
    let other = w.base.join("other/scripts/gates");
    for f in ["last-run.sh", "last-run/make"] {
        let text = std::fs::read_to_string(w.tree.join("scripts/gates").join(f)).unwrap();
        std::fs::create_dir_all(other.join(f).parent().unwrap()).unwrap();
        l7r_base::testkit::write_executable(&other.join(f), &text);
    }
    let path = format!(
        "PATH=\"$PWD/scripts/gates/last-run:{}/last-run:$PATH\"",
        other.display()
    );
    let (text, runs) = shell(&w, &format!("export {path}; timeout 60 {CHECK}; echo $?"));
    assert_eq!((text.as_str(), runs), ("one\n2", 1));
}

#[test]
fn every_other_call_is_left_alone() {
    let w = built("last-run-pass");
    assert!(ask(&w, "PreToolUse", "a1", "make other").is_empty());
    assert!(ask(&w, "PreToolUse", "a1", "echo 'make rust-test'").is_empty());
    assert!(ask(&w, "PreToolUse", "", CHECK).is_empty());
    assert!(ask(&w, "PreToolUse", "a9", CHECK).is_empty());
    let bare = ask(&w, "PreToolUse", "a1", &format!("{CHECK} # LAST_RUN_OK"));
    assert!(matches!(bare[..], [Answer::Refuse(_)]));
    // a torn line says nothing
    let kept = l7r_queue::guards::event_log_hooks::own_git_dir(&w.tree).join("last-run");
    put(&kept.join("said-toolu_1"), "torn\n");
    assert!(ask(&w, "PostToolUse", "a1", CHECK).is_empty());
    // a tree from before the stand-in
    std::fs::remove_file(w.tree.join("scripts/gates/last-run/make")).unwrap();
    assert!(ask(&w, "PreToolUse", "a1", CHECK).is_empty());
}

mod detached;
