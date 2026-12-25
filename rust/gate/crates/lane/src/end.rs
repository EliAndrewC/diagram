// `make lane-end BATCH= REASON=`: the verb that ENDS AN OPEN BATCH, nothing landed and nothing ejected. A snapshot batch's resume reruns
// the tip it last froze (`lane_snapshot::run::snapshot::again`), so a red that its one fix-up cannot answer, such as a duplicate task row,
// would stop the runner on every start. This verb carries out the round arbiter's ruling to end such a batch.
//
// It writes what the runner's own end writes (`crate::lines::landed_line`, shared with `ended_batch`): one `landed` line, `landed` empty,
// `ejected` the changes the batch's own `eject` lines had already ejected, its runs and minutes, and an `ended` object (`by`, `reason`,
// `ruling`); then one `owed` line. So every reader of the lane's log reads the batch as ended. `state_of` maps `landed` to `Landed`, and
// the batch is no longer `open()`, so the runner resumes nothing. Each hand-in it held is in no open batch, neither landed nor ejected, and
// so reads `waiting` again. Its fix-up's repair entry, open only while the batch awaits its fix-up, closes. The candidate's ref
// `refs/l7r/batch/<id>` is deleted, as the runner's end deletes it; the done refs are kept, since the hand-ins wait. Develop's next
// snapshot then forms a new batch (`snapshot::step`) with whatever fix has reached develop by then.
//
// It is refused, with nothing written:
// - without a batch or a reason of two words or more (exit 2);
// - where the reason names no round arbiter's trigger (`ask:<...>`, exit 2): a batch is ended only on a ruling, never as a session's
//   shortcut past a red;
// - where no `specs/open/features/*/arbiter.jsonl` row holds that trigger with a ruling (exit 1), read in the tree the verb runs in and in the
//   coordinator's tree, where the arbiter records it uncommitted;
// - where the ruling's row does not name the batch, so that the wrong trigger was named (exit 1);
// - while a runner lives, which would resume the batch under the line (exit 1);
// - where the log has no such batch, or it is not open (exit 1).
//
// ITS FIX-UP IS NOT LOST WITH THE REF (`crate::fixup_carry`). One that arrived is carried onto `staging` where `hand-in-base` is `staged`;
// one that is not to be carried is kept at `refs/l7r/fixup-ended/<id>` and named in the `owed` line. One whose carry onto `staging` stopped
// is filed as an integrate repair, and that filing answers its own entry moot and parks its done refs, so that no second entry is left for
// the same commit.
//
// ITS FIX-UP'S TREE IS FREED ([`fixup_tree`]): the pool tree held for its fix-up's builder is released, its uncommitted work kept at
// `refs/l7r/fixup-ended/<id>` first.

use std::path::Path;

use l7r_base::tool::{flock, flock_within};
use l7r_gate_core::Reply;
use serde_json::json;

use crate::batch_ref::REF as BATCH_REF;
use crate::locks;
use crate::log;
use crate::ruling::{names_batch, refuse, roots, ruling, trigger_of};

const USAGE: &str = "lane: make lane-end BATCH=<id> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";

// `make lane-end`: batch `batch` of the lane under `common` ended on `reason`, run from `cwd` (the module's doc).
#[must_use]
pub fn end(common: &Path, cwd: &Path, batch: Option<&str>, reason: Option<&str>) -> Reply {
    let id = batch.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || !l7r_base::escape::enough(reason) {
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
                "lane: no ruling of the round arbiter holds the trigger {trigger} (read: every feature's arbiter.jsonl of {}) - make arbiter-ask asks one\n",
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
    // The runner's own lock is taken, and held until the lines are written and the ref deleted. A probe let go at once would let a runner
    // start in the gap and resume the batch under the line.
    let Ok(Some(lock)) = flock_within(&locks::lock_path(common), 0.0) else {
        return refuse(
            format!("lane: the lane's runner is alive, and would resume batch {id} - make lane-stop NOW=1 TIER=lane first, then make lane-end again\n"),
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
    let (mut line, ejected, minutes, runs) = crate::lines::landed_line(&b.lines, &b.id, &[], runs);
    line["ended"] = json!({"by": "make lane-end", "reason": reason, "ruling": trigger});
    let utc = l7r_gate_core::record::repo::utc_now();
    log::append(common, &utc, "landed", &line)?;
    // its fix-up, read at the ref before it goes: carried onto `staging`, or kept and named
    let mut fix = crate::fixup_carry::carried(common, &b.lines, &b.id, trigger);
    // the tree held for its fix-up's builder freed, its uncommitted work kept first
    fix.push_str(&fixup_tree::freed(
        common,
        &b.lines,
        &b.id,
        &crate::watchdog::release,
    ));
    let _ = crate::git::git(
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
        "lane: batch {} ended by make lane-end on the round arbiter's ruling {trigger} - nothing landed, {out} ({runs} run(s), {minutes} minutes beside the builders): its {waiting} change(s) wait again, and develop's next snapshot forms a new batch{fix}",
        b.id
    ) + &log::flaky_said(&b.lines);
    log::append(common, &utc, "owed", &json!({"batch": b.id, "line": words}))?;
    Ok(words)
}

pub(crate) mod fixup_tree;

#[cfg(test)]
mod tests;
