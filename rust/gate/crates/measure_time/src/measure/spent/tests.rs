use super::cli;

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
