// The writer's blindness held at intake: a set is refused whose writer's transcript shows a tool input naming the decision's
// directory or a `nested_memory` attachment of a file under it, the harness having put its CLAUDE.md in view.

use std::path::Path;

use super::super::{step, Step, WRITER};
use super::{at, ident, quiz, QUESTIONS};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{held, put};

// A writer's transcript `id` under `out`'s transcripts, of type `kind`, its prompt naming `out`'s writer bundle and then `lines`.
pub(super) fn writer_transcript(out: &Path, id: &str, kind: &str, lines: &[String]) {
    let prompt = serde_json::json!({"type": "user", "message": {"role": "user", "content": format!(
        "Read {}", out.join("writer/bundle.md").display()
    )}});
    let mut text = format!("{prompt}\n");
    for l in lines {
        text.push_str(l);
        text.push('\n');
    }
    put(
        out,
        &format!("transcripts/p/s/subagents/agent-{id}.jsonl"),
        &text,
    );
    put(
        out,
        &format!("transcripts/p/s/subagents/agent-{id}.meta.json"),
        &serde_json::json!({"agentType": kind}).to_string(),
    );
}

// A tool call of `name` with `input`, as the harness writes it in an assistant message.
fn call(name: &str, input: &serde_json::Value) -> String {
    serde_json::json!({"type": "assistant", "message": {"role": "assistant", "content": [
        {"type": "text", "text": "reading"},
        {"type": "tool_use", "id": "t1", "name": name, "input": input}
    ]}})
    .to_string()
}

// A `nested_memory` attachment of `path`, as the harness writes one when a read lands under a folder with a CLAUDE.md.
fn attached(path: &str) -> String {
    serde_json::json!({"type": "attachment", "attachment": {"type": "nested_memory", "path": path,
        "content": {"path": path, "type": "Project", "content": "# card"}}})
    .to_string()
}

fn taken(root: &Path) -> bool {
    quiz(root, "SOME_RULE").join("questions.md").exists()
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.writer_saw_no_file.
#[test]
fn a_set_whose_writer_read_the_decision_s_directory_or_had_its_card_attached_is_refused() {
    let root = held("dq-blind");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    let s = "2026-12-11T10-00-00Z";
    step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    put(&out, "writer/questions.md", QUESTIONS);
    let card = format!("/diagram/.worktrees/coordinator/{DIR}/SOME_RULE/CLAUDE.md");
    for (lines, why) in [
        (
            vec![call(
                "Bash",
                &serde_json::json!({"command": format!("ls -R {DIR}/SOME_RULE; cat {DIR}/SOME_RULE/CLAUDE.md")}),
            )],
            "Bash input names docs/process/SOME_RULE",
        ),
        (
            vec![call("Read", &serde_json::json!({"file_path": card}))],
            "Read input names docs/process/SOME_RULE",
        ),
        (
            // a name inside a list of the input is searched as well
            vec![call(
                "Grep",
                &serde_json::json!({"paths": ["src", format!("{DIR}/SOME_RULE/why.md")]}),
            )],
            "Grep input names docs/process/SOME_RULE",
        ),
        (
            vec![attached(&card)],
            "had docs/process/SOME_RULE/CLAUDE.md attached",
        ),
        (
            // the directory itself, not only a file under it
            vec![call(
                "Grep",
                &serde_json::json!({"paths": ["src", format!("{DIR}/SOME_RULE")]}),
            )],
            "Grep input names docs/process/SOME_RULE",
        ),
    ] {
        writer_transcript(&out, "dirty", WRITER, &lines);
        let refused = step(&at(&root, "SOME_RULE", &out, s, None)).expect_err(why);
        assert!(
            refused.contains(why) && refused.contains("agent-dirty.jsonl"),
            "{why}: {refused}"
        );
        assert!(
            refused.contains("dispatch a fresh question-writer"),
            "{refused}"
        );
        assert!(!taken(&root) && out.join("writer/questions.md").exists());
    }
    // another ident's directory, a longer name, and the docs index attached are no sight of this one's directory
    writer_transcript(
        &out,
        "dirty",
        WRITER,
        &[
            call(
                "Read",
                &serde_json::json!({"file_path": format!("{DIR}/SOME_RULE_TWO/CLAUDE.md")}),
            ),
            attached("/diagram/docs/process/CLAUDE.md"),
            "not json".to_owned(),
        ],
    );
    let said = step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    assert!(said.contains("questions.md taken in"), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.writer_saw_no_file.
#[test]
fn the_writer_is_the_agent_named_else_the_newest_of_its_type_naming_the_bundle_and_none_is_refused()
{
    let root = held("dq-blind-named");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    let s = "2026-12-11T10-00-00Z";
    let none = root.join("no-transcripts");
    let bare = |transcripts: &Path, writer: Option<&'static str>| -> Step<'_> {
        Step {
            transcripts: transcripts.to_path_buf(),
            writer,
            ..at(&root, "SOME_RULE", &out, s, None)
        }
    };
    step(&bare(&none, None)).unwrap();
    put(&out, "writer/questions.md", QUESTIONS);
    // no transcript of the writer's type names this bundle: a general-purpose agent, or a writer of another bundle, is no writer of
    // this one
    writer_transcript(&none, "other", "general-purpose", &[]);
    let refused = step(&bare(&none, None)).unwrap_err();
    assert!(
        refused.contains("transcript under") && refused.contains("WRITER=<agent id>"),
        "{refused}"
    );
    // named: its transcript read whatever its type, a number in its input no string to search
    writer_transcript(
        &out,
        "dirty",
        WRITER,
        &[attached(&format!("{DIR}/SOME_RULE/CLAUDE.md"))],
    );
    let transcripts = out.join("transcripts");
    let lost = step(&bare(&transcripts, Some("ghost"))).unwrap_err();
    assert!(
        lost.contains("no transcript for the writer's agent ghost"),
        "{lost}"
    );
    std::fs::create_dir_all(transcripts.join("p/s/subagents/agent-dir.jsonl")).unwrap();
    let unread = step(&bare(&transcripts, Some("dir"))).unwrap_err();
    assert!(unread.contains("cannot be read"), "{unread}");
    writer_transcript(
        &out,
        "named",
        "general-purpose",
        &[call("Read", &serde_json::json!({"limit": 5}))],
    );
    let said = step(&bare(&transcripts, Some("named"))).unwrap();
    assert!(said.contains("questions.md taken in"), "{said}");
}
