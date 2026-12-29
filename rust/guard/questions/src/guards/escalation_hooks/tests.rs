// The decider over a fixture clone and its ledger, read in process by `karo_records::ledger` (`tests/hooks/test-escalation-hooks.sh`, replayed
// through the shim, is the verdict).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{classify, cli, decide, filtered_since_gm, judge, judge_ask, read_state, run_cli};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-esc-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/432-x")).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

const HEAD: &str = "## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";

fn review_row(acted: &str) -> String {
    format!("| 2026-10-12 | settlement-review | s | v | a bug | judgment | no | {acted} | 1 s | 1k in (0k cached) / 1.0k out |\n")
}

// The clone's ledger: seven rows, then `more`.
fn ledger(d: &Path, more: &str) {
    let rows: String = (0..7).map(|_| review_row("held for the GM")).collect();
    std::fs::create_dir_all(d.join(".tooling/logs/review-ledger")).unwrap();
    std::fs::write(
        d.join(".tooling/logs/review-ledger/2026-10.md"),
        format!("{HEAD}{rows}{more}"),
    )
    .unwrap();
}

fn agent(kind: &str, prompt: &str, d: &Path) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "tool_input": {"subagent_type": kind, "prompt": prompt}}),
    };
    judge(&e, &Session::from_input(&e.input), d)
}

// The `SubagentStop` of agent `id` of `kind`, its meta written at `depth` beside the session's transcript `d/tr.jsonl`.
fn back(kind: &str, id: &str, depth: u64, d: &Path) -> Vec<Answer> {
    let dir = d.join("tr/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("agent-{id}.meta.json")),
        json!({"spawnDepth": depth}).to_string(),
    )
    .unwrap();
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: json!({"agent_id": id, "agent_type": kind, "transcript_path": d.join("tr.jsonl")}),
    };
    judge(&e, &Session::from_input(&e.input), d)
}

// A builder's own building-review (its dispatch carries the builder's `agent_id`) neither arms nor disarms the session's filter; the
// session's own review is out until it returns - a sub-agent's of its type, another type's, or one with no meta does not end it - and
// its return, read from the agent's own transcript path too, is refused once.
// Asserts GM_ESCALATIONS_FILTERED.review_filtered.
#[test]
fn only_the_session_s_own_review_arms_and_only_once_it_has_returned() {
    let d = world("own");
    ledger(&d, "");
    let by_builder = |kind: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Agent", "agent_id": "b1", "tool_input": {"subagent_type": kind, "prompt": "go"}}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    assert!(by_builder("building-review").is_empty());
    assert_eq!(armed(&d), "");
    assert!(stop(&d).is_empty());
    agent("building-review", "go", &d);
    assert!(by_builder("escalation-check").is_empty());
    // a builder's filter disarms nothing
    assert_eq!(armed(&d), "building-review");
    assert!(back("building-review", "h1", 2, &d).is_empty());
    assert!(back("settlement-review", "s1", 1, &d).is_empty());
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: json!({"agent_id": "n1", "agent_type": "building-review", "agent_transcript_path": d.join("none/agent-n1.jsonl")}),
    };
    assert!(judge(&e, &Session::from_input(&e.input), &d).is_empty());
    assert!(stop(&d).is_empty(), "still out");
    let dir = d.join("own");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("agent-r2.meta.json"), r#"{"spawnDepth": 1}"#).unwrap();
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: json!({"agent_id": "r2", "agent_type": "building-review", "agent_transcript_path": dir.join("agent-r2.jsonl")}),
    };
    assert!(judge(&e, &Session::from_input(&e.input), &d).is_empty());
    assert!(refused(&stop(&d), "FINDINGS UNFILTERED: building-review"));
    assert!(stop(&d).is_empty(), "once");
    // a return with nothing out, or nothing armed, changes nothing
    assert!(back("building-review", "r3", 1, &d).is_empty());
    assert!(agent("escalation-check", "draft", &d).is_empty());
    assert!(back("building-review", "r4", 1, &d).is_empty());
    assert!(stop(&d).is_empty());
}

fn stop_with(input: &Value, d: &Path) -> Vec<Answer> {
    let e = Event {
        name: "Stop".to_owned(),
        input: input.clone(),
    };
    judge(&e, &Session::from_input(&e.input), d)
}

fn stop(d: &Path) -> Vec<Answer> {
    stop_with(&json!({"session_id": "t"}), d)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

fn armed(d: &Path) -> String {
    read_state(d)
        .get("armed_by")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn transcript(d: &Path, rows: &[Value]) -> String {
    let path = d.join("tr.jsonl");
    let lines: Vec<String> = rows.iter().map(ToString::to_string).collect();
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    path.to_string_lossy().into_owned()
}

fn gm(at: &str) -> Value {
    json!({"type": "user", "timestamp": at, "message": {"content": "please do it"}})
}

fn filter_dispatch() -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Agent", "input": {"subagent_type": "escalation-check"}}]}})
}

// Asserts GM_ESCALATIONS_FILTERED.review_filtered.
// Asserts GUARD_ESCAPE_STATES_REASON.prompt_excepted.
#[test]
fn a_review_arms_the_filter_disarms_and_the_refusal_comes_once() {
    let d = world("arm");
    ledger(&d, "");
    assert!(
        matches!(&agent("settlement-review", "go", &d)[..], [Answer::Notice(t)] if t.contains("escalation-check"))
    );
    assert_eq!(armed(&d), "settlement-review");
    assert_eq!(
        read_state(&d).get("ledger_rows").and_then(Value::as_str),
        Some("7")
    );
    // out: the Stop that waits on it passes; its return arms the refusal
    assert!(stop(&d).is_empty());
    back("settlement-review", "r1", 1, &d);
    assert!(refused(&stop(&d), "FINDINGS UNFILTERED: settlement-review"));
    assert!(stop(&d).is_empty());
    assert!(agent("escalation-check", "draft", &d).is_empty());
    assert_eq!(armed(&d), "");
    // a bare token, or one with too short a reason, escapes nothing
    for bare in ["x ESCALATION_OK", "x ESCALATION_OK=\"no\""] {
        agent("building-review", bare, &d);
        assert_eq!(armed(&d), "building-review", "{bare}");
    }
    assert!(agent("size-audit", "x ESCALATION_OK=\"nothing relayed here\"", &d).is_empty());
    assert_eq!(armed(&d), "");
    assert!(agent("quote-check", "x", &d).is_empty());
    let bash = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(judge(&bash, &Session::from_input(&bash.input), &d).is_empty());
}

// Asserts GM_ESCALATIONS_FILTERED.disposed_review_passes.
#[test]
fn a_disposed_review_owes_nothing_and_a_failed_count_is_zero() {
    let d = world("disposed");
    ledger(&d, "");
    agent("settlement-review", "go", &d);
    ledger(&d, &review_row("fixed"));
    assert!(stop(&d).is_empty());
    assert_eq!(armed(&d), "");
    std::fs::write(d.join(".tooling/logs/review-ledger/2026-10.md"), [0xff_u8]).unwrap();
    agent("settlement-review", "go", &d);
    assert_eq!(
        read_state(&d).get("ledger_rows").and_then(Value::as_str),
        Some("0")
    );
}

// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
#[test]
fn asks_and_offers_are_told_apart() {
    let (asks, offers) = classify("Should I go on?\nDo the thing.\n```\nshall I?\n```\n> should I?\nI can revert it.\nWhat do you think?\n`should I` is named\n\"should I\"");
    assert_eq!(asks, ["Should I go on?", "What do you think?"]);
    assert_eq!(offers, ["I can revert it."]);
    assert_eq!(classify("Is it done?").0.len(), 0);
}

// Statements that speak of waiting on the GM or of a decision and put nothing to him are no ask, since each taken for one costs a whole
// escalation-check run; the asks and offers beside them must still fire.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_statement_that_nothing_waits_on_the_gm_is_no_ask() {
    let statements = [
        "Nothing is waiting on you.",
        "Nothing is waiting on you, but the page session is still running.",
        "That last message didn't ask you anything, but the hook read it as one.",
        "Nothing else is waiting on you. Page session P3's check session is still running in the clone.",
        "Seventeen tasks have landed this stretch; the clone is level with `main` at `b1b4fe`, and nothing is waiting on you.",
        "**Nothing needs your decision right now.** Two questions came up and neither reached you:",
        "That last message didn't ask you anything. The Stop hook read `x` as a question to you, the same misreading T235 fixes.",
        "That lets you see, for example, whether plan reviews cost more in the agent's judging, which would mean smaller sections or fewer rounds.",
        "- **Started task:** the marker for the task being worked, which one clone holds once.",
        "The two options differ in which of two piles of text the index covers.",
        "- **Waiting on you** is still reported, with its minutes and its share of the whole window. Every other percentage uses working time as its denominator: the total less the time spent waiting on you.",
        "Waiting on you was 458 of 2,340 blocking minutes, 20% of the window.",
        "- **Your waits:** 442 minutes of waiting on you.",
        "4. Put a time limit on it, so a run this long stops itself and says why instead of waiting for you to notice.",
        "| Waiting for you to answer | 0.5 | 1% |",
    ];
    for s in statements {
        assert_eq!(classify(s), (Vec::new(), Vec::new()), "{s}");
    }
    let asks = [
        "Should I redraw the three sheets, or record the deviation?",
        "Which should I do: start T168, or set 451 down?",
        "Which one do you want",
        "**Waiting on you:** the removal command from my earlier message hasn't been run.",
        "**Waiting on you, not blocking:** the four statements attributed to you with no recorded words.",
        "T26 is still waiting on your budget answer, so I'm working T22 meanwhile.",
        "It is not landed, and it is waiting on your go-ahead.",
        "Waiting on your go-ahead to land it.",
        "| T22 | Waiting on you: the budget's words |",
        "| T26 | Waiting on your budget answer |",
        "This can't land without your call.",
        "Nothing else needs your decision except the budget.",
        "Nothing is left but your call on the split.",
        "It brings back a Python check you chose to delete, so whether to keep it is your call.",
        "| T22 | yours to decide |",
    ];
    for s in asks {
        assert_eq!(classify(s).0.len(), 1, "{s}");
    }
    let offers = [
        "If you'd rather keep the broader skip, say so and it stands.",
        "If you agree, I'll file it as a 451 task.",
        "Say if you want them moved.",
        "Neither names the wrong thing. Say if that reading is wrong.",
    ];
    for s in offers {
        assert_eq!(classify(s), (Vec::new(), vec![s.to_owned()]), "{s}");
    }
    assert_eq!(classify("I can't say if it helps.").1.len(), 0);
}

// `what's waiting on you` as one item of a list of contents names a kind of content and puts nothing to the GM; the same words naming
// the thing that waits still do, and so does a statement marked `for you to confirm`.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn what_is_waiting_on_the_gm_as_a_listed_content_is_no_ask() {
    let statements = [
        "| Where things stand and what's next | this conversation | a morning handoff file in the repo: what landed, what's open, what was measured, what's waiting on you. Enough for a session with no memory of today. |",
        "The handoff file says what landed, what was measured and what is waiting on you.",
        "| handoff | what landed, what\u{2019}s still waiting on you, and what\u{2019}s next |",
        "It lists what landed, what was waiting for you and what is open.",
    ];
    for s in statements {
        assert_eq!(classify(s), (Vec::new(), Vec::new()), "{s}");
    }
    let asks = [
        "Here is what's waiting on you: the budget answer.",
        "What's waiting on you is the budget answer.",
        "The budget answer is what's waiting on you.",
        "| T22 | what landed, and what's waiting on you: the budget's words |",
        "Two things landed, and what's waiting on you is the split.",
        "It lists what landed, what's waiting on you, the budget answer.",
        "It lists what landed and what's waiting on your budget answer.",
        "It lists what landed and what's waiting on you (the budget answer).",
        "- **The two-builders rule is marked provisional, for you to confirm.** I'd recorded it as closed under your pre-approval. Your condition included peak memory under a margin, and memory was never measured.",
    ];
    for s in asks {
        assert_eq!(classify(s).0.len(), 1, "{s}");
    }
}

// Asking the GM to finish a message of his that cut off, quoting where it stopped, puts nothing to him; a real question beside the
// cut-off, or a resend asked with no quote of his words, still fires.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn asking_the_gm_to_finish_his_cut_off_message_is_no_ask() {
    let statements = [
        "Your second sentence cut off at \"Also, now that we're doing more in other sessions and subagents\". What did you want to ask about that?",
        "Your message was cut off at \u{201c}and the ford\u{201d} - could you finish it?",
        "It got cut off after \"the budget\". What were you going to say?",
        "Your last line was truncated at \"so the banks\". Can you resend the rest?",
    ];
    for s in statements {
        assert_eq!(classify(s), (Vec::new(), Vec::new()), "{s}");
    }
    let asks = [
        "Your second sentence cut off at \"Also, now that\". Which width do you want for the banks?",
        "Your message cut off at \"the ford\". Should I land it?",
        "Your message cut off at \"the ford\". Do you accept the wider banks?",
        "Your message cut off. What did you want to ask about that?",
        "What did you want to ask about the banks?",
        "You stopped at \"the ford\", so what did you want to say about the banks? Should I redraw them?",
    ];
    for s in asks {
        assert_eq!(classify(s).0.len(), 1, "{s}");
    }
}

// A report that describes an ask's wording, a check described by the question it asks, a checklist's own questions listed, and a figure
// of the time spent waiting on the GM put nothing to him; the ask beside each still fires.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_report_of_an_ask_a_check_s_question_or_a_figure_is_no_ask() {
    const CHECKLIST: &str = "`docs/process/performance-checklist.md`, from late October. It has six questions that a performance change answers in its plan:\n1. Where does the time go?\n2. Does the change remove work, or only move it?\n3. What do you expect to save?\n4. How does the work grow?\n\nEvery task marked as performance work gets those questions.";
    let statements = [
        "- **The other case was not a false positive.** `for you to confirm` does ask you for a confirmation, so the hook was right to stop me this morning.",
        "- **The other case was not a false positive.** \"For you to confirm\" does ask you for a confirmation, so the hook was right.",
        "The phrase \u{201c}your call\u{201d} did ask you for a decision, and the hook read it so.",
        "- **A check when a builder finishes, and again when I try to end a turn.** It asks: is a pool tree free, and does the queue hold a task that waits on nothing and doesn't overlap the files of the tasks in flight?",
        "When I end a turn the hook asks whether a pool tree is free, and whether the queue holds a ready task?",
        "I added a seventh. It asks if the decision was recorded, and where?",
        CHECKLIST,
        "The checklist's last two:\n\n- What do you expect to save?\n- Where does the time I measured go?",
        "**Your wait is reported apart, as you asked:** 485 minutes of blocking were waiting on you, 27% of the window's blocking. About half of that was overnight, while you were away.",
        "About 40% of the window was waiting on you.",
        "Of the blocking, 2.5 hours were spent waiting on you; the rest was builds.",
        "| overnight | 242 minutes were waiting for you |",
        "From 17:00 to 19:43, six tasks landed. Blocking minutes, with waiting on you kept separate:",
        "Every percentage below is of working time, with waiting on you counted apart.",
    ];
    for s in statements {
        assert_eq!(classify(s), (Vec::new(), Vec::new()), "{s}");
    }
    let asks = [
        "**The two-builders rule is marked provisional, for you to confirm.**",
        "Do you accept the wider banks as a convention, or should they be drawn true size?",
        "What needs your word: whether round two runs under two-tier checking",
        // an ask in the session's own voice beside a quoted phrase, and a quoted phrase that is not the subject
        "On \"the wide banks\" I do ask you for a ruling.",
        "`make land` refused it, so I must ask you which task goes first.",
        // a reported question that is put to him, and a question of the session's own after a reported one
        "The review asks: are the wider banks acceptable to you?",
        "The reviewer asks whether your budget covers the wider banks?",
        "The check asks whether a tree is free. Can I hand it to T300?",
        "What do you make of the check? It asks: is a tree free?",
        "Two hours of review are waiting on you.",
        "It asks: is a tree free? And may I hand it to T300?",
        // a count of things that wait, a figure with the thing that waits named, and a duration something has waited
        "3 questions were waiting on you.",
        "485 minutes of blocking were waiting on you: the budget's words.",
        "485 minutes of blocking were waiting on you, the budget answer.",
        "40 minutes were waiting on your budget answer.",
        "The sheet has been 40 minutes waiting on you.",
        "Two tasks are waiting on you, kept separate below.",
        "Blocking minutes, with waiting on you: the budget's words.",
    ];
    for s in asks {
        assert_eq!(classify(s).0.len(), 1, "{s}");
    }
    // a list of questions is a checklist's only where its lead-in says so, every item is a question, and none is put to him
    let lists = [
        ("Two questions for you:\n1. What width do you want for the banks?\n2. Where do I draw the ford?", 2),
        ("Open questions:\n- What do you expect to save?\n- Where do I draw the ford?", 2),
        ("I have two questions on the checklist:\n1. What do you expect to save?\n2. Where do I draw the ford?", 2),
        ("The checklist has two items:\n1. Measure first.\n2. What do you expect to save?", 1),
        ("The checklist has one question:\n1. What do you expect to save?", 1),
        ("It has two questions.\n\nWhat do you expect to save?", 1),
        ("1. What do you expect to save?\n2. Did any map move?", 1),
        ("The checklist asks two questions:\n1. Should I redraw the three sheets?\n2. Did any map move?", 1),
        ("The checklist has two questions:\n1. Did any map move?\n2. What do you expect to save?\nWhat do you make of it?", 1),
    ];
    for (s, n) in lists {
        assert_eq!(classify(s).0.len(), n, "{s}");
    }
    let offers = [
        "If you'd rather it be plain `karo-backlog`, that's a one-line change.",
        "- **Three or four at once stays only for work that compiles nothing,** and only if you want that rule kept.",
    ];
    for s in offers {
        assert_eq!(classify(s).1.len(), 1, "{s}");
    }
}

// The cap on usage is the GM's alone to set, so a line that says how to change it offers no decision. Would catch the turn spent on one (the
// lines are the session's of 2026-12-28), and another offer let by because its line names the cap.
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
#[test]
fn a_line_on_the_usage_cap_is_no_offer_and_another_offer_beside_it_is() {
    let cap = [
        "**At this pace, we'll reach the 25% cap around 9:30 AM and the builders will wind down.** If you'd like them to keep going, give me a new number.",
        "- **Usage is at 23%,** so the builders will probably wind down within the next hour or so at your 25% cap. If you want them to keep going, tell me a new number.",
        "**The soft cap stays off after the reset too**, so nothing will slow the builders down. If you want it back, give me a number.",
        "Usage is at 90%, and the cap is at 95%. If you'd like more headroom, raise it.",
    ];
    for s in cap {
        let (asks, offers) = classify(s);
        assert!(asks.is_empty() && offers.is_empty(), "{s}");
    }
    let offers = [
        "Usage is at 23% of the 25% cap. If you want them to keep going, tell me a new number. I can revert the map.",
        "We'll reach the 25% cap by noon. If you'd rather it be plain, that's a one-line change.",
        // no cap named: a number of something else
        "Twelve builders run. If you want fewer, give me a new number.",
    ];
    for s in offers {
        assert_eq!(classify(s).1.len(), 1, "{s}");
    }
}

// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_question_owes_the_filter_once_and_a_dispatch_since_the_gm_answers_it() {
    let d = world("ask");
    ledger(&d, "");
    let tr = transcript(&d, &[gm("2026-11-08T01:00:00Z")]);
    let ask = json!({"transcript_path": tr, "last_assistant_message": "Should I go on?", "cwd": d});
    assert!(refused(&stop_with(&ask, &d), "QUESTION UNFILTERED"));
    assert!(stop_with(&ask, &d).is_empty());
    let offer =
        json!({"transcript_path": tr, "last_assistant_message": "I can revert it.", "cwd": d});
    assert!(refused(&stop_with(&offer, &d), "OFFER UNFILTERED"));
    let tr2 = transcript(&d, &[gm("x"), filter_dispatch()]);
    assert!(filtered_since_gm(&tr2));
    assert!(judge_ask(
        &json!({"transcript_path": tr2, "last_assistant_message": "Should I?"}),
        &d
    )
    .is_none());
    let tr3 = transcript(&d, &[filter_dispatch(), gm("x")]);
    assert!(!filtered_since_gm(&tr3));
    assert!(filtered_since_gm("/no/such"));
    assert!(judge_ask(&json!({"last_assistant_message": "All done."}), &d).is_none());
}

// Asserts GM_REVIEW_AFTER_LANDING.said_until_answered.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_kept_question_is_put_to_him_and_its_restatement_is_no_new_ask() {
    let d = world("kept");
    ledger(&d, "");
    let row = json!({"kind": "question", "status": "kept", "kept": "2026-11-08T02:00:00Z", "question": "which road?"});
    let owed = json!({"kind": "question", "status": "owed", "question": "old?"});
    std::fs::write(
        d.join("specs/open/features/432-x/gm-review.jsonl"),
        format!("{row}\nnot json\n{owed}\n"),
    )
    .unwrap();
    let tr = transcript(&d, &[gm("2026-11-08T01:00:00Z")]);
    let input =
        |said: &str| json!({"transcript_path": tr, "last_assistant_message": said, "cwd": d});
    let got = stop_with(&input("done"), &d);
    assert!(refused(&got, "432#0 (normal): which road?"), "{got:?}");
    assert!(!refused(&got, "old?"));
    assert!(stop_with(&input("done"), &d).is_empty());
    let named = input("Should I take 432#0, which road do you want?");
    assert!(judge_ask(&named, &d).is_none());
    assert!(stop_with(&named, &d).is_empty());
    // one still owed the check has been filtered by nobody
    assert!(judge_ask(&input("Should I take 432#1, the old one?"), &d).is_some());
}

// An offer the escalation-check kept, restated in a later turn of the session, names its kept id and is not owed the filter again; a
// number that only ends or begins with the id's digits (`1432#0`, `432#01`) is not that id.
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
#[test]
fn a_kept_offer_restated_by_its_id_is_no_new_offer() {
    let d = world("kept-offer");
    ledger(&d, "");
    let row = json!({"kind": "question", "status": "kept", "kept": "2026-11-08T00:00:00Z", "question": "three at once?"});
    std::fs::write(
        d.join("specs/open/features/432-x/gm-review.jsonl"),
        format!("{row}\n"),
    )
    .unwrap();
    let tr = transcript(&d, &[gm("2026-11-08T05:00:00Z")]);
    let said =
        |text: &str| json!({"transcript_path": tr, "last_assistant_message": text, "cwd": d});
    let restated = said("Three at once stays only for work that compiles nothing, and I can drop that rule (432#0).");
    assert!(judge_ask(&restated, &d).is_none());
    assert!(stop_with(&restated, &d).is_empty());
    assert!(judge_ask(&said("I can drop that rule (`432#0`)."), &d).is_none());
    let long = format!("I can drop that rule, {} (432#0).", "x".repeat(300));
    assert!(judge_ask(&said(&long), &d).is_none());
    assert!(judge_ask(&said("Should I take 432#0?"), &d).is_none());
    for other in [
        "I can drop that rule (1432#0).",
        "I can drop that rule (432#01).",
    ] {
        assert_eq!(judge_ask(&said(other), &d).map(|(w, _)| w), Some("offer"));
    }
    let ask = said("Should I keep it, 1432#0?");
    assert_eq!(judge_ask(&ask, &d).map(|(w, _)| w), Some("ask"));
    let got = stop_with(&said("I can revert it."), &d);
    assert!(refused(&got, "name its id"), "{got:?}");
}

#[test]
fn a_gm_message_is_told_from_a_hook_echo() {
    let d = world("gm");
    let meta = json!({"type": "user", "isMeta": true, "message": {"content": "note"}});
    let echo = json!({"type": "user", "message": {"content": "<hook>"}});
    let blocks = json!({"type": "user", "timestamp": "b", "message": {"content": [{"type": "text", "text": "hi"}]}});
    let tool = json!({"type": "user", "message": {"content": [{"type": "tool_result"}]}});
    let bare = json!({"type": "user"});
    let tr = transcript(&d, &[blocks, meta, echo, tool, bare]);
    assert_eq!(super::gm_last_at(&tr), "b");
    let path = d.join("big.jsonl");
    // a line longer than the shared reader's step (`transcript::backward`, 1 MiB)
    let padding = "x".repeat(1 << 20);
    std::fs::write(
        &path,
        format!(
            "{}\n{}\n{}\n",
            gm("first"),
            json!({"pad": padding}),
            "tail not json"
        ),
    )
    .unwrap();
    assert_eq!(super::gm_last_at(&path.to_string_lossy()), "first");
    let single = d.join("one.jsonl");
    std::fs::write(&single, gm("only").to_string()).unwrap();
    assert_eq!(super::gm_last_at(&single.to_string_lossy()), "only");
}

#[test]
fn the_seams_take_only_a_fixture_path() {
    let d = world("cli");
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let at = d.to_string_lossy().into_owned();
    assert_eq!(run_cli(&args(&["arm", &at, "size-audit"]), &d).code, 0);
    assert_eq!(armed(&d), "size-audit");
    assert!(run_cli(&args(&["state"]), &d)
        .stdout
        .contains("armed by  size-audit"));
    assert!(run_cli(&args(&["state", &at]), &d)
        .stdout
        .contains("armed by  size-audit"));
    assert_eq!(run_cli(&args(&["disarm", &at]), &d).code, 0);
    assert_eq!(armed(&d), "");
    assert_eq!(run_cli(&args(&["arm", &at]), &d).code, 0);
    assert_eq!(armed(&d), "settlement-review");
    assert_eq!(run_cli(&args(&["arm", "/karo"]), &d).code, 2);
    assert_eq!(run_cli(&args(&["other"]), &d).code, 0);
    assert!(run_cli(&args(&["state", "/"]), &d)
        .stdout
        .contains("<none>"));
    assert_eq!(cli(&args(&["other"])).code, 0);
}

#[test]
fn outside_a_repository_nothing_is_said() {
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({}),
    };
    assert!(judge(&e, &Session::from_input(&e.input), Path::new("/")).is_empty());
    let bash = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(decide(&bash, &Session::from_input(&bash.input)).is_empty());
}

// The escalation state is the SESSION's, so a review armed from a linked worktree of the clone (a pool tree, its `.git` a file) is kept
// in the clone's common git dir and read from either tree.
#[test]
fn a_review_armed_in_a_linked_worktree_is_the_clones() {
    let d = world("linked");
    let (clone, tree) = karo_os::testkit::held_linked_worktree(&d);
    ledger(&tree, "");
    agent("building-review", "go", &tree);
    assert_eq!(armed(&clone), "building-review");
    assert_eq!(armed(&tree), "building-review");
    assert!(clone.join(".git/escalation-state.json").is_file());
}

// In the develop branch layout the escalation state stands in the git common directory the resolver reads - the main checkout's, where
// the registry names the coordinator's linked worktree - so an arming in the coordinator's tree is read from the checkout too. A path
// with no `.git` above it has no state: it reads as none and an arming there writes nothing.
#[test]
fn in_the_develop_branch_layout_the_state_is_the_checkout_s() {
    let d = world("layout");
    let (checkout, coord) = karo_os::testkit::held_linked_worktree(&d);
    let entry = karo_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&checkout.join(".git"), &[entry]).unwrap();
    let shape = karo_text::layout::Layout::of(&coord).map(|l| l.shape());
    assert_eq!(shape, Some(karo_text::layout::Shape::Layout));
    ledger(&coord, "");
    agent("building-review", "go", &coord);
    assert_eq!(armed(&checkout), "building-review");
    assert_eq!(armed(&coord), "building-review");
    assert!(checkout.join(".git/escalation-state.json").is_file());
    let nowhere = karo_os::tempdir::TempDir::new("guard-esc-norepo");
    assert!(karo_text::layout::common_dir(&nowhere).is_none());
    super::arm(&nowhere, "building-review");
    assert_eq!(armed(&nowhere), "");
}

// A session the lane's runner started (its environment marker, `karo_lane::lane_wake::agent`) shares the clone's state but is not the
// coordinator: its Stop is not refused for the coordinator's returned review - nor spends that one refusal - and its own review
// dispatch arms nothing.
// Asserts GM_ESCALATIONS_FILTERED.review_filtered.
#[test]
fn a_session_the_lane_s_runner_started_neither_arms_nor_spends_the_coordinator_s_refusal() {
    let d = world("runner-agent");
    ledger(&d, "");
    agent("settlement-review", "go", &d);
    back("settlement-review", "r1", 1, &d);
    karo_text::env::set(karo_lane_facts::agent::ENV, "468-1");
    let (its_stop, its_review) = (stop(&d), agent("building-review", "go", &d));
    karo_text::env::unset(karo_lane_facts::agent::ENV);
    // nor does a child session (`claude -p --agent builder`), which carries no runner's marker
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let (child_stop, child_review) = (stop(&d), agent("building-review", "go", &d));
    drop(builder);
    assert!(its_stop.is_empty(), "{its_stop:?}");
    assert!(its_review.is_empty(), "{its_review:?}");
    assert!(child_stop.is_empty(), "{child_stop:?}");
    assert!(child_review.is_empty(), "{child_review:?}");
    assert_eq!(armed(&d), "settlement-review");
    // the main session, whose hooks carry `CLAUDE_CODE_CHILD_SESSION` too, is judged as ever
    let _main = karo_lane_facts::agent::testkit::hook(false);
    assert!(refused(&stop(&d), "FINDINGS UNFILTERED: settlement-review"));
}

// On the way back to the GM's last message, a line that cannot be his message, the filter's dispatch or the session's words - a tool's
// result, a call - is passed by its bytes, never parsed: a long transcript is mostly tools' results, and parsing every line of it as
// JSON made each Stop slow.
#[test]
fn a_tool_result_is_not_parsed_on_the_way_back_to_the_gm() {
    let d = world("parsed");
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "toolu_1", "content": "ok"}]}});
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": "ls"}}]}});
    let said =
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "Done."}]}});
    let mut rows = vec![gm("2026-11-08T01:00:00Z")];
    for _ in 0..100 {
        rows.extend([call.clone(), result.clone()]);
    }
    rows.push(said);
    let tr = transcript(&d, &rows);
    super::PARSED.with(|n| n.set(0));
    assert!(!filtered_since_gm(&tr));
    assert_eq!(super::gm_last_at(&tr), "2026-11-08T01:00:00");
    // the GM's message read by each of the two
    assert_eq!(super::PARSED.with(std::cell::Cell::get), 2);
}

// A line that is not UTF-8 is still asked for its words, read lossily.
#[test]
fn a_line_not_utf8_is_read_for_its_words() {
    assert!(super::names(
        b"{\"type\":\"user\" \xff}",
        r#""type":"user""#
    ));
    assert!(!super::names(b"{\xff}", r#""type":"user""#));
}

// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS NAMED, ONCE: it becomes his the moment its last wait lands, and nothing else would
// tell him. The Stop is refused once naming it, its question and `make gm-answered`; never again while it stays ready; a final message
// that names it counts as telling him; its question answered takes it off.
// Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
#[test]
fn a_gm_held_task_whose_waits_landed_is_named_once() {
    let d = world("gm-ready");
    ledger(&d, "");
    let tasks = |ids: &str| {
        ids.split(' ')
            .map(|t| format!("- [ ] {t} (waits: T42 lands) HELD FOR THE GM\n"))
            .collect::<Vec<_>>()
            .concat()
            + "- [x] T42 lists\n"
    };
    karo_os::testkit::tasks::put(&d.join("specs/open/features/432-x"), tasks("T43"));
    let q = json!({"kind": "question", "status": "kept", "question": "the lists are ready for his review (432 T43, 432 T44)"});
    std::fs::write(
        d.join("specs/open/features/432-x/gm-review.jsonl"),
        format!("{q}\n"),
    )
    .unwrap();
    let input = json!({"session_id": "t", "last_assistant_message": "done", "cwd": d});
    let got = stop_with(&input, &d);
    assert!(refused(&got, "READY FOR THE GM"), "{got:?}");
    let listed = refused(&got, "432 T43 (432#0): the lists are ready");
    let command = refused(&got, "make gm-answered ID=432#0 WORDS=");
    assert!(listed && command, "{got:?}");
    assert!(stop_with(&input, &d).is_empty());
    // a second task ready: named by the final message, it is told without a refusal
    karo_os::testkit::tasks::put(&d.join("specs/open/features/432-x"), tasks("T43 T44"));
    let named =
        json!({"session_id": "t", "last_assistant_message": "432 T44 is yours now", "cwd": d});
    assert!(stop_with(&named, &d).is_empty());
    assert!(stop_with(&input, &d).is_empty());
    // answered: off the list, and an older tree that shows it open brings it back to nobody
    let reviewed = json!({"kind": "question", "status": "kept", "reviewed": "2026-12-21", "question": q["question"]});
    std::fs::write(
        d.join("specs/open/features/432-x/gm-review.jsonl"),
        format!("{reviewed}\n"),
    )
    .unwrap();
    assert!(stop_with(&input, &d).is_empty());
    std::fs::write(
        d.join("specs/open/features/432-x/gm-review.jsonl"),
        format!("{q}\n"),
    )
    .unwrap();
    assert!(stop_with(&input, &d).is_empty());
}

// The shell in the main checkout, whose files are behind, reads the coordinator's tree: a question he has answered there is not said,
// and one open there alone is, once, whichever tree the next Stop stands in.
// Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
#[test]
fn a_gm_held_task_is_read_in_the_coordinator_s_tree() {
    use karo_text::builder_pool::{write, Tree, COORDINATOR};
    let d = world("gm-ready-tree");
    let tree = d.join(".worktrees/coordinator");
    let own = d.join(".git/worktrees/coordinator");
    for at in [
        &tree,
        &own,
        &d.join("specs/open/features/432-x"),
        &tree.join("specs/open/features/432-x"),
    ] {
        std::fs::create_dir_all(at).unwrap();
    }
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    write(&d.join(".git"), &[entry]).unwrap();
    let task = "- [ ] T43 (waits: T42 lands) HELD FOR THE GM\n- [x] T42 lists\n";
    let open = json!({"kind": "question", "status": "kept", "question": "his review (432 T43)"});
    let mut answered = open.clone();
    answered["reviewed"] = json!("2026-12-22");
    let ask = |at: &Path, row: &serde_json::Value| {
        karo_os::testkit::tasks::put(&at.join("specs/open/features/432-x"), task);
        std::fs::write(
            at.join("specs/open/features/432-x/gm-review.jsonl"),
            format!("{row}\n"),
        )
        .unwrap();
    };
    let input =
        |cwd: &Path| json!({"session_id": "t", "last_assistant_message": "done", "cwd": cwd});
    ask(&d, &open);
    ask(&tree, &answered);
    assert!(stop_with(&input(&d), &d).is_empty());
    ask(&d, &answered);
    ask(&tree, &open);
    assert!(refused(&stop_with(&input(&d), &d), "432 T43 (432#0)"));
    assert!(stop_with(&input(&tree), &tree).is_empty());
    assert!(stop_with(&input(&d), &d).is_empty());
}

// A line that says what a kind of question is puts none; one that names the thing, asks in the same row or stands as a sentence does.
// Would catch the hold of 2026-12-25 on a table of three kinds of reminder.
// Asserts GM_ESCALATIONS_FILTERED.question_filtered.
#[test]
fn a_kind_of_question_described_is_no_question() {
    for s in [
        "| **Normal** | Something needs your answer | Once a day, as one short list |",
        "| Normal | a question that is still waiting on you |",
        "- **Normal**: something needs your answer, said once a day",
        "2. Normal: a decision that needs your ruling.",
    ] {
        assert_eq!(classify(s), (Vec::new(), Vec::new()), "{s}");
    }
    for s in [
        "Something needs your answer before I go on.",
        "- **Budget**: something needs your answer: 5 or 10 trees.",
        "| Budget | Something needs your answer: 5 or 10 |",
        "| Budget | Something needs your answer | is it 5 or 10? |",
        "| Budget | The width needs your answer | today |",
    ] {
        assert_eq!(classify(s).0.len(), 1, "{s}");
    }
}

// Would catch a wake for a line that offers nothing: what the GM is happy with, or an invitation to look (2026-12-25, two false alarms).
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
#[test]
fn a_line_that_leaves_nothing_to_decide_is_no_offer() {
    let offers = |s: &str| !super::sorted(s).1.is_empty();
    assert!(!offers(
        "Half of those 18 are map work, which you're happy to leave open."
    ));
    assert!(!offers(
        "The new folders are there if you want to look around."
    ));
    assert!(offers("I'm happy to leave them open."));
    assert!(offers("If you want to keep it, I'd save the example."));
}
