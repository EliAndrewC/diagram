// ONE TIER-CYCLE A BATCH (477 T216): an `Agent` dispatch of `tier-cycle` whose prompt names a batch (`BATCH=<id>`) is refused at
// `PreToolUse` where the lane already has that batch's review or fix-up check in hand - the batch's last `owed` line carrying a
// bundle (the prompt's `BUNDLE=` where it names one, so a review and its fix-up's check are told apart) was MOVED by the lane's
// runner and its agent still lives (`shared::lane_wake::agent::lives`), or its reply is recorded (`owed::replied`). The refusal
// names the runner's agent (pid and output) or the record. WHY: on 2026-12-08 the runner's tier-cycle for lane-331 (17:56:14Z,
// spec-fidelity 870 s) and the session's own (993 s, 6.95M tokens in) both reviewed the batch and recorded it (findings.jsonl
// 18:11:01Z f398-f403, 18:18:15Z f404), the second overwriting `lane-331.reply.md`.
//
// IT PASSES: an ended runner agent with no reply recorded (the runner's sweep writes the line again unmoved, which wakes the session:
// its dispatch is then the one asked), a line the runner did not move, another agent type, a prompt naming no batch or one with no
// bundle line. THE ESCAPE: `TIER_CYCLE_OK: <why, two words or more>` in the prompt (`shared::escape`), recorded.
// GUARD_EDIT_OK: feature 477 T216 - adding an operation, a second tier-cycle of a batch refused

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{common_of, re};
use crate::protocol::{Answer, Event};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::lane_log::{batches, lines_of, REVIEW_FIELD};
use crate::shared::lane_wake::{agent, owed};
use crate::shared::log::fire;
use crate::shared::names::lane_dir;
use crate::shared::names::LANE_LOG;
use crate::shared::session::Session;
use crate::shared::state::field;

// The escape token, in the dispatch's prompt.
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

// The lane's hold, under `common` (`proc` its `/proc`), on batch `batch`'s last `owed` line carrying a bundle - `bundle`'s where
// one is named - and that line's work (a review, or a fix-up check where it names its commit).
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
    (line[agent::MOVED] == true && agent::lives(proc, pid, batch)).then(|| {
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
    let proc = crate::shared::env::opt("POOL_IDLE_PROC");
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
        // GUARD_EDIT_OK: message-check a7434519940796cab - BREVITY: the second-review clause restated "already recorded"
        Held::Recorded => {
            format!("batch {batch}'s {work} reply is already recorded in the lane's findings.jsonl")
        }
    };
    format!(
        "pool-idle: {why}. Dispatch none. To dispatch one anyway: a prompt line {TOKEN}: <why, two words or more>.\n"
    )
}

#[cfg(test)]
mod tests;
