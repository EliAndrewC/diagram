//! An author-assessor dispute and its round arbiter (feature 479 T10; spec FR-027, SC-020; plan D21): `make
//! self-assessment-dispute IDENT= ITEM= [BY= VERDICT= WHY=]`.
//!
//! WHY: the GM, 2026-12-07, "we probably need an arbiter to resolve the back and forth". An item the close found the two copies
//! differ on (a `differs` line of `findings.jsonl`) is a finding; the author may answer it and the assessor rule again, each answer a
//! line `{"kind": "answer", "item", "by", "round", "verdict", "why"}` of the same file, in turn - the author first, then the
//! assessor, one round. The two verdicts agreeing settles it. Past [`DISPUTE_CAP`] rounds still apart, the command with no `BY=`
//! asks the existing `round-arbiter` through `make arbiter-ask` - the item, both verdicts, each round, and the run's figures and
//! copies as its evidence - and records `{"kind": "asked", "item", "round", "trigger"}`; run again once the arbiter has ruled
//! (its row in a feature's `arbiter.jsonl`, read as the arbiter's own readers read it), it records `{"kind": "ruled", "item",
//! "trigger", "ruling", "stands", "why", "what"}`: `continue` upholds the assessor's verdict, `accept` lets the author's stand,
//! `process-fault` leaves none standing. The ruling is binding; the dispute takes no answer after the ask, and the run goes on
//! from the ruling.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use super::{run_of, Run};
use crate::checks::process_self_assessment::VERDICTS;

/// The rounds of author answer and assessor ruling a dispute runs before the round arbiter is asked (plan D21).
pub const DISPUTE_CAP: usize = 2; // PROCESS: GUESS - plan D21, no dispute yet measured

/// One disputed item as `findings.jsonl` reads: its words, its place among the differences, each side's verdict now, the rounds
/// answered, and the ask and ruling where made.
struct Dispute {
    item: String,
    index: usize,
    author: Option<String>,
    assessor: Option<String>,
    rounds: Vec<(String, String, String)>,
    asked: Option<String>,
    ruled: Option<Value>,
}

impl Dispute {
    fn by(&self, side: &str) -> usize {
        self.rounds.iter().filter(|r| r.0 == side).count()
    }

    /// Whose answer comes next: the author opens each round.
    fn turn(&self) -> &'static str {
        if self.by("author") == self.by("assessor") {
            "author"
        } else {
            "assessor"
        }
    }

    /// The rounds the assessor has closed.
    fn closed(&self) -> usize {
        self.by("assessor")
    }

    fn settled(&self) -> bool {
        self.author.is_some() && self.author == self.assessor
    }
}

fn word(v: Option<&str>) -> &str {
    v.unwrap_or("no verdict")
}

fn text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The run's `findings.jsonl` lines, refused where the close has not written it.
fn findings(run: &Run, ident: &str) -> Result<Vec<Value>, String> {
    let path = run.dir.join("findings.jsonl");
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Err(format!(
            "{} has no findings.jsonl - make self-assessment-close IDENT={ident} DATE={} writes the findings a dispute answers",
            run.rel, run.date
        ));
    };
    Ok(body
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

/// The disputed item `words` names - its whole words, else the one difference whose words hold them - and its state.
fn dispute(lines: &[Value], words: &str) -> Result<Dispute, String> {
    let differs: Vec<String> = lines
        .iter()
        .filter(|l| text(l, "kind") == "differs")
        .map(|l| text(l, "item"))
        .collect();
    let named: Vec<&String> = match differs.iter().find(|d| *d == words) {
        Some(d) => vec![d],
        None => differs.iter().filter(|d| d.contains(words)).collect(),
    };
    let item = match named[..] {
        [one] => one.clone(),
        [] => {
            return Err(format!(
                "no item the two copies differ on reads \"{words}\" - ITEM= one of: {}",
                differs
                    .iter()
                    .map(|d| format!("\"{d}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
        _ => {
            return Err(format!(
                "\"{words}\" names {} items - ITEM= more of one's words: {}",
                named.len(),
                named
                    .iter()
                    .map(|d| format!("\"{d}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    };
    let index = differs.iter().position(|d| *d == item).unwrap_or(0) + 1;
    let mut d = Dispute {
        item,
        index,
        author: None,
        assessor: None,
        rounds: Vec::new(),
        asked: None,
        ruled: None,
    };
    for line in lines.iter().filter(|l| text(l, "item") == d.item) {
        let verdict = line
            .get("verdict")
            .and_then(Value::as_str)
            .map(str::to_owned);
        match text(line, "kind").as_str() {
            "differs" => {
                d.author = line
                    .get("author")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                d.assessor = line
                    .get("assessor")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
            }
            "answer" => {
                let by = text(line, "by");
                if by == "author" {
                    d.author.clone_from(&verdict);
                } else {
                    d.assessor.clone_from(&verdict);
                }
                d.rounds
                    .push((by, verdict.unwrap_or_default(), text(line, "why")));
            }
            "asked" => d.asked = Some(text(line, "trigger")),
            "ruled" => d.ruled = Some(line.clone()),
            _ => {}
        }
    }
    Ok(d)
}

/// Whether `findings.jsonl` holds a dispute's line - an answer, an ask or a ruling - which the close refuses to write over.
pub(super) fn begun(run: &Run) -> bool {
    std::fs::read_to_string(run.dir.join("findings.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .any(|l| ["answer", "asked", "ruled"].contains(&text(&l, "kind").as_str()))
}

fn append(run: &Run, line: &Value) -> Result<(), String> {
    use std::io::Write as _;
    std::fs::OpenOptions::new()
        .append(true)
        .open(run.dir.join("findings.jsonl"))
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("{}/findings.jsonl cannot be added to: {e}", run.rel))
}

/// Why a dispute takes no answer now, or nothing.
fn closed_to_answers(d: &Dispute) -> Option<String> {
    if let Some(r) = &d.ruled {
        return Some(format!(
            "\"{}\" is ruled by the round arbiter ({}, {}): binding - the run goes on from it",
            d.item,
            text(r, "trigger"),
            text(r, "ruling")
        ));
    }
    if let Some(t) = &d.asked {
        return Some(format!(
            "\"{}\" is asked of the round arbiter ({t}) - its ruling settles it, no answer after the ask",
            d.item
        ));
    }
    d.settled().then(|| {
        format!(
            "\"{}\" is settled: both {}",
            d.item,
            word(d.author.as_deref())
        )
    })
}

/// `make self-assessment-dispute IDENT= ITEM= BY= VERDICT= WHY=`: one side's answer to a finding, in turn, as a line of
/// `findings.jsonl`.
pub(in crate::checks) fn answer(
    root: &Path,
    ident: &str,
    date: Option<&str>,
    item: &str,
    by: &str,
    verdict: &str,
    why: &str,
) -> Result<String, String> {
    if !["author", "assessor"].contains(&by) {
        return Err(format!("BY= is author or assessor, not \"{by}\""));
    }
    if !VERDICTS.contains(&verdict) {
        return Err(format!(
            "\"{verdict}\" is not a verdict - one of {} (spec FR-021)",
            VERDICTS.join(", ")
        ));
    }
    if why.trim().is_empty() {
        return Err(
            "WHY= what backs the answer: a figure of figures.md, its short or its why".to_owned(),
        );
    }
    let run = run_of(root, ident, date)?;
    let d = dispute(&findings(&run, ident)?, item)?;
    if let Some(why) = closed_to_answers(&d) {
        return Err(why);
    }
    let round = d.closed() + 1;
    if by == "author" && d.closed() >= DISPUTE_CAP {
        return Err(format!(
            "\"{}\" stands apart past {DISPUTE_CAP} rounds (a GUESS, plan D21) - the round arbiter rules it: make self-assessment-dispute IDENT={ident} ITEM=\"{}\" DATE={}",
            d.item, d.item, run.date
        ));
    }
    if by != d.turn() {
        let next = if d.turn() == "author" {
            "the author answers next"
        } else {
            "the assessor rules again next"
        };
        return Err(format!("\"{}\" round {round}: {next}", d.item));
    }
    append(
        &run,
        &json!({"kind": "answer", "item": d.item, "by": by, "round": round, "verdict": verdict, "why": why.trim()}),
    )?;
    let d = dispute(&findings(&run, ident)?, &d.item)?;
    let said = if d.settled() {
        format!("settled at round {round}: both {verdict}")
    } else if by == "author" {
        format!("round {round}: the assessor rules again next - make self-assessment-dispute IDENT={ident} ITEM=\"{}\" BY=assessor VERDICT= WHY=", d.item)
    } else if d.closed() >= DISPUTE_CAP {
        format!("round {round} of {DISPUTE_CAP}, still apart - make self-assessment-dispute IDENT={ident} ITEM=\"{}\" asks the round arbiter", d.item)
    } else {
        format!("round {}: the author answers next - make self-assessment-dispute IDENT={ident} ITEM=\"{}\" BY=author VERDICT= WHY=", round + 1, d.item)
    };
    Ok(format!(
        "self-assessment-dispute: {}: \"{}\" - {said}\n",
        run.rel, d.item
    ))
}

/// Which side's verdict a ruling lets stand: `continue` the assessor's, `accept` the author's, anything else none.
fn stands<'a>(
    ruling: &str,
    author: Option<&'a str>,
    assessor: Option<&'a str>,
) -> Option<(&'static str, &'a str)> {
    match ruling {
        "continue" => assessor.map(|v| ("assessor", v)),
        "accept" => author.map(|v| ("author", v)),
        _ => None,
    }
}

/// The question put to the round arbiter: the item, both verdicts, each round, and what each ruling means here.
fn question(run: &Run, d: &Dispute) -> String {
    let (a, s) = (word(d.author.as_deref()), word(d.assessor.as_deref()));
    let rounds: Vec<String> = d
        .rounds
        .chunks(2)
        .enumerate()
        .map(|(i, pair)| {
            let said: Vec<String> = pair
                .iter()
                .map(|(by, v, why)| format!("the {by} {v} ({why})"))
                .collect();
            format!("round {}: {}", i + 1, said.join("; "))
        })
        .collect();
    format!(
        "A self-assessment dispute, run {rel}, item \"{item}\": the assessor rules {s}, the author holds {a}, still apart after {n} \
         rounds (the cap {DISPUTE_CAP}, a GUESS, plan D21). {rounds}. Does the assessor's verdict stand? continue: the assessor's {s} \
         stands and the author acts on it; accept: the author's {a} stands, the finding waived; process-fault: the item or its \
         evidence requirement is itself at fault and no verdict stands. Judge on the figures alone: figures.md the measurer's, \
         author.md and assessor.md the two copies, findings.jsonl the rounds (spec FR-026, FR-027).",
        rel = run.rel,
        item = d.item,
        n = d.closed(),
        rounds = rounds.join(". "),
    )
}

/// `make arbiter-ask SUBJECT= WHY= FILES=` run in `root` by the program `make` names: its output, or why it failed. `WHY` goes as
/// written: the Makefile takes a `FREE_TEXT` name's command-line text verbatim (`$(value WHY)`), so a `$` doubled here reached the
/// arbiter doubled (479 T10's closing half, found by the end-to-end test through the real recipe).
fn ask(make: &str, root: &Path, subject: &str, why: &str, files: &str) -> Result<String, String> {
    let done = Command::new(make)
        .arg("-C")
        .arg(root)
        .arg("--no-print-directory")
        .arg("arbiter-ask")
        .arg(format!("SUBJECT={subject}"))
        .arg(format!("WHY={why}"))
        .arg(format!("FILES={files}"))
        // filed in the active feature alone: an `F` the caller's shell exports (a landing's `F="485 477 483"`) would reach
        // `make arbiter-ask`'s `F=` (477 T379) and name no feature
        .arg("F=")
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .output()
        .map_err(|e| format!("the arbiter's ask could not be run: {e}"))?;
    let out = String::from_utf8_lossy(&done.stdout).into_owned();
    if done.status.success() {
        Ok(out)
    } else {
        Err(format!("{out}{}", String::from_utf8_lossy(&done.stderr)))
    }
}

/// The ruling on `trigger` recorded in any feature's `arbiter.jsonl`, where the arbiter's readers find it.
fn ruling(root: &Path, trigger: &str) -> Option<Value> {
    let mut dirs: Vec<_> = std::fs::read_dir(root.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.iter()
        .filter_map(|d| l7r_shared::checks::arbiter::rulings_at(root, d).remove(trigger))
        .find(|row| row.get("ruling").and_then(Value::as_str).is_some())
}

/// `make self-assessment-dispute IDENT= ITEM=`: where the dispute stands - settled, ruled, waiting on the arbiter - and, past
/// [`DISPUTE_CAP`] rounds still apart, the round arbiter asked; a ruling made since the ask recorded.
pub(in crate::checks) fn settle(
    root: &Path,
    ident: &str,
    date: Option<&str>,
    item: &str,
) -> Result<String, String> {
    let run = run_of(root, ident, date)?;
    let d = dispute(&findings(&run, ident)?, item)?;
    let head = format!("self-assessment-dispute: {}: \"{}\"", run.rel, d.item);
    if let Some(r) = &d.ruled {
        return Ok(format!(
            "{head} - already ruled {} ({}), binding\n",
            text(r, "ruling"),
            text(r, "trigger")
        ));
    }
    if let Some(trigger) = &d.asked {
        let Some(row) = ruling(root, trigger) else {
            return Ok(format!("{head} - {trigger} asked, not ruled yet: dispatch round-arbiter on its bundle, then run this again\n"));
        };
        let said = text(&row, "ruling");
        let kept = stands(&said, d.author.as_deref(), d.assessor.as_deref());
        append(
            &run,
            &json!({"kind": "ruled", "item": d.item, "trigger": trigger, "ruling": said, "stands": kept.map(|k| k.1),
                    "why": text(&row, "why"), "what": text(&row, "what")}),
        )?;
        let outcome = kept.map_or_else(
            || "no verdict stands - the item or its evidence is at fault".to_owned(),
            |(side, v)| format!("the {side}'s {v} stands"),
        );
        return Ok(format!(
            "{head} - ruled {said}: {outcome}; recorded, and the run goes on from it\n"
        ));
    }
    if d.settled() {
        return Ok(format!(
            "{head} - settled: both {}\n",
            word(d.author.as_deref())
        ));
    }
    if d.closed() < DISPUTE_CAP {
        let next = if d.turn() == "author" {
            "the author answers"
        } else {
            "the assessor rules again"
        };
        return Err(format!(
            "\"{}\" has run {} round(s) of {DISPUTE_CAP} - the round arbiter is asked only past them; {next} next: make self-assessment-dispute IDENT={ident} ITEM=\"{}\" BY={} VERDICT= WHY=",
            d.item,
            d.closed(),
            d.item,
            d.turn()
        ));
    }
    let subject = format!("sa-{ident}-{}-{}", run.date, d.index);
    let files: Vec<String> = ["figures.md", "author.md", "assessor.md", "findings.jsonl"]
        .iter()
        .filter(|f| run.dir.join(f).is_file())
        .map(|f| format!("{}/{f}", run.rel))
        .collect();
    let said = ask(
        "make",
        root,
        &subject,
        &question(&run, &d),
        &files.join(" "),
    )
    .map_err(|e| {
        format!(
            "the round arbiter could not be asked, nothing recorded: {}",
            e.trim()
        )
    })?;
    let trigger = format!("ask:{subject}");
    append(
        &run,
        &json!({"kind": "asked", "item": d.item, "round": d.closed() + 1, "trigger": trigger}),
    )?;
    Ok(format!(
        "{said}{head} - {trigger} asked; run this again once it has ruled, to record its ruling\n"
    ))
}

const USAGE: &str = "usage: l7r-gate check process-self-assessment --dispute <IDENT> <ROOT> --item <words> [--date <run>] \
                     [--by author|assessor --verdict <verdict> --why <what backs it>]\n";

/// `check process-self-assessment --dispute ...`.
pub(in crate::checks) fn cli(args: &[String]) -> super::super::Outcome {
    let mut words: Vec<&str> = Vec::new();
    let (mut item, mut date, mut by, mut verdict, mut why) = (None, None, None, None, None);
    let mut rest = args[1..].iter();
    while let Some(a) = rest.next() {
        let slot = match a.as_str() {
            "--item" => &mut item,
            "--date" => &mut date,
            "--by" => &mut by,
            "--verdict" => &mut verdict,
            "--why" => &mut why,
            _ if a.starts_with("--") => return super::super::Outcome::usage(USAGE),
            _ => {
                words.push(a);
                continue;
            }
        };
        *slot = rest.next().map(String::as_str);
    }
    let (&[ident, root], Some(item)) = (&words[..], item) else {
        return super::super::Outcome::usage(USAGE);
    };
    let root = Path::new(root);
    let done = match (by, verdict, why) {
        (None, None, None) => settle(root, ident, date, item),
        (Some(by), Some(verdict), Some(why)) => answer(root, ident, date, item, by, verdict, why),
        _ => return super::super::Outcome::usage(USAGE),
    };
    match done {
        Ok(said) => super::super::Outcome::out(said),
        Err(why) => {
            super::super::Outcome::refuse(format!("check-process-self-assessment: {why}\n"))
        }
    }
}

#[cfg(test)]
mod tests;
