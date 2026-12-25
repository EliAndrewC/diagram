// The quiz's agents are defined types: each role the step names dispatches a type of `.claude/agents/`, and each type's file
// carries the tools and the model its work wants - a reader reads (sonnet), the writer and the grader judge (the session's model).

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::super::{Reader, GRADER, READER, WRITER};
use crate::checks::frontmatter;

// The repository the test reads, as the documents checks find it.
fn agents() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../../../../.claude/agents")
}

fn front(kind: &str) -> BTreeMap<String, String> {
    let path = agents().join(format!("{kind}.md"));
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
// for the key, and a judge pinned to a model would not follow a switch of the session's.
// Asserts DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone.
#[test]
fn each_quiz_agent_file_names_its_type_its_tools_and_its_model() {
    let want = [
        (WRITER, "Read, Grep, Glob, Bash, Write", None),
        (READER, "Read, Write", Some(("sonnet", "medium"))),
        (GRADER, "Read, Write", None),
    ];
    for (kind, tools, tier) in want {
        let fm = front(kind);
        assert_eq!(fm.get("name").map(String::as_str), Some(kind));
        assert_eq!(fm.get("tools").map(String::as_str), Some(tools), "{kind}");
        let omits = fm.get("omitClaudeMd").map(String::as_str);
        assert_eq!(omits, Some("true"), "{kind}");
        let pinned = fm
            .get("model")
            .map(String::as_str)
            .zip(fm.get("effort").map(String::as_str));
        assert_eq!(pinned, tier, "{kind}");
        let neither = !fm.contains_key("model") && !fm.contains_key("effort");
        assert_eq!(neither, tier.is_none(), "{kind}");
    }
}
