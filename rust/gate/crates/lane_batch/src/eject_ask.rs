// `make lane-eject BATCH= C= REASON=`: one change of an open batch asked ejected, on the round arbiter's ruling. A batch can stop
// open on a refusal that names no change of it, while the ruling is to eject one change and run the rest. Without this command the
// batch would have to be held, ended and formed again.
//
// It writes one `eject-asked` line: `batch`, `change` whole, `reason`, `ruling`, and `units`, the ruling's as its repair carries
// them (`tripwire::units`). The runner ejects the change at its next run of the batch, before the gate
// (`rust/gate/crates/lane_snapshot/src/run/snapshot/asked.rs`), as it ejects a placed red, so that the ejection and its repair stay
// the runner's own, in its tree and under its locks. Only a snapshot batch's change can be asked: the runner reads the line in no
// other.
//
// Refused, with nothing written:
//
// - exit 2: no batch or change, a reason of fewer than two words, or one that names no `ask:<trigger>`;
// - exit 1, as `make lane-end` refuses (`rust/gate/crates/lane/src/end.rs`): a trigger no ruling holds, a ruling that does not name
//   the batch, or a live runner, whose lock is taken until the line is written;
// - exit 1: a ruling whose `what` asks none of the change's tasks ejected ([`ejects`]), which guards against ejecting the wrong
//   change; a batch the log does not have, one not open or not a snapshot's; and a change the batch does not hold, one already
//   ejected or already asked.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_os::tool::{flock, flock_within};
use serde_json::{json, Value};

use crate::lines::{EVENT, MODE};
use crate::log;
use crate::ruling::{names_batch, refuse, roots, ruling, trigger_of};

const USAGE: &str = "lane: make lane-eject BATCH=<id> C=<change> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";

// `make lane-eject`: the change `change` of batch `batch` of the lane under `common` asked ejected on `reason`, run from `cwd` (the
// opening comment).
#[must_use]
pub fn eject(
    common: &Path,
    cwd: &Path,
    batch: Option<&str>,
    change: Option<&str>,
    reason: Option<&str>,
) -> Reply {
    eject_on(common, &|| roots(common, cwd), (batch, change, reason))
}

// [`eject`], with the trees whose rulings are read given as `roots`. They are asked for only once the words of the ask stand,
// because finding them is its one git call; a test gives its own.
fn eject_on(
    common: &Path,
    roots: &dyn Fn() -> Vec<PathBuf>,
    (batch, change, reason): (Option<&str>, Option<&str>, Option<&str>),
) -> Reply {
    let id = batch.map(str::trim).unwrap_or_default();
    let change = change.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || change.is_empty() || !karo_base::escape::enough(reason) {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(trigger) = trigger_of(reason) else {
        return refuse("lane: a change is ejected by hand only on the round arbiter's ruling - REASON= names its trigger (ask:<trigger>), and make arbiter-ask asks one\n".to_owned(), 2);
    };
    let roots = roots();
    let Some(row) = ruling(&roots, &trigger) else {
        let read: Vec<String> = roots.iter().map(|r| r.display().to_string()).collect();
        return refuse(
            format!(
                "lane: no ruling of the round arbiter holds the trigger {trigger} (read: every feature's rulings of {}) - make arbiter-ask asks one\n",
                read.join(" and ")
            ),
            1,
        );
    };
    if !names_batch(&row.to_string(), id) {
        return refuse(
            format!("lane: the ruling {trigger} does not name batch {id} - name the ruling that ejects its change\n"),
            1,
        );
    }
    let Ok(Some(lock)) = flock_within(&crate::locks::lock_path(common), 0.0) else {
        return refuse(
            format!("lane: the lane's runner is alive, and runs batch {id} under the ask - make lane-stop NOW=1 TIER=lane first, then make lane-eject again\n"),
            1,
        );
    };
    let said = asked(common, (id, change), reason, (&trigger, &row));
    let _ = flock(&lock, "-u");
    said
}

// The ask written, the runner's lock held by the caller: the batch found open and a snapshot's, the change one of its own, not
// ejected or asked, and one of its tasks one the ruling's `what` ejects ([`ejects`]).
fn asked(
    common: &Path,
    (id, change): (&str, &str),
    reason: &str,
    (trigger, row): (&str, &Value),
) -> Reply {
    let lane = log::read(common);
    let Some(b) = log::batches(&lane).into_iter().rev().find(|b| b.id == id) else {
        return refuse(format!("lane: the lane's log has no batch {id}\n"), 1);
    };
    if !b.open() {
        return refuse(
            format!(
                "lane: batch {id} is not open ({}) - nothing to eject\n",
                b.state
            ),
            1,
        );
    }
    if b.lines.first().is_none_or(|x| x["mode"] != MODE) {
        return refuse(format!("lane: batch {id} is not a snapshot batch - only a snapshot batch's change is ejected by hand\n"), 1);
    }
    let Some(sha) = b.changes.iter().find(|c| log::names(c, change)).cloned() else {
        return refuse(
            format!(
                "lane: {change} is not a change of batch {id} ({})\n",
                b.changes
                    .iter()
                    .map(|c| karo_gate_land_base::branches::short(c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            1,
        );
    };
    let short = karo_gate_land_base::branches::short(&sha);
    if karo_lane::lane_log::less_ejected([sha.clone()].into(), &lane).is_empty() {
        return refuse(
            format!("lane: {short} is already ejected from batch {id}\n"),
            1,
        );
    }
    if lane
        .iter()
        .any(|x| x["event"] == EVENT && x["batch"] == id && x["change"] == sha.as_str())
    {
        return refuse(format!("lane: {short} of batch {id} is already asked ejected - make lane-start runs the batch and ejects it\n"), 1);
    }
    let pool = crate::log::pool(common);
    let (feature, tasks) = log::hand_ins(&pool)
        .into_iter()
        .find(|h| h.commit == sha)
        .map_or((String::new(), Vec::new()), |h| (h.feature, h.tasks));
    let what = row["what"].as_str().unwrap_or_default();
    if !tasks.iter().any(|t| ejects(what, &feature, t)) {
        return refuse(
            format!("lane: the ruling {trigger} asks none of {short}'s tasks ({feature} {}) ejected in its what (an eject word before the feature and task, one clause) - name the ruling that asks it ejected\n", tasks.join(" ")),
            1,
        );
    }
    let units = crate::tripwire::units(row);
    let utc = karo_gate_core::record::repo::utc_now();
    let entry =
        json!({"batch": id, "change": sha, "reason": reason, "ruling": trigger, "units": units});
    log::append(common, &utc, EVENT, &entry).map_or_else(|e| refuse(format!("{e}\n"), 1), |()| Reply {
        stdout: format!(
            "lane: {short} ({feature} {}) of batch {id} asked ejected on the round arbiter's ruling {trigger} - make lane-start runs the batch (a hand-in starts it too), which holds it out of the candidate, with what is built on it, before its next run, reverting nothing, files the ruling's repair to fix it on top of staging, and runs the rest\n",
            tasks.join(" ")
        ),
        stderr: String::new(),
        code: 0,
    })
}

// Whether the ruling's `what` asks task `task` of feature `feature` ejected: some clause of it names `<feature> <task>`, or a standalone task's id, whole after
// an eject word (`eject`, `ejects`, ...), with no negating word ([`NEGATING`]) in the clause before the task, case aside. A clause
// ends at a word that ends in `.`, `,`, `;` or `:`, and at `and`, `but` or `then`.
//
// A ruling names every change of the batch, those it keeps among them, so the task's name alone proves nothing: "Re-run the batch
// with 477 T141 and 454 T15 only", "Do not eject 454 T15". Nor is it enough to look at the word just before the eject word: "Re-run
// without ejecting 454 T15" would be caught, but not "no need to eject 454 T15" or "Eject neither 454 T15 nor 477 T141".
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone
fn ejects(what: &str, feature: &str, task: &str) -> bool {
    // a standalone task's id names it alone
    let id = if karo_text::py_text::is_standalone(task) {
        task.to_lowercase()
    } else {
        format!("{feature} {task}").to_lowercase()
    };
    // a feature's task may be named by its whole id, `F454.T15`
    let whole = format!("f{feature}.{task}").to_lowercase();
    let what = what.to_lowercase().replace(&whole, &id);
    let mut clause = Vec::new();
    let mut clauses = Vec::new();
    for word in what.split_whitespace() {
        if matches!(word, "and" | "but" | "then") {
            clauses.push(std::mem::take(&mut clause));
            continue;
        }
        clause.push(word);
        if word.ends_with(['.', ',', ';', ':']) {
            clauses.push(std::mem::take(&mut clause));
        }
    }
    clauses.push(clause);
    clauses.iter().any(|words| {
        words.iter().enumerate().any(|(i, w)| {
            if !bare(w).starts_with("eject") {
                return false;
            }
            let Some(k) =
                (i + 1..words.len()).find(|&k| names_batch(&words[i + 1..=k].join(" "), &id))
            else {
                return false;
            };
            !words[..k]
                .iter()
                .enumerate()
                .any(|(j, x)| j != i && NEGATING.contains(&bare(x)))
        })
    })
}

// The words that negate an eject word anywhere before its task in one clause, and those that leave the task out of the ejection or
// keep it ("Eject everything except 454 T15", "Eject 477 T141 to keep 454 T15").
const NEGATING: &[&str] = &[
    "not",
    "never",
    "no",
    "don't",
    "without",
    "rather",
    "instead",
    "neither",
    "nor",
    "need",
    "nothing",
    "except",
    "excluding",
    "other",
    "apart",
    "save",
    "keep",
    "keeping",
    "leave",
    "leaving",
];

// `word` without the punctuation around it, its apostrophe kept.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
}

#[cfg(test)]
mod tests;
