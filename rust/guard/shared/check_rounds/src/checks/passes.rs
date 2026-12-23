// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.return_logged
//
// A check's pass logged, read off its transcript (features 371, 294; from `hm_checks.log_pass`): one line per return in `<git common dir>/check-passes.jsonl`, the ledger's
// cost cells computed over the transcript by `l7r_records::ledger::cost` (the one review cost, feature 449 T83); its wall cells are timings gathered in support of the task time breakdown (`make task-time`, 451 T243). Never raises (the tool-usage line an automatic step leaves is `l7r_base::usage`'s, feature 449 T129): a hook that fails here must not take the session's tool call with it.

use std::path::Path;

use serde_json::{json, Value};

use super::reply::read_lossy;
use super::text;
use l7r_base::py_text::py_lines;
use l7r_base::pyjson;
use l7r_base::tool::ask;
use l7r_records::ledger::cost::{cells, cost, segments, transcript};
use l7r_records::ledger::CHECKS;

const PASS_LOG: &str = "check-passes.jsonl";

// The dispatch's prompt - the transcript's first user message - whole; a workflow agent's its task, the harness's frame taken off and a
// relay of the user's request passed over (`l7r_base::harness`, 495 T51).
fn first_prompt(lines: &[&str]) -> String {
    l7r_base::harness::first_task(lines.iter().filter_map(|line| {
        let rec = serde_json::from_str::<Value>(line).ok()?;
        let msg = rec
            .get("message")
            .filter(|m| m.is_object())
            .cloned()
            .unwrap_or_else(|| json!({}));
        if text(&msg, "role") != "user" {
            return None;
        }
        Some(match msg.get("content") {
            Some(Value::String(s)) => s.clone(),
            other => other
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|p| p.is_object())
                .map(|p| p.get("text").and_then(Value::as_str).unwrap_or(""))
                .collect::<Vec<_>>()
                .join(" "),
        })
    }))
}

// A prompt line as a one-line subject a ledger cell can hold: pipes and whitespace as single spaces, cut at 100 characters.
#[must_use]
pub fn subject(line: &str) -> String {
    let flat: String = line
        .chars()
        .map(|c| {
            if c == '|' || c.is_whitespace() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let squeezed = flat
        .split(' ')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    squeezed
        .chars()
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned()
}

// A STAND-IN (485 T147): a close-out stage of a type the session lacks runs as general-purpose under 485 T145's fallback
// (.claude/workflows/close-out.js, `standIn`), its prompt opening with this line and the close-out's own `CLOSE-OUT ...` line
// after it. It judges as the agent it reads, so where that type is a check its pass owes the row the typed pass would
// (CHECK_PASS_OWES_LEDGER_ROW): logged under that type and the next line as its subject, which `make ledger-owed SUBJECT=` takes
// (ledger_passes/pick.rs). Read only off a general-purpose agent's prompt, so a typed check is never logged as another.
const STAND_IN: (&str, &str) = ("Read .claude/agents/", ".md and act as that agent.");

// The check a pass is logged under and its subject: the dispatched type and the prompt's first non-empty line, or a stand-in's
// type and the line after its opening; a framed prompt read past the harness's frame (495 T51), so `make ledger-owed` reads a pass
// logged under the frame line by this same function.
#[must_use]
pub fn logged_as(check: &str, prompt: &str) -> (String, String) {
    let prompt = l7r_base::harness::task_text(prompt);
    let mut heads = prompt.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = heads.next().unwrap_or("");
    let read = first
        .strip_prefix(STAND_IN.0)
        .and_then(|r| r.strip_suffix(STAND_IN.1))
        .filter(|_| check == "general-purpose");
    match read {
        Some(of) => (of.to_owned(), subject(heads.next().unwrap_or(""))),
        None => (check.to_owned(), subject(first)),
    }
}

fn transcript_of(agent: &str) -> Option<std::path::PathBuf> {
    transcript(
        agent,
        &Path::new(&std::env::var("HOME").ok()?).join(".claude/projects"),
    )
}

// The local date of an epoch time, as `time.strftime("%Y-%m-%d", time.localtime(at))` (this crate reads no time zone itself, so `date` answers).
fn local_date(at: f64) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "an epoch time fits an i64")]
    let secs = at as i64;
    let said = ask(
        Path::new("/"),
        "date",
        &["-d", &format!("@{secs}"), "+%Y-%m-%d"],
        "",
    );
    said.out.trim().to_owned()
}

// Which agent's transcript and check `mode` reports: `(check, agent id, transcript)`, or None where nothing is logged.
fn identity(
    mode: &str,
    payload: &Value,
    find: &dyn Fn(&str) -> Option<std::path::PathBuf>,
) -> Option<(String, String, String)> {
    if mode == "returned" {
        return Some((
            text(payload, "agent_type").to_owned(),
            text(payload, "agent_id").to_owned(),
            text(payload, "agent_transcript_path").to_owned(),
        ));
    }
    let resp = payload
        .get("tool_response")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    if text(&resp, "status") != "completed" {
        return None;
    }
    let ti = payload
        .get("tool_input")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let aid = text(&resp, "agentId").to_owned();
    let found = (!aid.is_empty()).then(|| find(&aid)).flatten();
    Some((
        text(&ti, "subagent_type").to_owned(),
        aid,
        found.map_or_else(String::new, |p| p.to_string_lossy().into_owned()),
    ))
}

// Append a check's pass to the log; false where there is nothing to log.
#[must_use = "the log is an append; a caller may ignore whether it wrote"]
pub fn log_pass_at(git_dir: &Path, mode: &str, payload: &Value, at: f64) -> bool {
    log_pass_found(git_dir, mode, payload, at, &transcript_of)
}

// `log_pass_at`, its transcript finder given.
fn log_pass_found(
    git_dir: &Path,
    mode: &str,
    payload: &Value,
    at: f64,
    find: &dyn Fn(&str) -> Option<std::path::PathBuf>,
) -> bool {
    let Some((dispatched, aid, tpath)) = identity(mode, payload, find) else {
        return false;
    };
    let may = CHECKS.contains(&dispatched.as_str()) || dispatched == "general-purpose";
    if !may || tpath.is_empty() {
        return false;
    }
    let Some(body) = read_lossy(Path::new(&tpath)) else {
        return false;
    };
    let lines = py_lines(&body);
    let (check, about) = logged_as(&dispatched, &first_prompt(&lines));
    if !CHECKS.contains(&check.as_str()) {
        return false;
    }
    let parts = segments(&lines);
    let Some(costed) = parts.last().and_then(|p| cost(p).ok()) else {
        return false;
    };
    let both = cells(&costed);
    let (wall, tokens) = both.split_once(" | ").unwrap_or((&both, ""));
    let segment = parts.len() - 1;
    let log = git_dir.join(PASS_LOG);
    // read, then appended to: one call at a time, under the log's own lock (502 T44)
    let _held = super::locked(&log);
    let mut prior = Vec::new();
    for raw in std::fs::read_to_string(&log)
        .unwrap_or_default()
        .split('\n')
        .filter(|l| !l.trim().is_empty())
    {
        match serde_json::from_str::<Value>(raw) {
            Ok(row) => prior.push(row),
            Err(_) => return false,
        }
    }
    if prior.iter().any(|r| {
        text(r, "agent") == aid
            && r.get("segment").and_then(Value::as_u64) == Some(u64::try_from(segment).unwrap_or(0))
    }) {
        return false;
    }
    let rec = json!({"date": local_date(at), "check": check, "subject": about, "agent": aid, "segment": segment, "wall": wall, "tokens": tokens});
    append_line(&log, &format!("{}\n", pyjson::dumps(&rec, None, true))).is_ok()
}

// `log_pass`, the outcome dropped (`hm_checks._handle` ignores it).
pub fn log_pass(git_dir: &Path, mode: &str, payload: &Value, at: f64) {
    let _ = log_pass_at(git_dir, mode, payload, at);
}

fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    f.write_all(line.as_bytes())
}

#[cfg(test)]
mod tests;
