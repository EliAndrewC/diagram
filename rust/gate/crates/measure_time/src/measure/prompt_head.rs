// `karo-gate measure prompt-head <transcript.jsonl> ...`, `make prompt-head TRANSCRIPT=`: what each transcript was asked to do, one line a
// transcript. The line holds its path and the first two lines of its task that are not empty, separated by tabs and cut as the pass log
// cuts a subject.
//
// A close-out finds the agents it dispatched by the `CLOSE-OUT <feature> <task> <ident>` these lines show. The workflow harness opens a
// prompt with a frame of its own, or relays the user's request first, so the task is read past both (`karo_base::harness`). Two lines are
// shown because an agent standing in for a defined type is first told to read that type's file.

use std::fmt::Write as _;
use std::io::BufRead as _;
use std::path::Path;

use serde_json::Value;

use super::reply;
use crate::Reply;

#[must_use]
pub fn cli(args: &[String]) -> Reply {
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return reply(
            String::new(),
            "usage: karo-gate measure prompt-head <transcript.jsonl> ...\n".to_owned(),
            2,
        );
    }
    let mut out = String::new();
    for a in args {
        let task = karo_base::harness::first_task(said(Path::new(a)));
        let mut lines = task.lines().map(str::trim).filter(|l| !l.is_empty());
        let mut head = || karo_check_rounds::checks::passes::subject(lines.next().unwrap_or(""));
        let (first, second) = (head(), head());
        let _ = writeln!(out, "{a}\t{first}\t{second}");
    }
    reply(out, String::new(), 0)
}

// The texts of a transcript's user messages, in order; none where it cannot be read. They are read lazily, since the task stands near the
// start of a file that can be long.
pub(super) fn said(path: &Path) -> impl Iterator<Item = String> {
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
