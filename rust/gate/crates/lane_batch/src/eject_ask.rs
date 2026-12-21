// `make lane-eject BATCH= C= REASON=` (477 T146): ONE CHANGE OF AN OPEN BATCH ASKED EJECTED on the round arbiter's ruling. Why it
// exists: lane-292 (2026-12-07) stopped open on a first-pass row naming no change of it, and the ruling `ask:lane-292-record-gate`
// said to eject 454 T17 and run the rest - but no command ejects one change by hand, so the batch was held, ended and formed again
// in its place (3 refused attempts, then 13 minutes of hand steps: `make lane-hold`, `make lane-end`, `make lane-release`).
//
// What it writes is ONE `eject-asked` line (`batch`, `change` whole, `reason`, `ruling`, `units` the ruling's as its repair
// carries them, `tripwire::units`); the runner does the ejection at its next run of the batch, before the gate
// (`run::snapshot::asked`), as it ejects a placed red - reverted on `staging` and on the candidate, filed as a `fix` repair
// `why` `arbiter` whose `attempt` is the trigger - so the revert, the repair and the carrying back of later hand-ins stay the
// runner's own, in its tree and under its locks. A snapshot batch's only: the lane forms no other kind since lane-12.
//
// REFUSED, nothing written, as `make lane-end` refuses (the lane crate's `end.rs`): no batch, change or reason of two words (exit 2), a reason
// naming no `ask:<trigger>` (exit 2), a trigger no ruling holds or one whose row does not name the batch (exit 1), a live runner
// (exit 1; its lock taken until the line is written); and (exit 1) a ruling whose `what` asks none of the change's `<feature> <task>`
// ejected ([`ejects`], 477 T156) - the guard against ejecting the wrong change - a batch the log has none of, one not open or not
// a snapshot's, a change it does not hold, one already ejected, or one already asked.

use std::path::{Path, PathBuf};

use l7r_base::tool::{flock, flock_within};
use l7r_gate_core::Reply;
use serde_json::{json, Value};

use crate::lines::{EVENT, MODE};
use crate::log;
use crate::ruling::{names_batch, refuse, roots, ruling, trigger_of};

const USAGE: &str = "lane: make lane-eject BATCH=<id> C=<change> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";

// `make lane-eject`: the change `change` of batch `batch` of the lane under `common` asked ejected on `reason`, run from `cwd`
// (the module's doc).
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

// [`eject`] with the trees whose rulings are read given as `roots`, asked only once the ask's words stand (491 T16: its one git
// call, the tree's top, is the reader's; the decision runs on the lane's and the pool's logs and the rulings' rows).
fn eject_on(
    common: &Path,
    roots: &dyn Fn() -> Vec<PathBuf>,
    (batch, change, reason): (Option<&str>, Option<&str>, Option<&str>),
) -> Reply {
    let id = batch.map(str::trim).unwrap_or_default();
    let change = change.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || change.is_empty() || !l7r_base::escape::enough(reason) {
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
                "lane: no ruling of the round arbiter holds the trigger {trigger} (read: every specs/*/arbiter.jsonl of {}) - make arbiter-ask asks one\n",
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
                    .map(|c| l7r_gate_land_base::branches::short(c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            1,
        );
    };
    let short = l7r_gate_land_base::branches::short(&sha);
    if l7r_lane::lane_log::less_ejected([sha.clone()].into(), &lane).is_empty() {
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
    let utc = l7r_gate_core::record::repo::utc_now();
    let entry =
        json!({"batch": id, "change": sha, "reason": reason, "ruling": trigger, "units": units});
    log::append(common, &utc, EVENT, &entry).map_or_else(|e| refuse(format!("{e}\n"), 1), |()| Reply {
        stdout: format!(
            "lane: {short} ({feature} {}) of batch {id} asked ejected on the round arbiter's ruling {trigger} - make lane-start runs the batch (a hand-in starts it too), which reverts it on staging and the candidate before its next run, files it as the ruling's repair (why arbiter), and runs the rest\n",
            tasks.join(" ")
        ),
        stderr: String::new(),
        code: 0,
    })
}

// Whether the ruling's `what` asks task `task` of feature `feature` ejected (477 T156, T158): some clause of it (split at `.`, `,`,
// `;` or `:` before a space, and at `and`, `but` or `then`) names `<feature> <task>` whole, after an eject word (`eject`, `ejects`,
// ...), with no negating word ([`NEGATING`]) anywhere in the clause before the task but the eject word itself, case aside. WHY:
// lane-292's real ruling names all three of its changes in `asked` and says "Re-run batch lane-292 with 477 T141 and 454 T15 only"
// and "Do not eject T15" in `what`, so a bare task id matched anywhere in the row let every change of the batch through, and a T17
// of any feature with them; and a negation read only from the word just before the eject word let "Re-run without ejecting 454
// T15", "Rather than ejecting 454 T15", "no need to eject 454 T15" and "Eject neither 454 T15 nor 477 T141" eject what they keep
// (477 T158). A command - the eject word opening its clause, after an item marker like "(1)" or nothing - has no word before it to
// negate, so it ejects unless a negating word stands between it and the task ("Eject neither 454 T15 nor ...").
fn ejects(what: &str, feature: &str, task: &str) -> bool {
    let id = format!("{feature} {task}").to_lowercase();
    let what = what.to_lowercase();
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

// The words that negate an eject word anywhere before its task in one clause (477 T158), and those that leave the task out of the
// ejection or keep it ("Eject everything except 454 T15", "Eject 477 T141 to keep 454 T15", 477 T160).
const NEGATING: [&str; 20] = [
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
