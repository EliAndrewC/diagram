// The command lines `karo-gate reviews ledger-lint`, `ledger-rows` and `review-cost`. The lint and the cost themselves are in the
// guard's `karo_records::ledger`: the guards need them in process too, and no guard can reach this crate.
//
// An unreadable ledger or transcript, or a cost the transcript cannot give, is answered with exit 1 and a `Traceback` line.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::measure::time_kind;
use karo_records::ledger::cost::{cells, cost, read_segments, transcript};
use karo_records::ledger::{measured_rows, problems, COLUMNS};
use serde_json::json;

use super::reply;
use crate::record::args::{parse, Spec};
use crate::Reply;

// The reply to an error a command cannot answer: exit 1, what it had printed, and the message after a `Traceback` line.
#[must_use]
pub fn raised(printed: String, cmd: &str, why: &str) -> Reply {
    reply(
        printed,
        format!("Traceback (most recent call last):\n  karo-gate reviews {cmd}\n{why}\n"),
        1,
    )
}

// Each short row of `ledger`: a file's by line, a folder's by month file and line, as the ledger guard names them.
fn lint(ledger: &Path) -> std::io::Result<Vec<String>> {
    if !ledger.is_dir() {
        return std::fs::read_to_string(ledger).map(|t| problems(&t));
    }
    karo_records::ledger::folder::problems(ledger)
}

// `ledger-lint [LEDGER]`: each measured row short of a cell, exit 1 when one is. The default ledger is that of `tree`, the gate's
// own.
#[must_use]
pub fn lint_cli(args: &[String], tree: &Path) -> Reply {
    let ledger = args.first().map_or_else(
        || tree.join(karo_records::ledger::folder::DIR),
        PathBuf::from,
    );
    match lint(&ledger) {
        Ok(found) => {
            let out: String = found.iter().flat_map(|p| [p.as_str(), "\n"]).collect();
            reply(out, String::new(), i32::from(!found.is_empty()))
        }
        Err(e) => raised(
            String::new(),
            "ledger-lint",
            &format!("{}: {e}", ledger.display()),
        ),
    }
}

// `ledger-rows [LEDGER]`: the measured rows of the ledger (its text on `input` when none is named), as `{"columns": [...], "rows":
// [[line, [cells]], ...]}`.
#[must_use]
pub fn rows_cli(args: &[String], input: &mut dyn std::io::Read) -> Reply {
    let mut text = String::new();
    let read = match args.first() {
        Some(path) => std::fs::read_to_string(path).map(|t| text = t),
        None => input.read_to_string(&mut text).map(|_| ()),
    };
    if let Err(e) = read {
        return raised(String::new(), "ledger-rows", &e.to_string());
    }
    let rows: Vec<serde_json::Value> = measured_rows(&text)
        .into_iter()
        .map(|(n, cells)| json!([n, cells]))
        .collect();
    reply(
        format!("{}\n", json!({"columns": COLUMNS, "rows": rows})),
        String::new(),
        0,
    )
}

// `review-cost --agent <id> [--root DIR] [--last]`: the ledger's two cost cells of the agent's newest transcript, one line a return
// when it was resumed, only the latest with `--last`.
#[must_use]
pub fn cost_cli(args: &[String], home: &str) -> Reply {
    let usage = |why: &str| {
        reply(
            String::new(),
            format!("usage: karo-gate reviews review-cost --agent ID [--root DIR] [--last]\nkaro-gate reviews review-cost: error: {why}\n"),
            2,
        )
    };
    let p = match parse(
        args,
        &[
            Spec::value("--agent"),
            Spec::value("--root"),
            Spec::flag("--last"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    if !p.has("--agent") {
        return usage("the following arguments are required: --agent");
    }
    let default_root = format!("{home}/.claude/projects");
    let (agent, root) = (p.text("--agent", ""), p.text("--root", &default_root));
    let Some(path) = transcript(agent, Path::new(root)) else {
        return reply(
            String::new(),
            format!("_review_cost: no transcript for agent {agent} under {root}\n"),
            1,
        );
    };
    let parts = match read_segments(&path) {
        Ok(parts) => parts,
        Err(why) => return raised(String::new(), "review-cost", &why),
    };
    let chosen: Vec<&Vec<String>> = if p.on("--last") {
        parts.last().into_iter().collect()
    } else {
        parts.iter().collect()
    };
    let mut out = String::new();
    for (n, part) in chosen.iter().enumerate() {
        match cost(part) {
            Ok(c) if chosen.len() == 1 => {
                let _ = writeln!(out, "{}", cells(&c));
            }
            Ok(c) => {
                let _ = writeln!(out, "return {}: {}", n + 1, cells(&c));
            }
            Err(why) => return raised(out, "review-cost", &why),
        }
    }
    // the cells go into the ledger as they are, so what they are is said beside them
    time_kind::headed(
        &["review-cost".to_owned()],
        true,
        reply(out, String::new(), 0),
    )
}

#[cfg(test)]
mod tests;
