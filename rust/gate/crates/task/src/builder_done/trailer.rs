//! THE CO-AUTHOR TRAILER NAMES THE MODEL THE SESSION RUNS (468 T197). Until then `builder_done.rs` wrote the constant
//! `Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>` on every hand-in, but a builder runs on the session's model (470 T103,
//! the `builder` agent pins none) - Opus 5.5 on 2026-12-05 (470 T125's report) - so every hand-in's commit named the wrong one.
//!
//! The model is read, first that answers: `L7R_SESSION_MODEL` (an id such as `claude-opus-5-5`, or a name, for a launch that says
//! it); else the session's own transcript - `<CLAUDE_CONFIG_DIR, else HOME/.claude>/projects/*/<CLAUDE_CODE_SESSION_ID>.jsonl`,
//! its last assistant turn's `message.model` (a builder's Agent dispatch carries the parent session's id, and its model is the
//! session's); else the plain `Claude`, never a model the session may not run. No harness variable names the model (read
//! 2026-12-05: `CLAUDE_CODE_SESSION_ID`, `CLAUDE_EFFORT`, none with the model), so the transcript is the one record of it.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

/// The variable a launch names its model in.
const MODEL: &str = "L7R_SESSION_MODEL";
/// The transcript's tail read for its last assistant turn: a long session's file runs to hundreds of MiB.
const TAIL: u64 = 4 << 20;

/// The trailer for the model the session runs, read through `var` (the process's environment in use).
pub(crate) fn of(var: &dyn Fn(&str) -> Option<String>) -> String {
    let model = var(MODEL)
        .filter(|m| !m.trim().is_empty())
        .or_else(|| transcript(var).and_then(|t| last_model(&t)));
    let name = model.map_or_else(|| "Claude".to_owned(), |m| name(m.trim()));
    format!("Co-Authored-By: {name} <noreply@anthropic.com>")
}

/// A model's id as its name: `claude-opus-5-5[1m]` is `Claude Opus 5.5`, `claude-3-5-haiku-20241022` `Claude Haiku 3.5`, an alias
/// `opus` `Claude Opus`; a name given (`Claude Fable 5.2`) is kept.
fn name(model: &str) -> String {
    if model.starts_with("Claude") {
        return model.to_owned();
    }
    let id = model.split('[').next().unwrap_or_default();
    let id = id.strip_prefix("claude-").unwrap_or(id);
    let parts: Vec<&str> = id
        .split('-')
        .filter(|p| !p.is_empty() && p.len() < 8)
        .collect();
    let (digits, words): (Vec<&str>, Vec<&str>) = parts
        .iter()
        .partition(|p| p.chars().all(|c| c.is_ascii_digit()));
    let mut out = String::from("Claude");
    for w in words {
        let mut c = w.chars();
        let head = c
            .next()
            .map(|h| h.to_uppercase().collect::<String>())
            .unwrap_or_default();
        out = format!("{out} {head}{}", c.as_str());
    }
    if !digits.is_empty() {
        out = format!("{out} {}", digits.join("."));
    }
    out
}

/// The session's transcript, where its id and a config directory are known and the file stands.
fn transcript(var: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let id = var("CLAUDE_CODE_SESSION_ID").filter(|i| !i.is_empty())?;
    let config = var("CLAUDE_CONFIG_DIR")
        .filter(|c| !c.is_empty())
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| Path::new(&h).join(".claude")))?;
    let file = format!("{id}.jsonl");
    std::fs::read_dir(config.join("projects"))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path().join(&file))
        .find(|p| p.is_file())
}

/// The model of the last assistant turn in the transcript `file`'s tail.
fn last_model(file: &Path) -> Option<String> {
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    String::from_utf8_lossy(&bytes)
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["type"] == "assistant")
        .filter_map(|v| v["message"]["model"].as_str().map(str::to_owned))
        .find(|m| m.starts_with("claude-"))
}

#[cfg(test)]
mod tests;
