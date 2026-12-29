// The short reads: a small question a hook or a report puts to `claude -p`, with no tool, setting, hook or server of the account's. It
// leaves no transcript, from which the usage log takes every other session's tokens, so each read's own are kept here as its reply says
// them: one JSON line a read in [`FILE`], which the log's hour lines count (the `measure_usage` crate's `usage_log/sources.rs`).
//
// The flag that keeps no transcript stands in this file alone, so a new reader that asks through [`ask`] is counted.
//
// A LINE: `utc`, when the reply came; `reader`, who asked; `models`, each model's raw counts under the names an hour line has. A read
// stopped at its limit gives no reply, so what it took is not known and it has no line.

use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use karo_os::{iso, tool};
use serde_json::{json, Map, Value};

// The record, under the git common directory, beside the usage log.
pub const FILE: &str = "karo-events/usage/short-reads.jsonl";

// Who asks and how: its name in the record, the model, the effort where it sets one, and the longest it waits.
#[derive(Debug, Clone, Copy)]
pub struct Asker<'a> {
    pub name: &'a str,
    pub model: &'a str,
    pub effort: Option<&'a str>,
    pub limit: Duration,
}

// The words `by`'s model answers `prompt` with under the system prompt `system`; None where the read failed. Its tokens are kept under the
// git common directory of `tree`, the failed read's too where it has a reply.
// The unchanging text is the whole system prompt and nothing of the account's is loaded, so the lane's flags would drop nothing more:
// with `--disable-slash-commands` a read wrote the same tokens (S1635).
// PROCESS: TASK_USAGE_LOGGED.week_and_hours_logged
#[must_use]
pub fn ask(tree: &Path, by: &Asker, system: &str, prompt: &str) -> Option<String> {
    let mut args = vec!["-p", prompt, "--model", by.model];
    args.extend(by.effort.into_iter().flat_map(|e| ["--effort", e]));
    args.extend([
        "--tools",
        "",
        "--setting-sources",
        "",
        "--settings",
        r#"{"disableAllHooks":true}"#,
        "--no-session-persistence",
        "--strict-mcp-config",
        "--output-format",
        "json",
        "--system-prompt",
        system,
    ]);
    let said = tool::ask_within(&std::env::temp_dir(), "claude", &args, by.limit);
    let reply: Value = serde_json::from_str(&said.out).ok()?;
    if let Some(common) = karo_text::layout::common_dir(tree) {
        keep(&common.join(FILE), by.name, &reply);
    }
    Some(reply["result"].as_str()?.to_owned())
}

// Adds the line of `reply` to `file`; none where it names no model. One that cannot be written is lost, and no read fails for it.
fn keep(file: &Path, reader: &str, reply: &Value) {
    let used = reply["modelUsage"].as_object().into_iter().flatten();
    let models: Map<String, Value> = used.map(|(m, u)| (m.clone(), counts(u))).collect();
    if models.is_empty() {
        return;
    }
    let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
    let row = json!({"utc": iso::utc(now), "reader": reader, "models": models});
    let _ = file.parent().map(std::fs::create_dir_all);
    let open = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file);
    // in one write, since several readers add lines at once
    let _ = open.and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()));
}

// One model's counts in a reply. A cache write not called an hour's is a 5-minute one, as in an hour line.
fn counts(used: &Value) -> Value {
    let n = |key: &str| used[key].as_i64().unwrap_or(0);
    let long = n("cacheCreationEphemeral1hInputTokens");
    json!({
        "turns": 1,
        "fresh": n("inputTokens"),
        "write_5m": (n("cacheCreationInputTokens") - long).max(0),
        "write_1h": long,
        "cache_read": n("cacheReadInputTokens"),
        "output": n("outputTokens"),
    })
}

// Each read kept under the git common directory `common`: when its reply came, and its models' counts. A line that does not parse is
// skipped.
#[must_use]
pub fn kept(common: &Path) -> Vec<(f64, Map<String, Value>)> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let read = |line: &str| {
        let row: Value = serde_json::from_str(line).ok()?;
        let at = iso::parse(row["utc"].as_str()?)?;
        Some((at, row["models"].as_object()?.clone()))
    };
    text.lines().filter_map(read).collect()
}

#[cfg(test)]
mod tests;
