// SONNET'S AND OPUS'S VERDICTS ON ONE PROCESS RULE, SIDE BY SIDE. One change in five has its rule read by `rule-check` on both, blind to each
// other (`rule_first/alone.rs` of the plan crate): Opus's verdict is kept in `second_reads`, Sonnet's as a row of `rule_rounds`.
//
// A PAIR is the two on the same answers. Sonnet's is its FIRST row there, since a later one may have been told what Opus blocked on. Where the
// answers were mended before Opus read them there is no pair, and the task is named as such.
//
// WHAT IS COMPARED is the points that block: each id of the criterion, and for an attempt left out the attempt itself. A point ASKS MORE where
// the verdict says that the work must change for it and not the words alone, which stands here for "changed the work". Whether the work did
// change is read from the builder's edits.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted

use std::collections::BTreeMap;

use karo_records::features::review_record::RULE_CHECK;
use serde_json::Value;

use super::{said, share, tasks};

// What a verdict blocks on: each point, and whether it asks more of the work.
type Points = BTreeMap<String, bool>;

fn points(verdict: &Value) -> Points {
    let mut out = Points::new();
    let mut add = |point: String, more: &Value| *out.entry(point).or_default() |= *more == true;
    let all = verdict["decisions"].as_array().into_iter().flatten();
    for d in all.filter(|d| d["ruling"] == "NOT LEGITIMATE") {
        let id = d["id"].as_str().unwrap_or_default();
        let left = d["left_out"].as_array();
        if left.is_none_or(Vec::is_empty) {
            add(id.to_owned(), &d["asks_more"]);
        }
        for one in left.into_iter().flatten() {
            let name = one["attempt"].as_str().unwrap_or_default();
            // `F529.T04` and `529 T04 (possible)` are one attempt; one named by its date alone is its words
            let mut named = tasks(name);
            if named.is_empty() {
                named.insert(name.to_owned());
            }
            for attempt in named {
                add(format!("{id}: {attempt}"), &one["asks_more"]);
            }
        }
    }
    out
}

// The section on the pairs, of the rows and the second verdicts of each task.
pub(super) fn section(
    rounds: &BTreeMap<String, Vec<Value>>,
    seconds: &BTreeMap<String, Value>,
) -> String {
    let (mut pairs, mut blocks, mut more) = (0, 0, 0);
    let [mut missed, mut words, mut part, mut alarms, mut apart] = [const { Vec::new() }; 5];
    for (task, opus) in seconds {
        let mut own = rounds.get(task).into_iter().flatten();
        let same =
            own.find(|r| r["by"] == RULE_CHECK && r["answers_sha256"] == opus["answers_sha256"]);
        let Some(sonnet) = same else {
            apart.push(task.clone());
            continue;
        };
        pairs += 1;
        let (theirs, ours) = (points(opus), points(sonnet));
        let asks = theirs.values().any(|m| *m);
        blocks += usize::from(!theirs.is_empty());
        more += usize::from(asks);
        let lacking: Vec<String> = theirs
            .iter()
            .filter(|(p, _)| !ours.contains_key(*p))
            .map(|(p, more)| format!("{p}{}", if *more { ", asks more" } else { "" }))
            .collect();
        let told = format!("{task} ({})", lacking.join("; "));
        match (theirs.is_empty(), ours.is_empty()) {
            (true, false) => alarms.push(task.clone()),
            (false, true) if asks => missed.push(told),
            (false, true) => words.push(told),
            (false, false) if !lacking.is_empty() => part.push(told),
            _ => {}
        }
    }
    let (n, off) = (missed.len(), alarms.len());
    let rate = if more == 0 {
        "no share yet".to_owned()
    } else {
        format!("{:.1}%", share(n, more))
    };
    format!("\n## Sonnet beside Opus on one process rule\n\n{pairs} tasks were read by both on the same answers.\n\n- Opus blocked: {blocks}, of which {more} asked more of the work\n- of those {more}, Sonnet cleared: {n}, {rate} (its line: 10%): {}\n- Sonnet cleared where Opus asked for words alone: {}\n- both blocked, Opus on a point that Sonnet did not name: {}\n- false alarms, Sonnet blocked and Opus cleared: {off}: {}\n- no pair, no verdict of Sonnet's on the answers that Opus read: {}\n", said(missed), said(words), said(part), said(alarms), said(apart))
}

#[cfg(test)]
mod tests;
