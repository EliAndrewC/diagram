// The guards on Claude Code's tool calls: one process for a hook event, every guard's check in it, their answers merged by the hook
// protocol (`F449/contracts/guard-protocol.md`). `guards.rs` names the crate that holds each guard; a project's
// own guards are a program of its own, which `listed-hooks` asks.

pub mod guards;
// The hook protocol and what every guard reads live in the eleven crates under `shared/` (`karo_base`, `karo_check_rounds`,
// `karo_event_log`, `karo_hooks`, `karo_lane`, `karo_lane_facts`, `karo_paths`, `karo_queue`, `karo_records`, `karo_set_down`,
// `karo_tree_walk`), so that the gate's crates can build on them and not on this crate. A guard names the piece it reads; the protocol
// alone is re-exported here.
pub use karo_hooks::protocol;
pub mod suite_tools;
// PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out
// The shipped guard's Stop held to the one-second budget. It is a time bar, which a loaded machine lengthens, so it is ignored in the
// plain run and, since an ignored test's lines count as unrun, left out of the coverage build; it is run by hand with
// `-- --include-ignored stop_budget`.
#[cfg(all(test, not(coverage)))]
mod stop_budget;
// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

// what one tool call builds of the guards' patterns, counted
#[cfg(test)]
mod call_cost;

use protocol::{run, Answer, Event, Guard, Reply};

// The guards, in their fixed order.
#[must_use]
pub fn guards() -> Vec<Guard> {
    vec![
        guards::gate_hooks::GUARD,
        guards::measure_hooks::GUARD,
        guards::no_poll_hooks::GUARD,
        guards::main_tree_hooks::GUARD,
        guards::event_log_hooks::GUARD,
        guards::context_cap_hooks::GUARD,
        guards::clone_sync_hooks::GUARD,
        guards::idle_tests_hooks::GUARD,
        guards::agent_stall_hooks::GUARD,
        guards::stall_watchdog_hooks::GUARD,
        guards::scratch_sweep_hooks::GUARD,
        guards::finished_run_hooks::GUARD,
        guards::gm_tree_hooks::GUARD,
        guards::batching_hooks::GUARD,
        guards::no_branch_hooks::GUARD,
        guards::discard_hooks::GUARD,
        guards::builder_pool_hooks::GUARD,
        guards::conflict_marker_hooks::GUARD,
        guards::gate_write_hooks::GUARD,
        guards::feature_approval_hooks::GUARD,
        guards::ledger_hooks::GUARD,
        guards::readme_hooks::GUARD,
        guards::set_down_hooks::GUARD,
        guards::repo_safety_hooks::GUARD,
        guards::agent_model_hooks::GUARD,
        guards::builder_brief_hooks::GUARD,
        guards::wakeup_hooks::GUARD,
        guards::agent_prefix_hooks::GUARD,
        guards::workflow_hooks::GUARD,
        guards::source_block_hooks::GUARD,
        guards::house_style_hooks::GUARD,
        guards::escalation_hooks::GUARD,
        guards::review_round_hooks::GUARD,
        guards::make_only_hooks::GUARD,
        guards::guard_file_hooks::GUARD,
        // the project's own guards, after every guard that refuses what may not be done at all and before those that log or rewrite last
        guards::listed_hooks::GUARD,
        guards::checks_hooks::GUARD,
        guards::builder_stop_hooks::GUARD,
        guards::static_runs_hooks::GUARD,
        guards::pool_idle_hooks::GUARD,
        guards::coordinator_hooks::GUARD,
        guards::spec_commit_hooks::GUARD,
        guards::builder_confine_hooks::GUARD,
        guards::last_run_hooks::GUARD,
        guards::builder_memory_hooks::GUARD,
        guards::wake_calls_hooks::GUARD,
        // after every guard that reads a commit message, since it rewrites one: a new guard goes before it
        guards::shell_check_hooks::GUARD,
        // last, so that every other guard reads a filing's own command and not the quiet job it is run as
        guards::foreground_hooks::GUARD,
    ]
}

// Whether a call's stdin holds a hook's input, by its first word. A command's is its caller's own, never read: a make run in the
// background holds one that never ends, and the read would hang (527 T36).
#[must_use]
pub fn reads_input(first: Option<&str>) -> bool {
    !matches!(
        first,
        None | Some(
            "--version"
                | "--self-check"
                | "--idle-tests"
                | "--builder-status"
                | "--agent-stall"
                | "--escalation"
                | "--review-round"
                | "--stall-watchdog"
                | "--scratch-sweep"
                | "--finished-run"
                | "permit"
                | "dropped"
                | "deps"
                | "trace"
                | "bench"
                | "messages"
        )
    )
}

// The command line: `<event>` decides the hook input on `stdin` with every guard; `--only <guard> <event>` with that one guard, its
// suite's entry point; `--self-check` runs every guard on a fixed input, which a build must pass to be kept as the last good one;
// `--version`. The other forms are a guard's own command or the suites' tooling. An input that is not JSON runs no guard and lets the
// call go on.
#[must_use]
pub fn cli(args: &[String], stdin: &str, all: &[Guard]) -> Reply {
    let say = |stderr: String, code: i32| Reply {
        stdout: String::new(),
        stderr,
        code,
    };
    match args.first().map(String::as_str) {
        Some("--version") => Reply {
            stdout: format!("karo-guard {}", version()),
            stderr: String::new(),
            code: 0,
        },
        Some("--self-check") => {
            for name in [
                "PreToolUse",
                "PostToolUse",
                "UserPromptSubmit",
                "Stop",
                "SubagentStop",
                "SubagentStart",
                "PostToolUseFailure",
            ] {
                let mut e = Event {
                    name: name.to_owned(),
                    input: serde_json::json!({"tool_name": "Bash", "tool_input": {"command": "true"}}),
                };
                let _ = run(&mut e, all);
            }
            Reply {
                stdout: format!("karo-guard self-check: {} guard(s) answered", all.len()),
                stderr: String::new(),
                code: 0,
            }
        }
        Some("--only") => {
            let (Some(name), Some(event)) = (args.get(1), args.get(2)) else {
                return say("karo-guard: --only <guard> <event>".to_owned(), 1);
            };
            let named = |name: &str| -> Vec<Guard> {
                let one = all.iter().filter(|g| g.name == name);
                one.map(|g| Guard { matcher: "*", ..*g }).collect()
            };
            let mut one = named(name);
            // one that is not built in here is a listed program's, which is told which of its guards to ask
            let mut input = None;
            if one.is_empty() {
                one = named(guards::listed_hooks::GUARD.name);
                input = serde_json::from_str::<serde_json::Value>(stdin).ok();
            }
            if let Some(input) = input.as_mut().and_then(serde_json::Value::as_object_mut) {
                input.insert(protocol::ONLY.to_owned(), name.as_str().into());
            }
            if one.is_empty() {
                return say(format!("karo-guard: no guard named {name}"), 1);
            }
            // an event no guard of this binary takes is an unknown mode, an error and not a pass; "" is the payload's own
            if !event.is_empty() && !all.iter().any(|g| g.events.contains(&event.as_str())) {
                return say(format!("karo-guard: unknown event {event}"), 1);
            }
            let input = input.map_or_else(|| stdin.to_owned(), |i| i.to_string());
            decide(event, &input, &one)
        }
        // the detached timer and the printed stagger: the guard's two entries that are not a hook event
        Some("--idle-tests") => guards::idle_tests_hooks::cli(&args[1..]),
        // the Stop's background idle check: exit 2 wakes an idle session with the block on stderr, anything else is silent
        Some("--idle-check") => {
            let input = serde_json::from_str(stdin).unwrap_or_default();
            // its block is kept in a suite's corpus under the guard it speaks for, as a hook's answer is
            let lapsed = std::cell::Cell::new(false);
            // the message to the GM is read first, within the check's wait (`escalation_hooks/lapse.rs`)
            let lapse = |stop: &serde_json::Value| {
                let said = guards::escalation_hooks::lapse::unmended(stop)?;
                lapsed.set(true);
                Some(said)
            };
            let procs = guards::finished_run_hooks::idle_procs();
            guards::set_down_hooks::idle_check_after(&input, &procs, &lapse).map_or_else(
                || say(String::new(), 0),
                |t| {
                    // a lapse is told, with no call or turn refused
                    if lapsed.get() {
                        protocol::keep_said(guards::escalation_hooks::GUARD.name, "Stop", &Answer::Notice(t.clone()));
                    } else {
                        protocol::keep_said(guards::set_down_hooks::GUARD.name, "Stop", &Answer::Refuse(t.clone()));
                    }
                    say(t, 2)
                },
            )
        }
        // the coordinator's watchdog, run at session start and again at each Stop by `asyncRewake` hook entries, whose exit 2 wakes the
        // session
        Some("--watchdog-start") => guards::pool_idle_hooks::autostart::cli(stdin),
        // its guard, which wakes the session where no watchdog runs, by the same entries
        Some("--watchdog-guard") => guards::pool_idle_hooks::watchdog_guard::cli(stdin),
        // the status probe: each builder of an open task working or stalled, by the idle check's own reading
        Some("--builder-status") => {
            let transcript = std::path::Path::new(args.get(1).map_or("", String::as_str));
            let input = serde_json::json!({
                "transcript_path": transcript,
                "session_id": transcript.file_stem().unwrap_or_default().to_string_lossy(),
                "cwd": std::env::current_dir().unwrap_or_default(),
            });
            Reply {
                stdout: guards::set_down_hooks::status(&input, &guards::finished_run_hooks::idle_procs()) + "\n",
                stderr: String::new(),
                code: 0,
            }
        }
        Some("--agent-stall") => guards::agent_stall_hooks::cli(&args[1..]),
        Some("--escalation") => guards::escalation_hooks::cli(&args[1..]),
        Some("--review-round") => guards::review_round_hooks::cli(&args[1..]),
        Some("--stall-watchdog") => guards::stall_watchdog_hooks::cli(&args[1..]),
        Some("--scratch-sweep") => guards::scratch_sweep_hooks::cli(&args[1..]),
        Some("--finished-run") => guards::finished_run_hooks::cli(&args[1..]),
        // the suites' own tooling, `messages` below included, and the guards' own commands
        Some("permit") => guards::guard_file_hooks::cli(&args[1..]),
        Some("dropped") => guards::listed_hooks::dropped(&args[1..]),
        Some("deps") => suite_tools::deps::cli(&args[1..]),
        Some("trace") => suite_tools::trace::cli(&args[1..]),
        Some("bench") => suite_tools::bench::cli(&args[1..]),
        // every guard message the suites render, held to its budget and its review
        Some("messages") => suite_tools::messages::cli(&args[1..]),
        Some(event) => decide(event, stdin, all),
        None => say(
            "karo-guard: <event> | --only <guard> <event> | --idle-tests <mode> | --watchdog-start | --watchdog-guard | --agent-stall <mode> | --stall-watchdog <mode> | --scratch-sweep <mode> | --finished-run <mode> | --self-check | --version".to_owned(),
            1,
        ),
    }
}

fn decide(event: &str, stdin: &str, guards: &[Guard]) -> Reply {
    match serde_json::from_str::<serde_json::Value>(stdin) {
        Ok(input) => {
            // no event named: the payload's own (`hook_event_name`), as a hook called with no mode reads it
            let name = if event.is_empty() {
                input
                    .get("hook_event_name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_owned()
            } else {
                event.to_owned()
            };
            run(&mut Event { name, input }, guards)
        }
        // An input that is not JSON is nothing to judge: no guard runs and the call goes on. A guard run on a guessed empty input
        // would act on it, as the event log would write a line for a call nobody can name.
        // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.not_json_passes
        Err(_) => Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        },
    }
}

// The guard binary's version, which `karo-guard --version` prints.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::protocol::{Answer, Event, Guard};
    use super::{cli, guards};

    fn refuse(_: &Event, _: &karo_os::session::Session) -> Vec<Answer> {
        vec![Answer::Refuse("refused".to_owned())]
    }

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_owned()).collect()
    }

    // A command, or a call of no word, never reads its caller's stdin, which may never end; an entry that takes a hook's input does.
    #[test]
    fn only_a_hook_s_input_is_read() {
        for command in [
            None,
            Some("messages"),
            Some("deps"),
            Some("dropped"),
            Some("--builder-status"),
            Some("--version"),
        ] {
            assert!(!super::reads_input(command), "{command:?}");
        }
        for hook in [
            "PreToolUse",
            "Stop",
            "--only",
            "--idle-check",
            "--watchdog-start",
            "--watchdog-guard",
        ] {
            assert!(super::reads_input(Some(hook)), "{hook}");
        }
    }

    // The idle check's block reaches the command line as exit 2 and its words on stderr, which is how an `asyncRewake` hook wakes the
    // session.
    #[test]
    fn the_idle_check_s_block_is_exit_2() {
        let g: [Guard; 0] = [];
        let d = karo_os::tempdir::TempDir::new("cli-idle-check");
        let c = d.join("c");
        std::fs::create_dir_all(c.join("specs/open/features/385-x")).unwrap();
        assert!(karo_os::testkit::git::run(&c.to_string_lossy(), &["init", "-q"]).ok());
        karo_os::testkit::tasks::put(
            &c.join("specs/open/features/385-x"),
            "- [ ] T02 the next thing\n",
        );
        std::fs::write(
            c.join("specs/open/features/385-x/spec.md"),
            "# F\n\n**Status**: Draft\n",
        )
        .unwrap();
        let start = r#"{"feature": "385-x", "task": "T02", "utc": "2026-10-18T23:00:00Z"}"#;
        std::fs::write(c.join(".git/task-starts.jsonl"), format!("{start}\n")).unwrap();
        std::fs::write(d.join("tr.jsonl"), "").unwrap();
        karo_text::env::set("SET_DOWN_ROOT", &c);
        karo_text::env::set("KARO_IDLE_CHECK_SECS", "0");
        // the idle check runs `writer-alive.sh` on each stale waiter it finds in the real process table: here a stand-in, since the main
        // checkout's script can start a detached build of a stale guard that outlives the run
        let lib = d.join("tree/scripts/hooks/lib");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join("writer-alive.sh"), "exit 0\n").unwrap();
        karo_text::env::set("KARO_GUARD_TREE", d.join("tree"));
        let idle = serde_json::json!({"transcript_path": d.join("tr.jsonl"), "background_tasks": [], "session_id": "tr"});
        // its block is kept in a suite's corpus under set-down-hooks, as a hook's answer is
        karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("m"));
        let said = cli(&args(&["--idle-check"]), &idle.to_string(), &g);
        karo_text::env::unset("KARO_MESSAGE_CORPUS");
        let kept = std::fs::read_to_string(d.join("m/messages.jsonl")).unwrap_or_default();
        let line = serde_json::json!({"guard": "set-down-hooks", "event": "Stop", "kind": "refuse", "text": said.stderr});
        assert_eq!(kept, format!("{line}\n"));
        // the status probe reads the list that Stop kept
        let status = cli(
            &args(&["--builder-status", &d.join("tr.jsonl").to_string_lossy()]),
            "",
            &g,
        );
        assert!(
            status
                .stdout
                .contains("No builder of an open task reads as running."),
            "{}",
            status.stdout
        );
        karo_text::env::unset("KARO_IDLE_CHECK_SECS");
        karo_text::env::unset("SET_DOWN_ROOT");
        karo_text::env::unset("KARO_GUARD_TREE");
        assert_eq!(said.code, 2, "{}", said.stderr);
    }

    // A lapse admitted to the GM is said by the same entry, before the idle check's wait, and kept under escalation-hooks.
    #[test]
    fn the_idle_check_says_a_lapse_first() {
        let d = karo_os::tempdir::TempDir::new("cli-lapse");
        std::fs::create_dir_all(d.join(".git")).unwrap();
        let gm = serde_json::json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": "How is it going?"}});
        std::fs::write(d.join("tr.jsonl"), format!("{gm}\n")).unwrap();
        karo_os::testkit::program("claude", |_, args| {
            let first = args.last().is_some_and(|s| s.contains("\"problems\""));
            let answer = if first {
                r#"{"problems":[{"sentence":"That was too slow on my part.","answer":"none"}]}"#
            } else {
                r#"{"fault":"slow","whose":"session","dealt":"none","verdict":"HOLD"}"#
            };
            karo_os::testkit::says(0, &serde_json::json!({ "result": answer }).to_string())
        });
        let stop = serde_json::json!({"transcript_path": d.join("tr.jsonl"), "session_id": "s1", "cwd": d.path(), "last_assistant_message": "It waited 20 minutes. That was too slow on my part."});
        karo_text::env::set("SET_DOWN_ROOT", d.path());
        karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("m"));
        let said = cli(&args(&["--idle-check"]), &stop.to_string(), &[]);
        karo_text::env::unset("KARO_MESSAGE_CORPUS");
        karo_text::env::unset("SET_DOWN_ROOT");
        assert_eq!(said.code, 2, "{}", said.stderr);
        assert!(said.stderr.contains("  That was too slow on my part.\n"));
        let kept = std::fs::read_to_string(d.join("m/messages.jsonl")).unwrap_or_default();
        assert!(kept.contains(r#""guard":"escalation-hooks""#), "{kept}");
    }

    // The watchdog's start and its guard are asked by name and run for no session but the coordinator's: an input of none, exit 0.
    #[test]
    fn the_watchdog_s_two_entries_answer_an_input_of_no_session_with_nothing() {
        for entry in ["--watchdog-start", "--watchdog-guard"] {
            let said = cli(&args(&[entry]), "{}", &[]);
            let got = (said.code, said.stdout.as_str(), said.stderr.as_str());
            assert_eq!(got, (0, "", ""), "{entry}");
        }
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
    // Every guard has its suite: `make hooks-test` finds a guard by its link in `tests/hooks/`, so a guard with no link runs no suite
    // and is not named as one without a test.
    #[test]
    fn every_guard_has_its_link_and_its_suite() {
        let hooks = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/hooks"));
        let here = |f: String| hooks.join(f).is_file();
        let suite = |n: &str| here(format!("test-{n}.sh")) || here(format!("test-{n}.1.sh"));
        let all = guards();
        let bare = all.iter().map(|g| g.name);
        let bare = bare.filter(|n| !here(format!("{n}.sh")) || !suite(n));
        // the fix: ln -s guard-shim.sh tests/hooks/<guard>.sh, and its suite tests/hooks/test-<guard>.sh
        assert_eq!(bare.collect::<Vec<_>>(), Vec::<&str>::new());
    }

    // The wakeup guard every project shares (`~/.claude/hooks/wakeup-guard.py`) steps aside where this marker stands. Without it that
    // guard reads the whole transcript again at each turn end; left behind after ours is gone, it would leave no guard at all.
    // Asserts STOP_HOOKS_TIME_BUDGET.stop_under_a_second.
    #[test]
    fn the_wakeup_guard_and_its_marker_stand_together() {
        let marker = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../.claude/own-wakeup-guard"
        );
        let ours = guards().iter().any(|g| g.name == "wakeup-hooks");
        assert_eq!(std::path::Path::new(marker).is_file(), ours);
    }

    // Every guard has its row in the suite that drives each with a real payload and reads the entry it logs, so that a guard which acts
    // and logs nothing is seen: a guard with none is red here, before the landing runs the suite.
    #[test]
    fn every_guard_has_its_row_in_the_firing_log_suite() {
        // the guards that log no firing: the event log's refuses, rewrites and reminds of nothing, and the idle tests keep a record of
        // their own
        let exempt = ["event-log-hooks", "idle-tests-hooks"];
        let hooks = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/hooks"));
        let suite = std::fs::read_to_string(hooks.join("test-guard-log.sh")).unwrap();
        let rows = suite.lines().filter_map(|l| l.strip_prefix("fires "));
        let rows: Vec<&str> = rows.filter_map(|l| l.split(' ').next()).collect();
        let all = guards();
        // the fix: a line of its own there, `fires <guard> <event> <rule> <mode> <payload>`
        let bare = all.iter().map(|g| g.name).filter(|n| !rows.contains(n));
        assert_eq!(bare.collect::<Vec<_>>(), exempt);
    }

    // The guards' fixed order, by name: kept outside the test below, which would be longer than its line limit with it.
    const ORDER: &[&str] = &[
        "gate-hooks",
        "measure-hooks",
        "no-poll-hooks",
        "main-tree-hooks",
        "event-log-hooks",
        "context-cap-hooks",
        "clone-sync-hooks",
        "idle-tests-hooks",
        "agent-stall-hooks",
        "stall-watchdog-hooks",
        "scratch-sweep-hooks",
        "finished-run-hooks",
        "gm-tree-hooks",
        "batching-hooks",
        "no-branch-hooks",
        "discard-hooks",
        "builder-pool-hooks",
        "conflict-marker-hooks",
        "gate-write-hooks",
        "feature-approval-hooks",
        "ledger-hooks",
        "readme-hooks",
        "set-down-hooks",
        "repo-safety-hooks",
        "agent-model-hooks",
        "builder-brief-hooks",
        "wakeup-hooks",
        "agent-prefix-hooks",
        "workflow-hooks",
        "source-block-hooks",
        "house-style-hooks",
        "escalation-hooks",
        "review-round-hooks",
        "make-only-hooks",
        "guard-file-hooks",
        "listed-hooks",
        "checks-hooks",
        "builder-stop-hooks",
        "static-runs-hooks",
        "pool-idle-hooks",
        "coordinator-hooks",
        "spec-commit-hooks",
        "builder-confine-hooks",
        "last-run-hooks",
        "builder-memory-hooks",
        "wake-calls-hooks",
        "shell-check-hooks",
        "foreground-hooks",
    ];

    #[test]
    fn the_command_line_answers_each_form() {
        // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.not_json_passes.
        let g = [Guard {
            name: "x-hooks",
            events: &["PreToolUse"],
            matcher: "*",
            decide: refuse,
        }];
        let input = r#"{"tool_name": "Bash", "tool_input": {"command": "ls"}}"#;
        assert_eq!(
            cli(&args(&["--version"]), "", &g).stdout,
            "karo-guard 0.1.0"
        );
        assert_eq!(cli(&args(&["messages"]), "", &g).code, 64);
        // the idle check: a sub-agent's stop is silent at once
        assert_eq!(
            cli(&args(&["--idle-check"]), r#"{"agent_id": "a1"}"#, &g).code,
            0
        );
        assert!(cli(&args(&["--self-check"]), "", &g)
            .stdout
            .contains("1 guard(s) answered"));
        assert_eq!(cli(&args(&["PreToolUse"]), input, &g).code, 2);
        assert_eq!(
            cli(&args(&["--only", "x-hooks", "PreToolUse"]), input, &g).stderr,
            "refused"
        );
        assert_eq!(
            cli(&args(&["--only", "y-hooks", "PreToolUse"]), input, &g).code,
            1
        );
        assert_eq!(cli(&args(&["--only", "x-hooks"]), input, &g).code, 1);
        assert_eq!(
            cli(&args(&["--only", "x-hooks", "bogus"]), input, &g).code,
            1
        );
        assert_eq!(
            cli(&args(&["--only", "x-hooks", "PreToolUse"]), "not json", &g).code,
            0
        );
        assert_eq!(cli(&args(&[]), input, &g).code, 1);
        assert_eq!(
            cli(
                &args(&["--only", "x-hooks", ""]),
                r#"{"hook_event_name": "PreToolUse"}"#,
                &g
            )
            .code,
            2
        );
        // one that is not built in is asked of the guard that starts the project's programs
        let listed = [Guard {
            name: "listed-hooks",
            decide: |e, _| vec![Answer::Refuse(e.input["only_guard"].to_string())],
            ..g[0]
        }];
        let of = args(&["--only", "y-hooks", "PreToolUse"]);
        assert_eq!(cli(&of, input, &listed).stderr, "\"y-hooks\"");
        assert_eq!(cli(&of, "not json", &listed).code, 0);
        // the old recipe of `make dispatch-dropped` is never taken for a hook event, which would answer nothing with exit 0
        let d = karo_os::tempdir::TempDir::new("cli-dropped");
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::create_dir_all(d.join(".settings/project")).unwrap();
        std::fs::write(d.join(".settings/project/guards.toml"), "not toml").unwrap();
        let old = ["dropped", "drop", "--root", &d.to_string_lossy()].map(str::to_owned);
        assert_eq!(cli(&old, "", &g).code, 1);
        let bad = cli(&args(&["PreToolUse"]), "not json", &g);
        assert!(bad.code == 0 && bad.stderr.is_empty() && bad.stdout.is_empty());
        assert!(guards().iter().map(|g| g.name).collect::<Vec<_>>() == ORDER);
    }
}
