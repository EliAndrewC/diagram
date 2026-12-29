// The quiz's agents are defined types: each role the step names dispatches a type of `.claude/agents/`, and each type's file
// carries the tools its work wants and the model and effort of its row in `.settings/agent-models.json`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::super::{Reader, GRADER, READER, WRITER};
use crate::checks::frontmatter;

// A file of the repository the test reads, as the documents checks find it.
fn repo(rel: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../../../..")
        .join(rel)
}

fn front(kind: &str) -> BTreeMap<String, String> {
    let path = repo(&format!(".claude/agents/{kind}.md"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    frontmatter(&text).unwrap_or_default()
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone.
#[test]
fn each_reader_role_dispatches_the_reader_type() {
    for r in [Reader::Blind, Reader::NoHistory, Reader::FullSource] {
        assert_eq!(r.agent(), READER, "{}", r.word());
    }
}

// A definition with the wrong tools or model spoils the quiz unseen: a blind reader given Grep or Bash could search the repository
// for the key, and an agent on another tier than its row's would run where `make agent-model` does not say. No tier is written here, so
// that a switch of one, which moves the row and the file together, breaks nothing.
// Asserts DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone.
#[test]
fn each_quiz_agent_file_names_its_type_its_tools_and_its_row_s_tier() {
    let rows = std::fs::read_to_string(repo(".settings/agent-models.json")).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&rows).unwrap();
    let want = [
        (WRITER, "Read, Grep, Glob, Bash, Write"),
        (READER, "Read, Write"),
        (GRADER, "Read, Write"),
    ];
    for (kind, tools) in want {
        let fm = front(kind);
        assert_eq!(fm.get("name").map(String::as_str), Some(kind));
        assert_eq!(fm.get("tools").map(String::as_str), Some(tools), "{kind}");
        let omits = fm.get("omitClaudeMd").map(String::as_str);
        assert_eq!(omits, Some("true"), "{kind}");
        for key in ["model", "effort"] {
            let row = rows[kind][key].as_str();
            assert!(row.is_some(), "{kind} {key}");
            // A row on `session` pins nothing, and its file carries neither key.
            let pinned = row.filter(|v| *v != "session");
            assert_eq!(fm.get(key).map(String::as_str), pinned, "{kind} {key}");
        }
    }
}
