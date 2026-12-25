// The conditional waiter's cases - a foreground `make wait-for` - through the whole no-poll judge.

use std::path::PathBuf;

use serde_json::json;

use super::super::{judge, Ctx};
use super::WAITER;
use l7r_base::session::Session;
use l7r_base::shape::{strip_heredocs, strip_quotes};
use l7r_hooks::protocol::{Answer, Event};

fn run(cmd: &str, background: bool) -> Vec<Answer> {
    l7r_base::log::quiet();
    let ti = json!({"command": cmd, "run_in_background": background});
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": ".", "tool_input": ti}),
    };
    let s = Session::from_input(&json!({}));
    judge(&Ctx {
        event: &e,
        session: &s,
        cmd: cmd.to_owned(),
        scan: strip_quotes(&strip_heredocs(cmd)),
        lib: PathBuf::from("/lib"),
        minute: super::super::local_minute,
    })
}

// Asserts NO_POLLING.waiter_backgrounded.
#[test]
fn a_foreground_wait_is_backgrounded_and_told() {
    for cmd in [
        "make wait-for COND=\"on-develop:483 T38,T39\"",
        "cd /diagram/.worktrees/coordinator && make -s wait-for OWED=12",
    ] {
        let ti = json!({"command": cmd, "run_in_background": true});
        let told = vec![Answer::Rewrite(ti), Answer::Notice(WAITER.to_owned())];
        assert_eq!(run(cmd, false), told, "{cmd}");
    }
    assert!(WAITER.contains("backgrounded") && WAITER.len() <= 200);
}

// Asserts NO_POLLING.waiter_backgrounded.
#[test]
fn a_backgrounded_wait_and_an_owe_pass_untouched() {
    for (cmd, bg) in [
        ("make wait-for COND=\"on-develop:483 T38\"", true),
        // an owed item is recorded and waited on by the watchdog, so its command returns at once
        ("make owe NOTE=x WHEN=\"landed:483 T38\"", false),
        ("make owe NOTE=x WHEN=2026-12-13", false),
        ("make owe NOTE=x WHEN=\"once 483 T38 lands\"", false),
        // a mention is no run
        ("echo make wait-for", false),
        ("make owed", false),
    ] {
        assert!(run(cmd, bg).is_empty(), "{cmd}");
    }
}
