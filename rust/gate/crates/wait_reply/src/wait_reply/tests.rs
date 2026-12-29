// An agent's reply awaited by its form: an interim stop ("I'll wait for the background task's completion notification.") is no reply in
// any form, and each form's closing line is one. The agent files that dispatch or reply must name the wait, and the reviewers' the rule
// against ending a turn on one's own background work.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use super::{await_new_reply, await_reply, cli, final_reply, Form};

fn said(id: &str, text: &str) -> String {
    json!({"type": "assistant", "message": {"id": id, "content": [{"type": "text", "text": text}]}})
        .to_string()
}

fn used(id: &str) -> String {
    json!({"type": "assistant", "message": {"id": id, "content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}).to_string()
}

const INTERIM: &str = "I'll wait for the background task's completion notification.";
const CHANGES: &str = "1. FR-003 says X; it should say Y.\n\nCHANGES REQUIRED\n1. FR-003: say Y.";
const AMENDED: &str = "COMMIT: 0123abc 468: FR-003 says Y\nCHANGED: FR-003 - says Y\nCHECKS: stale-terms clean, spec-lint clean\nNOT SETTLED: nothing\nNEXT: spec-fidelity on 0123abc";

fn transcript(last: &str) -> String {
    [
        used("m1"),
        said("m2", INTERIM),
        used("m3"),
        said("m4", last),
    ]
    .join("\n")
}

#[test]
fn an_interim_stop_is_no_reply_in_any_form() {
    let interim = [used("m1"), said("m2", INTERIM)].join("\n");
    for form in [Form::Verdict, Form::SpecFidelity, Form::SpecAmend] {
        assert_eq!(final_reply(&interim, form), None, "{form:?}");
        assert_eq!(final_reply("", form), None, "{form:?}");
    }
}

#[test]
fn spec_fidelity_replies_by_a_line_its_verdict_word_opens() {
    assert_eq!(
        final_reply(&transcript(CHANGES), Form::SpecFidelity).as_deref(),
        Some(CHANGES)
    );
    for closing in [
        "All items resolved.\n\nFAITHFUL",
        "**FAITHFUL**",
        "## Verdict: `CHANGES REQUIRED`\n1. x",
        "- NOT-REVIEWABLE: FR-2's figure has no source",
        "VERDICT: FAITHFUL",
    ] {
        let got = final_reply(&transcript(closing), Form::SpecFidelity);
        assert_eq!(got.as_deref(), Some(closing), "{closing}");
    }
    // the words inside a sentence are no verdict: an interim plan names them
    let musing = "Once the run ends I will return FAITHFUL or CHANGES REQUIRED.";
    assert_eq!(final_reply(&transcript(musing), Form::SpecFidelity), None);
    // a verdict in an earlier message is not the reply while a later one holds none
    let later = [said("m1", CHANGES), said("m2", INTERIM)].join("\n");
    assert_eq!(final_reply(&later, Form::SpecFidelity), None);
    // the other forms' closing lines are not spec-fidelity's
    assert_eq!(final_reply(&transcript(AMENDED), Form::SpecFidelity), None);
}

#[test]
fn spec_amend_and_the_tier_review_reply_by_their_own_lines_and_a_streamed_message_is_joined() {
    assert_eq!(
        final_reply(&transcript(AMENDED), Form::SpecAmend).as_deref(),
        Some(AMENDED)
    );
    let unsettled = "NOT SETTLED: the GM's words name two rates";
    assert_eq!(
        final_reply(&transcript(unsettled), Form::SpecAmend).as_deref(),
        Some(unsettled)
    );
    assert_eq!(final_reply(&transcript(CHANGES), Form::SpecAmend), None);
    let streamed = [
        used("m1"),
        said("m2", "OPEN f110 | stops: no"),
        said("m2", "VERDICT: FINDINGS\nSTOPS: no"),
    ]
    .join("\n");
    assert_eq!(
        final_reply(&streamed, Form::Verdict).as_deref(),
        Some("OPEN f110 | stops: no\n\nVERDICT: FINDINGS\nSTOPS: no")
    );
    assert_eq!(final_reply(&transcript(CHANGES), Form::Verdict), None);
    // a record with no id stands alone
    let bare =
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": AMENDED}]}})
            .to_string();
    assert_eq!(
        final_reply(&bare, Form::SpecAmend).as_deref(),
        Some(AMENDED)
    );
}

#[test]
fn the_reply_is_saved_whole_once_it_comes_and_owed_with_the_command_again_until_then() {
    let dir = karo_gate_core::ci::fixtures::scratch("wait-reply");
    let out = dir.path().join("agent.output");
    let reply = dir.path().join("deep/round-1.md");
    let zero = Duration::ZERO;
    // a wait reads the transcript again each step until its bound
    let tick = Duration::from_millis(1);
    assert_eq!(
        await_reply(&out, &reply, Form::SpecAmend, tick, tick)
            .unwrap()
            .1,
        3
    );
    // not yet written, then interim: owed, exit 3, the same command named
    let (said_, code) = await_reply(&out, &reply, Form::SpecFidelity, zero, zero).unwrap();
    assert_eq!(code, 3, "{said_}");
    let named = said_.contains("not yet written") && said_.contains("run the same command again");
    assert!(named, "{said_}");
    std::fs::write(&out, [used("m1"), said("m2", INTERIM)].join("\n")).unwrap();
    let (said_, code) = await_reply(&out, &reply, Form::SpecFidelity, zero, zero).unwrap();
    assert_eq!(code, 3, "{said_}");
    let idle = said_.contains(INTERIM) && said_.contains("unchanged for 0 min");
    assert!(idle, "{said_}");
    assert!(!reply.exists());
    // the reply: saved whole, its directory made
    std::fs::write(&out, transcript(CHANGES)).unwrap();
    let (said_, code) = await_reply(&out, &reply, Form::SpecFidelity, zero, zero).unwrap();
    assert_eq!(code, 0, "{said_}");
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{CHANGES}\n")
    );
    assert!(said_.contains(&reply.display().to_string()), "{said_}");
    // a reply's file that cannot be written is an error
    let blocked = dir.path().join("agent.output/x.md");
    assert!(await_reply(&out, &blocked, Form::SpecFidelity, zero, zero).is_err());
    // a reply path with no directory part: nothing to make, and the write itself refused
    assert!(await_reply(&out, Path::new(""), Form::SpecFidelity, zero, zero).is_err());
    // a record that is no assistant's (the user's, a tool result) is read past
    let user = json!({"type": "user", "message": {"content": "go"}}).to_string();
    let with_user = format!("{}\n{user}", transcript(CHANGES));
    assert_eq!(
        final_reply(&with_user, Form::SpecFidelity).as_deref(),
        Some(CHANGES)
    );
}

#[test]
fn the_command_line_names_the_form_and_refuses_an_unknown_one() {
    let dir = karo_gate_core::ci::fixtures::scratch("wait-reply-cli");
    let out = dir.path().join("a.output");
    std::fs::write(&out, transcript(AMENDED)).unwrap();
    let reply = dir.path().join("r.md");
    let args = |form: &str| {
        [
            form,
            &out.display().to_string(),
            &reply.display().to_string(),
        ]
        .map(str::to_owned)
    };
    let done = cli(&args("spec-amend"));
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{AMENDED}\n")
    );
    for name in ["verdict", "spec-fidelity", "spec-amend"] {
        assert!(Form::named(name).is_some(), "{name}");
    }
    let bad = cli(&args("faithful"));
    assert_eq!(bad.code, 2);
    assert!(
        bad.stderr.contains("verdict|spec-fidelity|spec-amend"),
        "{}",
        bad.stderr
    );
    assert_eq!(cli(&[]).code, 2);
    let unwritable = cli(&[
        "spec-amend".to_owned(),
        out.display().to_string(),
        out.join("r.md").display().to_string(),
    ]);
    assert_eq!(unwritable.code, 1, "{}", unwritable.stderr);
}

fn agent(name: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    std::fs::read_to_string(Path::new(&root).join(".claude/agents").join(name)).unwrap()
}

#[test]
fn spec_cycle_waits_for_each_reply_in_its_own_turn_and_promises_no_foreground() {
    let text = agent("spec-cycle.md");
    for wait in [
        "make wait-reply FORM=spec-amend",
        "make wait-reply FORM=spec-fidelity",
    ] {
        assert!(text.contains(wait), "spec-cycle.md lost `{wait}` (468 T33)");
    }
    let foreground = text.contains("in the FOREGROUND");
    assert!(!foreground, "spec-cycle.md: a foreground promise (468 T33)");
}

#[test]
fn a_reviewer_finishes_its_verdict_in_its_own_turn() {
    for name in ["spec-fidelity.md", "spec-fidelity-verify.md"] {
        let text = agent(name);
        let rule = text.contains("Finish your verdict in your own turn");
        let wait = text.contains("timeout 170 tail --pid=");
        assert!(rule && wait, "{name} lost its in-turn rule (468 T34)");
    }
}

// A later round resumes the round-1 spec-amend (`SendMessage`), whose transcript already ends in round 1's `COMMIT:` reply; the resume's
// own prompt lands there up to about 20 s after the send. Without the reply saved for the previous prompt (`PRIOR`), that stale reply
// would come back at once as the new one.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.earlier_reply_skipped.
#[test]
fn a_resumed_agents_earlier_reply_is_owed_until_a_new_one_follows_it() {
    let dir = karo_gate_core::ci::fixtures::scratch("wait-reply-resumed");
    let out = dir.path().join("agent.output");
    let prior = dir.path().join("r1-amend.md");
    let reply = dir.path().join("r2-amend.md");
    std::fs::write(&prior, format!("{AMENDED}\n")).unwrap();
    let args = [
        "spec-amend".to_owned(),
        out.display().to_string(),
        reply.display().to_string(),
        prior.display().to_string(),
    ];
    // the resume's prompt not yet written, then written, then an interim stop: round 1's reply is owed, not saved
    let resumed = json!({"type": "user", "message": {"content": "apply this spec-fidelity verdict, round 1"}}).to_string();
    let stages = [
        transcript(AMENDED),
        format!("{}\n{resumed}", transcript(AMENDED)),
        format!(
            "{}\n{resumed}\n{}",
            transcript(AMENDED),
            said("m5", INTERIM)
        ),
    ];
    // each owed stage is asked with no wait: `cli` would wait its real 160 s on each
    let zero = Duration::ZERO;
    for stage in &stages {
        std::fs::write(&out, stage).unwrap();
        let owed = await_new_reply(&out, &reply, Form::SpecAmend, Some(&prior), zero, zero);
        let (said_, code) = owed.unwrap();
        assert_eq!(code, 3, "{said_}");
        assert!(!reply.exists());
    }
    // without PRIOR, round 1's reply is taken at once as round 2's
    std::fs::write(&out, &stages[1]).unwrap();
    let stale = cli(&args[..3]);
    assert_eq!(stale.code, 0, "{}{}", stale.stdout, stale.stderr);
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{AMENDED}\n")
    );
    // round 2's own reply is saved whole
    let second = "COMMIT: 4567def 468: FR-004 says Z\nNOT SETTLED: nothing";
    let next = format!("{}\n{resumed}\n{}", transcript(AMENDED), said("m6", second));
    std::fs::write(&out, next).unwrap();
    let done = cli(&args);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{second}\n")
    );
    // a PRIOR that cannot be read is the dispatcher's error, never a wait
    let missing = [
        args[0].clone(),
        args[1].clone(),
        args[2].clone(),
        dir.path().join("none.md").display().to_string(),
    ];
    let lost = cli(&missing);
    assert_eq!(lost.code, 1, "{}", lost.stdout);
    assert!(
        lost.stderr.contains("cannot read the prior reply"),
        "{}",
        lost.stderr
    );
}

// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept.
#[test]
fn spec_cycle_resumes_its_round_one_spec_amend_and_says_its_fallback() {
    let text = agent("spec-cycle.md");
    let tools = text
        .lines()
        .find(|l| l.starts_with("tools:"))
        .unwrap_or_default();
    let sends = tools.contains("SendMessage");
    assert!(sends, "spec-cycle.md's tools lack SendMessage: {tools}");
    for needed in ["SendMessage", "PRIOR=", "FALLBACK"] {
        let has = text.contains(needed);
        assert!(has, "spec-cycle.md lost `{needed}` (477 T390)");
    }
    let fresh = text.contains("Each round's\n  `spec-amend` is a FRESH dispatch");
    assert!(!fresh, "spec-cycle.md: each round's spec-amend fresh");
}

// Without a form for a plan review (`spec-fidelity` MODE 4, which replies `CLEAR` or `BLOCKED`), a builder could only sleep a fixed time,
// which often runs on well after the reply has come. `FORM=plan-review` ends the wait as soon as the verdict line is read.
#[test]
fn a_plan_reviews_verdict_ends_the_wait_the_moment_it_lands() {
    let dir = karo_gate_core::ci::fixtures::scratch("wait-reply-plan-review");
    let out = dir.path().join("review.output");
    let reply = dir.path().join("477-t407-review.md");
    let args = [
        "plan-review".to_owned(),
        out.display().to_string(),
        reply.display().to_string(),
    ];
    for closing in [
        "**Verdict: CLEAR.** The one changed block of feature 477's plan, T352, makes 9 decisions.",
        "Recorded.\n\nBLOCKED - D3 narrows FR-002",
        "## Verdict: `CLEAR`",
    ] {
        std::fs::write(&out, transcript(closing)).unwrap();
        let at = std::time::Instant::now();
        let done = cli(&args);
        assert_eq!(done.code, 0, "{closing}: {}{}", done.stdout, done.stderr);
        let quick = at.elapsed() < Duration::from_secs(2);
        assert!(quick, "{closing}");
        let saved = std::fs::read_to_string(&reply).unwrap();
        assert_eq!(saved, format!("{closing}\n"));
    }
    // an interim plan that names the words, and another form's reply, are no verdict
    let musing = "I will record CLEAR or BLOCKED once the bundle is read.";
    let form = Form::named("plan-review").expect("plan-review is a form");
    for other in [musing, INTERIM, AMENDED] {
        assert_eq!(final_reply(&transcript(other), form), None, "{other}");
    }
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn a_builder_waits_on_its_plan_review_by_its_reply_never_a_fixed_sleep() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let rules = std::fs::read_to_string(root.join("docs/instructions/builder/common.md")).unwrap();
    let wait = rules.contains("make wait-reply FORM=plan-review OUTPUT=");
    assert!(wait, "common.md lost the plan review's wait (477 T407)");
    let sleep = rules.contains("never a fixed sleep");
    assert!(sleep, "common.md lost the fixed sleep's refusal (477 T407)");
}

// A plan review's final message names its verdict in the middle of a sentence as often as it opens a line with it, and a wait that saw
// only the second would run its full time on a finished review. Each wording below is one reviewers used: a bold verdict word anywhere in
// a line, or the line `make plan-verdict` prints, quoted. A line with both words in bold, or with a plain one in mid-sentence, is still
// no verdict.
#[test]
fn a_plan_reviews_verdict_named_mid_sentence_ends_the_wait() {
    let form = Form::named("plan-review").expect("plan-review is a form");
    for closing in [
        "I recorded **CLEAR** for all 4 blocks of feature 477's plan.",
        "The verdict is **CLEAR**: the two changed T35 blocks of feature 483's plan stay within what the GM asked.",
        "I've recorded a **CLEAR** verdict for both changed T54 blocks of feature 483's plan.",
        "The plan review for T342 is **CLEAR**: none of its five decisions narrows what was asked.",
        "The verdict is **BLOCKED**, and it is recorded (14 decisions, 1 narrowing, ruled NOT LEGITIMATE).",
        "I recorded it with `make plan-verdict F=477 BLOCKS=1`, which answered: `plan-verdict: CLEAR recorded for 1 block(s) of 477-lane-builder-followups's plan (13 decision(s))`.",
    ] {
        let saved = final_reply(&transcript(closing), form);
        assert_eq!(saved.as_deref(), Some(closing));
    }
    for musing in [
        "I will record **CLEAR** or **BLOCKED** once the bundle is read.",
        "**Decisions carried over unchanged from round 3's CLEAR:**",
        "- **Earlier verdict:** the earlier CLEAR on T02 (round 1, 17 decisions) is not touched by these blocks.",
    ] {
        assert_eq!(final_reply(&transcript(musing), form), None, "{musing}");
    }
}

// A verdict that stands behind the name of what was judged, inside one bold span or in plain words, was missed, and the wait ran its full
// time on a reply already in: 44 of 1,857 plan reviews in the 14 days to 2026-12-25. Each closing below is one a reviewer wrote. The
// others name another verdict in passing, a word that only begins as one, or both words, and must stay no verdict.
#[test]
fn a_plan_reviews_verdict_behind_the_tasks_name_ends_the_wait() {
    let form = Form::named("plan-review").expect("plan-review is a form");
    for closing in [
        "**S1783, round 2: CLEAR.**",
        "**MODE 4 verdict: CLEAR**, recorded for feature 503, T84.",
        "**MODE 4 verdict for S1751: BLOCKED.** I recorded it: 17 decisions, 4 of them narrowing.",
        "**T12's verdict is CLEAR**, recorded for feature 528.",
        "The verdict is CLEAR. Both changed T98 blocks stay within what the task asked for.",
        "The plan verdict for **485 T51 is CLEAR**, and it is recorded with 5 decisions.",
        "**The plan blocks for 500 T06 are BLOCKED.** I recorded the verdict for all 3 blocks.",
        "**The plan review for feature 477, task T615, came back CLEAR**, and I recorded it.",
        "**T10's plan review is recorded as CLEAR** for both blocks.",
    ] {
        let saved = final_reply(&transcript(closing), form);
        assert_eq!(saved.as_deref(), Some(closing));
    }
    for other in [
        "The verdict is CLEAR or BLOCKED once the bundle is read.",
        "**What changed since round 1's CLEAR**",
        "- **The plan's recorded CLEAR no longer covers one block.** Item 6 edited it.",
        "**Aside, not a finding.** The old file is untracked: BLOCKED is what it records.",
        "What is CLEARED first: the scratch files.",
        "The knob reads mode:CLEAR for now.",
    ] {
        assert_eq!(final_reply(&transcript(other), form), None, "{other}");
    }
}

// A drafter's open items (`FOR REVIEW:`) go to the round's reviewer, whose `RULED` and `NOT RULABLE` lines precede its verdict word: the
// reviewer's reply is still closed by its verdict word alone, and the drafter's report that holds such items is still in its form.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.open_items_ruled_in_round.
#[test]
fn a_drafters_open_items_go_to_the_reviewer_and_its_rulings_close_no_reply() {
    let ruled = "RULED 1: the record's page says 12; FR-003 keeps it.\nNOT RULABLE 2: the GM's words are silent on the rate.";
    assert_eq!(final_reply(&transcript(ruled), Form::SpecFidelity), None);
    let verdict = format!("{ruled}\n\nFAITHFUL");
    let got = final_reply(&transcript(&verdict), Form::SpecFidelity);
    assert_eq!(got.as_deref(), Some(verdict.as_str()));
    let report =
        "COMMIT: 0123abc 486: FR-003\nFOR REVIEW: 1. the figure, re-count it\nNOT SETTLED: nothing";
    let amended = final_reply(&transcript(report), Form::SpecAmend);
    assert_eq!(amended.as_deref(), Some(report));
    let pins = [
        ("spec-amend.md", "FOR REVIEW: <each open item"),
        ("spec-cycle.md", "THE DRAFTER'S OPEN ITEMS"),
        ("spec-cycle.md", "NOT RULABLE: <the reviewer's line"),
        (
            "spec-cycle.md",
            "rule each before your verdict word, a line RULED <n>:",
        ),
        ("spec-fidelity-verify.md", "THE DRAFTER'S OPEN ITEMS"),
    ];
    for (name, pin) in pins {
        let has = agent(name).contains(pin);
        assert!(has, "{name} lost `{pin}` (477 T508)");
    }
    let stops = agent("spec-amend.md").contains("NOT SETTLED line for the session");
    assert!(!stops, "disputed item stops it (477 T508)");
}

// Agents waited on by hand, a close-out's and a decision quiz's, are each known by their own reply form (the saved workflow waits on
// none): `process-format`'s count line, `process-drift`'s, the claims triage's `TOUCHES`/`NONE` lines, the round arbiter's JSON ruling,
// the decision quiz's report line and a fix round builder's `STATE:` headline. An interim stop of any of them is no reply.
#[test]
fn the_close_out_cycle_waits_on_each_of_its_agents_by_its_reply_form() {
    let cases = [
        ("process-format", "BUNDLE: /x/b.md\nprocess-format: NO_POLLING - 2 finding(s)\nBROKEN why.md ..."),
        ("process-drift", "process-drift: 6 claims - IN-STEP 5, DRIFTED 1\nVERDICT k IN-STEP - ok"),
        ("claims-triage", "TOUCHES a.rs::x - the waiter block"),
        ("claims-triage", "NONE"),
        ("round-arbiter", "{\"ruling\": \"accept\", \"why\": \"w\", \"what\": \"x\", \"reviewer\": \"upheld\"}"),
        ("round-arbiter", "{\n  \"ruling\": \"continue\",\n  \"why\": \"w\"\n}"),
        ("decision-quiz", "decision-quiz: 12 answered, 2 cannot tell - /x/answers/reader.md"),
        ("builder", "STATE: 485 T60; STOP POINT met; handed in: task/485-T60 abc\nFOR THE SESSION: nothing owed\n/x/485-T60.md"),
    ];
    let interim = [used("m1"), said("m2", INTERIM)].join("\n");
    for (name, reply) in cases {
        let form = Form::named(name).expect("a close-out form (485 T56)");
        let (got, early) = (
            final_reply(&transcript(reply), form),
            final_reply(&interim, form),
        );
        assert_eq!(got.as_deref(), Some(reply), "{name}");
        assert_eq!(early, None, "{name}");
    }
    // a word in passing closes none of them: an interim plan names what it waits for
    let musing = "I will reply NONE or TOUCHES once the process-format: run and the ruling are in; STATE: later.";
    for name in [
        "process-format",
        "process-drift",
        "claims-triage",
        "round-arbiter",
        "decision-quiz",
        "builder",
    ] {
        let form = Form::named(name).expect("a close-out form (485 T56)");
        assert_eq!(final_reply(&transcript(musing), form), None, "{name}");
    }
    assert!(Form::NAMES.contains(
        "process-format|process-drift|claims-triage|round-arbiter|decision-quiz|builder"
    ));
}

// The quiz agents' files must name the report line that a hand run's wait on them closes on. The saved workflow
// `.claude/workflows/close-out.js` waits on no reply, since each agent() returns its structured verdict: it dispatches each of the
// close-out's types by its literal name, takes the task in first and runs no decision quiz.
#[test]
fn the_close_out_workflow_dispatches_each_agent_and_the_quiz_agents_their_report_line() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let script = std::fs::read_to_string(root.join(".claude/workflows/close-out.js")).unwrap();
    for typ in [
        "process-format",
        "verdict-apply",
        "fix-reader",
        "claims-triage",
        "process-drift",
        "round-arbiter",
        "builder",
        "close-out-runner",
        "spec-fidelity",
    ] {
        let call = format!("agentType: '{typ}'");
        assert!(script.contains(&call), "close-out.js lacks {call}");
    }
    assert!(!script.contains("decision-quiz"));
    let take = script.find("make procedure-take F=${F} T=${T}").unwrap();
    assert!(take < script.find("make process-format-bundle").unwrap());
    // a run after the first is built from the last run's verdict, so that it judges the changes since and that verdict's BROKEN items alone
    assert!(script.contains(" PREVIOUS=${verdictFile(runNo - 1)}"));
    assert!(!root.join(".claude/agents/close-out-cycle.md").exists());
    for name in [
        "decision-quiz-writer.md",
        "decision-quiz-reader.md",
        "decision-quiz-grader.md",
    ] {
        let says = agent(name).contains("`decision-quiz: ");
        assert!(says, "{name}: no report line (485 T56)");
    }
}

// A close-out run by hand waits on the verdict-apply step by its report line, `verdict-apply: <IDENT> - ...`, which the agent's file must
// name; a sentence naming it in passing closes nothing.
#[test]
fn the_close_out_cycle_waits_on_the_verdict_apply_step_by_its_report_line() {
    let form = Form::named("verdict-apply").expect("the apply step's form (485 T132)");
    let reply = "verdict-apply: NO_POLLING - 2 applied, 0 set aside; committed abc1234";
    let interim = [used("m1"), said("m2", INTERIM)].join("\n");
    assert_eq!(
        final_reply(&transcript(reply), form).as_deref(),
        Some(reply)
    );
    assert_eq!(final_reply(&interim, form), None);
    let musing = "I will reply with the verdict-apply: line once the edits are made.";
    assert_eq!(final_reply(&transcript(musing), form), None);
    assert!(Form::NAMES.contains("|verdict-apply|"));
    assert!(agent("verdict-apply.md").contains("`verdict-apply: <IDENT> - "));
    // the saved workflow dispatches the apply step as a typed stage of its own
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let script = std::fs::read_to_string(root.join(".claude/workflows/close-out.js")).unwrap();
    assert!(script.contains("agentType: 'verdict-apply'"));
}

mod workflow;
