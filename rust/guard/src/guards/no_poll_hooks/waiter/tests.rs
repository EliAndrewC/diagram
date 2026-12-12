//! The conditional waiter backgrounded for you (477 T397): a foreground `make wait-for`, or `make owe` on a condition, through the
//! whole no-poll judge.
// GUARD_EDIT_OK: feature 477 T397 - adding an operation: the conditional waiter backgrounded, its tests

use std::path::PathBuf;

use serde_json::{json, Value};

use super::super::{judge, Ctx};
use super::WAITER;
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::shape::{strip_heredocs, strip_quotes};

fn run(cmd: &str, background: bool) -> Vec<Answer> {
    crate::shared::log::quiet();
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
        minute: || 0,
    })
}

#[test]
fn a_foreground_wait_is_backgrounded_and_told() {
    for cmd in [
        "make wait-for COND=\"on-develop:483 T38,T39\"",
        "cd /diagram/.worktrees/coordinator && make -s wait-for OWED=12",
        "make owe NOTE=\"brief 483 T38\" WHEN=\"landed:483 T38\"",
        "make owe NOTE=x WHEN='ref:develop 1f4f7bdfe5'",
        "make owe NOTE=x WHEN=batch:lane-423",
    ] {
        let a = run(cmd, false);
        let [Answer::Rewrite(ti), Answer::Notice(said)] = &a[..] else {
            panic!("{cmd}: {a:?}");
        };
        assert_eq!(ti["run_in_background"], Value::Bool(true), "{cmd}");
        assert_eq!(ti["command"], cmd, "{cmd}");
        assert_eq!(said, WAITER);
    }
    assert!(WAITER.contains("BACKGROUNDED") && WAITER.len() <= 200);
}

#[test]
fn a_backgrounded_wait_and_an_owe_on_no_condition_pass_untouched() {
    for (cmd, bg) in [
        ("make wait-for COND=\"on-develop:483 T38\"", true),
        ("make owe NOTE=x WHEN=\"landed:483 T38\"", true),
        ("make owe NOTE=x WHEN=2026-12-13", false),
        ("make owe NOTE=x WHEN=\"once 483 T38 lands\"", false),
        // a broken condition: make owe refuses it at once, so it blocks nothing
        ("make owe NOTE=x WHEN=\"landed:483\"", false),
        // a mention is no run
        ("echo make wait-for", false),
        ("make owed", false),
    ] {
        assert!(run(cmd, bg).is_empty(), "{cmd}");
    }
}
