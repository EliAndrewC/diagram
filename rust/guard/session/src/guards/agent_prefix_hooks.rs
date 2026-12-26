// PROCESS: `AGENT_SHARED_PROMPT_IN_FILE`
// PROCESS: `AGENT_WAVE_THROUGH_WORKFLOW`
//
// `agent-prefix-hooks` refuses an agent prompt that repeats a large block from an earlier dispatch of the same type and model, wherever
// the block sits. Only a subagent's system prompt, its agent file, is reused from the cache across launches. The launch prompt has no
// cache breakpoint inside it, so a repeated block is written, and paid for, again each time. A prompt identical to an earlier one as a
// whole is reused, and passes.
//
// It also refuses a fourth launch of one type within seconds, which belongs in the `check-wave` workflow: each agent launched by hand
// wakes the main session when it ends, and a workflow wakes it once.
//
// Two escapes, each in the prompt with a reason: `AGENT_PREFIX_OK` for a repeated block, `WAVE_OK` for a wave launched by hand.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::guards::workflow_hooks::WAVE_JOBS;
use l7r_base::escape::reason;
use l7r_base::sha256;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::ask;
use l7r_text::py_text::lines_kept;

pub const GUARD: Guard = Guard {
    name: "agent-prefix-hooks",
    events: &["PreToolUse"],
    matcher: "Agent",
    decide,
};

// CONVENTION: the shortest repeated block that is refused, in characters. It is about 500 tokens, a guess at where a repeat starts to
// count beside the roughly 2,500 that a dispatch writes in any case.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused
const SHARED: usize = 2000;
// CONVENTION: how many characters of a prompt are compared and kept.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.prompts_compared
const CAP: usize = 65536;
// CONVENTION: how many of the session's last dispatches that passed are kept for comparison.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.prompts_compared
const KEEP: usize = 30;
// CONVENTION: at most `WAVE_N` launches of one type inside `WAVE_S` seconds go by hand. Both are design numbers with no measurement
// behind them.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.fourth_launch_refused
const WAVE_N: usize = 3;
const WAVE_S: f64 = 10.0;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_ok_with_reason
static WAVE_ESCAPE: LazyLock<Regex> = LazyLock::new(|| re(r#"WAVE_OK\s*[=:]\s*["']?\S+\s+\S+"#));
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.escape_with_reason
static ESCAPE: LazyLock<Regex> = LazyLock::new(|| re(r#"AGENT_PREFIX_OK\s*[=:]\s*["']?\S+\s+\S+"#));

fn matches(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

fn width(line: &str) -> usize {
    line.chars().count()
}

// Each run of consecutive identical lines that both texts hold, as long as it goes and of at least `least` characters: its length in
// characters and its start offset in `new`, in the order they start.
fn shared_runs(new: &str, old: &str, least: usize) -> Vec<(usize, usize)> {
    let (nl, ol) = (lines_kept(new), lines_kept(old));
    let mut wherever: HashMap<&str, Vec<usize>> = HashMap::new();
    for (j, line) in ol.iter().enumerate() {
        wherever.entry(line).or_default().push(j);
    }
    let mut offsets = Vec::with_capacity(nl.len());
    let mut pos = 0;
    for line in &nl {
        offsets.push(pos);
        pos += width(line);
    }
    let mut best: BTreeMap<usize, usize> = BTreeMap::new();
    let mut run: HashMap<usize, (usize, usize)> = HashMap::new();
    for (i, line) in nl.iter().enumerate() {
        let mut next = HashMap::new();
        for j in wherever.get(line).into_iter().flatten() {
            let (size, start) = j
                .checked_sub(1)
                .and_then(|p| run.get(&p).copied())
                .unwrap_or((0, i));
            let grown = size + width(line);
            next.insert(*j, (grown, start));
            let slot = best.entry(start).or_insert(0);
            *slot = (*slot).max(grown);
        }
        run = next;
    }
    best.into_iter()
        .filter(|(_, size)| *size >= least)
        .map(|(start, size)| (size, offsets[start]))
        .collect()
}

// The first block of at least `SHARED` characters that `new` repeats from `old`; none when the two prompts are identical as a whole.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.identical_prompt_passes
fn finding(new: &str, old: &str) -> Option<(usize, usize)> {
    let new: String = new.chars().take(CAP).collect();
    let old: String = old.chars().take(CAP).collect();
    if new == old {
        return None;
    }
    shared_runs(&new, &old, SHARED).first().copied()
}

fn store(git_dir: &Path, session: &str) -> PathBuf {
    let name = sha256::hex(session.as_bytes());
    git_dir
        .join("l7r-agent-prompts")
        .join(format!("{}.jsonl", &name[..16]))
}

// Every row kept for the session; none when the file cannot be read or any line of it is not JSON.
fn all_rows(git_dir: &Path, session: &str) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(store(git_dir, session)) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .unwrap_or_default()
}

// Whether a launch of `kind` at `now` would be one more than may go by hand.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.fourth_launch_refused
fn waved(rows: &[Value], kind: &str, now: f64) -> bool {
    let near = |r: &&Value| {
        let age = now - r.get("t").and_then(Value::as_f64).unwrap_or(0.0);
        field(r, "key").split('|').next() == Some(kind) && (0.0..WAVE_S).contains(&age)
    };
    rows.iter().filter(near).count() >= WAVE_N
}

// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.prompts_compared
fn remember(git_dir: &Path, session: &str, key: &str, prompt: &str, now: f64) {
    let path = store(git_dir, session);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut rows: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect();
    let kept: String = prompt.chars().take(CAP).collect();
    rows.push(json!({"key": key, "prompt": kept, "t": now}).to_string());
    let from = rows.len().saturating_sub(KEEP);
    let text = rows[from..].join("\n") + "\n";
    let _ = l7r_os::file_swap::put(&path, text.as_bytes());
}

// The verdict on one dispatch.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    Pass,
    Escaped,
    Wave(String),
    Repeat(String),
}

pub(crate) fn verdict(event: &Event, git_dir: &Path, now: f64, wave_unit: bool) -> Said {
    let null = Value::Null;
    let ti = event.input.get("tool_input").unwrap_or(&null);
    if event.tool() != "Agent" {
        return Said::Pass;
    }
    let (prompt, session) = (field(ti, "prompt"), field(&event.input, "session_id"));
    let kind = Some(field(ti, "subagent_type"))
        .filter(|k| !k.is_empty())
        .unwrap_or("general-purpose");
    let key = format!("{kind}|{}", field(ti, "model"));
    let rows = all_rows(git_dir, session);
    // PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.fourth_launch_refused
    // PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_ok_with_reason
    if !wave_unit && !matches(&WAVE_ESCAPE, prompt) && waved(&rows, kind, now) {
        return Said::Wave(kind.to_owned());
    }
    let escaped = matches(&ESCAPE, prompt);
    // PROCESS: AGENT_SHARED_PROMPT_IN_FILE.prompts_compared
    let same_key = rows.iter().rev().filter(|r| field(r, "key") == key);
    for old in same_key {
        let Some((size, start)) = finding(prompt, field(old, "prompt")) else {
            continue;
        };
        // PROCESS: AGENT_SHARED_PROMPT_IN_FILE.escape_with_reason
        if escaped {
            remember(git_dir, session, &key, prompt, now);
            return Said::Escaped;
        }
        let tail: String = prompt.chars().skip(start).collect();
        let head: String = tail.chars().take(70).collect();
        let first = if tail.trim().is_empty() {
            ""
        } else {
            lines_kept(&head)
                .first()
                .map_or("", |l| l.trim_end_matches(['\n', '\r']))
        };
        return Said::Repeat(format!("{size} characters of this prompt repeat an earlier `{kind}` dispatch's, from character {start}: `{first}`"));
    }
    remember(git_dir, session, &key, prompt, now);
    Said::Pass
}

// The reason `WAVE_OK` gives, where this launch would be refused as a wave without it; asked before [`verdict`], which adds the launch to
// the rows.
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
fn wave_reason(event: &Event, git_dir: &Path, now: f64, wave_unit: bool) -> Option<String> {
    let null = Value::Null;
    let ti = event.input.get("tool_input").unwrap_or(&null);
    let (prompt, kind) = (field(ti, "prompt"), field(ti, "subagent_type"));
    let kind = if kind.is_empty() {
        "general-purpose"
    } else {
        kind
    };
    if event.tool() != "Agent" || wave_unit || !matches(&WAVE_ESCAPE, prompt) {
        return None;
    }
    let rows = all_rows(git_dir, field(&event.input, "session_id"));
    waved(&rows, kind, now).then(|| format!("{kind}: {}", reason(prompt, "WAVE_OK")))
}

fn bold(line: &str) -> String {
    format!("\nBLOCKED: {line}\n")
}

const TRAILER: &str = "(rust/guard/session/src/guards/agent_prefix_hooks.rs; feature 383 amendment 6; `make subagent-cache` measures it)";

// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_through_check_wave
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.fourth_launch_refused
fn wave_text(kind: &str) -> String {
    let way = if WAVE_JOBS.contains(&kind) {
        format!("  Workflow({{name: \"check-wave\", args: {{agentType: \"{kind}\", units: [{{label: \"<unit>\", prompt: \"<its prompt>\"}}, ...]}}}})\nTwo or three of a type stay plain Agent calls. If this batch must stay hand-launched: WAVE_OK: <reason> in the prompt.\n")
    } else {
        format!("`{kind}` is not one of check-wave's authorized jobs, so that route is closed to it: send at most three now and the\nrest in the next message, or, if this batch must go together: WAVE_OK: <reason> in the prompt.\n")
    };
    format!(
        "{}Every agent launched by hand wakes the main session when it finishes, and each wake re-reads its whole context\n(5,544 wakes a month, a median 405k tokens each - feature 383 research R20). A workflow staggers the launches by itself\nand wakes the session once, and its guard holds each unit to every check this one would have:\n{way}{TRAILER}",
        bold(&format!("a 4th `{kind}` launch within seconds - a wave goes through the check-wave workflow."))
    )
}

// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused
fn repeat_text(line: &str) -> String {
    format!(
        "{}Only a subagent's agent file is cached across launches; text the launch prompts repeat is written fresh on every\ndispatch, wherever it sits. Move the shared text into the agent file (.claude/agents/<name>.md), or a new defined\nagent if this job recurs, and keep only what is particular to the unit in the prompt.\nIf this shape is right here: AGENT_PREFIX_OK: <reason, two words or more> in the prompt.\n",
        bold(&format!("{line}."))
    )
}

pub(crate) fn judge(
    event: &Event,
    session: &Session,
    git_dir: &Path,
    now: f64,
    wave_unit: bool,
    headless: bool,
) -> Vec<Answer> {
    let fire = |kind: &str, detail: &str, rule: &str| {
        log::fire("agent-prefix", kind, detail, rule, &event.input, session);
    };
    if let Some(why) = wave_reason(event, git_dir, now, wave_unit) {
        fire("escaped", &why, "wave-ok");
    }
    match verdict(event, git_dir, now, wave_unit) {
        Said::Pass => Vec::new(),
        Said::Escaped => {
            fire(
                "escaped",
                "a shared block after a differing part, with a reason",
                "escape",
            );
            Vec::new()
        }
        // A headless session has no Workflow tool, so launching by hand is its only route. Its agents return inside its own turn, so
        // none of them wakes it again.
        // PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.headless_wave_passes
        Said::Wave(kind) if headless => {
            fire(
                "escaped",
                &format!("a headless page session's {kind} wave (no Workflow tool)"),
                "escape",
            );
            Vec::new()
        }
        Said::Wave(kind) => {
            fire(
                "blocked",
                &format!("a 4th {kind} launch within seconds"),
                "wave",
            );
            vec![Answer::Refuse(wave_text(&kind))]
        }
        Said::Repeat(line) => {
            fire("blocked", &line, "repeated-block");
            vec![Answer::Refuse(repeat_text(&line))]
        }
    }
}

// What the environment says: the clock a test suite sets, whether this launch is a unit of a workflow's wave, whether the session is
// headless.
fn switches(env: &dyn Fn(&str) -> Option<String>) -> (Option<f64>, bool, bool) {
    (
        env("L7R_AGENT_NOW").and_then(|c| c.parse().ok()),
        env("L7R_WAVE_UNIT").as_deref() == Some("1"),
        env("L7R_DISPATCHER").is_some_and(|v| !v.is_empty()),
    )
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cwd = Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .unwrap_or(".");
    let said = ask(
        Path::new("."),
        "git",
        &[
            "-C",
            cwd,
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ],
        "",
    );
    if !said.ok() {
        return Vec::new();
    }
    let (clock, wave_unit, headless) = switches(&|k| std::env::var(k).ok());
    let now = clock.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64())
    });
    judge(
        event,
        session,
        Path::new(said.out.trim()),
        now,
        wave_unit,
        headless,
    )
}

#[cfg(test)]
mod tests;
