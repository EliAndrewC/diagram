// The co-author trailer names the model the session runs. A builder runs on the session's model, so a constant here would name the
// wrong one as soon as that model changed.
//
// The model is read from the first of these that answers: `KARO_SESSION_MODEL` (an id such as `claude-opus-5-5`, or a name, for a launch
// that says it); then the session's own transcript, `<CLAUDE_CONFIG_DIR, else HOME/.claude>/projects/*/<CLAUDE_CODE_SESSION_ID>.jsonl`,
// its last assistant turn's `message.model` (a builder's dispatch carries the parent session's id, and its model is the session's);
// else the plain `Claude`, never a model the session may not run. The harness sets no variable that names the model, so the transcript
// is the one record of it. The caller hands the environment in, so a test reads no transcript of the session that
// runs it.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

// The variable a launch names its model in.
const MODEL: &str = "KARO_SESSION_MODEL";
// The transcript's tails read for its last assistant turn, the next only where the one before holds none: a long session's file runs to
// hundreds of MiB, and the turn that runs this command stands near its end.
// PROCESS: GUESS.
const TAILS: [u64; 2] = [64 << 10, 4 << 20];

// The model the session runs, an id or a name, read through `var`, which answers a variable not set with an empty text; empty where
// nothing names it.
pub fn model(var: &dyn Fn(&str) -> String) -> String {
    let given = var(MODEL);
    if !given.trim().is_empty() {
        return given.trim().to_owned();
    }
    transcript(var)
        .and_then(|t| last_model(&t))
        .unwrap_or_default()
}

// The trailer for `model` ([`model`]), the plain `Claude` where it is empty.
pub fn of(model: &str) -> String {
    let name = if model.is_empty() {
        "Claude".to_owned()
    } else {
        name(model)
    };
    format!("Co-Authored-By: {name} <noreply@anthropic.com>")
}

// A model's id as its name: `claude-opus-5-5[1m]` is `Claude Opus 5.5`, `claude-3-5-haiku-20241022` `Claude Haiku 3.5`, an alias
// `opus` `Claude Opus`; a name given (`Claude Fable 5.2`) is kept.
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

// The session's transcript, where its id and a config directory are known and the file stands.
fn transcript(var: &dyn Fn(&str) -> String) -> Option<PathBuf> {
    let set = |k: &str| Some(var(k)).filter(|v| !v.is_empty());
    let id = set("CLAUDE_CODE_SESSION_ID")?;
    let config = set("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| set("HOME").map(|h| Path::new(&h).join(".claude")))?;
    let file = format!("{id}.jsonl");
    std::fs::read_dir(config.join("projects"))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path().join(&file))
        .find(|p| p.is_file())
}

// The model of the last assistant turn in the transcript `file`'s tail.
fn last_model(file: &Path) -> Option<String> {
    TAILS.iter().find_map(|tail| model_in(file, *tail))
}

// The model of the last assistant turn in the last `tail` bytes of the transcript `file`.
fn model_in(file: &Path, tail: u64) -> Option<String> {
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(tail))).ok()?;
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
