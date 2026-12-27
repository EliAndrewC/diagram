use std::path::Path;

use serde_json::json;

use crate::Reply;

fn cli(args: &[String]) -> Reply {
    super::cli(args, Path::new("/nonexistent"))
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_streamed_message_counts_once_and_transcripts_fold_together() {
    let dir = crate::checks::scratch("measure-spent");
    let session = dir.join("session.jsonl");
    let agent = dir.join("agent.jsonl");
    let usage = |id: &str, out: i64| {
        format!("{{\"type\":\"assistant\",\"message\":{{\"id\":\"{id}\",\"usage\":{{\"input_tokens\":3,\"cache_creation_input_tokens\":100,\"cache_read_input_tokens\":1000,\"output_tokens\":{out}}}}}}}")
    };
    // The first message is streamed as two records and its output grows. The user record and the one without usage are no calls.
    let lines = [
        usage("a", 5),
        usage("a", 9),
        "{\"type\":\"user\",\"message\":{}}".to_owned(),
        "{\"type\":\"assistant\",\"message\":{\"id\":\"b\"}}".to_owned(),
        "not json".to_owned(),
    ];
    std::fs::write(&session, lines.join("\n")).unwrap();
    // The second transcript has one new message and repeats the session's `a`, which counts once.
    std::fs::write(&agent, [usage("c", 1), usage("a", 9)].join("\n")).unwrap();
    let one = cli(&words(&[&session.display().to_string()]));
    assert_eq!(
        (one.code, one.stdout.as_str()),
        (
            0,
            "{\"calls\":1,\"fresh\":103,\"cache_read\":1000,\"output\":9,\"total\":1112}\n"
        )
    );
    let both = cli(&words(&[
        &session.display().to_string(),
        &agent.display().to_string(),
    ]));
    assert_eq!(
        both.stdout,
        "{\"calls\":2,\"fresh\":206,\"cache_read\":2000,\"output\":10,\"total\":2216}\n"
    );
}

#[test]
fn it_refuses_no_transcript_a_flag_and_a_missing_path() {
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&words(&["--since", "x"])).code, 2);
    let missing = cli(&words(&["/nonexistent/484-t09.jsonl"]));
    assert_eq!(
        (missing.code, missing.stderr.as_str()),
        (
            1,
            "measure spent: no transcript at /nonexistent/484-t09.jsonl\n"
        )
    );
}

// One conversion's transcripts among others: a builder's own session, a fix round's, stages of a defined type, a stand-in's and one with
// no type on record. Catches one found by a mention further down, by an id that opens alike, or outside the checkout's own.
#[test]
fn a_task_s_builders_and_close_out_stages_are_found_and_summed_by_type() {
    let home = crate::checks::scratch("measure-spent-task");
    let light = "-diagram--worktrees-light1/s/subagents/workflows/wf_1";
    let fix = "BUILDER-BRIEF 523 T7 KIND=fix\nread the source notes (/g/l7r-handoffs/522-T5-sources.md) first";
    let stood_in =
        "Read .claude/agents/process-drift.md and act as that agent.\nCLOSE-OUT 522 T5 X drift1";
    let runner = "close-out-runner";
    let brief = "BUILDER-BRIEF 522 T5 KIND=fix\nBlocks: none";
    let cases = [
        ("-diagram--worktrees-b1", "b", brief, "", 1),
        (light, "agent-fix", fix, "builder", 2),
        (light, "agent-a", "CLOSE-OUT 522 T5 X take", runner, 3),
        (light, "agent-b", "CLOSE-OUT 522 T5 X tick", runner, 4),
        (light, "agent-c", stood_in, "general-purpose", 500),
        (light, "agent-d", "CLOSE-OUT 522 T5 X format1", "", 1),
        (light, "agent-like", "CLOSE-OUT 522 T50 X take", runner, 9),
        (
            light,
            "agent-told",
            "Count\nCLOSE-OUT 522 T5 X",
            "claude",
            9,
        ),
        (light, "agent-empty", "", "claude", 9),
        ("-elsewhere", "s", brief, "", 9),
    ];
    for (dir, name, task, kind, out) in cases {
        let path = home.join(dir).join(format!("{name}.jsonl"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let user = json!({"type": "user", "message": {"content": task}});
        let usage = json!({"input_tokens": 1000, "output_tokens": out});
        let spent = json!({"type": "assistant", "message": {"id": name, "usage": usage}});
        std::fs::write(&path, format!("{user}\n{spent}\n")).unwrap();
        if !kind.is_empty() {
            let meta = json!({ "agentType": kind }).to_string();
            std::fs::write(path.with_extension("meta.json"), meta).unwrap();
        }
    }
    let got = super::cli(&words(&["--task", "522", "T5"]), &home);
    let want = format!(
        "| builder | calls | in | cached | out | total |\n|---|---|---|---|---|---|\n\
         | {0}/-diagram--worktrees-b1/b.jsonl | 1 | 1,000 | 0 | 1 | 1,001 |\n\
         | {0}/{light}/agent-fix.jsonl (fix round) | 1 | 1,000 | 0 | 2 | 1,002 |\n\n\
         | agent type | n | calls | in | cached | out | total |\n|---|---|---|---|---|---|---|\n\
         | close-out-runner | 2 | 2 | 2,000 | 0 | 7 | 2,007 |\n\
         | process-drift (general-purpose fallback, 485 T145) | 1 | 1 | 1,000 | 0 | 500 | 1,500 |\n\
         | unknown | 1 | 1 | 1,000 | 0 | 1 | 1,001 |\n\
         | total | 4 | 4 | 4,000 | 0 | 508 | 4,508 |\n\n\
         Builder plus close-out dispatches = 6,511 tokens in 6 calls.\n\
         Working minutes = 0.0: one or more of them at work, a silence over 10 min left out.\n",
        home.display()
    );
    assert_eq!((got.code, got.stdout), (0, want));
    // three transcripts are no task
    assert_eq!(cli(&words(&["/no/a", "/no/b", "/no/c"])).code, 1);
}

// Catches the time a conversion stood waiting counted as work, and two agents at work at once counted twice.
// Asserts GATE_TIME_ATTRIBUTED.clock_read.
#[test]
fn a_task_s_working_minutes_leave_out_its_waits_and_count_an_overlap_once() {
    let home = crate::checks::scratch("measure-spent-minutes");
    let dir = home.join("-diagram--worktrees-light1");
    std::fs::create_dir_all(&dir).unwrap();
    // the builder works 20 min with 10 min commands in them, stands silent to 08:00, then works 1; the close-out's two steps overlap
    let cases = [
        (
            "b",
            "BUILDER-BRIEF 522 T5 KIND=fix",
            &["00:00", "00:10", "00:20", "08:00", "08:01"][..],
        ),
        ("c", "CLOSE-OUT 522 T5 X format1", &["08:30", "08:36"]),
        ("d", "CLOSE-OUT 522 T5 X drift1", &["08:33", "08:39"]),
        ("e", "CLOSE-OUT 522 T50 X take", &["09:00", "09:05"]),
    ];
    for (name, task, times) in cases {
        let mut lines = vec![json!({"type": "user", "message": {"content": task}}).to_string()];
        let record = |t: &&str| json!({"timestamp": format!("2026-12-24T{t}:00.000Z")}).to_string();
        lines.extend(times.iter().map(record));
        std::fs::write(dir.join(format!("{name}.jsonl")), lines.join("\n")).unwrap();
    }
    let got = super::cli(&words(&["--task", "522", "T5"]), &home).stdout;
    assert!(got.contains("\nWorking minutes = 30.0: "), "{got}");
}
