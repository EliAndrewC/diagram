use serde_json::json;

use super::cli;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// trial 7's close-out (495 T46): a typed stage's task behind the harness's frame, a stand-in's behind a relay too, a plain prompt, a
// transcript with no user record and none at all
#[test]
fn each_transcript_gives_its_task_head_past_the_harness_frame() {
    let dir = crate::checks::scratch("measure-prompt-head");
    let user = |content: serde_json::Value| {
        json!({"type": "user", "message": {"content": content}}).to_string()
    };
    let frame = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime. The computed task text follows:";
    let put = |name: &str, lines: &[String]| {
        let p = dir.join(name);
        std::fs::write(&p, lines.join("\n")).unwrap();
        p.display().to_string()
    };
    let typed = put(
        "typed.jsonl",
        &[
            "not json".to_owned(),
            user(json!(format!(
                "{frame}\n  CLOSE-OUT 495 T46 X format1\n  Read | it"
            ))),
        ],
    );
    let stand_in = put(
        "stand-in.jsonl",
        &[
            user(json!(
                "[Workflow harness \u{2014} user request] relayed:\n  go"
            )),
            user(
                json!([{"type": "text", "text": format!("{frame}\n  Read .claude/agents/process-drift.md and act as that agent.\n\n  CLOSE-OUT 495 T46 X drift1")}]),
            ),
        ],
    );
    let plain = put(
        "plain.jsonl",
        &[user(json!("BUILDER-BRIEF 495 T51 KIND=fix"))],
    );
    let none = put(
        "none.jsonl",
        &[json!({"type": "assistant"}).to_string(), user(json!(5))],
    );
    let missing = dir.join("missing.jsonl").display().to_string();
    let got = cli(&words(&[&typed, &stand_in, &plain, &none, &missing]));
    assert_eq!(got.code, 0);
    assert_eq!(
        got.stdout,
        format!(
            "{typed}\tCLOSE-OUT 495 T46 X format1\tRead it\n\
             {stand_in}\tRead .claude/agents/process-drift.md and act as that agent.\tCLOSE-OUT 495 T46 X drift1\n\
             {plain}\tBUILDER-BRIEF 495 T51 KIND=fix\t\n\
             {none}\t\t\n\
             {missing}\t\t\n"
        )
    );
    for bad in [&[][..], &["--x"][..]] {
        let r = cli(&words(bad));
        assert_eq!(
            (r.code, r.stderr.as_str()),
            (
                2,
                "usage: l7r-gate measure prompt-head <transcript.jsonl> ...\n"
            )
        );
    }
}
