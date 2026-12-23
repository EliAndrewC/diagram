use serde_json::json;

use super::log_pass_at;
use l7r_base::testkit::dir;

fn transcript(lines: &[String]) -> String {
    format!("{}\n", lines.join("\n"))
}

fn line(body: &serde_json::Value) -> String {
    body.to_string()
}

fn sample() -> Vec<String> {
    vec![
        line(
            &json!({"message": {"role": "user", "content": "first line of the prompt | piped\nmore"}, "timestamp": "2026-11-01T00:00:00Z"}),
        ),
        line(
            &json!({"requestId": "r1", "message": {"role": "assistant", "usage": {"input_tokens": 1000, "cache_read_input_tokens": 500, "cache_creation_input_tokens": 100, "output_tokens": 50}}, "timestamp": "2026-11-01T00:00:13Z"}),
        ),
        line(
            &json!({"requestId": "r1", "message": {"usage": {"input_tokens": 1000, "output_tokens": 2500}}}),
        ),
        line(
            &json!({"message": {"id": "m2", "usage": {"output_tokens": 1000}}, "timestamp": null}),
        ),
        "not json".to_owned(),
        line(&json!({"message": {"usage": 3}})),
        line(&json!({"message": {"role": "user", "content": 7}})),
    ]
}

#[test]
fn a_returned_check_logs_one_pass_and_a_second_return_a_second() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("passes");
    let t = g.join("agent.jsonl");
    std::fs::write(&t, transcript(&sample())).unwrap();
    let payload = json!({"agent_type": "quote-check", "agent_id": "ag1", "agent_transcript_path": t.to_string_lossy()});
    let at = 1_762_000_000.0;
    assert!(!log_pass_at(
        &g,
        "returned",
        &json!({"agent_type": "not-a-check", "agent_id": "x", "agent_transcript_path": t.to_string_lossy()}),
        at
    ));
    assert!(!log_pass_at(
        &g,
        "returned",
        &json!({"agent_type": "quote-check", "agent_id": "x"}),
        at
    ));
    assert!(!log_pass_at(
        &g,
        "returned",
        &json!({"agent_type": "quote-check", "agent_id": "x", "agent_transcript_path": "/no/such"}),
        at
    ));
    assert!(log_pass_at(&g, "returned", &payload, at));
    let row: serde_json::Value = serde_json::from_str(
        std::fs::read_to_string(g.join("check-passes.jsonl"))
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(row["check"], json!("quote-check"));
    assert_eq!(row["subject"], json!("first line of the prompt piped"));
    assert_eq!(row["segment"], json!(0));
    assert_eq!(row["wall"], json!("13 s"));
    assert_eq!(row["tokens"], json!("1k in (0k cached) / 3.5k out"));
    assert_eq!(row["date"], json!("2025-11-01"));
    assert!(!log_pass_at(&g, "returned", &payload, at));
    let mut more = sample();
    more.push(line(&json!({"message": {"role": "user", "content": [{"type": "text", "text": "resumed"}]}, "timestamp": "2026-11-01T00:00:20Z"})));
    more.push(line(
        &json!({"message": {"role": "user", "content": [{"type": "tool_result"}]}}),
    ));
    std::fs::write(&t, transcript(&more)).unwrap();
    assert!(log_pass_at(&g, "returned", &payload, at));
    let last: serde_json::Value = serde_json::from_str(
        std::fs::read_to_string(g.join("check-passes.jsonl"))
            .unwrap()
            .lines()
            .last()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        (last["segment"].clone(), last["subject"].clone()),
        (json!(1), json!("first line of the prompt piped"))
    );
    std::fs::write(g.join("check-passes.jsonl"), "not json\n").unwrap();
    assert!(!log_pass_at(&g, "returned", &payload, at));
}

#[test]
fn a_transcript_that_cannot_be_costed_is_not_logged() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("cost-bad");
    let t = g.join("bad.jsonl");
    let payload = json!({"agent_type": "quote-check", "agent_id": "ag", "agent_transcript_path": t.to_string_lossy()});
    std::fs::write(&t, transcript(&[line(&json!({"timestamp": "not-a-date"}))])).unwrap();
    assert!(!log_pass_at(&g, "returned", &payload, 1.0));
    std::fs::write(&t, transcript(&["[1, 2]".to_owned()])).unwrap();
    assert!(!log_pass_at(&g, "returned", &payload, 1.0));
    std::fs::write(
        &t,
        transcript(&[
            line(&json!({"message": 3})),
            line(&json!({"timestamp": "2026-01-01T00:00:00Z"})),
        ]),
    )
    .unwrap();
    assert!(log_pass_at(&g, "returned", &payload, 1.0));
    let row = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    assert!(row.contains("\"subject\": \"\"") && row.contains("\"wall\": \"0 s\""));
}

#[test]
fn only_a_finished_foreground_launch_is_a_pass() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("launched");
    let payload = json!({"tool_response": {"status": "completed", "agentId": "nobody-has-this-id"}, "tool_input": {"subagent_type": "quote-check"}});
    assert!(!log_pass_at(&g, "launched", &payload, 1.0));
    assert!(!log_pass_at(
        &g,
        "launched",
        &json!({"tool_response": {"status": "async_launched"}}),
        1.0
    ));
    assert!(!log_pass_at(&g, "launched", &json!({}), 1.0));
    super::log_pass(&g, "launched", &payload, 1.0);
    let t = g.join("found.jsonl");
    std::fs::write(
        &t,
        transcript(&[
            line(&json!({"timestamp": "2026-01-01T00:00:00Z"})),
            line(&json!({"message": {"role": "user", "content": [{"text": "from parts"}, 4]}})),
        ]),
    )
    .unwrap();
    let found = t.clone();
    let done = |_: &str| Some(found.clone());
    assert!(super::log_pass_found(&g, "launched", &payload, 1.0, &done));
    let logged = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    assert!(logged.contains("\"subject\": \"from parts\""));
    assert!(!log_pass_at(
        &g,
        "launched",
        &json!({"tool_response": 3, "tool_input": 4}),
        1.0
    ));
}

#[test]
fn a_prompt_after_noise_and_two_transcripts_of_one_agent() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("noise");
    let t = g.join("found.jsonl");
    std::fs::write(
        &t,
        transcript(&[
            "not json at first".to_owned(),
            line(&json!({"timestamp": "2026-01-01T00:00:00Z"})),
            line(&json!({"message": {"role": "user", "content": [{"text": "from parts"}, 4]}})),
        ]),
    )
    .unwrap();
    let found = t.clone();
    let done = |_: &str| Some(found.clone());
    let payload = json!({"tool_response": {"status": "completed", "agentId": "x"}, "tool_input": {"subagent_type": "quote-check"}});
    assert!(super::log_pass_found(&g, "launched", &payload, 1.0, &done));
    let odd_input =
        json!({"tool_response": {"status": "completed", "agentId": "x"}, "tool_input": 3});
    assert!(!super::log_pass_found(
        &g, "launched", &odd_input, 1.0, &done
    ));
}

// 485 T121 (e): a close-out's process-drift dispatch is a check whose pass owes its ledger row, as impl-drift's does - T66's
// close-out wrote 3 rows for its 10 dispatches, process-drift's among those the log never kept
#[test]
fn a_returned_process_drift_logs_its_pass() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("process-drift");
    let t = g.join("agent.jsonl");
    std::fs::write(&t, transcript(&sample())).unwrap();
    let payload = json!({"agent_type": "process-drift", "agent_id": "pd1", "agent_transcript_path": t.to_string_lossy()});
    assert!(log_pass_at(&g, "returned", &payload, 1_762_000_000.0));
    let logged = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    assert!(logged.contains("\"check\": \"process-drift\""), "{logged}");
}

// 485 T147: a close-out stage run as general-purpose under 485 T145's fallback is the check it stands in for - its pass logged
// under that type and the close-out's own line, so make ledger-owed SUBJECT= takes it; a stand-in for a type that is no check
// (the runner, verdict-apply), and a general-purpose agent with no such opening, logs nothing
#[test]
fn a_general_purpose_stand_in_for_a_check_logs_the_check_under_its_close_out_line() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("stand-in");
    let t = g.join("agent.jsonl");
    let at = 1_762_000_000.0;
    let ret = |id: &str| json!({"agent_type": "general-purpose", "agent_id": id, "agent_transcript_path": t.to_string_lossy()});
    let opening = |prompt: &str| {
        let mut lines = sample();
        lines[0] = line(
            &json!({"message": {"role": "user", "content": prompt}, "timestamp": "2026-11-01T00:00:00Z"}),
        );
        std::fs::write(&t, transcript(&lines)).unwrap();
    };
    opening("Read .claude/agents/process-format.md and act as that agent.\n\nCLOSE-OUT 485 T136 X format-1\nbody");
    assert!(log_pass_at(&g, "returned", &ret("gp1"), at));
    let logged = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    let ok = logged.contains("\"check\": \"process-format\"")
        && logged.contains("\"subject\": \"CLOSE-OUT 485 T136 X format-1\"");
    assert!(ok, "{logged}");
    opening(
        "Read .claude/agents/verdict-apply.md and act as that agent.\nCLOSE-OUT 485 T136 X apply-1",
    );
    assert!(!log_pass_at(&g, "returned", &ret("gp2"), at));
    opening("Read .claude/agents/process-format.md first, then judge");
    assert!(!log_pass_at(&g, "returned", &ret("gp3"), at));
    opening("Read .claude/agents/process-drift.md and act as that agent.");
    assert!(log_pass_at(&g, "returned", &ret("gp4"), at));
    let last = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    let row: serde_json::Value = serde_json::from_str(last.lines().last().unwrap()).unwrap();
    assert_eq!(
        (row["check"].clone(), row["subject"].clone()),
        (json!("process-drift"), json!(""))
    );
    // a typed check opening so is its own type, never another's
    let typed = json!({"agent_type": "quote-check", "agent_id": "q1", "agent_transcript_path": t.to_string_lossy()});
    opening("Read .claude/agents/process-format.md and act as that agent.\nCLOSE-OUT 485 T136 X format-2");
    assert!(log_pass_at(&g, "returned", &typed, at));
    let last = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
    let row: serde_json::Value = serde_json::from_str(last.lines().last().unwrap()).unwrap();
    assert_eq!(row["check"], json!("quote-check"));
}

// 495 T51: a close-out stage a workflow started has its task behind the harness's frame line (trial 7, 2026-12-19: every pass logged
// under that line, so SUBJECT="CLOSE-OUT ..." took none); its pass is logged under the task's own first line, a stand-in's under the
// line after its opening, and a relay of the user's request before it passed over. A prompt with no frame stays as it was.
#[test]
fn a_workflow_agent_is_logged_under_its_task_past_the_harness_frame() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
    let g = dir("framed");
    let t = g.join("agent.jsonl");
    let at = 1_762_000_000.0;
    let frame = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime by a workflow script. The computed task text follows:";
    let relay =
        "[Workflow harness \u{2014} user request] The harness relays the user request:\n  go";
    let opening = |prompts: &[String]| {
        let mut lines = sample();
        lines.splice(
            0..1,
            prompts
                .iter()
                .map(|p| line(&json!({"message": {"role": "user", "content": p}, "timestamp": "2026-11-01T00:00:00Z"}))),
        );
        std::fs::write(&t, transcript(&lines)).unwrap();
    };
    let last = || -> serde_json::Value {
        let log = std::fs::read_to_string(g.join("check-passes.jsonl")).unwrap();
        serde_json::from_str(log.lines().last().unwrap()).unwrap()
    };
    let ret = |kind: &str, id: &str| json!({"agent_type": kind, "agent_id": id, "agent_transcript_path": t.to_string_lossy()});
    opening(&[format!(
        "{frame}\n  CLOSE-OUT 495 T46 X format1\n  Read the bundle."
    )]);
    assert!(log_pass_at(
        &g,
        "returned",
        &ret("process-format", "w1"),
        at
    ));
    assert_eq!(last()["subject"], json!("CLOSE-OUT 495 T46 X format1"));
    opening(&[
        relay.to_owned(),
        format!("{frame}\n  Read .claude/agents/process-drift.md and act as that agent.\n  CLOSE-OUT 495 T46 X drift1"),
    ]);
    assert!(log_pass_at(
        &g,
        "returned",
        &ret("general-purpose", "w2"),
        at
    ));
    assert_eq!(
        (last()["check"].clone(), last()["subject"].clone()),
        (json!("process-drift"), json!("CLOSE-OUT 495 T46 X drift1"))
    );
    opening(&["CLOSE-OUT 495 T46 X format2".to_owned()]);
    assert!(log_pass_at(
        &g,
        "returned",
        &ret("process-format", "w3"),
        at
    ));
    assert_eq!(last()["subject"], json!("CLOSE-OUT 495 T46 X format2"));
}
