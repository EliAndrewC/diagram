// The tokens a pass spent: `karo-gate measure spent <transcript.jsonl> ...`, `make spent TRANSCRIPT=`. A pass that is given a token budget
// is checked against the `total` it prints: input, cache creation, cache reads and output together.
//
// The transcript writes one message as several records, so the records are folded by message id (`model_trial::fold_usage`), and each
// figure of a message counts once, at its largest value. Several transcripts, such as a session's and its agents', are folded as one, so
// that a message two of them hold also counts once.
//
// `--task <feature> <task>` finds the transcripts itself and prints tables in place of the line (`of_task.rs`).
//
// The output is one JSON line with `calls`, `fresh` (input and cache creation), `cache_read`, `output` and `total`.

use std::path::Path;

use super::model_trial::{fold_usage, records_of};
use super::reply;
use crate::Reply;

#[must_use]
pub fn cli(args: &[String], projects: &Path) -> Reply {
    if let [flag, feature, task] = args {
        if flag == "--task" {
            return reply(of_task::tables(projects, feature, task), String::new(), 0);
        }
    }
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return reply(
            String::new(),
            "usage: karo-gate measure spent <transcript.jsonl> ... | --task <feature> <task>\n"
                .to_owned(),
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

fn line(folded: &serde_json::Value) -> String {
    let n = |k: &str| folded[k].as_i64().unwrap_or(0);
    let (fresh, cached, output) = (n("fresh"), n("cached"), n("output"));
    format!(
        "{{\"calls\":{},\"fresh\":{fresh},\"cache_read\":{cached},\"output\":{output},\"total\":{}}}\n",
        n("turns"),
        fresh + cached + output
    )
}

mod of_task;
#[cfg(test)]
mod tests;
