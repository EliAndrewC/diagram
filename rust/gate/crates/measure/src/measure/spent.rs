//! A pass's spent tokens (477 T165, first built as 484 T09): `l7r-gate measure spent <transcript.jsonl> ...`, `make spent TRANSCRIPT=`, the
//! agent transcripts' assistant records folded by message id and input + cache creation + cache read + output summed - 484 spec US1
//! scenario 4's count, which a budgeted pass checks against its token budget.
//!
//! WHY. 484 T01 read it by `docs/records/measurements/2026-12-08/484-t01-inventory/spent.sh`, a jq one-liner, 6 times (1,525,629 tokens over 21
//! calls); every budgeted pass needs it, so it is a command (the GM's rule: everything runs through `make`).
//!
//! THE FOLD is `model_trial::fold_usage`, the one fold (`ask:449-T77-replays`): a message streamed as several records counts once,
//! each figure its largest value. It keeps input and cache creation as one figure (`fresh`), the largest of their sum where spent.sh
//! took each one's largest; the records of one message carry the same input and cache creation, so the totals agree. Several
//! transcripts (a session and its agents) are folded as one, a message id counted once across them.
//!
//! THE OUTPUT is one JSON line on stdout: `calls`, `fresh`, `cache_read`, `output`, `total`.

use std::path::Path;

use super::model_trial::{fold_usage, records_of};
use super::reply;
use crate::Reply;

/// `l7r-gate measure spent <transcript.jsonl> ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return reply(
            String::new(),
            "usage: l7r-gate measure spent <transcript.jsonl> ...\n".to_owned(),
            2,
        );
    }
    if let Some(missing) = args.iter().find(|a| !Path::new(a).is_file()) {
        return reply(
            String::new(),
            format!("measure spent: no transcript at {missing}\n"),
            1,
        );
    }
    let records: Vec<_> = args.iter().flat_map(|a| records_of(Path::new(a))).collect();
    reply(line(&fold_usage(&records)), String::new(), 0)
}

/// The fold's figures as the one output line.
fn line(folded: &serde_json::Value) -> String {
    let n = |k: &str| folded[k].as_i64().unwrap_or(0);
    let (fresh, cached, output) = (n("fresh"), n("cached"), n("output"));
    format!(
        "{{\"calls\":{},\"fresh\":{fresh},\"cache_read\":{cached},\"output\":{output},\"total\":{}}}\n",
        n("turns"),
        fresh + cached + output
    )
}

#[cfg(test)]
mod tests;
