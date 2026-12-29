// WHAT THE SIX QUESTIONS ON A PROCESS CHANGE TOOK, of a task's turns and tokens: the field `rule_block` of its line.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_cost_logged

use karo_records::features::change_block;
use serde_json::{json, Value};

use super::read::{Agent, Head, Turn};

// How much of a call was for the six questions on a process change, from 0 to 1: all of one that reads their page or the earlier attempts,
// and of one that writes, the part of its text that is the block's. `said` is its command or the file it names.
pub fn on_block(said: &str, input: &Value) -> f64 {
    if said.contains("rule-history") || said.contains(change_block::PAGE) {
        return 1.0;
    }
    let wrote = input["new_string"].as_str().or(input["content"].as_str());
    change_block::share(wrote.unwrap_or(said))
}

// What the builders among `agents` spent on the six questions on a process change (`parts.rs`'s doc).
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a turn's calls and tokens, a part of them rounded"
)]
pub fn spent(agents: &[Agent]) -> Value {
    let builders = agents.iter().filter(|a| matches!(a.head, Head::Builder(_)));
    let turns: Vec<_> = builders
        .flat_map(|a| &a.turns)
        .filter(|t| t.block > 0.0)
        .collect();
    let part = |t: &&Turn| t.block / t.uses.len() as f64 * t.tok.total() as f64;
    let tokens: f64 = turns.iter().map(part).sum();
    json!({"turns": turns.len(), "tokens": tokens.round() as i64})
}

#[cfg(test)]
mod tests;
