// The question-writer's blindness held at intake: a draft is taken in only once its writer's transcript shows no sight of the
// decision's own directory - no tool input naming `docs/process/<IDENT>` (the name whole, a longer ident's directory not it), and
// no `nested_memory` attachment of a file under it, since the harness attaches the directory's CLAUDE.md to a read of any file
// there.
//
// The writer's bundle tells it to read nothing there, but an agent can break that order, or be shown the CLAUDE.md by a read it
// thought harmless, and its questions would then measure the decision's files against themselves. The writer is the agent `WRITER=`
// names, else the newest `decision-quiz-writer` transcript (by its `.meta.json`'s `agentType`) naming this ident's writer bundle.
// Where none is found the draft is refused, since nothing then shows that its writer was blind.

use std::path::{Path, PathBuf};

use karo_records::ledger::cost::{subagent_files, transcript};
use serde_json::Value;

use super::{Step, DIR, WRITER};

// The writer's transcript: the agent `WRITER=` names, else the newest `decision-quiz-writer` naming `bundle_dir`.
fn find(s: &Step<'_>, bundle_dir: &str) -> Result<PathBuf, String> {
    if let Some(id) = s.writer {
        return transcript(id, &s.transcripts).ok_or_else(|| {
            format!(
                "no transcript for the writer's agent {id} under {}",
                s.transcripts.display()
            )
        });
    }
    let typed = |file: &Path| {
        let meta = file.with_extension("meta.json");
        std::fs::read_to_string(meta)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .is_some_and(|m| m.get("agentType").and_then(Value::as_str) == Some(WRITER))
    };
    let mut hits: Vec<(PathBuf, f64)> = subagent_files(&s.transcripts, &|n: &str| {
        n.starts_with("agent-") && Path::new(n).extension().is_some_and(|e| e == "jsonl")
    })
    .into_iter()
    .filter(|(f, _)| typed(f) && std::fs::read_to_string(f).is_ok_and(|t| t.contains(bundle_dir)))
    .collect();
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    hits.pop().map(|(f, _)| f).ok_or_else(|| {
        format!(
            "no `{WRITER}` transcript under {} names {bundle_dir} - its draft is taken in only once its writer is seen blind: name the agent, make decision-quiz IDENT={} WRITER=<agent id>",
            s.transcripts.display(),
            s.ident
        )
    })
}

// Whether `text` names `dir` (`docs/process/<IDENT>`) with the ident whole: the next character no part of an ident's name.
fn names(text: &str, dir: &str) -> bool {
    text.match_indices(dir).any(|(at, _)| {
        !text[at + dir.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// Every string under `v`.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

// What one transcript line shows of `dir`: each tool input naming it, each attachment of a file under it.
fn seen(line: &Value, dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let attachment = line.get("attachment");
    if attachment
        .and_then(|a| a.get("type"))
        .and_then(Value::as_str)
        == Some("nested_memory")
    {
        let path = attachment
            .and_then(|a| a.get("path"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if let Some(at) = path.find(&format!("{dir}/")) {
            out.push(format!("had {} attached", &path[at..]));
        }
    }
    let content = line.pointer("/message/content").and_then(Value::as_array);
    for item in content.into_iter().flatten() {
        if item.get("type").and_then(Value::as_str) != Some("tool_use") {
            continue;
        }
        let mut words = Vec::new();
        strings(item.get("input").unwrap_or(&Value::Null), &mut words);
        if words.iter().any(|w| names(w, dir)) {
            let tool = item.get("name").and_then(Value::as_str).unwrap_or("a tool");
            out.push(format!("its {tool} input names {dir}"));
        }
    }
    out
}

// The draft at `<out>/writer/questions.md` refused where its writer saw the decision's directory, with the fix.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.writer_saw_no_file
pub(super) fn check(s: &Step<'_>) -> Result<(), String> {
    let bundle_dir = s.out.join("writer");
    let bundle_dir = bundle_dir.display().to_string();
    let file = find(s, &bundle_dir)?;
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("{} cannot be read: {e}", file.display()))?;
    let dir = format!("{DIR}/{}", s.ident);
    let sights: Vec<String> = text
        .lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i, serde_json::from_str::<Value>(l).ok()?)))
        .flat_map(|(i, v)| {
            seen(&v, &dir)
                .into_iter()
                .map(move |w| format!("line {}: {w}", i + 1))
        })
        .collect();
    if sights.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{bundle_dir}/questions.md is not blind - its writer's transcript {} saw the decision's own files (483 T58):\n  {}\ndispatch a fresh question-writer, a `{WRITER}` agent, on {bundle_dir}/bundle.md; it writes the draft again",
        file.display(),
        sights.join("\n  ")
    ))
}
