// The owed list's and the rulings' commands, and the replay (`promise-scan`) over a fixture transcript.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::reads::Reads;
use super::{cli, hold_minutes, list, now, rulings_since};
use crate::guards::escalation_hooks::run_cli;

fn world(tag: &str) -> l7r_os::tempdir::Held<PathBuf> {
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new(&format!("guard-owed-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

fn run(words: &[&str]) -> (String, String, i32) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&args).unwrap();
    (r.stdout, r.stderr, r.code)
}

#[test]
fn the_clock_and_the_knob_have_their_seams() {
    assert!(now() > 1_700_000_000);
    assert_eq!(hold_minutes(), 60);
    l7r_text::env::set("L7R_OWED_NOW", "86400");
    l7r_text::env::set("L7R_OWED_HOLD_MINUTES", "5");
    assert_eq!((now(), hold_minutes()), (86400, 5));
}

// The list is written in the clone's git directory, an item's id its line; a wrong call says what it takes.
#[test]
fn the_list_s_commands() {
    let d = world("list");
    let at = d.to_string_lossy().into_owned();
    l7r_text::env::set("L7R_OWED_NOW", "86400");
    assert_eq!(run(&["owed", &at]).0, "nothing is owed\n");
    let (_, err, code) = run(&["owe", &at, "file it", " "]);
    assert_eq!((err.as_str(), code), ("make owe: NOTE=\"<what is owed>\" and WHEN=\"<YYYY-MM-DD[THH:MM], or its trigger in words>\" are both required - only a dated WHEN is ever reminded\n", 2));
    assert_eq!(run(&["owe", &at, "", "later"]).2, 2);
    assert_eq!(run(&["owe", &at, "file it", "the landing"]).2, 0);
    assert_eq!(run(&["owe", &at, "tag T117", "r9 lands"]).2, 0);
    let text = std::fs::read_to_string(d.join(".git/l7r-owed.jsonl")).unwrap();
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(
        first,
        json!({"utc": "1970-01-02T00:00:00Z", "at": 86400, "note": "file it", "when": "the landing", "state": "open", "reminded": 0})
    );
    assert_eq!(run(&["owed", &at]).0, "#1 file it (when: the landing; owed 1970-01-02T00:00:00Z)\n#2 tag T117 (when: r9 lands; owed 1970-01-02T00:00:00Z)\n");
    for id in ["0", "3", "x", ""] {
        let (_, err, code) = run(&["owed-done", &at, id]);
        assert_eq!(
            (err, code),
            (
                format!("make owed-done: no open item ID={id}; `make owed` lists them\n"),
                2
            )
        );
    }
    assert_eq!(
        run(&["owed-done", &at, "1", "filed as T150"]).0,
        "closed #1: file it\n"
    );
    assert_eq!(run(&["owed-done", &at, "1"]).2, 2);
    assert_eq!(
        run(&["owed", &at]).0,
        "#2 tag T117 (when: r9 lands; owed 1970-01-02T00:00:00Z)\n"
    );
    let closed = &list(&d)[0];
    assert_eq!(
        (closed["state"].as_str(), closed["done_note"].as_str()),
        (Some("done"), Some("filed as T150"))
    );
    // the list cannot be written: said, never silent
    let e = world("unwritable");
    std::fs::create_dir_all(e.join(".git/l7r-owed.jsonl.tmp")).unwrap();
    let (_, err, code) = run(&["owe", &e.to_string_lossy(), "file it", "later"]);
    assert_eq!(
        (err.as_str(), code),
        ("make owe: the owed list could not be written\n", 2)
    );
    // a path in no git tree, and a word that is no command of these
    assert_eq!(run(&["owed", "/"]).1, "owed: / is in no git tree\n");
    assert!(cli(&["state".to_owned()]).is_none());
    assert_eq!(
        run_cli(&["owed".to_owned(), at], &d).stdout,
        "#2 tag T117 (when: r9 lands; owed 1970-01-02T00:00:00Z)\n"
    );
}

// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_ruling_is_one_of_four_and_names_its_guard_or_task() {
    let d = world("ruled");
    let at = d.to_string_lossy().into_owned();
    l7r_text::env::set("L7R_OWED_NOW", "86400");
    let (_, err, code) = run(&["promise-ruled", &at, "MAYBE", "check hourly", "x"]);
    assert_eq!((err.as_str(), code), ("make promise-ruled: RULING= is one of ALREADY-ENFORCED, EXTEND, FILE, NOT-ENFORCED and PROMISE=\"<its words>\" is required\n", 2));
    assert_eq!(run(&["promise-ruled", &at, "FILE", " ", "T150"]).2, 2);
    let (_, err, code) = run(&["promise-ruled", &at, "EXTEND", "check hourly"]);
    assert_eq!((err.as_str(), code), ("make promise-ruled: RULING=EXTEND names its guard or its task: NAMED=\"<the guard file, or the task's id>\"\n", 2));
    assert_eq!(
        run(&[
            "promise-ruled",
            &at,
            "ALREADY-ENFORCED",
            "check hourly",
            "pool_idle_hooks.rs"
        ])
        .0,
        "promise ruled ALREADY-ENFORCED: check hourly\n"
    );
    assert_eq!(run(&["promise-ruled", &at, "NOT-ENFORCED", "read less"]).0, "promise ruled NOT-ENFORCED: read less\nsay in the final message that it is an intention and no guarantee\n");
    assert_eq!(rulings_since(&d, "1970-01-02T00:00:00").len(), 2);
    assert_eq!(rulings_since(&d, "1970-01-02T00:00:01").len(), 0);
    assert_eq!(
        rulings_since(&d, "")[0],
        json!({"utc": "1970-01-02T00:00:00Z", "ruling": "ALREADY-ENFORCED", "promise": "check hourly", "named": "pool_idle_hooks.rs"})
    );
}

// The replay reads a day's final messages as the Stop rule would: a hit once a turn, marked by where it was said.
#[test]
fn the_replay_counts_a_day_s_final_messages() {
    let d = world("scan");
    let rec = |kind: &str, at: &str, stop: &str, text: &str| {
        json!({"type": kind, "timestamp": at, "message": {"stop_reason": stop, "content": [{"type": "text", "text": text}]}}).to_string()
    };
    let rows = [
        rec(
            "assistant",
            "2026-11-27T23:59:00Z",
            "end_turn",
            "I'll file it later.",
        ),
        rec("user", "2026-11-28T14:40:00Z", "", "go"),
        rec(
            "assistant",
            "2026-11-28T14:41:00Z",
            "tool_use",
            "so I'll tag it once that lands.",
        ),
        rec("assistant", "2026-11-28T14:44:00Z", "end_turn", "Briefed."),
        "not json \"timestamp\":\"2026-11-28".to_owned(),
        rec(
            "assistant",
            "2026-11-28T14:45:00Z",
            "end_turn",
            "Briefed, still.",
        ),
        rec("user", "2026-11-28T17:10:00Z", "", "<task-notification>"),
        rec(
            "assistant",
            "2026-11-28T17:11:00Z",
            "end_turn",
            "**What I'll change, starting now:**",
        ),
        rec("user", "2026-11-28T17:20:00Z", "", "<task-notification>"),
        rec(
            "assistant",
            "2026-11-28T17:21:00Z",
            "end_turn",
            "When T125 lands I'll restart the lane.",
        ),
        // a filing put off and then done in its own turn is released, read as the Stop reads it
        rec("user", "2026-11-28T18:00:00Z", "", "go"),
        rec(
            "assistant",
            "2026-11-28T18:01:00Z",
            "tool_use",
            "I'll file the gap afterwards.",
        ),
        json!({"type": "assistant", "timestamp": "2026-11-28T18:02:00Z", "message": {"content": [{"type": "tool_use", "name": "Bash", "id": "f1", "input": {"command": "make task-add F=461 TITLE=gap"}}]}}).to_string(),
        json!({"type": "user", "timestamp": "2026-11-28T18:02:05Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "f1"}]}}).to_string(),
        rec("assistant", "2026-11-28T18:03:00Z", "end_turn", "Filed."),
    ];
    let path = d.join("tr.jsonl");
    std::fs::write(&path, rows.join("\n")).unwrap();
    let (out, _, code) = run(&["promise-scan", &path.to_string_lossy(), "2026-11-28"]);
    let want = "14:44 turn  deferred-one-off | I'll tag it once | so I'll tag it once that lands.\n\
17:11 final standing-change | What I'll change | **What I'll change, starting now:**\n\
5 final messages on 2026-11-28: 2 held reading the whole turn, 1 reading the final message alone; 1 deferred one-offs, 1 standing changes; 1 released as filed in their turn\n";
    assert_eq!((out.as_str(), code), (want, 0));
    assert_eq!(
        run(&["promise-scan", "/nonexistent", "2026-11-28"]).1,
        "promise-scan: /nonexistent cannot be read\n"
    );
}

// A FILE ruling ranks the task it names: its open box tagged `[bugfix]`, the scheduling policy's class, so the promise is not
// left to the queue; a box already in a class is left as it is; a task with no open box, or a NAMED that is a title, is refused
// with the filing that ranks it.
#[test]
fn a_file_ruling_tags_its_task_bugfix_or_names_the_filing() {
    let d = world("file-tags");
    let at = d.to_string_lossy().into_owned();
    l7r_text::env::set("L7R_OWED_NOW", "86400");
    let dir = d.join("specs/461-landing-lane");
    std::fs::create_dir_all(&dir).unwrap();
    let tasks = "# Tasks\n\n- [ ] T89 restart with lane-stop\n- [ ] T90 [P] [blocking] the lane is down\n- [ ] T91 [perf] [bugfix] faster\n- [x] T92 done already\n";
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    let (out, _, code) = run(&[
        "promise-ruled",
        &at,
        "FILE",
        "restart, never kill",
        "461 T89",
    ]);
    assert_eq!(code, 0);
    assert!(out.starts_with("promise ruled FILE: restart, never kill\n461 T89 tagged [bugfix] in specs/461-landing-lane/tasks.md"), "{out}");
    let now = std::fs::read_to_string(dir.join("tasks.md")).unwrap();
    let tagged = "- [ ] T89 [bugfix] restart with lane-stop\n";
    assert!(now.contains(tagged), "{now}");
    assert!(l7r_queue::builder_queue::policy::bugfix(
        "[bugfix] restart with lane-stop"
    ));
    // already in a class: nothing written, said so
    for id in ["T90", "T91", "T89"] {
        let (out, _, code) = run(&["promise-ruled", &at, "FILE", "x y", &format!("461 {id}")]);
        assert_eq!(code, 0);
        let said = format!("461 {id} is already ranked");
        assert!(out.contains(&said), "{out}");
    }
    assert_eq!(std::fs::read_to_string(dir.join("tasks.md")).unwrap(), now);
    // the feature moved under `specs/open/features/`: tagged where it stands
    let open = d.join("specs/open/features");
    std::fs::create_dir_all(&open).unwrap();
    let dir = open.join("461-landing-lane");
    std::fs::rename(d.join("specs/461-landing-lane"), &dir).unwrap();
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    let (out, _, code) = run(&["promise-ruled", &at, "FILE", "x y", "461 T89"]);
    assert_eq!(code, 0);
    let said = "461 T89 tagged [bugfix] in specs/open/features/461-landing-lane/tasks.md";
    assert!(out.contains(said), "{out}");
    // no open box: ticked, absent, a feature with no directory
    for named in ["461 T92", "461 T93", "999 T1"] {
        let (_, err, code) = run(&["promise-ruled", &at, "FILE", "x y", named]);
        assert_eq!(code, 2, "{named}");
        let of = named.split(' ').next().unwrap();
        let said = format!("names no open task (no open box in feature {of})");
        assert!(err.contains(&said), "{err}");
        assert!(err.contains("make task-add F="), "{err}");
    }
    // a title, or a bare id: refused with the filing and the re-run
    l7r_text::env::set("SPECIFY_FEATURE", "461-landing-lane");
    let (_, err, code) = run(&[
        "promise-ruled",
        &at,
        "FILE",
        "restart, never kill",
        "a restart rule",
    ]);
    assert_eq!(code, 2);
    let filing = "make task-add F=461 BUGFIX=1 TITLE=\"a restart rule\"";
    assert!(err.contains(filing), "{err}");
    let rerun = "RULING=FILE PROMISE=\"restart, never kill\" NAMED=\"461 T<n>\"";
    assert!(err.contains(rerun), "{err}");
    let (_, err, _) = run(&["promise-ruled", &at, "FILE", "x y", "T89"]);
    assert!(err.contains("NAMED=\"461 T89\""), "{err}");
    // nothing refused was recorded
    assert_eq!(rulings_since(&d, "").len(), 5);
    // at hand-in-base staged the tag is filed onto staging; a tasks.md that cannot be written is refused, nothing recorded
    let more = format!("{now}- [ ] T94 at staged\n- [ ] T95 unwritable\n");
    std::fs::write(dir.join("tasks.md"), &more).unwrap();
    std::fs::create_dir_all(d.join("docs/settings")).unwrap();
    std::fs::write(
        d.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    )
    .unwrap();
    let (out, _, code) = run(&["promise-ruled", &at, "FILE", "x y", "461 T94"]);
    assert_eq!(code, 0);
    assert!(out.contains("make file-staged MSG="));
    let mut ro = std::fs::metadata(dir.join("tasks.md"))
        .unwrap()
        .permissions();
    ro.set_readonly(true);
    std::fs::set_permissions(dir.join("tasks.md"), ro.clone()).unwrap();
    let (_, err, code) = run(&["promise-ruled", &at, "FILE", "x y", "461 T95"]);
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the fixture's file is made writable again so its directory can be removed"
    )]
    ro.set_readonly(false);
    std::fs::set_permissions(dir.join("tasks.md"), ro).unwrap();
    assert_eq!(code, 2);
    assert!(err.contains("cannot be written"));
    assert_eq!(rulings_since(&d, "").len(), 6);
}

// A date alone is the GM's date (UTC-5, the knob's seam beside it); a time is UTC; an agent of the session holds an item whose
// `#<id>` its description or prompt names, and nothing else.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_date_is_the_gm_s_and_a_running_agent_s_named_item_is_in_hand() {
    use super::{due, in_hand, running};
    use l7r_os::iso::gm_utc_offset_hours;
    let day = json!({"when": "1970-01-02"});
    assert_eq!(gm_utc_offset_hours(), -5);
    // 04:00Z is the 1st by the GM's clock, 05:00Z his midnight; a time is UTC
    assert!(!due(&day, 86_400 + 4 * 3600));
    assert!(due(&day, 86_400 + 5 * 3600));
    let timed = json!({"when": "1970-01-02T00:30"});
    assert!(due(&timed, 86_400 + 1800) && !due(&timed, 86_400 + 1799));
    l7r_text::env::set("L7R_OWED_UTC_OFFSET_HOURS", "0");
    assert!(due(&day, 86_400));
    let briefs = vec!["Measure tick routes\nfor owed #140: count them".to_owned()];
    assert!(in_hand(&briefs, 140));
    assert!(!in_hand(&briefs, 14) && !in_hand(&briefs, 1400) && !in_hand(&[], 140));
    assert!(running("").is_empty() && running("/nonexistent/t.jsonl").is_empty());
}

// The reminder passes over a due item a running agent of the session names, and names the one no agent holds.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn the_reminder_passes_an_item_a_running_agent_holds() {
    use super::remind;
    let d = world("in-hand");
    let row = |note: &str| json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": "1970-01-01T00:00", "state": "open", "reminded": 0});
    std::fs::write(
        d.join(".git/l7r-owed.jsonl"),
        format!("{}\n{}\n", row("measured"), row("unheld")),
    )
    .unwrap();
    let tr = d.join("session.jsonl");
    std::fs::write(&tr, "{\"toolUseResult\": {\"agentId\": \"m1\"}}\n").unwrap();
    let agents = d.join("session/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    std::fs::write(
        agents.join("agent-m1.meta.json"),
        json!({"spawnDepth": 1, "description": "Measure it for owed #1"}).to_string(),
    )
    .unwrap();
    let late = remind(&d, 86_400 * 30, &tr.to_string_lossy(), &Reads::made(&d, ""));
    assert_eq!(late.len(), 1, "{late:?}");
    assert!(late[0].starts_with("#2 unheld"), "{late:?}");
}

// An owed round-arbiter trigger is named on the session's prompt, oldest first with its age and the command that rules it, beside
// the owed list's line or alone. A builder's own reversal (its `by`) holds only that builder's dispatches and is not the
// session's to rule, so it is left out.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn a_prompt_names_the_owed_arbiter_triggers() {
    use crate::guards::escalation_hooks::judge;
    use l7r_hooks::protocol::{Answer, Event};
    use l7r_os::session::Session;
    let d = world("arbiter");
    l7r_text::env::set(super::reads::HOW, "now");
    l7r_text::env::set("L7R_OWED_NOW", "1000000");
    let prompt = |agent: &str| {
        let e = Event {
            name: "UserPromptSubmit".to_owned(),
            input: json!({"session_id": "t", "prompt": "go", "agent_id": agent}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    assert!(prompt("").is_empty());
    let owed = json!({
        "ask:lane-477-T241": {"kind": "ask", "t": 1_000_000.0 - 7.0 * 3600.0 - 59.0},
        "round:x|plan:1@3": {"kind": "round", "t": 1_000_000.0 - 12.0 * 60.0},
        "reversal:/b/a.rs": {"kind": "reversal", "by": "a1", "sid": "s", "t": 1.0},
        "reversal:/s/b.rs": {"kind": "reversal", "by": "", "sid": "s", "t": 1_000_000.0 - 3.0 * 86_400.0},
        "cascade:449": {"kind": "cascade", "t": 1_000_000.0 - 30.0},
    });
    std::fs::write(d.join(".git/arbiter-owed.json"), owed.to_string()).unwrap();
    let rule = "ARBITER OWED - rule each: make arbiter-bundle TRIGGER=\"<it>\", dispatch `round-arbiter` on its MANIFEST:\n  ";
    let want = format!(
        "{rule}reversal:/s/b.rs (3d); ask:lane-477-T241 (7h); round:x|plan:1@3 (12m); and 1 more"
    );
    assert_eq!(prompt(""), [Answer::Print(want.clone())]);
    assert!(prompt("a1").is_empty());
    run(&["owe", &d.to_string_lossy(), "file it", "the landing"]);
    assert_eq!(
        prompt(""),
        [Answer::Print(format!(
            "owed: 1 open, none due - `make owed`\n{want}"
        ))]
    );
    // one, and a row with no clock, said once with no age
    let one = json!({"ask:a-b": {"kind": "ask"}});
    std::fs::write(d.join(".git/arbiter-owed.json"), one.to_string()).unwrap();
    std::fs::write(d.join(".git/l7r-owed.jsonl"), "").unwrap();
    assert_eq!(prompt(""), [Answer::Print(format!("{rule}ask:a-b"))]);
    // two rows of one clock are named in their triggers' order
    let tied = json!({
        "round:z": {"kind": "round", "t": 1_000_000.0 - 60.0},
        "ask:y": {"kind": "ask", "t": 1_000_000.0 - 60.0},
    });
    std::fs::write(d.join(".git/arbiter-owed.json"), tied.to_string()).unwrap();
    assert_eq!(
        prompt(""),
        [Answer::Print(format!("{rule}ask:y (1m); round:z (1m)"))]
    );
}

// A plan review's trigger whose task a builder's tree holds is that builder's to rule, so it is left out: told of it, the session
// would bundle its own tree's stub of the section. Once no tree holds the task, the session is told.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn a_plan_trigger_whose_task_a_builder_holds_is_not_the_session_s() {
    use super::arbiter;
    use l7r_text::builder_pool::{write, Tree};
    let d = world("arbiter-held");
    let common = d.join(".git");
    let pool = |feature: &str, tasks: &[&str]| {
        let tree = Tree {
            tree: d.join(".worktrees/b1"),
            feature: feature.to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: String::new(),
        };
        write(&common, &[tree]).unwrap();
    };
    let round = "round:spec-fidelity|plan:489-next#T78@3";
    let owe = |map: serde_json::Value| {
        std::fs::write(common.join("arbiter-owed.json"), map.to_string()).unwrap();
    };
    std::fs::create_dir_all(d.join(".worktrees/b1")).unwrap();
    owe(json!({round: {"kind": "round", "feature": "489-next"}}));
    pool("489", &["T77", "T78"]);
    assert_eq!(arbiter(&d, &Reads::made(&d, "")), None);
    // a repair spanning features holds another feature's task under its number
    pool("494", &["T1", "489:T78"]);
    assert_eq!(arbiter(&d, &Reads::made(&d, "")), None);
    // a free tree, another feature's T78, another task
    for (feature, tasks) in [("", &[][..]), ("494", &["T78"]), ("489", &["T7"])] {
        pool(feature, tasks);
        let said = arbiter(&d, &Reads::made(&d, "")).unwrap_or_default();
        assert!(said.contains(round), "{tasks:?}");
    }
    // an ask about the plan review (REVIEW=plan) is judged as its round is; any other ask is the session's whoever holds the task
    pool("489", &["T78"]);
    owe(json!({
        "ask:489-t78-third": {"kind": "ask", "feature": "489-next", "review": "plan"},
        "ask:489-T78-route": {"kind": "ask", "feature": "489-next"},
    }));
    let said = arbiter(&d, &Reads::made(&d, "")).unwrap();
    assert!(said.contains("ask:489-T78-route"), "{said}");
    assert!(!said.contains("t78-third"), "{said}");
}

// Under the soft cap's pause a due item is named once, at a prompt or a Stop, and not again until the pause lifts; a new pause
// names it once more.
#[test]
fn the_soft_cap_s_pause_names_a_due_item_once() {
    use super::{note, remind};
    let d = world("soft-cap");
    let row = |note: &str| json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": "1970-01-01T00:00", "state": "open", "reminded": 0});
    std::fs::write(
        d.join(".git/l7r-owed.jsonl"),
        format!("{}\n{}\n", row("first"), row("second")),
    )
    .unwrap();
    let caps = d.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    // the cap in force at the figure the pause was made at, so it stands
    let at = json!({"acct": {"cap": 60}}).to_string();
    std::fs::write(caps.join("caps.json"), at).unwrap();
    l7r_text::env::set("USAGE_CAP_DIR", &caps);
    let pause = |utc: &str| l7r_lane::pool_hold::Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: utc.to_owned(),
        soft_cap: Some(l7r_base::soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
        }),
    };
    let common = d.join(".git");
    l7r_lane::pool_hold::pause_as(&common, &pause("2026-12-20T16:48:00Z")).unwrap();
    let first = note(&d, &Reads::made(&d, "")).unwrap_or_default();
    let both = first.contains("#1 first") && first.contains("#2 second");
    assert!(both, "{first}");
    assert_eq!(
        note(&d, &Reads::made(&d, "")).unwrap_or_default(),
        "owed: 2 open, none due - `make owed`"
    );
    assert!(remind(&d, 86_400 * 30, "", &Reads::made(&d, "")).is_empty());
    // the pause lifted, both are named again
    l7r_lane::pool_hold::resume(&common).unwrap();
    assert_eq!(remind(&d, 86_400 * 30, "", &Reads::made(&d, "")).len(), 2);
    assert!(note(&d, &Reads::made(&d, ""))
        .unwrap_or_default()
        .contains("#1 first"));
    // a new pause: named once more, at the Stop this time, and then not at the prompt
    l7r_lane::pool_hold::pause_as(&common, &pause("2026-12-21T10:00:00Z")).unwrap();
    assert_eq!(remind(&d, 86_400 * 60, "", &Reads::made(&d, "")).len(), 2);
    assert!(remind(&d, 86_400 * 90, "", &Reads::made(&d, "")).is_empty());
    assert!(!note(&d, &Reads::made(&d, ""))
        .unwrap_or_default()
        .contains("#1"));
    l7r_text::env::unset("USAGE_CAP_DIR");
}

// A FILE ruling on a task that is a file of its own tags its header; a finished one is no open task, and one that cannot be read or is
// ranked already is said so.
#[test]
fn a_file_ruling_ranks_a_task_that_is_a_file_of_its_own() {
    let d = world("rank-file");
    let at = d.display().to_string();
    let tasks = d.join("specs/461-landing-lane/tasks");
    std::fs::create_dir_all(tasks.join("closed")).unwrap();
    std::fs::write(d.join("specs/461-landing-lane/tasks.md"), "# Tasks\n").unwrap();
    let own = |id: &str| format!("---\nid: F461.{id}\ntitle: a step\n---\n\nWhy.\n");
    std::fs::write(tasks.join("F461.T89.md"), own("T89")).unwrap();
    std::fs::write(tasks.join("closed/F461.T90.md"), own("T90")).unwrap();
    std::fs::write(tasks.join("F461.T91.md"), "no header\n").unwrap();
    let ruled = |id: &str| {
        let (out, err, code) = run(&["promise-ruled", &at, "FILE", "x y", &format!("461 {id}")]);
        (format!("{out}{err}"), code)
    };
    let (said, code) = ruled("T89");
    let told = "461 T89 tagged [bugfix] in specs/461-landing-lane/tasks/F461.T89.md";
    assert!(code == 0 && said.contains(told), "{said}");
    let text = std::fs::read_to_string(tasks.join("F461.T89.md")).unwrap();
    assert!(text.contains("title: a step\nbugfix: yes\n---\n"), "{text}");
    let (said, code) = ruled("T89");
    assert!(code == 0 && said.contains("already ranked"), "{said}");
    for (id, why) in [
        ("T90", "names no open task"),
        ("T91", "cannot be tagged (its first line is not"),
    ] {
        let (said, code) = ruled(id);
        assert!(code != 0 && said.contains(why), "{said}");
    }
}

// A trigger of a task ticked since is dropped from the line, which the list it is read from decides (`checks::arbiter::to_rule`).
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named.
#[test]
fn the_prompt_leaves_out_a_trigger_whose_task_is_ticked_on_staging() {
    use super::arbiter;
    let d = world("arbiter-closed");
    let git = |args: &[&str]| {
        let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
        let said = l7r_os::tool::ask(&d, "git", &[&who[..], args].concat(), "");
        assert!(said.ok(), "{}", said.err);
    };
    let dir = d.join("specs/500-next");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("tasks.md"), "- [x] T1 a\n- [ ] T2 b\n").unwrap();
    git(&["init", "-q"]);
    git(&["add", "specs"]);
    git(&["-c", "commit.gpgsign=false", "commit", "-qm", "c"]);
    git(&["branch", "-f", "staging"]);
    let owe = |tasks: &[&str]| {
        let row = |t: &&str| (format!("ask:500-{t}-route"), json!({"kind": "ask"}));
        let map: serde_json::Map<String, serde_json::Value> = tasks.iter().map(row).collect();
        let text = serde_json::Value::Object(map).to_string();
        std::fs::write(d.join(".git/arbiter-owed.json"), text).unwrap();
    };
    owe(&["T1", "T2"]);
    assert!(arbiter(&d, &Reads::made(&d, ""))
        .unwrap()
        .ends_with("\n  ask:500-T2-route"));
    owe(&["T1"]);
    assert_eq!(arbiter(&d, &Reads::made(&d, "")), None);
}
