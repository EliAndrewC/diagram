// AN HOUR'S TOKENS BY SOURCE: the usage log's line for each finished hour, which holds what no task's line does - the coordinating
// session's turns, and when a token was spent. `make task-time-turns-and-tokens` prints its last table from these, so it opens no
// transcript.
//
// A LINE: `utc`, the hour's end; `hour`, its start; `sources`, each source's models with `turns`, `fresh`, `write_5m`, `write_1h`,
// `cache_read` and `output`. The counts are raw and no price is stored, so a price that changes is applied to old hours too. No
// `account`: the lines that say the percentage are the others. An hour nobody worked has its line, with no source in it.
//
// THE SOURCES: `builders`, a transcript whose prompt holds a brief; `close-outs`, a close-out's agent, one of its workflow or one
// started under it; `subagents`, any other agent a session or a builder started (a plan review among them), and a session a program
// started with no brief (the lane's restart review); `coordinator`, a session at the project's own directory or the coordinator's
// tree; `short-reads`, the small questions a hook or a report puts to `claude -p`, which leave no transcript and keep their tokens in
// a record of their own ([`short_reads`]); `other`, what is none of these, a trial's session in a scratch
// directory among them. One message is counted once, at its first row's hour, whatever transcripts hold it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use l7r_lane_facts::short_reads;
use serde_json::{json, Map, Value};

use super::super::events::ts;
use super::after::QUIET_S;
use super::read::{meta, Head, Index};
use super::{append, secs, utc_of, FILE};

pub const COORDINATOR: &str = "coordinator";
pub const BUILDERS: &str = "builders";
pub const SUBAGENTS: &str = "subagents";
pub const CLOSE_OUTS: &str = "close-outs";
pub const SHORT_READS: &str = "short-reads";
pub const OTHER: &str = "other";

// An hour's seconds.
// PROCESS: NONE (a unit, no process decision)
pub const HOUR: f64 = 3600.0;
// The directories Claude Code keeps the coordinating session's transcripts in: the main checkout's and the coordinator's tree's.
const AT: [&str; 2] = ["-diagram", "-diagram--worktrees-coordinator"];

// One message's usage, or a sum: turns, fresh, 5-minute and 1-hour cache writes, cache reads, output.
pub type Counts = [i64; 6];
// What each place of a [`Counts`] is called in a line.
pub const NAMES: [&str; 6] = [
    "turns",
    "fresh",
    "write_5m",
    "write_1h",
    "cache_read",
    "output",
];

struct Message {
    at: f64,
    source: &'static str,
    model: String,
    counts: Counts,
}

// The start of the hour that holds `t`.
pub fn hour_of(t: f64) -> f64 {
    (t / HOUR).floor() * HOUR
}

// The finished hours from `from` that `rows` hold no line for: an hour is finished [`QUIET_S`] past its end, its messages whole.
fn owed(rows: &[Map<String, Value>], from: f64, now: f64) -> Vec<f64> {
    let known: HashSet<&str> = rows
        .iter()
        .filter_map(|r| r.get("hour")?.as_str())
        .collect();
    let mut out = Vec::new();
    let mut hour = (from / HOUR).ceil() * HOUR;
    while hour + HOUR + QUIET_S <= now {
        if !known.contains(&utc_of(hour).as_str()) {
            out.push(hour);
        }
        hour += HOUR;
    }
    out
}

// Writes the lines of the finished hours from `from` that `rows` lack, and returns how many. `filled` where they are written late: the
// hours then begin at the first message found, since what was spent before it is not known, however old a transcript's file is.
// PROCESS: TASK_USAGE_LOGGED.week_and_hours_logged
pub fn write(
    (common, projects): (&Path, &Path),
    rows: &[Map<String, Value>],
    (from, now): (f64, u64),
    filled: bool,
) -> usize {
    let mut owed = owed(rows, from, secs(now));
    let Some(first) = owed.first() else {
        return 0;
    };
    let mut spent = spent(&Index::with_scratch(projects, *first));
    if filled {
        let first = spent.iter().map(|m| m.at).fold(f64::INFINITY, f64::min);
        owed.retain(|h| *h >= hour_of(first));
    }
    // after the first hour is known: the transcripts alone say from when an hour is whole
    spent.extend(asked(common));
    for hour in &owed {
        let mut sources = BTreeMap::<&str, BTreeMap<&str, Counts>>::new();
        for m in spent
            .iter()
            .filter(|m| hour_of(m.at).total_cmp(hour).is_eq())
        {
            let sum = sources.entry(m.source).or_default();
            let sum = sum.entry(&m.model).or_default();
            for (s, n) in sum.iter_mut().zip(m.counts) {
                *s += n;
            }
        }
        let named = |c: &Counts| -> Map<String, Value> {
            let each = NAMES.iter().zip(c);
            each.map(|(k, n)| ((*k).to_owned(), json!(n))).collect()
        };
        let sources: Map<String, Value> = sources
            .iter()
            .map(|(s, models)| {
                let models = models
                    .iter()
                    .map(|(m, c)| ((*m).to_owned(), named(c).into()));
                ((*s).to_owned(), Value::Object(models.collect()))
            })
            .collect();
        let mut row = Map::new();
        row.insert("utc".to_owned(), utc_of(hour + HOUR).into());
        row.insert("hour".to_owned(), utc_of(*hour).into());
        row.insert("sources".to_owned(), sources.into());
        if filled {
            row.insert("filled".to_owned(), true.into());
        }
        append(&common.join(FILE), row);
    }
    owed.len()
}

// The short reads kept under `common`, each model of one a message.
fn asked(common: &Path) -> Vec<Message> {
    let of = |(at, models): (f64, Map<String, Value>)| {
        models.into_iter().map(move |(model, n)| Message {
            at,
            source: SHORT_READS,
            model,
            counts: NAMES.map(|k| n[k].as_i64().unwrap_or(0)),
        })
    };
    short_reads::kept(common).into_iter().flat_map(of).collect()
}

// Each model call that the transcripts under the project directory `dir` made from `from` to `to`: its model and its counts.
pub fn within(dir: &Path, (from, to): (f64, f64)) -> Vec<(String, Counts)> {
    let all = spent(&Index::of_project(dir, from)).into_iter();
    let mine = all.filter(|m| (from..=to).contains(&m.at));
    mine.map(|m| (m.model, m.counts)).collect()
}

// Every message of `index`'s transcripts, once.
fn spent(index: &Index) -> Vec<Message> {
    let heads: HashMap<&Path, &Head> = index.all.iter().map(|(p, h)| (p.as_path(), h)).collect();
    let mut seen = HashMap::<String, Message>::new();
    for (path, head) in &index.all {
        let mut source = of_agent(index, &heads, path, head);
        let lines = std::fs::File::open(path).map(|f| BufReader::new(f).lines());
        for line in lines.into_iter().flatten().map_while(Result::ok) {
            if !line.contains("\"usage\"") {
                continue;
            }
            let row: Value = serde_json::from_str(&line).unwrap_or_default();
            let message = &row["message"];
            let at = row["timestamp"].as_str().and_then(|t| ts(t).ok());
            let (Some(at), Some(id)) = (at, message["id"].as_str()) else {
                continue;
            };
            // `<synthetic>` is Claude Code's own line, no model's turn
            let model = message["model"].as_str().unwrap_or("unknown");
            if row["type"] != "assistant" || model == "<synthetic>" {
                continue;
            }
            let source = *source.get_or_insert_with(|| of_session(path, &row["entrypoint"]));
            let usage = &message["usage"];
            // an advisor's call inside the message is of a model of its own, and the message's own figures leave it out
            let inner = usage["iterations"].as_array().into_iter().flatten();
            let advisor = inner
                .enumerate()
                .filter(|(_, i)| i["type"] == "advisor_message");
            let advisor = advisor.map(|(n, i)| {
                let model = i["model"].as_str().unwrap_or("unknown");
                (format!("{id} advisor {n}"), model, i)
            });
            for (id, model, usage) in advisor.chain([(id.to_owned(), model, usage)]) {
                let one = seen.entry(id).or_insert_with(|| Message {
                    at,
                    source,
                    model: model.to_owned(),
                    counts: Counts::default(),
                });
                one.at = one.at.min(at);
                for (most, n) in one.counts.iter_mut().zip(counts(usage)) {
                    *most = n.max(*most);
                }
            }
        }
    }
    seen.into_values().collect()
}

// One row's usage. A write its `cache_creation` does not call an hour's is a 5-minute one.
fn counts(usage: &Value) -> Counts {
    let n = |v: &Value| v.as_i64().unwrap_or(0);
    let long = n(&usage["cache_creation"]["ephemeral_1h_input_tokens"]);
    [
        1,
        n(&usage["input_tokens"]),
        (n(&usage["cache_creation_input_tokens"]) - long).max(0),
        long,
        n(&usage["cache_read_input_tokens"]),
        n(&usage["output_tokens"]),
    ]
}

// The source of a transcript with a head of its own, or of an agent; none for a session, whose rows tell ([`of_session`]).
fn of_agent(
    index: &Index,
    heads: &HashMap<&Path, &Head>,
    path: &Path,
    head: &Head,
) -> Option<&'static str> {
    match head {
        Head::Builder(_) => return Some(BUILDERS),
        Head::CloseOut(..) => return Some(CLOSE_OUTS),
        Head::Other => {}
    }
    if !path.iter().any(|d| d == "subagents") {
        return None;
    }
    let of_close_out = |p: &Path| {
        matches!(heads.get(p), Some(Head::CloseOut(..))) || index.fix_round_of(p).is_some()
    };
    // itself, then each agent above it, by the parent its `.meta.json` names
    let mut at: PathBuf = path.to_path_buf();
    loop {
        if of_close_out(&at) {
            return Some(CLOSE_OUTS);
        }
        let parent = meta(&at, "parentAgentId");
        let up = at.with_file_name(format!("agent-{parent}.jsonl"));
        if parent.is_empty()
            || up == at
            || matches!(heads.get(up.as_path()), Some(Head::Builder(_)))
        {
            return Some(SUBAGENTS);
        }
        at = up;
    }
}

// The source of a session with no brief, by where it ran and what its rows say started it.
fn of_session(path: &Path, entrypoint: &Value) -> &'static str {
    let project = path.parent().and_then(Path::file_name);
    if !AT.iter().any(|d| project.is_some_and(|p| p == *d)) {
        OTHER
    } else if entrypoint.as_str().is_some_and(|e| e.starts_with("sdk")) {
        SUBAGENTS
    } else {
        COORDINATOR
    }
}

#[cfg(test)]
mod tests;
