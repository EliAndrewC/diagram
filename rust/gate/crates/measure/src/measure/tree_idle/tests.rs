//! `make tree-idle` over a small session transcript and two event logs (472 T16), each figure worked by hand below.
//!
//! The window 10:00Z to 11:00Z on 2026-12-01, the session `sess1`.
//! - a111 on b1 (its brief's `TREE=`), 10:10 to 10:30; a555 on b1 again starts 11:30, past the window, and is skipped.
//! - a222 on diagram-backlog-t269 (an older dispatch naming its clone), 09:50 to 10:20, clipped to the window's start.
//! - a444 on b2 (`TREE=`), from 10:05 with no stop logged after its start (one at 10:00, before it): it ends at its last logged
//!   event, a tool call `by` it at 10:40.
//! - a666 on b2, 09:00 to 09:30, ends before the window and is skipped; a333 is no builder (its prompt names no tree).
//! - The session: a prompt at 09:00, its turn ended at 10:45, a prompt at 10:50; another session's stop at 10:35 is not its.
//! - Two `make land` runs 10:32-10:34 and 10:35-10:36, 60 s apart, are one landing run 10:32-10:36 (4 min); one before the window
//!   and one past it are not counted.
//!
//! Busy: b1 20 of 60, b2 35, t269 20. Idle, each 10 s classed (a landing running, else the session stopped, else its turn):
//! b1 10:00-10:10 turn 10; b1 10:30-11:00 landing 4, stopped 5, turn 21; b2 10:00-10:05 turn 5; b2 10:40-11:00 stopped 5,
//! turn 15; t269 10:20-11:00 landing 4, stopped 5, turn 31. Totals: turn 82, landing 8, stopped 15, total 105.
//!
//! HELD with `--warm b1,b2` (each warm tree's idle 10 s by how many of all trees were busy): b1 10:00-10:05 one busy (t269),
//! 10:05-10:10 two (b2, t269), 10:30-10:40 one (b2), 10:40-11:00 none; b2 10:00-10:05 one (t269), 10:40-11:00 none. So 0 busy:
//! stopped 10, turn 30; 1 busy: turn 20; 2 busy: turn 5. A tree outside the warm ones (t269) busy beside 15, none 50. With every
//! tree warm, t269 idle 10:20-10:30 too beside two busy (b1, b2), 10:30-10:40 beside one, 10:40-11:00 beside none: 0 busy stopped
//! 15, turn 45; 1 busy: turn 30; 2 busy: turn 15.

use super::cli;

const SESSION: &str = r#"{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u1","input":{"prompt":"BUILDER-BRIEF 472 T1 KIND=fix JOBS=1 TREE=/d/.worktrees/b1\nwork"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u1","content":[{"type":"text","text":"started agentId: a111111111111 (in the background)"}]}]}}
{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u2","input":{"prompt":"work in /diagram/.clones/diagram-backlog-t269 now"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u2","content":"agentId: a222222222222"}]}}
{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u3","input":{"prompt":"read a page"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u3","content":"agentId: a333333333333"}]}}
{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u4","input":{"prompt":"BUILDER-BRIEF 472 T2 KIND=fix JOBS=1 TREE=/d/.worktrees/b2\n"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u4","content":"agentId: a444444444444"}]}}
{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u5","input":{"prompt":"BUILDER-BRIEF 472 T3 KIND=fix JOBS=1 TREE=/d/.worktrees/b1\n"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u5","content":"agentId: a555555555555"}]}}
{"message":{"content":[{"type":"tool_use","name":"Agent","id":"u6","input":{"prompt":"BUILDER-BRIEF 472 T4 KIND=fix JOBS=1 TREE=/d/.worktrees/b2\n"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u6","content":"agentId: a666666666666"}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"u1","content":"no agentId: named"},{"type":"text","text":"agentId"}]}}
{"message":{"content":"an agentId: in no list"}}
{"message":"Agent" not json
{"message":"a plain line, never parsed"}
"#;

const LOG_A: &str = r#"{"t":"2026-12-01T09:00:00.000Z","sid":"sess1","ev":"UserPromptSubmit"}
{"t":"2026-12-01T10:10:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a111111111111"}
{"t":"2026-12-01T10:30:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a111111111111"}
{"t":"2026-12-01T09:50:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a222222222222"}
{"t":"2026-12-01T10:20:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a222222222222"}
{"t":"2026-12-01T10:00:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a333333333333"}
{"t":"2026-12-01T10:50:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a333333333333"}
{"t":"2026-12-01T10:45:00.000Z","sid":"sess1","ev":"Stop"}
{"t":"2026-12-01T10:35:00.000Z","sid":"other","ev":"Stop"}
{"ev":"Phase","make":"land","t0":"2026-12-01T10:32:00.000Z","t1":"2026-12-01T10:34:00.000Z"}
{"sid":"sess1","ev":"Stop"}
{"t":"2026-12-01T10:00:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a444444444444"}
not json
{"aid": not json
"#;

const LOG_B: &str = r#"{"t":"2026-12-01T10:05:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a444444444444"}
{"t":"2026-12-01T10:40:00.000Z","sid":"sess1","ev":"PreToolUse","by":"a444444444444"}
{"t":"2026-12-01T11:30:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a555555555555"}
{"t":"2026-12-01T11:40:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a555555555555"}
{"t":"2026-12-01T09:00:00.000Z","sid":"sess1","ev":"SubagentStart","aid":"a666666666666"}
{"t":"2026-12-01T09:30:00.000Z","sid":"sess1","ev":"SubagentStop","aid":"a666666666666"}
{"t":"2026-12-01T10:50:00.000Z","sid":"sess1","ev":"UserPromptSubmit"}
{"ev":"Phase","make":"land","t0":"2026-12-01T10:35:00.000Z","t1":"2026-12-01T10:36:00.000Z"}
{"ev":"Phase","make":"done","t0":"2026-12-01T10:00:00.000Z","t1":"2026-12-01T10:59:00.000Z"}
{"ev":"Phase","make":"land","t0":"2026-12-01T11:10:00.000Z","t1":"2026-12-01T11:20:00.000Z"}
{"ev":"Phase","make":"land","t0":"2026-12-01T09:10:00.000Z","t1":"2026-12-01T09:20:00.000Z"}
{"t":"2026-12-01T10:41:00.000Z","ev":"PreToolUse","tool":"Bash"}
"#;

struct Fixture {
    dir: l7r_shared::tempdir::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let dir = l7r_shared::tempdir::TempDir::new("tree-idle");
        let events = dir.path().join("l7r-events");
        std::fs::create_dir_all(events.join("samples")).unwrap();
        std::fs::write(events.join("461-a.jsonl"), LOG_A).unwrap();
        std::fs::write(events.join("472-b.jsonl"), LOG_B).unwrap();
        // not an event log: neither read
        std::fs::write(events.join("notes.txt"), LOG_B).unwrap();
        std::fs::write(events.join("samples/mem-samples.jsonl"), LOG_B).unwrap();
        std::fs::write(dir.path().join("sess1.jsonl"), SESSION).unwrap();
        Self { dir }
    }

    fn ask(&self, extra: &[&str]) -> crate::Reply {
        let common = self.dir.path().display().to_string();
        let transcript = self.dir.path().join("sess1.jsonl").display().to_string();
        let mut args: Vec<String> = [
            "--transcript",
            &transcript,
            "--common",
            &common,
            "--from",
            "2026-12-01T10:00:00Z",
            "--to",
            "2026-12-01T11:00:00Z",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        args.extend(extra.iter().map(|s| (*s).to_owned()));
        cli(&args)
    }
}

#[test]
fn each_tree_is_busy_from_its_builders_start_to_their_stop_and_its_idle_is_classed() {
    let said = Fixture::new().ask(&[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        "tree-idle 2026-12-01T10:00:00Z to 2026-12-01T11:00:00Z: builders mapped to a tree 5\n\
         b1 busy 20 min of 60\n\
         b2 busy 35 min of 60\n\
         diagram-backlog-t269 busy 20 min of 60\n\
         gaps of 3 min or more:\n\
         \x20 10:00 b1 idle 10.0: session in its own turn 10.0\n\
         \x20 10:00 b2 idle 5.0: session in its own turn 5.0\n\
         \x20 10:20 diagram-backlog-t269 idle 40.0: session in its own turn 31.0, a landing running 4.0, session stopped, its turn ended 5.0\n\
         \x20 10:30 b1 idle 30.0: session in its own turn 21.0, a landing running 4.0, session stopped, its turn ended 5.0\n\
         \x20 10:40 b2 idle 20.0: session in its own turn 15.0, session stopped, its turn ended 5.0\n\
         tree-idle minutes by what the session was doing: session in its own turn 82, a landing running 8, session stopped, its turn ended 15; total 105\n\
         landing runs: 4 min, 1 runs\n\
         held (each warm tree's idle minutes by how many trees were busy then):\n\
         \x20 0 busy: session in its own turn 45.0, session stopped, its turn ended 15.0\n\
         \x20 1 busy: session in its own turn 30.0\n\
         \x20 2 busy: session in its own turn 15.0\n"
    );
}

#[test]
fn the_warm_trees_and_the_shortest_gap_are_asked() {
    let said = Fixture::new().ask(&["--warm", "b1,b2", "--min-gap", "6"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = said.stdout;
    let gaps = out.contains("gaps of 6 min or more:\n  10:00 b1 idle 10.0");
    assert!(gaps, "{out}");
    assert!(!out.contains("10:00 b2"), "{out}");
    let held = out.ends_with(
        "held (each warm tree's idle minutes by how many trees were busy then):\n\
             \x20 0 busy: session in its own turn 30.0, session stopped, its turn ended 10.0\n\
             \x20 1 busy: session in its own turn 20.0\n\
             \x20 2 busy: session in its own turn 5.0\n\
             \x20 a tree outside the warm ones busy 15.0, none 50.0\n",
    );
    assert!(held, "{out}");
}

#[test]
fn a_bad_ask_is_refused_with_its_usage() {
    let fx = Fixture::new();
    for extra in [
        &["--from", "2026-12-01T12:00:00Z"][..],
        &["--min-gap", "x"][..],
        &["--bogus"][..],
    ] {
        let said = fx.ask(extra);
        assert_eq!(said.code, 2, "{extra:?}");
        assert!(
            said.stderr.starts_with("usage: l7r-gate measure tree-idle"),
            "{}",
            said.stderr
        );
    }
    let none = cli(&[
        "--from".to_owned(),
        "2026-12-01T10:00:00Z".to_owned(),
        "--to".to_owned(),
        "2026-12-01T11:00:00Z".to_owned(),
    ]);
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("--transcript"), "{}", none.stderr);
    let missing = cli(&[
        "--transcript".to_owned(),
        "/nonexistent/x.jsonl".to_owned(),
        "--events".to_owned(),
        fx.dir.path().join("l7r-events").display().to_string(),
        "--from".to_owned(),
        "2026-12-01T10:00:00Z".to_owned(),
        "--to".to_owned(),
        "2026-12-01T11:00:00Z".to_owned(),
    ]);
    assert_eq!(missing.code, 2);
    assert!(
        missing.stderr.contains("/nonexistent/x.jsonl"),
        "{}",
        missing.stderr
    );
    let empty = l7r_shared::tempdir::TempDir::new("tree-idle-empty");
    let no_logs = cli(&[
        "--transcript".to_owned(),
        fx.dir.path().join("sess1.jsonl").display().to_string(),
        "--events".to_owned(),
        empty.path().display().to_string(),
        "--from".to_owned(),
        "2026-12-01T10:00:00Z".to_owned(),
        "--to".to_owned(),
        "2026-12-01T11:00:00Z".to_owned(),
    ]);
    assert_eq!(no_logs.code, 2);
    assert!(
        no_logs.stderr.contains("no event logs"),
        "{}",
        no_logs.stderr
    );
}

#[test]
fn the_subcommand_is_routed() {
    let root = std::path::Path::new("/nonexistent");
    let said = crate::measure::cli(&["tree-idle".to_owned()], root);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.starts_with("usage: l7r-gate measure tree-idle"),
        "{}",
        said.stderr
    );
}
