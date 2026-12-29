// `make promotion-mend C=<commit> [BATCH="<check-n> ..."] [ANSWERS=<file>]`: a mend of a red promotion, answered for in writing and owed
// until a batch that holds it has passed.
//
// With no `ANSWERS=` it prints the questions ([`QUESTIONS`], of `docs/process/question-lists/promotion-red.md`) beside what the log and git
// know of them. The one that was missed twice on 2026-12-28 is the second: the checks run by the tools as `develop` has them, so a mend of
// a tool, or of a list built into one, changes nothing for the next batch while it waits on `staging`.
//
// With them it writes the mend on the owed list (`karo_lane::owed_due::mend`). Promotion's runner closes it at the first move of `develop`
// that holds it ([`passed`]), or where it was ejected.
//
// PROCESS: COORDINATOR_KEPT_AWAKE.mend_owed_till_passed

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_land_base::branches::{self, short, DEVELOP, STAGING};
use karo_lane::owed_due::mend::{self, Mend, PAGE};
use serde_json::Value;

use crate::git::git;
use crate::log;
use crate::tier::lines;

const USAGE: &str = "make promotion-mend C=<the mend's commit on staging> [BATCH=\"<the check-n it is for> ...\", default the red one standing] [ANSWERS=<file, each answer opening its line with 1. to 4.>; without it the questions are printed]";

// The questions, in the page's words and order.
// PROCESS: COORDINATOR_KEPT_AWAKE.mend_owed_till_passed
pub const QUESTIONS: [&str; 4] = [
    "Which check is red, and with which build and which list does it judge?",
    "Does the mend act there, in that build and on that list?",
    "What must the next batch show?",
    "Is make develop-fix the quicker way?",
];

// The files whose code the checks themselves run: a mend of one acts only in the tools built of it.
const TOOLS: [&str; 3] = ["rust/gate/", "rust/guard/", "scripts/"];

// What the command was given, each word as `make` exports it.
pub struct Ask {
    pub change: String,
    pub batches: String,
    pub answers: String,
}

// The command, run in `cwd` for the clone of `common` at `now` (epoch seconds).
#[must_use]
pub fn cli(common: &Path, cwd: &Path, ask: &Ask, now: u64) -> Reply {
    match recorded(common, cwd, ask, now) {
        Ok(stdout) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("promotion-mend: {why}\n"),
            code: 2,
        },
    }
}

fn recorded(common: &Path, cwd: &Path, ask: &Ask, now: u64) -> Result<String, String> {
    let commit = mended(cwd, ask.change.trim())?;
    let log = lines(common);
    let batches = red_ones(&log, &ask.batches)?;
    let file = ask.answers.trim();
    if file.is_empty() {
        return asked(cwd, &log, &commit, &batches);
    }
    let answers = std::fs::read_to_string(cwd.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let left = unanswered(&answers);
    if !left.is_empty() {
        return Err(format!(
            "not answered, each on a line that opens with its number: {} ({PAGE})",
            left.join(" ")
        ));
    }
    let subject = git(cwd, &["log", "-1", "--format=%s", &commit]).unwrap_or_default();
    let m = Mend {
        commit: &commit,
        subject: subject.trim(),
        batches: &batches,
        answers: answers.trim(),
    };
    mend::keep(common, now, &m)?;
    Ok(format!(
        "promotion-mend: {} is owed as a mend of {} - not fixed yet, and nobody is told that it is: promotion's runner closes it once a batch that holds it has passed (make owed)\n",
        short(&commit),
        batches.join(", ")
    ))
}

// The mend `change` names, whole: a commit that `staging` holds.
fn mended(cwd: &Path, change: &str) -> Result<String, String> {
    if change.is_empty() || change.starts_with('-') {
        return Err(USAGE.to_owned());
    }
    let commit = format!("{change}^{{commit}}");
    let sha = git(cwd, &["rev-parse", "--verify", "-q", &commit])
        .ok_or_else(|| format!("{change} names no commit"))?;
    let sha = sha.trim().to_owned();
    if git(cwd, &["merge-base", "--is-ancestor", &sha, STAGING]).is_none() {
        return Err(format!("{} is not on staging, so no batch can hold it: hand it in or file it first, then name its commit there", short(&sha)));
    }
    Ok(sha)
}

// The snapshots `named`, each with a red run in `log`; with none named, the one that stands red.
fn red_ones(log: &[Value], named: &str) -> Result<Vec<String>, String> {
    let named: Vec<String> = named
        .split([',', ' '])
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect();
    if named.is_empty() {
        let red = mend::red_now(log);
        return red.map(|r| vec![r]).ok_or_else(|| {
            "promotion does not stand red: BATCH= names the red batch the mend is for".to_owned()
        });
    }
    let green = named.iter().find(|b| red_run(log, b).is_none());
    green.map_or(Ok(named.clone()), |b| {
        Err(format!("the lane's log holds no red run of {b}"))
    })
}

fn red_run<'a>(log: &'a [Value], id: &str) -> Option<&'a Value> {
    log.iter()
        .find(|l| l["event"] == "run" && l["id"] == id && l["code"] != 0)
}

// The questions beside what is known of each, for the mend `commit` of `batches`.
fn asked(cwd: &Path, log: &[Value], commit: &str, batches: &[String]) -> Result<String, String> {
    let develop = branches::tip(cwd, DEVELOP)?.unwrap_or_default();
    let reds: Vec<String> = batches
        .iter()
        .filter_map(|b| red_run(log, b))
        .map(|l| {
            let (id, out) = (l["id"].as_str(), l["attempt"].as_str());
            let red = l["red"].as_array().into_iter().flatten();
            let red: Vec<&str> = red.filter_map(Value::as_str).collect();
            let (id, out) = (id.unwrap_or_default(), out.unwrap_or("no output kept"));
            format!("{id} red in {} ({out})", red.join(", "))
        })
        .collect();
    let shown = ["diff-tree", "--no-commit-id", "--name-only", "-r", commit];
    let files = git(cwd, &shown).unwrap_or_default();
    let tools: Vec<&str> = files
        .lines()
        .filter(|f| TOOLS.iter().any(|t| f.starts_with(t)))
        .collect();
    let acts = if tools.is_empty() {
        "it changes none of the tools' own code".to_owned()
    } else {
        format!("it changes {} file(s) of the tools' own code, {} first: where the red comes from that code, or a list built into it, the next batch is judged without the mend, and only make develop-fix brings it there", tools.len(), tools[0])
    };
    let known = [
        format!("{}. The checks run by the tools built of develop ({}), not of the batch; what they compile and test is the batch's own code.", reds.join("; "), short(&develop)),
        format!("The mend {} is on staging and not yet passed; {acts}.", short(commit)),
        "Name the check that turns green and the line its output then holds.".to_owned(),
        format!("make develop-fix C={} CRATE=\"<its crates>\" REASON=\"<why>\" BATCH=\"{}\" moves it at once; the next batch takes the time of a whole check.", short(commit), batches.join(" ")),
    ];
    let mut out =
        format!("promotion-mend: answer these ({PAGE}), then give the file as ANSWERS=\n");
    for (i, (q, k)) in QUESTIONS.iter().zip(known).enumerate() {
        out += &format!("{}. {q}\n   Known: {k}\n", i + 1);
    }
    Ok(out)
}

// The numbers of the questions that `text` does not answer in two words or more, on a line that opens with the number.
fn unanswered(text: &str) -> Vec<String> {
    let given = |n: &String| {
        let mut said = text.lines().filter_map(|l| l.trim().strip_prefix(n));
        said.any(|a| karo_base::escape::enough(a.trim()))
    };
    let all = (1..=QUESTIONS.len()).map(|n| format!("{n}."));
    all.filter(|n| !given(n)).collect()
}

// Closes at `now` each open mend that `develop` holds at `to`, its tip after batch `id` passed, by ancestry or as a copy, and each that was
// ejected from `staging`, by the lane's log.
//
// # Errors
// The owed list cannot be written.
pub fn passed(common: &Path, tree: &Path, id: &str, to: &str, now: u64) -> Result<(), String> {
    let open = mend::standing(common);
    if open.is_empty() {
        return Ok(());
    }
    let log = log::read(common);
    for (_, commit) in open {
        let on = git(tree, &["merge-base", "--is-ancestor", &commit, to]).is_some();
        let copied = || {
            let one = std::slice::from_ref(&commit);
            !karo_gate_task_base::held::held_by(tree, to, one).is_empty()
        };
        let why = if karo_lane::lane_log::ejected(&commit, &log) {
            "no mend: it was ejected from staging".to_owned()
        } else if on || copied() {
            format!("fixed: {id} passed with it")
        } else {
            continue;
        };
        mend::close(common, now, &commit, &why)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
