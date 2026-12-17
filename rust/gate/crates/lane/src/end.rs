// `make lane-end BATCH= REASON=` (feature 464 T44): the verb that ENDS AN OPEN BATCH, nothing landed and nothing ejected. Why it
// exists: a snapshot batch's resume reruns the tip it last froze (`runner::run::snapshot::again`), so a red its one fix-up cannot
// answer - lane-13's duplicate task row from the session's hand carries, 2026-11-29 - stops the runner on every start, and the round
// arbiter's ruling `ask:lane-13-t25` ("End batch lane-13 and eject nothing") had no command to carry it out.
//
// What it writes is what the runner's own end writes (`runner::run::landed_line`, shared with `ended_batch`): one `landed` line,
// `landed` empty, `ejected` the changes the batch's own `eject` lines had already ejected (none on lane-13), its runs and minutes,
// and an `ended` object (`by`, `reason`, `ruling`); then ONE `owed` line. So every reader of the lane's log reads the batch ended:
// `state_of` maps `landed` to `Landed`, the batch is no longer `open()` (Recovery resumes nothing), each hand-in it held is neither
// landed nor ejected nor in an open batch and so reads `waiting` again, and its fix-up's repair entry, open only while the batch
// awaits its fix-up, closes. The candidate's ref `refs/l7r/batch/<id>` is deleted, as the runner's end deletes it; the done refs
// are kept - the hand-ins wait. Develop's next snapshot then forms a new batch (`snapshot::step`), with whatever fix has reached
// develop by then.
//
// REFUSED, nothing written: without a batch or a reason of two words or more (exit 2); a reason naming no round arbiter's trigger
// (`ask:<...>`, exit 2) - a batch is ended only on a ruling, never as a session's shortcut past a red; a trigger no
// `specs/*/arbiter.jsonl` row holds with a ruling, read in the tree the verb runs in and in the coordinator's tree (the clone today), where the arbiter
// records it uncommitted (exit 1); a ruling whose row does not name the batch (exit 1: the wrong trigger named); a live runner (exit 1: it
// would resume the batch under the line) - the runner's lock is TAKEN, not probed, and held until both lines are written and the ref
// deleted, so no runner starts in between; a batch the log has none of, or one not open (exit 1).
//
// ITS FIX-UP IS NOT LOST WITH THE REF (464 T69 (4), [`carry`]): one that arrived is carried onto `staging` at `hand-in-base`
// `staged`, or kept at `refs/l7r/fixup-ended/<id>` and named in the `owed` line; one whose carry stopped and was filed as an
// integrate repair has its own entry answered moot by that filing, its done refs parked (477 T127: lane-280's r331, left beside
// r333 for a hand `make repair-moot`).
//
// ITS FIX-UP'S TREE IS FREED (477 T636, [`fixup_tree`]): the pool tree held for its fix-up's builder released, its uncommitted work
// kept at `refs/l7r/fixup-ended/<id>` first - lane-551's r573 tree stayed held about 40 minutes until the session freed it by hand.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::checks::arbiter::{rulings_of, spec_dirs};
use l7r_shared::tool::{flock, flock_within};
use serde_json::{json, Value};

use crate::log;
use crate::runner::{self, run::BATCH_REF};

const USAGE: &str = "lane: make lane-end BATCH=<id> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";

fn refuse(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// The first `ask:<trigger>` the reason names, its surrounding punctuation dropped.
fn trigger_of(reason: &str) -> Option<String> {
    reason.split_whitespace().find_map(|w| {
        let at = w.find("ask:")?;
        let t = w[at..].trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'));
        (t.len() > "ask:".len()).then(|| t.to_owned())
    })
}

// Whether `text` names `id` as a whole name: `lane-13` in `lane-13's`, never in `lane-130`.
pub(crate) fn names_batch(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + id.len()..].chars().next();
        let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
        !part(before) && !part(after)
    })
}

// The trees whose `specs/*/arbiter.jsonl` are read: the one the verb runs in, then the coordinator's tree, where the arbiter records a
// ruling uncommitted (the layout resolver's: today's clone, `/diagram/.worktrees/coordinator` in the develop branch layout, never
// the main checkout; 463 T068), once each.
pub(crate) fn roots(common: &Path, cwd: &Path) -> Vec<PathBuf> {
    let top = crate::lane::git(cwd, &["rev-parse", "--show-toplevel"])
        .map_or_else(|| cwd.to_path_buf(), |t| PathBuf::from(t.trim()));
    let clone = l7r_shared::layout::Layout::from_common(common).coordinator();
    let mut out = vec![top];
    if !out.contains(&clone) {
        out.push(clone);
    }
    out
}

// The row of the ruling on `trigger`, from the first of `roots` that records one.
pub(crate) fn ruling(roots: &[PathBuf], trigger: &str) -> Option<Value> {
    roots
        .iter()
        .flat_map(|r| spec_dirs(r, ""))
        .filter_map(|d| rulings_of(&d).get(trigger).cloned())
        .find(|row| row["ruling"].as_str().is_some_and(|r| !r.trim().is_empty()))
}

// `make lane-end`: batch `batch` of the lane under `common` ended on `reason`, run from `cwd` (the module's doc).
#[must_use]
pub fn end(common: &Path, cwd: &Path, batch: Option<&str>, reason: Option<&str>) -> Reply {
    let id = batch.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || !l7r_shared::escape::enough(reason) {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(trigger) = trigger_of(reason) else {
        return refuse("lane: a batch is ended only on the round arbiter's ruling - REASON= names its trigger (ask:<trigger>), and make arbiter-ask asks one\n".to_owned(), 2);
    };
    let roots = roots(common, cwd);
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
            format!("lane: the ruling {trigger} does not name batch {id} - name the ruling that ends it\n"),
            1,
        );
    }
    // the runner's own lock, held until the lines are written and the ref deleted: a probe let go at once let a runner start in the
    // gap and resume the batch under the line (464 T44's tier review, f-on-062b8e8d5f)
    let Ok(Some(lock)) = flock_within(&runner::lock_path(common), 0.0) else {
        return refuse(
            format!("lane: the lane's runner is alive, and would resume batch {id} - make lane-stop NOW=1 first, then make lane-end again\n"),
            1,
        );
    };
    let said = ended(common, id, reason, &trigger);
    let _ = flock(&lock, "-u");
    said
}

// The open batch `id` ended, the runner's lock held by the caller: the log read, the batch found open, its lines written.
fn ended(common: &Path, id: &str, reason: &str, trigger: &str) -> Reply {
    let lane = log::read(common);
    let Some(b) = log::batches(&lane).into_iter().rev().find(|b| b.id == id) else {
        return refuse(format!("lane: the lane's log has no batch {id}\n"), 1);
    };
    if !b.open() {
        return refuse(
            format!(
                "lane: batch {id} is not open ({}) - nothing to end\n",
                b.state
            ),
            1,
        );
    }
    match write(common, &b, reason, trigger) {
        Ok(words) => Reply {
            stdout: format!("{words}\n"),
            stderr: String::new(),
            code: 0,
        },
        Err(e) => refuse(format!("{e}\n"), 1),
    }
}

// The batch `b`'s `landed` and `owed` lines written and its candidate's ref deleted; the `owed` line's words.
fn write(common: &Path, b: &log::Batch, reason: &str, trigger: &str) -> Result<String, String> {
    let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
    let (mut line, ejected, minutes, runs) = runner::run::landed_line(&b.lines, &b.id, &[], runs);
    line["ended"] = json!({"by": "make lane-end", "reason": reason, "ruling": trigger});
    let utc = l7r_gate_core::record::repo::utc_now();
    log::append(common, &utc, "landed", &line)?;
    // its fix-up, read at the ref before it goes: carried onto `staging`, or kept and named (464 T69 (4), [`carry`])
    let mut fix = carry::carried(common, &b.lines, &b.id, trigger);
    // the tree held for its fix-up's builder freed, its uncommitted work kept first (477 T636, [`fixup_tree`])
    fix.push_str(&fixup_tree::freed(
        common,
        &b.lines,
        &b.id,
        &crate::watchdog::release,
    ));
    let _ = crate::lane::git(
        common,
        &["update-ref", "-d", &format!("{BATCH_REF}{}", b.id)],
    );
    let out = if ejected == 0 {
        "nothing ejected".to_owned()
    } else {
        format!("its {ejected} earlier ejection(s) standing")
    };
    let waiting = b.changes.len() - ejected.min(b.changes.len());
    let words = format!(
        "lane: batch {} ended by make lane-end on the round arbiter's ruling {trigger} - nothing landed, {out} ({runs} run(s), {minutes} minutes): its {waiting} change(s) wait again, and develop's next snapshot forms a new batch{fix}",
        b.id
    ) + &log::flaky_said(&b.lines);
    log::append(common, &utc, "owed", &json!({"batch": b.id, "line": words}))?;
    Ok(words)
}

pub(crate) mod carry;
pub mod eject;
pub(crate) mod fixup_tree;
pub mod tier_carry;

#[cfg(test)]
mod tests;
