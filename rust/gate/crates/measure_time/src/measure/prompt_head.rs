// A transcript's task head (495 T51): `l7r-gate measure prompt-head <transcript.jsonl> ...`, `make prompt-head TRANSCRIPT=`, one line a
// transcript - its path, then the first two non-empty lines of the task it was given, each cut as the pass log cuts a subject
// (`l7r_check_rounds::checks::passes::subject`), tab-separated. The task is read past the workflow harness's frame and a relay of the
// user's request (`l7r_base::harness`), so the close-out's figures step finds its dispatches by `CLOSE-OUT <F> <T> <IDENT>` (a
// stand-in's on its second line, after its `Read .claude/agents/<type>.md and act as that agent.` opening). WHY: trial 7 (495 T46,
// 2026-12-19) opened every close-out prompt with the harness's line, so a first prompt line read bare named no close-out.

use std::fmt::Write as _;
use std::io::BufRead as _;
use std::path::Path;

use serde_json::Value;

use super::reply;
use crate::Reply;

// `l7r-gate measure prompt-head <transcript.jsonl> ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return reply(
            String::new(),
            "usage: l7r-gate measure prompt-head <transcript.jsonl> ...\n".to_owned(),
            2,
        );
    }
    let mut out = String::new();
    for a in args {
        let task = l7r_base::harness::first_task(said(Path::new(a)));
        let mut lines = task.lines().map(str::trim).filter(|l| !l.is_empty());
        let mut head = || l7r_check_rounds::checks::passes::subject(lines.next().unwrap_or(""));
        let (first, second) = (head(), head());
        let _ = writeln!(out, "{a}\t{first}\t{second}");
    }
    reply(out, String::new(), 0)
}

// The texts of a transcript's user messages in order, read lazily (a string, or its text parts joined by spaces); none where it
// cannot be read.
fn said(path: &Path) -> impl Iterator<Item = String> {
    let file = std::fs::File::open(path).ok();
    file.into_iter()
        .flat_map(|f| {
            std::io::BufReader::new(f)
                .split(b'\n')
                .map_while(Result::ok)
        })
        .filter_map(|line| serde_json::from_slice::<Value>(&line).ok())
        .filter(|d| d["type"] == "user")
        .map(|d| match &d["message"]["content"] {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter_map(|p| p["text"].as_str())
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        })
}

#[cfg(test)]
mod tests;
