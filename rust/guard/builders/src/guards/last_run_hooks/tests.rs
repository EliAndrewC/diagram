// `last-run-hooks` on a real linked pool tree, its rewritten command run by a real shell with a counting Makefile.

use serde_json::{json, Value};

use super::{decide, GUARD, SLOW};
use crate::guards::builder_confine_hooks::tests::{put, real_world as world, World};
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

// The knobs of the check these tests run in, which a tree's own call has none of: every name `last-run.sh` takes for one, so no
// way these tests are started (`make rust-test` exports an empty `L7R_RUST_FRESH`) reads as a knob of theirs.
fn knobs() -> Vec<String> {
    const KINDS: [&str; 4] = ["BUILDER_", "L7R_RUST_", "L7R_TESTS_", "L7R_GATE_"];
    let names = std::env::vars_os().filter_map(|(name, _)| name.into_string().ok());
    names
        .filter(|n| {
            ["CRATE", "ONLY", "RUST_OWN", "DEFER_FORM_OK"].contains(&n.as_str())
                || KINDS.iter().any(|kind| n.starts_with(kind))
        })
        .collect()
}

// `cmd` run as the guard leaves it: its standard output, and the runs counted since the world was made.
fn shell(w: &World, cmd: &str) -> (String, usize) {
    let mut call = std::process::Command::new("bash");
    for name in knobs() {
        call.env_remove(name);
    }
    let out = call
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

// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn the_guard_takes_a_bash_call_before_and_after() {
    assert_eq!(GUARD.name, "last-run-hooks");
    assert_eq!(GUARD.matcher, "Bash");
    assert!(GUARD.events.contains(&"PostToolUseFailure"));
    let sh = include_str!("../../../../../../scripts/gates/last-run.sh");
    assert!(sh.contains(&format!("GOALS=' {} '", SLOW.join(" "))));
}

// A builder that is a child session (`claude -p --agent builder` another session started) carries no `agent_id` and no lane marker;
// taken for the main session, it would get no stand-in and lose each check its call cut. Its brief is the first prompt of its own
// transcript, and its call is rewritten as a subagent's is. The same call from a hook in no child session is the main session's and is
// left alone.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_child_session_builder_s_check_is_given_the_stand_in() {
    let w = built("last-run-child");
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=fix JOBS=1 TREE={}\nSTOP POINT (fix)",
        w.tree.display()
    );
    let row = json!({"type": "user", "message": {"role": "user", "content": brief}});
    put(&w.base.join("s.jsonl"), &format!("{row}\n"));
    let pre = |child: bool| {
        l7r_base::log::quiet();
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_use_id": "toolu_2", "cwd": w.tree, "session_id": "c1",
                "tool_input": {"command": format!("timeout 170 {CHECK}")}, "transcript_path": w.base.join("s.jsonl")}),
        };
        let hook = l7r_lane_facts::agent::testkit::hook(child);
        let got = decide(&e, &Session::from_input(&e.input));
        drop(hook);
        got
    };
    assert!(pre(false).is_empty());
    let got = format!("{:?}", pre(true));
    let shim = got.contains("Rewrite") && got.contains("scripts/gates/last-run:$PATH");
    assert!(shim, "{got}");
}

// A first filter that hides the red must not cost a second whole run to see it.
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

// A check that rewrites the code itself, as its format does, is kept for the code it left; one with an edit after that rewrite is not.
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

// A green asked again with its crates in another order, or one named twice, must not run whole again.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn the_same_crates_in_another_order_or_named_twice_are_the_same_check() {
    let w = built("last-run-order");
    assert_eq!(shell(&w, "make builder-checks CRATE=\"b a  c\"").1, 1);
    for crates in ["a b c", "c b a b"] {
        let cmd = format!("make builder-checks CRATE=\"{crates}\"");
        let (text, runs) = shell(&w, &cmd);
        assert!(text.contains("one") && runs == 1, "{crates}: {text}");
    }
    assert_eq!(shell(&w, "CRATE='b a' make builder-checks").1, 2);
    assert_eq!(shell(&w, "CRATE='a b' make builder-checks").1, 2);
    // named in the environment or in a word is one check too; a value make itself works out is read as it was typed
    assert_eq!(shell(&w, "make builder-checks CRATE=\"a b\"").1, 2);
    assert_eq!(shell(&w, "make rust-test 'CRATE=$(word 2,b a)'").1, 3);
    assert_eq!(shell(&w, "make rust-test 'CRATE=$(word 2,a) b'").1, 4);
}

// A builder the runner starts carries the launcher's own names for its binary, which each `l7r-gate.sh` call sets anew: they differ from
// one builder of a task to the next, and the check does not.
#[test]
fn the_launcher_s_own_variables_are_no_part_of_the_check() {
    let w = built("last-run-launcher");
    assert_eq!(shell(&w, &format!("L7R_GATE_BUILD=x {CHECK}")).1, 1);
    let next = format!("L7R_GATE_BUILD=y L7R_GATE_FRESH=/b L7R_GATE_STARTED=/b {CHECK}");
    assert_eq!(shell(&w, &next).1, 1);
    assert_eq!(shell(&w, &format!("L7R_GATE_OWN_BUILD=1 {CHECK}")).1, 2);
    // `make rust-test` exports its fresh-run knob empty to all it starts, where no new run was asked
    let unasked = "L7R_RUST_FRESH='' make builder-checks CRATE";
    assert_eq!(shell(&w, &format!("{unasked}=b")).1, 3);
    assert_eq!(last(&w, "0")[5], "make builder-checks CRATE=b");
    assert_eq!(shell(&w, &format!("{unasked}=a")).1, 3);
    assert_eq!(shell(&w, &format!("L7R_RUST_FRESH=1 {CHECK}")).1, 4);
}

// What `last-run.sh --last <since>` says of the tree, its fields.
fn last(w: &World, since: &str) -> Vec<String> {
    let out = std::process::Command::new("bash")
        .args(["scripts/gates/last-run.sh", "--last", since])
        .current_dir(&w.tree)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    said.trim_end().split('\t').map(str::to_owned).collect()
}

// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_last_kept_check_is_told_with_its_command_its_exit_and_whether_the_code_stands() {
    let w = built("last-run-last");
    assert_eq!(last(&w, "0"), [""]);
    let recipe = "builder-checks:\n\t@echo two FAILED; exit 1\nrust-test:\n\t@exit $(or $(RC),0)\n";
    put(&w.tree.join("Makefile"), recipe);
    for name in ["a", "b", "c"] {
        let manifest = format!("[package]\nname = \"{name}\"\n");
        put(&w.tree.join(format!("rust/{name}/Cargo.toml")), &manifest);
    }
    shell(&w, "make rust-test ONLY=x");
    let part = last(&w, "0");
    assert_eq!(part[0], "rust-test");
    assert_eq!(part[5], "make rust-test ONLY=x");
    shell(&w, "BUILDER_COVER=1 make builder-checks CRATE=\"b a\"");
    // a first tier's check stands before a later part of one that is green, never before a red
    shell(&w, "make rust-test RC=1");
    let red = last(&w, "0");
    assert_eq!((red[0].as_str(), red[1].as_str()), ("rust-test", "2"));
    let gone = std::path::Path::new(&red[4]);
    std::fs::remove_file(gone.with_extension("rc")).unwrap();
    shell(&w, "make rust-test ONLY=y");
    let told = last(&w, "0");
    assert_eq!(
        [&told[0], &told[1], &told[3], &told[5]],
        [
            "builder-checks",
            "2",
            "stands",
            "BUILDER_COVER=1 make builder-checks 'CRATE=b a'"
        ]
    );
    assert!(told[2].ends_with('Z'));
    let log = std::fs::read_to_string(&told[4]).unwrap();
    assert!(log.contains("two FAILED"));
    // its text moved, then a crate it did not read, then the code
    put(&w.tree.join("specs/x/plan.md"), "a figure\n");
    assert_eq!(last(&w, "0")[3], "beside");
    let apart = w.tree.join("rust/c/src/lib.rs");
    put(&apart, "fn x() {}\n");
    assert_eq!(last(&w, "0")[3], "moved");
    std::fs::remove_file(apart).unwrap();
    assert_eq!(last(&w, "0")[3], "beside");
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    assert_eq!(last(&w, "0")[3], "moved");
    // the tree's check from before its task took it is another's
    assert_eq!(last(&w, "9999999999"), [""]);
    // asked from another directory, it is asked there again
    let away = format!("cd {}/specs && make -C .. rust-test", w.tree.display());
    shell(&w, "cd specs && make -C .. rust-test");
    assert_eq!(last(&w, "0")[0], "builder-checks");
    let kept = l7r_event_log::guards::event_log_hooks::own_git_dir(&w.tree).join("last-run");
    let ran = std::fs::read_dir(kept).unwrap().flatten();
    let mut asked = ran
        .filter(|f| f.path().extension().is_some_and(|e| e == "ran"))
        .map(|f| std::fs::read_to_string(f.path()).unwrap());
    assert!(asked.any(|t| t.contains(&away)), "{away}");
}

// Two trees' stand-ins on one PATH: a suite that runs this one in a fixture's tree, inside a call of a tree's own. A stand-in that took
// out itself alone would find the other as its make, and follow the run it is in.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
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

// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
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
    let kept = l7r_event_log::guards::event_log_hooks::own_git_dir(&w.tree).join("last-run");
    put(&kept.join("said-toolu_1"), "torn\n");
    assert!(ask(&w, "PostToolUse", "a1", CHECK).is_empty());
    // a tree from before the stand-in
    std::fs::remove_file(w.tree.join("scripts/gates/last-run/make")).unwrap();
    assert!(ask(&w, "PreToolUse", "a1", CHECK).is_empty());
}

mod detached;
