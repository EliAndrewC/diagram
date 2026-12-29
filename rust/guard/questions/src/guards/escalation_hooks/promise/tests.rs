// The promise check and the owed list's Stop rules, on the session's own words and on fixture transcripts.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{boundary, detect, turn, CHANGE, DEFERRAL};
use crate::guards::escalation_hooks::{judge, owed};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn rules(text: &str) -> Vec<&'static str> {
    detect(text).into_iter().map(|h| h.rule).collect()
}

// Deferred one-offs and standing changes, in the words a session said them in.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn the_day_s_promises_are_read() {
    let deferred = [
        "`.gitignore` isn't read by any hook, so it was simply never on the list. I'll add it to the list after the restart.",
        "T117 isn't on main yet. It rides in `r9`'s hand-in, so I'll tag it once that lands. Briefing T107's repair:",
        "The lane can't land any 461 work without it. I'll file the deadlock as a bug afterwards.",
        "**When it lands:**\n- 461's ticks reopen.\n- I'll file the deadlock that made this a hand job.",
        "Neither is a finished record, so `archive-split` leaves them. I\u{2019}ll file a 462 task for them once this landing is done.",
        "**When the hand landing finishes, I'll file it** as its own feature:",
        "I'll write that into FR-011 once the T74/T63 landing finishes.",
        "After report.md is split I will also record the figures.",
        "FR-011's wording should say so. I'll bring the spec in line once this is landed.",
        "**Still to do:**\n- I'll file the T82 gap.",
        "**Still to do:**\n- File the T82 bundle gap.",
        "Left to do:\n\n1. **Add** `.gitignore` to the list.",
    ];
    for text in deferred {
        assert_eq!(rules(text), [DEFERRAL], "{text}");
    }
    let standing = [
        "**What I'll change, starting now:**",
        "**What I'll change now.** Every builder that frees up goes to 461:",
        "One real cost here: the measurement holds build slots. I'll make future briefs measure on a smaller sample.",
        "From now on, I hand every amendment to an agent.",
        "Going forward I'll read only the verdicts.",
        "In future I will brief repairs first.",
        "I'll make sure to always check the queue before a hand landing.",
    ];
    for text in standing {
        assert_eq!(rules(text), [CHANGE], "{text}");
    }
    let hit = &detect("so I'll tag it once that lands")[0];
    assert_eq!(hit.phrase, "I'll tag it once");
    let under = &detect("When it lands:\n\n- I'll file the deadlock")[0];
    assert_eq!(under.phrase, "When ... - I'll file");
    let bid = &detect("**Still to do:**\n- File the gap.")[0];
    assert_eq!(bid.phrase, "Still to do ... - File");
}

// A promise to cease or change a behavior with no `from now on` in it is a standing change; the session's own one-off `I'll stop` and
// `I won't` reports and a report of what comes next are not.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_promise_to_cease_is_a_standing_change() {
    let standing = [
        "I'll stop telling builders to build on other branches' tips.",
        "That phrase is from the task title, not the GM's words, so I'll stop quoting it.",
        "That was evading a guard, not fixing it; I won't do it again.",
        "I won't ever hand a builder a moved tip.",
        "I will not brief a repair by hand anymore.",
        "I'll no longer brief a repair onto another branch's tip.",
        "I will no longer land a batch by hand.",
        "I'll never brief a builder onto another branch.",
        "I'll make sure to check the queue before a hand landing.",
        "Going forward, I'll name the tree in every brief.",
    ];
    for text in standing {
        assert_eq!(rules(text), [CHANGE], "{text}");
    }
    let quiet = [
        "I'll tell you when it lands.",
        "I'll stop it and re-arm on the agent's transcript.",
        "Usage is at 88% of the 90% soft cap, so after this landing I'll stop and report.",
        "That sounds good. I'll stop there and wait for you before anything touches homesteads.",
        "Next I'll stop the watcher, then write T95's plan section and land it.",
        "I'll stop the import from writing bytecode.",
        "If it refuses a removal, I'll stop and hand you the command.",
        "I'll stop nothing that runs.",
        "T09 is landing, so I won't touch this clone until it finishes.",
        "I won't start anything until you ask.",
        "I won't run it again until the review rules.",
        "I won't know they reach those lines until this run ends.",
        "The full run gained nothing, and I won't land it.",
    ];
    for text in quiet {
        assert_eq!(rules(text), [""; 0], "{text}");
    }
}

// The next step of the work in hand, and words the patterns could mistake for a promise, are not read.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn next_steps_and_other_words_are_not_read() {
    let quiet = [
        "When T125 lands I'll restart the lane.",
        "I'll brief T129 next.",
        "Once it lands, I'll brief T559 and T565 together on the two free trees.",
        "I'll restart the lane once they're pushed.",
        "Once it rules, I'll land T74 and T63 and restart the lane.",
        "I'll write it as an iterator, so every line is part of a closure that runs at least once:",
        "I'll write the rows once the refusal names them.",
        "I'll write that ledger row and re-run T122's hand-in myself as soon as the hand landing finishes.",
        "I'll point the installer at the wheel, so the crate finds the library where it always has.",
        "From now on the cache lives on the host and survives a rebuild.",
        "I'll file the gap. Once that is in, the lane restarts.",
        "> I'll tag it once that lands",
        "He said \"I'll tag it once that lands\" and `I'll file it later`.",
        "```\nI'll file it later\n```",
        "**Still to do:**\n- Land T572's measurement.\n- Re-hand T82 once T125 is in.",
        "When the gate fails:\n- Record the failure.",
        "Still to do, later.\n- File the gap.",
        "I'll bring T125's change into my clone once it lands.",
        "There's a second piece, and I'll add it to T294: when a landing proceeds, it names them.",
        "It lands when ready:\n\nThe rest.\n- I'll file the gap.",
        "- I'll file the gap.",
    ];
    for text in quiet {
        assert_eq!(rules(text), [""; 0], "{text}");
    }
    // a line said twice is one hit a rule
    assert_eq!(detect("I'll file it later.\nI'll file it later.").len(), 1);
}

// `write` the feature's next document is the work in hand's next step, and an offer that waits on the GM's word is his to start; a
// `write` of anything else, and a deferral beside the offer's sentence, still hold.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn next_documents_and_offers_to_the_gm_are_not_read() {
    let quiet = [
        "Once the review clears, I'll write the task list and start building phase 1.",
        "After that I'll write the task list and start building phase 1: the builder's hand-in.",
        "I'll write the plan once the spec review is back.",
        "Say go and I'll file the placeholder feature with your message quoted as its approval, move the tasks, and close 451 when the `462` set is in.",
        "If you agree, I'll record it in the decision log once the landing finishes.",
        "Understood. I'll record the whole note once you've finished the thought.",
        "When you approve it I'll file the feature.",
    ];
    for text in quiet {
        assert_eq!(rules(text), [""; 0], "{text}");
    }
    let deferred = [
        "I'll write the decision entry once the clone is free.",
        "When the measurement half is back, I'll write up best practice as a short plain note.",
        "I'll write the plan section's figures into the decision log once it lands.",
        "Say go and I'll file the feature. I'll tag T117 once that lands.",
        "If the gate goes red, I'll file it once the landing is done.",
    ];
    for text in deferred {
        assert_eq!(rules(text), [DEFERRAL], "{text}");
    }
}

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-promise-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let held = d.canonicalize().unwrap();
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    d.hold(held)
}

fn user(at: &str, content: impl Into<Value>) -> Value {
    json!({"type": "user", "timestamp": at, "message": {"content": content.into()}})
}

fn says(text: &str) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "text", "text": text}]}})
}

fn filter() -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Agent", "input": {"subagent_type": "escalation-check"}}]}})
}

fn feedback() -> Value {
    json!({"type": "user", "isMeta": true, "timestamp": "2099-01-01T00:00:00Z", "message": {"content": "Stop hook feedback:\nheld"}})
}

// A Stop of the session whose transcript holds `rows`, its final message `last`.
fn stop(d: &Path, rows: &[Value], last: &str) -> Vec<Answer> {
    stop_as(d, rows, last, "")
}

fn stop_as(d: &Path, rows: &[Value], last: &str, agent: &str) -> Vec<Answer> {
    let path = d.join("tr.jsonl");
    let lines: Vec<String> = rows.iter().map(ToString::to_string).collect();
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "transcript_path": path, "last_assistant_message": last, "agent_id": agent}),
    };
    judge(&e, &Session::from_input(&e.input), d)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

fn run(d: &Path, words: &[&str]) -> karo_hooks::protocol::Reply {
    let mut args = vec![words[0].to_owned(), d.to_string_lossy().into_owned()];
    args.extend(words[1..].iter().map(|w| (*w).to_owned()));
    owed::cli(&args).unwrap()
}

// A turn starts at the GM's message or a notification, never at a tool result or a hook's feedback.
#[test]
fn a_turn_runs_from_the_last_message_that_is_no_feedback() {
    let result = json!([{"type": "tool_result", "content": "ok"}, {"type": "text", "text": "x"}]);
    assert!(boundary(&user("t", json!("<task-notification>"))));
    assert!(boundary(&user(
        "t",
        json!([{"type": "text", "text": "hello"}])
    )));
    assert!(!boundary(&user("t", result.clone())));
    assert!(!boundary(&user("t", json!(7))));
    assert!(!boundary(&feedback()));
    assert!(!boundary(&says("x")));
    let d = world("turn");
    let rows = [
        says("before the turn"),
        user("2026-11-28T14:40:00.123Z", json!("go")),
        says("first"),
        filter(),
        user("x", result),
        feedback(),
        says("second"),
    ];
    stop(&d, &rows, "");
    let t = turn(&d.join("tr.jsonl").to_string_lossy());
    assert_eq!(
        (t.start.as_str(), t.text.as_str()),
        ("2026-11-28T14:40:00", "first\nsecond")
    );
    assert!(t.filtered);
    // unreadable: no start, nothing said, and the filter taken as run
    let none = turn("/nonexistent/tr.jsonl");
    assert!(none.start.is_empty() && none.text.is_empty() && none.filtered);
    std::fs::write(d.join("empty.jsonl"), "").unwrap();
    assert!(!turn(&d.join("empty.jsonl").to_string_lossy()).filtered);
}

// A deferred one-off said mid-turn is held until it is owed - past a hook's feedback too - and an unrelated item owed in an earlier
// turn does not answer for it.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_deferred_one_off_is_held_until_it_is_owed() {
    let d = world("owed");
    let mid = "T117 isn't on main yet, so I'll tag it once that lands.";
    let mut rows = vec![
        user("1970-01-12T13:46:40Z", json!("<task-notification>")),
        says(mid),
    ];
    let got = stop(&d, &rows, "Briefed.");
    assert!(refused(&got, "PROMISED FOR LATER, NOT OWED"));
    assert!(refused(&got, "so I'll tag it once that lands."));
    assert!(refused(&got, "make owe NOTE="));
    rows.push(feedback());
    assert!(refused(&stop(&d, &rows, "Briefed."), "NOT OWED"));
    // owed before the turn began: not this promise's
    karo_text::env::set("KARO_OWED_NOW", "999999");
    assert_eq!(run(&d, &["owe", "an older thing", "later"]).code, 0);
    assert!(refused(&stop(&d, &rows, "Briefed."), "NOT OWED"));
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let said = run(&d, &["owe", "tag T117 [bugfix]", "r9's hand-in lands"]);
    assert_eq!(said.stdout, "owed #2: tag T117 [bugfix] (when: r9's hand-in lands)\nclose it with: make owed-done ID=2\n");
    assert!(stop(&d, &rows, "Briefed.").is_empty());
    // in the final message alone, with no transcript to read: any item answers
    assert!(stop(&d, &[], "I'll file the gap afterwards.").is_empty());
    // a subagent's message is never read
    let e = world("sub");
    assert!(stop_as(
        &e,
        &rows,
        "I'll file the gap afterwards. From now on, I check.",
        "a1"
    )
    .is_empty());
    assert!(refused(&stop(&e, &rows, "Briefed."), "NOT OWED"));
}

// A deferral something of the session's carries is not held: it is logged with what carries it.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_deferral_a_running_job_carries_passes() {
    let d = world("owed-carried");
    let judged = |tasks: Value| {
        let e = Event {
            name: "Stop".to_owned(),
            input: json!({"session_id": "t", "last_assistant_message": "I'll file the gap afterwards.", "background_tasks": tasks}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    let shell = |c: &str| json!([{"id": "b1", "type": "shell", "command": c}]);
    assert!(judged(shell("make rust-test CRATE=x")).is_empty());
    assert!(refused(&judged(shell("make watchdog")), "NOT OWED"));
}

// `make stop-pass` passes the hold over the lines it named, and a hold over others stands; the line that was the escape is read no
// more, and is refused once a session.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn the_owed_hold_is_passed_by_a_command_and_not_by_a_line() {
    let d = world("owed-pass");
    let rows = [user("1970-01-12T13:46:40Z", json!("go"))];
    let last = "I'll file the gap afterwards.";
    let lined = format!("{last}\nOWED_OK: filed it this turn");
    let got = stop(&d, &rows, &lined);
    assert!(
        matches!(&got[..], [Answer::Refuse(a), Answer::Refuse(b)] if a.contains("NOT OWED") && b.contains("ARE READ NO MORE"))
    );
    assert!(refused(
        &stop(&d, &rows, &lined),
        "make stop-pass RULE=owed"
    ));
    assert_eq!(
        run(&d, &["stop-pass", "owed", "filed it this turn"]).code,
        0
    );
    assert!(stop(&d, &rows, last).is_empty());
    assert!(refused(
        &stop(&d, &rows, "I'll file the other gap later."),
        "NOT OWED"
    ));
}

// A Stop names an open item only once its trigger has come, since naming it at every Stop costs a turn each time: a `when` that names an
// event never, however long it waits (`make owed` lists it); a dated `when` from its date on, then once an interval; closed, nothing.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn an_open_item_is_named_once_its_date_has_come() {
    let d = world("late");
    let rows = [user("1970-01-12T13:46:40Z", json!("go"))];
    run(&d, &["owe", "file the deadlock", "T125 lands"]);
    run(&d, &["owe", "add .gitignore", "1970-01-13"]);
    run(&d, &["owe", "the three-week check", "1970-01-13T06:00"]);
    assert!(stop(&d, &rows, "Waiting.").is_empty());
    // a date alone is a day of the GM's, on Eastern time: the 13th begins at 05:00Z
    karo_text::env::set("KARO_OWED_NOW", "1054799");
    assert!(stop(&d, &rows, "Waiting.").is_empty());
    karo_text::env::set("KARO_OWED_NOW", "1054800");
    let got = stop(&d, &rows, "Waiting.");
    assert!(refused(
        &got,
        "OWED, DUE:\n  #2 add .gitignore (when: 1970-01-13; owed 1970-01-12T13:46:40Z)\n"
    ));
    assert!(!refused(&got, "#1") && !refused(&got, "#3"));
    assert!(refused(&got, "make owed-done ID=<n>"));
    assert!(refused(&got, "named again in 60 minutes"));
    assert!(stop(&d, &rows, "Waiting.").is_empty());
    karo_text::env::set("KARO_OWED_HOLD_MINUTES", "1");
    karo_text::env::set("KARO_OWED_NOW", "1058400");
    let got = stop(&d, &rows, "Waiting.");
    assert!(refused(&got, "#2 add") && refused(&got, "#3 the three-week"));
    assert!(refused(&got, "named again in 1 minutes") && !refused(&got, "#1"));
    run(&d, &["owed-done", "2"]);
    run(&d, &["owed-done", "3"]);
    karo_text::env::set("KARO_OWED_NOW", "9000000");
    assert!(stop(&d, &rows, "Waiting.").is_empty());
}

fn agent_event(name: &str, input: Value, d: &Path) {
    let e = Event {
        name: name.to_owned(),
        input,
    };
    judge(&e, &Session::from_input(&e.input), d);
}

fn dispatch(d: &Path) {
    agent_event(
        "PreToolUse",
        json!({"tool_name": "Agent", "tool_input": {"subagent_type": "escalation-check", "prompt": "MODE: PROMISE"}}),
        d,
    );
}

fn check_returns(d: &Path) {
    agent_event(
        "SubagentStop",
        json!({"agent_id": "c1", "agent_type": "escalation-check"}),
        d,
    );
}

// The real sequence: the promise is held; the filter is dispatched (async) and the Stop passes while it is out; its return is a
// NEW turn, whose plain final message is still held until the ruling is recorded; NOT ENFORCED owes the plain words; then it is closed.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_standing_change_is_held_across_the_check_s_return() {
    let d = world("ruled");
    let last = "**What I'll change, starting now:**\n- amendments go to an agent.";
    let mut rows = vec![user("1970-01-12T13:46:40Z", "is this right?")];
    let got = stop(&d, &rows, last);
    assert!(refused(&got, "STANDING PROMISE, NOT RULED"));
    assert!(refused(&got, "  **What I'll change, starting now:**\n"));
    assert!(refused(&got, "make promise-ruled RULING="));
    // a ruling with no dispatch of the filter is not the filter's
    run(
        &d,
        &[
            "promise-ruled",
            "EXTEND",
            "amendments go to an agent",
            "set_down_hooks.rs",
        ],
    );
    assert!(refused(&stop(&d, &rows, last), "RULED WITHOUT ITS CHECK"));
    std::fs::remove_file(d.join(".git/karo-promises.jsonl")).unwrap();
    dispatch(&d);
    rows.push(filter());
    assert!(stop(&d, &rows, last).is_empty());
    // the check is waited for ten minutes and no longer (killed, it never returns): held again, saying so, until dispatched again
    karo_text::env::set("KARO_OWED_NOW", "1000599");
    assert!(stop(&d, &rows, last).is_empty());
    karo_text::env::set("KARO_OWED_NOW", "1000600");
    let got = stop(&d, &rows, last);
    assert!(refused(
        &got,
        "STANDING PROMISE, ITS CHECK NOT BACK: escalation-check, dispatched over 10 minutes ago"
    ));
    assert!(refused(&got, "  **What I'll change, starting now:**\n"));
    karo_text::env::set("KARO_PROMISE_WAIT_MINUTES", "11");
    assert!(stop(&d, &rows, last).is_empty());
    karo_text::env::set("KARO_PROMISE_WAIT_MINUTES", "1");
    assert!(refused(&stop(&d, &rows, last), "over 1 minutes ago"));
    dispatch(&d);
    assert!(stop(&d, &rows, last).is_empty());
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    dispatch(&d);
    // another agent's return starts a turn while the check is still out: passed
    rows.push(user("1970-01-12T13:46:50Z", "<task-notification>"));
    agent_event(
        "SubagentStop",
        json!({"agent_id": "b1", "agent_type": "general-purpose"}),
        &d,
    );
    assert!(stop(&d, &rows, "Carried T77.").is_empty());
    // the check returns: a new turn, the promise no longer in its text, and still owed its ruling
    check_returns(&d);
    rows.push(user("1970-01-12T13:47:00Z", "<task-notification>"));
    let got = stop(&d, &rows, "The check is back.");
    assert!(refused(&got, "NOT RULED"));
    assert!(refused(&got, "  **What I'll change, starting now:**\n"));
    karo_text::env::set("KARO_OWED_NOW", "1000030");
    run(
        &d,
        &["promise-ruled", "NOT-ENFORCED", "amendments go to an agent"],
    );
    let got = stop(&d, &rows, "The check is back.");
    assert!(refused(&got, "PROMISE NOT ENFORCED, AND NOT SAID SO"));
    assert!(refused(&got, "  amendments go to an agent\n"));
    assert!(refused(
        &stop(&d, &rows, "That is my intention."),
        "NOT SAID SO"
    ));
    assert!(stop(
        &d,
        &rows,
        "This is an intention, not a guarantee: no guard holds it."
    )
    .is_empty());
    // closed: the next Stop asks nothing, and a new promise is not answered by the old ruling
    assert!(stop(&d, &rows, "Carrying on.").is_empty());
    rows.push(user("1970-01-12T13:48:00Z", "<task-notification>"));
    assert!(refused(
        &stop(&d, &rows, "From now on, I check the lane hourly."),
        "NOT RULED"
    ));
    // a reworded promise while one is open keeps the first's start
    assert!(refused(
        &stop(&d, &rows, "From now on, I check the lane daily."),
        "I check the lane daily."
    ));
    // dispatched and ruled inside one turn, before any Stop: passes, any other ruling than NOT ENFORCED owing no words
    let e = world("one-turn");
    run(
        &e,
        &[
            "promise-ruled",
            "ALREADY-ENFORCED",
            "check the lane hourly",
            "pool_idle_hooks.rs",
        ],
    );
    let rows = [user("1970-01-12T13:46:40Z", "go"), filter()];
    assert!(stop(&e, &rows, "From now on, I check the lane hourly.").is_empty());
}

// The hold reads a ruling by its time, never its words, so a ruling recorded with no `escalation-check` dispatch does not lift it: what
// is missing, the dispatch, is named, or the session would record the ruling again in other words. The promise is quoted as said, its
// code spans kept.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn a_ruling_with_no_dispatch_is_named_and_the_promise_quoted_as_said() {
    let d = world("spans");
    let said = "The watchdog's findings come in `lane:` lines, and my `grep \"^watchdog: \"` was filtering them out. I'll read the whole output from now on.";
    let mut rows = vec![user("1970-01-12T13:46:40Z", "<task-notification>")];
    let got = stop(&d, &rows, said);
    assert!(refused(&got, "STANDING PROMISE, NOT RULED"));
    assert!(refused(&got, &format!("  {said}\n")));
    run(&d, &["promise-ruled", "ALREADY-ENFORCED", said, "477 T558"]);
    let got = stop(&d, &rows, said);
    assert!(refused(&got, "STANDING PROMISE, RULED WITHOUT ITS CHECK"));
    assert!(refused(
        &got,
        "a ruling was recorded without an `escalation-check` dispatch"
    ));
    assert!(refused(&got, &format!("  {said}\n")));
    assert!(!refused(&got, "NOT RULED"));
    rows.push(filter());
    assert!(stop(&d, &rows, said).is_empty());
}

// `PROMISE_OK` with a reason passes; with none it is held; both rules' refusals come together.
// Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
#[test]
fn the_promise_escape_takes_a_reason_and_both_rules_answer() {
    let d = world("promise-ok");
    let rows = [user("1970-01-12T13:46:40Z", json!("go"))];
    let last = "From now on, I check the lane hourly.";
    assert!(refused(
        &stop(&d, &rows, &format!("{last}\nPROMISE_OK:")),
        "PROMISE_OK WITH NO REASON"
    ));
    assert!(stop(
        &d,
        &rows,
        &format!("{last}\nPROMISE_OK: describes the lane's rule")
    )
    .is_empty());
    let both = stop(&d, &rows, &format!("{last}\nI'll file the gap afterwards."));
    assert!(
        matches!(&both[..], [Answer::Refuse(a), Answer::Refuse(b)] if a.contains("NOT OWED") && b.contains("NOT RULED"))
    );
}

// Each promise is recorded as detected once, however often its Stop is held, and each hold, escape and ruling is on the guard log.
#[test]
fn detections_holds_and_rulings_are_recorded() {
    let d = world("log");
    let log = karo_os::tempdir::TempDir::new("guard-promise-log-dir");
    karo_text::env::set("GUARD_LOG_DIR", &*log);
    let rows = [user("1970-01-12T13:46:40Z", json!("go"))];
    let last = "From now on, I check the lane hourly. I'll file the gap afterwards.";
    stop(&d, &rows, last);
    stop(&d, &rows, last);
    stop(
        &d,
        &rows,
        &format!("{last}\nPROMISE_OK: the lane's own rule"),
    );
    run(&d, &["stop-pass", "owed", "filed it already"]);
    run(&d, &["owe", "file the gap", "the landing"]);
    run(&d, &["owed-done", "1", "filed as T150"]);
    // a FILE ruling ranks an open box of its feature
    std::fs::create_dir_all(d.join("specs/open/features/461-x")).unwrap();
    karo_os::testkit::tasks::put(&d.join("specs/open/features/461-x"), "- [ ] T150 the gap\n");
    run(
        &d,
        &["promise-ruled", "FILE", "check the lane hourly", "461 T150"],
    );
    let mut seen: Vec<String> = std::fs::read_dir(&*log)
        .unwrap()
        .map(|f| {
            serde_json::from_str::<Value>(&std::fs::read_to_string(f.unwrap().path()).unwrap())
                .unwrap()
        })
        .map(|r| {
            format!(
                "{} {} {}",
                r["guard"].as_str().unwrap(),
                r["event"].as_str().unwrap(),
                r["rule"].as_str().unwrap()
            )
        })
        .collect();
    seen.sort();
    let want = [
        "owed blocked deferred-one-off",
        "owed blocked deferred-one-off",
        "owed blocked deferred-one-off",
        "owed detected deferred-one-off",
        "owed done filed as T150",
        "owed escaped stop-pass",
        "owed owed the landing",
        "promise blocked promise-unruled",
        "promise blocked promise-unruled",
        "promise detected standing-change",
        "promise escaped PROMISE_OK",
        "promise ruled-file 461 T150",
    ];
    assert_eq!(seen, want);
}

fn runs(id: &str, command: &str) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "thinking"}, {"type": "tool_use", "name": "Bash", "id": id, "input": {"command": command}}]}})
}

fn result(id: &str, failed: bool) -> Value {
    user(
        "x",
        json!([{"type": "tool_result", "tool_use_id": id, "is_error": failed}]),
    )
}

// A filing put off and then done in the same turn owes nothing: `I'll file ...` said before a filing command that did not fail,
// and not said again after it. A refused filing, another verb, and the promise said again after the filing are all still held.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_filing_done_in_its_own_turn_is_released() {
    let d = world("filed");
    let log = karo_os::tempdir::TempDir::new("guard-promise-filed-log");
    karo_text::env::set("GUARD_LOG_DIR", &*log);
    let said = says("I'll file the gap afterwards. And I'll tag T117 once that lands.");
    let start = user("1970-01-12T13:46:40Z", "go");
    let filed = [
        start.clone(),
        says("I'll file the gap afterwards."),
        runs("a1", "ls"),
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Agent", "id": "a2", "input": {"subagent_type": "Explore"}}]}}),
        runs("f1", "cd x && make task-add F=461 TITLE=\"the gap\""),
        result("f1", false),
    ];
    assert!(refused(&stop(&d, &filed[..5], "Done."), "NOT OWED"));
    assert!(stop(&d, &filed, "Filed as T150.").is_empty());
    let rows: Vec<String> = std::fs::read_dir(&*log)
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    assert!(rows.iter().any(|r| r.contains("filed-in-turn")));
    // said again after the filing: another one, still put off
    let got = stop(&d, &filed, "I'll file the gap afterwards.");
    assert!(refused(&got, "NOT OWED"));
    // the filing was refused (a gate runs): nothing was done
    let refused_filing = [
        start.clone(),
        says("I'll file the gap afterwards."),
        runs("f1", "make task-add F=461 TITLE=x"),
        result("f1", true),
    ];
    assert!(refused(&stop(&d, &refused_filing, "Done."), "NOT OWED"));
    // a feature's claim files too; a tag has no command, and is held beside a released filing
    let mixed = [
        start,
        said,
        runs("f2", "make claim SLUG=gap"),
        result("f2", false),
    ];
    let got = stop(&d, &mixed, "Done.");
    assert!(refused(&got, "And I'll tag T117 once that lands."));
    assert!(!refused(&got, "make claims-triage"));
    let none = [
        says("I'll file it later."),
        runs("f3", "make claims-triage"),
        result("f3", false),
    ];
    assert!(refused(&stop(&d, &none, "Done."), "NOT OWED"));
}

// Every prompt of the session carries ONE short line while nothing owed is due, and names the due items alone otherwise - three, then
// a count, since the text rides every prompt and every task notification; a subagent's prompt, nothing.
#[test]
fn a_prompt_names_the_due_items() {
    let d = world("note");
    let prompt = |agent: &str| {
        let e = Event {
            name: "UserPromptSubmit".to_owned(),
            input: json!({"session_id": "t", "prompt": "go", "agent_id": agent}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    assert!(prompt("").is_empty());
    run(&d, &["owe", "file the deadlock", "T125 lands"]);
    run(&d, &["owe", "add .gitignore", "the restart"]);
    run(&d, &["owe", "the check", "1970-01-20"]);
    run(&d, &["owed-done", "1"]);
    let none = "owed: 2 open, none due - `make owed`";
    assert_eq!(prompt(""), [Answer::Print(none.to_owned())]);
    assert!(prompt("a1").is_empty());
    for n in ["three", "four", "five", "six"] {
        run(&d, &["owe", n, "1970-01-12"]);
    }
    let want = "OWED, DUE - do each, then `make owed-done ID=<n>`:\n  #4 three (when: 1970-01-12; owed 1970-01-12T13:46:40Z); #5 four (when: 1970-01-12; owed 1970-01-12T13:46:40Z); #6 five (when: 1970-01-12; owed 1970-01-12T13:46:40Z); and 1 more due; 6 open - `make owed`";
    assert_eq!(prompt(""), [Answer::Print(want.to_owned())]);
}

// One owed item a deferred line, and one `I'll file` line a filing: neither a single `make owe` nor a single filing answers for
// a turn's every promise, or the others would be dropped unseen.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn each_deferred_line_owes_its_own_answer() {
    let d = world("each");
    let start = user("1970-01-12T13:46:40Z", "go");
    let list = "**Still to do:**\n- File the T82 bundle gap.\n- Add the line to the list.";
    let got = stop(&d, &[start.clone()], list);
    assert!(refused(
        &got,
        "puts 2 one-off(s) off and the owed list holds 0 written this turn"
    ));
    run(&d, &["owe", "file the T82 gap", "the landing"]);
    let got = stop(&d, &[start.clone()], list);
    assert!(refused(
        &got,
        "puts 2 one-off(s) off and the owed list holds 1 written this turn"
    ));
    run(&d, &["owe", "add the line", "the landing"]);
    assert!(stop(&d, &[start.clone()], list).is_empty());
    // two filings promised, one made: the older is answered, the later still held
    let e = world("each-filed");
    let two = [
        start,
        says("I'll file the gap afterwards."),
        says("I'll file the deadlock once it lands."),
        runs("f1", "make task-add F=461 TITLE=gap"),
        result("f1", false),
    ];
    let got = stop(&e, &two, "Done.");
    assert!(refused(&got, "puts 1 one-off(s) off"));
    assert!(refused(&got, "  I'll file the deadlock once it lands.\n"));
    let mut both = two.to_vec();
    both.extend([
        runs("f2", "make task-add F=461 TITLE=deadlock"),
        result("f2", false),
    ]);
    assert!(stop(&e, &both, "Done.").is_empty());
}

// A filing releases only where its exit status is the command's own: piped, followed or backgrounded, a refusal would read as done.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_filing_whose_status_is_hidden_releases_nothing() {
    let d = world("hidden");
    let turn = |command: &str| {
        let rows = [
            user("1970-01-12T13:46:40Z", "go"),
            says("I'll file the gap afterwards."),
            runs("f1", command),
            result("f1", false),
        ];
        stop(&d, &rows, "Done.")
    };
    for hidden in [
        "make task-add F=461 TITLE=gap 2>&1 | tail -3",
        "make task-add F=461 TITLE=gap; git status",
        "make task-add F=461 TITLE=gap &",
        "make task-add F=461 TITLE=gap\nls",
    ] {
        assert!(refused(&turn(hidden), "NOT OWED"), "{hidden}");
    }
    for plain in [
        "export F=461 && make task-add F=461 TITLE=gap 2>&1",
        "make task-add F=461 TITLE=gap && git status",
    ] {
        assert!(turn(plain).is_empty(), "{plain}");
    }
}

// A promise an open item of an earlier turn already holds passes: the item's words overlap the line's, or the line or the final
// message names its `#<id>`. Each item answers one promise, and an unrelated one is still held.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_promise_an_open_item_holds_passes() {
    let d = world("held");
    karo_text::env::set("KARO_OWED_NOW", "999000");
    let note = "Once T129 and T130 (both halves) are on main, brief round two's nine at the full builder count and record per-task stage times";
    run(&d, &["owe", note, "468 T129 and T130 on main"]);
    run(&d, &["owe", "an older thing", "later"]);
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let start = user("1970-01-12T13:46:40Z", "go");
    let said = "T129 is in batch 136, whose fix-up the runner started itself at 12:16Z. T130 goes in the batch after it. Once both are on main I'll record the round-two hold and start round two.";
    assert!(stop(&d, &[start.clone(), says(said)], "Waiting on batch 136.").is_empty());
    // named by its id, in the line or in the final message
    let other = "I'll tag the release once that lands.";
    assert!(refused(
        &stop(&d, &[start.clone(), says(other)], "Waiting."),
        "NOT OWED"
    ));
    assert!(stop(
        &d,
        &[start.clone(), says(other)],
        "Waiting; owed #2 holds the tag."
    )
    .is_empty());
    assert!(stop(
        &d,
        &[start.clone(), says("I'll tag it (#2) once that lands.")],
        "Waiting."
    )
    .is_empty());
    // a closed item, or an id no item has, holds nothing
    assert!(refused(
        &stop(&d, &[start.clone(), says(other)], "Waiting; #9 holds it."),
        "NOT OWED"
    ));
    run(&d, &["owed-done", "2", "tagged"]);
    assert!(refused(
        &stop(&d, &[start.clone(), says(other)], "Waiting; #2 holds it."),
        "NOT OWED"
    ));
    // one item answers one promise: the second, unrelated, is still held and alone listed
    let got = stop(&d, &[start, says(said), says(other)], "Waiting.");
    assert!(refused(&got, "puts 1 one-off(s) off and the owed list holds 0 written this turn:\n  I'll tag the release"));
}

// An item owed and closed in the same turn still answers that turn's promise: the items written this turn are counted open or closed.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn an_item_owed_and_done_this_turn_still_counts() {
    let d = world("owed-done");
    let start = user("1970-01-12T13:46:40Z", "go");
    let said = says("I'll tag the release once that lands.");
    run(&d, &["owe", "tag the release", "later"]);
    run(&d, &["owed-done", "1", "tagged"]);
    assert!(stop(&d, &[start.clone(), said.clone()], "Waiting.").is_empty());
    // an item of an earlier turn, closed, answers nothing
    let e = world("owed-done-earlier");
    karo_text::env::set("KARO_OWED_NOW", "999000");
    run(&e, &["owe", "tag the release", "later"]);
    run(&e, &["owed-done", "1", "tagged"]);
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    assert!(refused(
        &stop(&e, &[start, said], "Waiting."),
        "holds 0 written this turn"
    ));
}

// A name in the final message holds whatever the words left: line A shares its words with #2 and line B with none, the message names
// #1; A goes to #2 and B to #1, though #1 comes first in the list and would hold A too.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_named_item_takes_only_what_the_words_left() {
    let d = world("named-last");
    karo_text::env::set("KARO_OWED_NOW", "999000");
    run(&d, &["owe", "an older thing", "later"]);
    let note = "Once T129 and T130 (both halves) are on main, brief round two's nine at the full builder count and record per-task stage times";
    run(&d, &["owe", note, "468 T129 and T130 on main"]);
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let start = user("1970-01-12T13:46:40Z", "go");
    let a =
        says("Once T129 and T130 are on main I'll record the round-two hold and start round two.");
    let b = says("I'll tag the release once that lands.");
    assert!(stop(
        &d,
        &[start.clone(), a.clone(), b.clone()],
        "Waiting; owed #1 holds the tag."
    )
    .is_empty());
    // with no name in the message, B is still held alone
    assert!(refused(
        &stop(&d, &[start, a, b], "Waiting."),
        "puts 1 one-off(s) off and the owed list holds 0 written this turn:\n  I'll tag the release"
    ));
}

// Each branch of each pattern still matches through its word check.
#[test]
fn each_branch_of_a_promise_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::DEFERRED,
        &[
            "I'll file it afterwards",
            "I will also tag it once it is",
            "When it is in, I'll add it",
            "later I'll fix it",
            "as soon as it is, I will log it",
            "after it I'll note it",
        ],
    );
    matched(
        &super::ON_THE_GM,
        &[
            "Say go",
            "say  yes",
            "say the word",
            "if you agree",
            "once you've approved",
            "when you said",
            "as soon as you have decided",
            "with your go-ahead",
            "on your ok",
            "with your say-so",
        ],
    );
    matched(&super::ITEM_DOES, &["- I'll file it", "1. **I will add it"]);
    matched(&super::ITEM_BIDS, &["- File it", "2) bring it in line"]);
    matched(
        &super::TRIGGERED,
        &["afterwards", "after", "once", "When", "later", "as soon as"],
    );
    matched(
        &super::TO_DO_LEAD,
        &[
            "Still to do",
            "left to do",
            "to do later",
            "to do afterwards",
            "still owed",
        ],
    );
    matched(
        &super::STANDING,
        &[
            "I'll read it from now on",
            "Starting now, I",
            "going forward I",
            "from here on I",
            "I'm doing it in the future",
            "henceforth I",
            "in future I",
            "I'll always",
            "I will make sure to  always",
            "I'll make every future brief",
            "what I'll change",
            "What I will do differently",
            "I'll stop telling",
            "I will no  longer",
            "I'll never",
            "I'll be sure to",
            "I'll make  sure to",
            "I won't do it again",
            "I will  not do it anymore",
            "I won't do it any more",
            "I won't any longer",
            "I won't ever",
        ],
    );
    matched(
        &super::FILING,
        &["make task-add", "make claim", "make -C x claim"],
    );
    matched(&super::FILES, &["File"]);
    matched(&super::INTENTION, &["an intention"]);
    matched(
        &super::NO_GUARANTEE,
        &["no guarantee", "not a guarantee", "without guarantee"],
    );
}

// The word check of a promise's patterns names every verb the patterns do: a verb added to `verbs!` alone would never be read.
#[test]
fn each_verb_of_the_patterns_passes_the_word_check() {
    let bids = super::ITEM_BIDS.on("- file").unwrap().as_str().to_owned();
    let listed = bids.split("(?:file").nth(1).unwrap();
    let mut depth = 0;
    let named = listed
        .chars()
        .filter(|c| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            *c == '|' && depth == 0
        })
        .count();
    assert_eq!(named + 1, super::VERBS.len());
    for verb in super::VERBS {
        let item = match verb {
            "bring" => "- I'll also bring it in line".to_owned(),
            _ => format!("- I will  then {verb} it"),
        };
        assert!(super::ITEM_DOES.is_match(&item), "{item}");
    }
}
