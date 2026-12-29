// PROCESS: ONE_AGENT_PER_JOB.one_tier_cycle_a_batch
//
// ONE TIER-CYCLE A BATCH. An `Agent` dispatch of `tier-cycle` whose prompt names a batch (`BATCH=<id>`) is refused at
// `PreToolUse` where the lane already has that batch's review or fix-up check in hand. It reads the batch's last `owed` line that
// carries a bundle, or the line of the prompt's `BUNDLE=` where it names one, which tells a review from its fix-up's check. The
// work is in hand where the lane's runner took that line and its agent still lives (`karo_lane_facts::agent::lives`), or
// where the reply is recorded (`owed::replied`). The refusal names the runner's agent (pid and output) or the record. A second
// tier-cycle would review the batch again at full cost, and its reply would overwrite the first one's.
//
// IT PASSES a runner's agent that ended with no reply recorded, since the runner's sweep then writes the line again for the
// session, whose dispatch is the one asked for. It passes a line the runner did not take, another agent type, and a prompt that
// names no batch or one with no line that carries a bundle. THE ESCAPE is `TIER_CYCLE_OK: <why, two words or more>` in the prompt
// (`karo_base::escape`), and it is recorded.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{common_of, re};
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_lane::lane_log::{batches, lines_of, REVIEW_FIELD};
use karo_lane::lane_wake::{agent, owed};
use karo_os::log::fire;
use karo_os::session::Session;
use karo_text::names::lane_dir;
use karo_text::names::LANE_LOG;

// The escape token, in the dispatch's prompt.
// PROCESS: ONE_AGENT_PER_JOB.one_tier_cycle_a_batch
const TOKEN: &str = "TIER_CYCLE_OK";

static BATCH: LazyLock<Regex> = LazyLock::new(|| re(r"\bBATCH=([^\s`]+)"));
static BUNDLE: LazyLock<Regex> = LazyLock::new(|| re(r"\bBUNDLE=([^\s`]+)"));

// The first capture of `pattern` in `text`.
fn named(pattern: &Regex, text: &str) -> Option<String> {
    let caps = pattern.captures(text).ok()??;
    caps.get(1).map(|m| m.as_str().to_owned())
}

// What the lane already has in hand for a batch's owed line: its runner's agent at work, or the reply recorded.
#[derive(Debug, PartialEq, Eq)]
enum Held {
    Running { pid: u64, log: String },
    Recorded,
}

// What the lane, under `common` (`proc` its `/proc`), has in hand on batch `batch`'s last `owed` line that carries a bundle -
// `bundle`'s where one is named - and what that line's work is: a review, or a fix-up check where it names its commit.
// PROCESS: ONE_AGENT_PER_JOB.one_tier_cycle_a_batch
fn held(
    common: &Path,
    proc: &Path,
    batch: &str,
    bundle: Option<&str>,
) -> Option<(Held, &'static str)> {
    let lane_lines = lines_of(&lane_dir(common).join(LANE_LOG));
    let b = batches(&lane_lines)
        .into_iter()
        .rev()
        .find(|b| b.id == batch)?;
    let line: &Value = b.lines.iter().rev().find(|x| {
        x["event"] == "owed"
            && x[REVIEW_FIELD]
                .as_str()
                .is_some_and(|r| bundle.is_none_or(|n| n == r))
    })?;
    let fixup = line["fixup"].as_str();
    let work = if fixup.is_some() {
        "fix-up check"
    } else {
        "tier review"
    };
    if owed::replied(common, batch, fixup) {
        return Some((Held::Recorded, work));
    }
    let pid = line[agent::PID].as_u64().unwrap_or(0);
    (line[agent::MOVED] == true && karo_lane_facts::agent::lives(proc, pid, batch)).then(|| {
        let log = line[agent::LOG].as_str().unwrap_or_default().to_owned();
        (Held::Running { pid, log }, work)
    })
}

// The verdict on one `PreToolUse` call of the session whose clone is `clone`: a refusal where it dispatches a second tier-cycle.
pub(crate) fn decide(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let input = event.input.get("tool_input");
    let kind = input.map_or("", |t| field(t, "subagent_type"));
    let prompt = input.map_or("", |t| field(t, "prompt"));
    let Some(clone) = clone.filter(|_| event.tool() == "Agent" && kind == "tier-cycle") else {
        return Vec::new();
    };
    let Some(batch) = named(&BATCH, prompt) else {
        return Vec::new();
    };
    let proc = karo_text::env::opt("POOL_IDLE_PROC");
    let bundle = named(&BUNDLE, prompt);
    let Some((hold, work)) = held(
        &common_of(clone),
        Path::new(proc.as_deref().unwrap_or("/proc")),
        &batch,
        bundle.as_deref(),
    ) else {
        return Vec::new();
    };
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    match escape_or_refuse(prompt, TOKEN) {
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: TIER_CYCLE_OK
            log("escaped", &why, "tier-cycle-twice-ok");
            Vec::new()
        }
        Escape::Refused(text) => {
            log("blocked", &batch, "TIER_CYCLE_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            log("blocked", &batch, "tier-cycle-twice");
            vec![Answer::Refuse(refusal(&batch, work, &hold))]
        }
    }
}

// The refusal of a second tier-cycle for `batch`'s `work`, already `hold`.
fn refusal(batch: &str, work: &str, hold: &Held) -> String {
    let why = match hold {
        Held::Running { pid, log } => format!(
            "batch {batch}'s {work} is already dispatched: the lane's runner started its tier-cycle (pid {pid}, output {log}), which records the reply; if it ends with none, the lane wakes this session"
        ),
        Held::Recorded => {
            format!("batch {batch}'s {work} reply is already recorded in the lane's findings.jsonl")
        }
    };
    format!(
        "pool-idle: {why}. Dispatch none. To dispatch one anyway: a prompt line {TOKEN}: <why: 2+ words, 8+ characters>.\n"
    )
}

#[cfg(test)]
mod tests;
