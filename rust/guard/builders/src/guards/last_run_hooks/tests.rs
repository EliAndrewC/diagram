// `last-run-hooks`: what the guard makes of a call, on a pool tree whose repository is held in memory. What the stand-in it puts on the
// call's PATH decides is `decisions`', and what the two do together, run by a real shell, `e2e`'s.

use serde_json::{json, Value};

use super::{decide, GUARD, SLOW};
use crate::guards::builder_confine_hooks::tests::{put, world, World};
use karo_event_log::guards::event_log_hooks::own_git_dir;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const CHECK: &str = "make builder-checks CRATE=a";
const HAND: &str = "make builder-done T=T06 F=470 MSG='a subject'";

// A pool tree whose stand-in is a file by its name alone, which is all the guard asks of it.
fn built(tag: &str) -> World {
    let w = world(tag, &["T06"], "");
    put(&w.tree.join("scripts/gates/last-run/make"), "");
    w
}

fn ask(w: &World, name: &str, agent: &str, cmd: &str) -> Vec<Answer> {
    karo_os::log::quiet();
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
        karo_os::log::quiet();
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_use_id": "toolu_2", "cwd": w.tree, "session_id": "c1",
                "tool_input": {"command": format!("timeout 170 {CHECK}")}, "transcript_path": w.base.join("s.jsonl")}),
        };
        let hook = karo_lane_facts::agent::testkit::hook(child);
        let got = decide(&e, &Session::from_input(&e.input));
        drop(hook);
        got
    };
    assert!(pre(false).is_empty());
    let got = format!("{:?}", pre(true));
    let shim = got.contains("Rewrite") && got.contains("scripts/gates/last-run:$PATH");
    assert!(shim, "{got}");
}

// The stand-in is first on the call's PATH and told its id; the escape asks a new run, its words left as they were typed.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn a_builder_s_check_is_given_the_stand_in_and_an_escape_a_new_run() {
    let w = built("last-run-given");
    let shim = format!(
        "export PATH=\"{}/scripts/gates/last-run:$PATH\" KARO_LAST_RUN=toolu_1",
        w.tree.display()
    );
    for cmd in [CHECK, HAND, "timeout 170 make decide F=470 T=T06"] {
        assert_eq!(left(&w, cmd), format!("{shim}; {cmd}"));
    }
    let escaped = format!("{CHECK} # LAST_RUN_OK: a flaky test run again");
    let again = format!("{shim} KARO_LAST_RUN_AGAIN=1; {escaped}");
    assert_eq!(left(&w, &escaped), again);
}

// What a pipe hid of an answer from a kept output is said to the session, once.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn an_answer_from_a_kept_output_is_told_once() {
    let w = built("last-run-told");
    assert!(ask(&w, "PostToolUse", "a1", CHECK).is_empty());
    let line = "builder-checks\t2\t2026-01-02T03:04:05Z\t/x/last-run/k.log\ntorn\n";
    put(&own_git_dir(&w.tree).join("last-run/said-toolu_1"), line);
    let told = format!("{:?}", ask(&w, "PostToolUse", "a1", CHECK));
    assert!(told.contains("Notice") && told.contains("LAST_RUN_OK="));
    let run = "`make builder-checks` (exit 2, run 2026-01-02T03:04:05Z): /x/last-run/k.log";
    assert!(told.contains(run), "{told}");
    assert!(ask(&w, "PostToolUseFailure", "a1", CHECK).is_empty());
}

// A red is handed over after its call, first met or asked again, and each asking again is counted apart. Catches the rest of a red left
// for another call to fetch, and that other call not counted.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
#[test]
fn a_red_s_whole_output_comes_with_its_call() {
    let w = built("last-run-red");
    let logs = w.base.join("log");
    karo_text::env::set("GUARD_LOG_DIR", &logs);
    let kept = own_git_dir(&w.tree).join("last-run");
    let out = kept.join("k.log");
    put(&out, "the finding\nthe end\n");
    let red = format!(
        "builder-checks\t2\t2026-01-02T03:04:05Z\t{}\n",
        out.display()
    );
    let tell = |lines: &str| {
        put(&kept.join("said-toolu_1"), lines);
        ask(&w, "PostToolUse", "a1", &format!("{CHECK} | tail -1"))
    };
    let first = tell(&format!("red\t{red}"));
    let Answer::Notice(text) = &first[0] else {
        panic!("{first:?}")
    };
    assert!(text.ends_with(":\nthe finding\nthe end"), "{text}");
    assert_eq!(
        (first.len(), tell(&format!("{red}read\t{red}")).len()),
        (1, 2)
    );
    let mut rules: Vec<String> = std::fs::read_dir(&logs)
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .map(|t| serde_json::from_str::<Value>(&t).unwrap()["rule"].to_string())
        .collect();
    rules.sort();
    let given = "\"red-output-given\"";
    let expected = [
        "\"answered-from-last-run\"",
        given,
        given,
        "\"red-read-again\"",
    ];
    assert_eq!(rules, expected);
}

// The hand-in's release takes the tree from the registry, and its next ask must still be told how it ended; a check there is no more
// this builder's.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_that_freed_its_tree_is_given_the_stand_in_and_a_check_is_not() {
    let w = built("last-run-freed");
    let pool = json!({"trees": [{"tree": w.tree, "feature": "", "tasks": [], "since": ""}]});
    put(&w.clone.join(".git/builder-pool.json"), &pool.to_string());
    assert!(left(&w, HAND).contains("scripts/gates/last-run:$PATH"));
    assert!(ask(&w, "PreToolUse", "a1", CHECK).is_empty());
}

// Catches a builder's slow check in a project with none of our scripts run bare, and so killed with its call.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_with_no_stand_in_is_given_the_running_build_s() {
    let w = world("last-run-kept", &["T06"], "");
    karo_text::env::set("KARO_TOOLS_DIR", &w.base);
    assert!(ask(&w, "PreToolUse", "a1", CHECK).is_empty());
    put(&w.base.join("good/scripts/gates/last-run/make"), "");
    let kept = w.base.join("good/scripts/gates/last-run");
    let path = format!("export PATH=\"{}:$PATH\"", kept.display());
    assert!(left(&w, CHECK).starts_with(&path));
}

// The guard reads the script a call runs. Catches a slow check in a file, one with an operator right after its name
// or one the same call writes, that make runs bare.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_check_in_a_script_file_is_given_the_stand_in() {
    let w = built("last-run-script");
    let at = w.base.display();
    let script = format!("cd {}\ntimeout 170 {CHECK}\n", w.tree.display());
    put(&w.base.join("check.sh"), &script);
    put(&w.base.join("plain"), "make other\n");
    for cmd in [
        format!("bash {at}/check.sh"),
        format!("{at}/check.sh > {at}/log 2>&1"),
        format!("cat > {at}/new <<'E'\n{HAND}\nE\nbash {at}/new"),
        format!("if true; then . \"{at}/check.sh\"; fi"),
        format!("bash {at}/check.sh|tail -4"),
        format!("bash {at}/check.sh;date"),
    ] {
        let got = left(&w, &cmd);
        assert!(got.contains("scripts/gates/last-run:$PATH"), "{got}");
    }
    for cmd in [
        format!("bash {at}/plain"),
        format!("bash {at}/gone; cat {at}/check"),
        format!("bash -c 'echo {CHECK}'"),
    ] {
        assert!(ask(&w, "PreToolUse", "a1", &cmd).is_empty(), "{cmd}");
    }
}

// The guard follows a script to those it runs. Catches a slow check two scripts deep, one named from a directory the script went to, one
// behind a comment's apostrophe, and two scripts that run each other, which must end; and one a comment alone names, followed.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_check_in_a_script_that_another_script_runs_is_given_the_stand_in() {
    let w = built("last-run-nested");
    let at = w.base.display();
    put(&w.base.join("bc.sh"), &format!("{CHECK}\n"));
    put(&w.base.join("go.sh"), &format!("bash {at}/bc.sh\n"));
    put(
        &w.base.join("deep.sh"),
        &format!("if true; then {at}/go.sh; fi\n"),
    );
    put(&w.base.join("went.sh"), &format!("cd {at}\nbash bc.sh\n"));
    let quoted = format!("date # the tree's own check\n{CHECK}\n");
    put(&w.base.join("quoted.sh"), &quoted);
    for script in ["quoted", "went", "go", "deep"] {
        let got = left(&w, &format!("bash {at}/{script}.sh"));
        assert!(got.contains("scripts/gates/last-run:$PATH"), "{script}");
    }
    put(&w.base.join("one.sh"), &format!("bash {at}/two.sh\n"));
    put(
        &w.base.join("two.sh"),
        &format!("bash {at}/one.sh\nmake other\n"),
    );
    put(&w.base.join("said.sh"), "  # as bc.sh does\ndate\n");
    for script in ["one", "said"] {
        let cmd = format!("cd {at}; bash {at}/{script}.sh");
        assert!(ask(&w, "PreToolUse", "a1", &cmd).is_empty(), "{cmd}");
    }
}

// A shell's name or a `.` that is another command's argument runs nothing. Catches a log read as a script: `grep -c . <log>` held the
// guard for 238 s on 2026-12-28. The same words that open their command still have their file read.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_file_after_a_shell_s_name_is_read_only_where_the_shell_runs_it() {
    let w = built("last-run-argument");
    let log = w.base.join("log.jsonl");
    put(&log, &format!("{CHECK}\n"));
    let log = log.display();
    for word in [".", "bash", "sh", "source"] {
        let cmd = format!("cd /; grep -c {word} {log} | head -3");
        assert!(ask(&w, "PreToolUse", "a1", &cmd).is_empty(), "{cmd}");
        for before in ["", "cd /; ", "timeout 170 ", "echo `", "x=$("] {
            let got = left(&w, &format!("{before}{word} \"{log}\""));
            assert!(got.contains("scripts/gates/last-run:$PATH"), "{got}");
        }
    }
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
    let kept = own_git_dir(&w.tree).join("last-run");
    put(&kept.join("said-toolu_1"), "torn\n");
    assert!(ask(&w, "PostToolUse", "a1", CHECK).is_empty());
    // a tree from before the stand-in
    std::fs::remove_file(w.tree.join("scripts/gates/last-run/make")).unwrap();
    assert!(ask(&w, "PreToolUse", "a1", CHECK).is_empty());
}

mod decisions;
mod e2e;
