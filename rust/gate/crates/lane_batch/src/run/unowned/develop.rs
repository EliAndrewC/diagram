// A FIRST-PASS ROW DEVELOP ANSWERS (477 T151; the round arbiter's ruling `ask:t151-hold-three-occurrences`): a snapshot batch's
// first pass refused on rows naming no change and no file of the batch - and no other row of the refusal naming a change of it
// ([`super::beside`]) - WAITS ON `develop` ([`WAIT`], `pending`): the runner stops as before, but no resume runs the frozen
// snapshot again, which no run can pass (`snapshot`'s doc, 464 T78). Once `develop`'s tip is past the snapshot - read at a
// resume and at each step's poll of the open batch - those rows' checks run ONCE on each tip ([`recheck`]: `make land`'s first pass
// alone, `L7R_LAND_FIRST_PASS`, over the refused attempt's set, in the lane's tree brought onto `origin/main` at that tip):
//
// - none of those checks refusing there, the batch ENDS, nothing landed or ejected, one [`REFORMED`] line naming the rows and
//   `develop`'s answering tip, and the next step forms the batch on a fresh snapshot of `develop`'s tip by itself - the hand route
//   lane-375 took (`ask:lane-375-plan-gate-answered-on-develop`), with no hold, no ask and no `make lane-end`;
// - refused there too (`refused`), it waits, no hand-in or start running it: the first such tip stops the runner with the
//   session's hold-and-ask as its fallback, and each later tip of `develop` is re-checked once - the row's own check is the
//   answer the T151 line names (the record gate's is `record-owed`), so the batch re-forms by itself on the first tip that answers;
// - the batch the one before it re-formed, refused so again (`rebuilt`: re-formed ONCE), waits the same way, each later tip
//   re-checked once, but a tip that answers it is not a second re-form: one `owed` line wakes the session (`answered`), which
//   ends it with `make lane-end`, and the wait is over.
//
// DEVELOP PAST THE SNAPSHOT ALREADY when the rows refuse (497 T62): nothing is waited for - the batch ends there and then as a stale
// stop does ([`super::past`]), its changes formed again on that tip by the runner's next step, whose first pass asks the rows; a batch
// itself re-formed for such a row waits as above. WHY: the wait stopped the runner, and its first pass over the tip was run again by the
// batch formed there.
//
// Each check is told by its row's unit up to its first `:` (`first-pass plan-gate.sh`), so a row whose words differ at the tip
// (another feature named) is the same check refusing. WHY: three batches were refused so and ended by hand under a ruling each -
// lane-292 (2026-12-07, 3 attempts and about 13 minutes by hand), lane-369 (2026-12-09, 8 attempts over about 100 minutes, 19
// changes and 10 hand-ins held off main) and lane-375 (2026-12-10, 2 attempts, 13 changes held) - each row answered on `develop`
// but unreachable from the frozen snapshot, and every hand-in restarting the runner into the same refusal.

use std::path::Path;

use l7r_gate_land::land::branches::{self, short, DEVELOP};
use l7r_gate_land::land::FIRST_PASS;
use serde_json::{json, Value};

use super::super::snapshot::red::onto_main;
use super::super::{
    all_hand_ins, attempt_named, bring, ended_batch, fixup, stopped, Attempt, HandIn, LandArgs,
    Lane,
};
use crate::attribute;
use crate::log::{self, Batch};
use crate::place::Place;

// The lane log's event of a batch waiting on `develop` (its `state` `pending`, `refused` or `rebuilt`).
pub const WAIT: &str = "develop-wait";
// The lane log's event of a batch ended to re-form on `develop`'s tip, which answered its rows.
pub const REFORMED: &str = "reformed";
const PENDING: &str = "pending";
const REBUILT: &str = "rebuilt";
const ANSWERED: &str = "answered";

// The check a row's unit names: its words up to the first `:` (`first-pass plan-gate.sh`).
fn check_of(unit: &str) -> &str {
    unit.split(':').next().unwrap_or(unit)
}

// Whether batch `id` is the one the snapshot batch before it re-formed ([`REFORMED`]): it is not re-formed again.
pub(super) fn rebuilt(lines: &[Value], id: &str) -> bool {
    let snapshots: Vec<&str> = lines
        .iter()
        .filter(|x| x["event"] == "batch" && x["mode"] == crate::lines::MODE)
        .filter_map(|x| x["batch"].as_str())
        .collect();
    let at = snapshots.iter().position(|b| *b == id).unwrap_or_default();
    at.checked_sub(1).is_some_and(|i| {
        lines
            .iter()
            .any(|x| x["event"] == REFORMED && x["batch"] == snapshots[i])
    })
}

// THE REFUSAL (the module's doc): batch `id`, frozen at `d`, refused at attempt `n` on `rows` (attempt file `at`) - its wait, the
// runner stopped.
//
// # Errors
//
// The stop's own, or a line that could not be written.
pub(in crate::run) fn waits(
    l: &Lane,
    (id, d, n): (&str, &str, usize),
    rows: &[String],
    at: &str,
    lines: &[Value],
) -> Result<Attempt, String> {
    let again = rebuilt(lines, id);
    let state = if again { REBUILT } else { PENDING };
    l.append(
        WAIT,
        &json!({"batch": id, "n": n, "frozen": d, "rows": rows, "state": state, "attempt": at}),
    )?;
    let head = format!("lane: batch {id} (develop's snapshot {}): make land's first pass refused at attempt {n} on a row naming no change of the batch and no file of it ({})", short(d), rows.join("; "));
    if again {
        return stopped(l, id, format!("{head} - it is the batch re-formed once on develop's tip for such a row (477 T151), so it is not re-formed again: it waits, no hand-in running it, each later tip of develop re-checked once and the session woken when one answers it; meanwhile {}: {at}", hold_and_ask(id)));
    }
    stopped(l, id, format!("{head} - the runner stopped, the batch open, nothing ejected, and it waits for develop to move past its snapshot: no resume runs the snapshot again, and each tip of develop past it runs those rows' checks once, the batch re-forming by itself on the first where they pass (477 T151): {at}"))
}

// The session's hold-and-ask, the route a wait falls back to.
fn hold_and_ask(id: &str) -> String {
    format!("the session's hold-and-ask - `make arbiter-ask` with this line, then `make lane-end BATCH={id}` on its ruling")
}

// Whether open batch `b` waits on `develop` (the module's doc): its last [`WAIT`] line, where it has one and no change was asked
// ejected after it - the session's ruling acted on (`make lane-eject`, 477 T146), which the batch's next run carries out.
fn state(b: &Batch) -> Option<&Value> {
    let at = b.lines.iter().rposition(|x| x["event"] == WAIT)?;
    let asked = b.lines[at..]
        .iter()
        .any(|x| x["event"] == crate::lines::EVENT);
    (!asked).then(|| &b.lines[at])
}

// Whether open batch `b` waits on `develop`: no attempt of it runs.
pub(in crate::run) fn held(b: &Batch) -> bool {
    state(b).is_some()
}

// THE POLL of open batch `b` (a resume's, a step's; the lane's tree's lock the caller's): a wait not yet `answered` whose `develop` tip is
// past its snapshot and the tip last re-checked, re-checked once there; true where it was.
//
// # Errors
//
// `develop` unreadable, the re-check's own, the stop, or a line that could not be written.
pub(in crate::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some(wait) = state(b).filter(|x| x["state"] != ANSWERED) else {
        return Ok(false);
    };
    let tip = branches::tip(&l.coordinator_tree(), DEVELOP)?.unwrap_or_default();
    let ask = |rows: &[String], set: &[HandIn]| brought(l, &b.id, &tip, rows, set);
    polled(l, b, wait, &tip, &ask)
}

// Whether `develop`'s tip `tip` is one the wait `wait` has not asked: none read, the tip last re-checked, or else the snapshot, is not.
fn unasked(wait: &Value, tip: &str) -> bool {
    let seen = wait["develop"].as_str().or(wait["frozen"].as_str());
    !tip.is_empty() && tip != seen.unwrap_or_default()
}

// [`recheck`] in the lane's tree, brought for batch `id`.
fn brought(l: &Lane, id: &str, tip: &str, rows: &[String], set: &[HandIn]) -> Rechecked {
    recheck(l, (id, &bring(l, id)?), tip, rows, set)
}

// What the re-check answers: whether the rows' checks passed at the tip, and its attempt file.
type Rechecked = Result<(bool, String), String>;

// The wait `wait` of open batch `b` over `develop`'s tip `tip` (491 T05: read before), its rows asked there by `recheck` where it is
// [`unasked`]: the batch re-formed, its session woken, or the wait going on. True: the tip was asked.
fn polled(
    l: &Lane,
    b: &Batch,
    wait: &Value,
    tip: &str,
    recheck: &dyn Fn(&[String], &[HandIn]) -> Rechecked,
) -> Result<bool, String> {
    if !unasked(wait, tip) {
        return Ok(false);
    }
    let frozen = wait["frozen"].as_str().unwrap_or_default();
    let rows: Vec<String> = wait["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_str().map(str::to_owned))
        .collect();
    let set = set_of(l, b);
    let (passed, recheck) = recheck(&rows, &set)?;
    let n = &wait["n"];
    let head = format!(
        "lane: batch {} (develop's snapshot {}): make land's first pass refused at attempt {n} on a row naming no change of the batch and no file of it ({})",
        b.id,
        short(frozen),
        rows.join("; ")
    );
    let rebuilt = wait["state"] == REBUILT;
    // A RE-FORMED BATCH A TIP ANSWERS is not re-formed twice: the session woken once, the wait ended
    if passed && rebuilt {
        l.append(
            WAIT,
            &json!({"batch": b.id, "n": n, "frozen": frozen, "develop": tip, "rows": rows, "state": ANSWERED, "attempt": recheck}),
        )?;
        let line = format!("{head}, and develop's tip {} answers it (those rows' checks run there: {recheck}) - it was re-formed once already, so it is not re-formed again (477 T151): `make lane-end BATCH={}` ends it and the next step forms its changes on develop's tip", short(tip), b.id);
        l.append("owed", &json!({"batch": b.id, "line": line}))?;
        return Ok(true);
    }
    if passed {
        l.append(
            REFORMED,
            &json!({"batch": b.id, "frozen": frozen, "develop": tip, "rows": rows, "attempt": recheck}),
        )?;
        let line = format!("{head}, and develop's tip {} answers it (those rows' checks run there: {recheck}) - the batch ended, nothing landed, nothing ejected, and re-forms on it by itself once (477 T151): its changes wait for the next step's batch", short(tip));
        fixup::ended(l, &b.id);
        let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
        ended_batch(l, &b.id, &set, &[], Some(line), runs, None)?;
        return Ok(true);
    }
    let now = if rebuilt { REBUILT } else { "refused" };
    let refused = json!({"batch": b.id, "n": n, "frozen": frozen, "develop": tip, "rows": rows, "state": now, "attempt": recheck});
    l.append(WAIT, &refused)?;
    // the first tip refusing it wakes the session once; a later one is said by its line alone
    if wait["state"] != PENDING {
        return Ok(true);
    }
    stopped(l, &b.id, format!("{head}, and develop's tip {} refuses it too (those rows' checks run there: {recheck}) - it waits, no hand-in running it again, each later tip of develop re-checked once and the batch re-forming on the first that answers it; should none, {}", short(tip), hold_and_ask(&b.id)))
}

// The set of batch `b`'s refused attempt (its last `run` line's), as the pool's log's hand-ins.
fn set_of(l: &Lane, b: &Batch) -> Vec<HandIn> {
    let all = all_hand_ins(l.common);
    let last = b.lines.iter().rev().find(|x| x["event"] == "run");
    last.and_then(|x| x["set"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str())
        .filter_map(|s| all.iter().find(|h| log::names(&h.commit, s)).cloned())
        .collect()
}

// THE RE-CHECK (the module's doc): `make land`'s first pass alone over `set`, in the lane's `tree`, brought and taken onto `origin/main` at
// `tip` - whether none of `rows`' checks refused there, and its attempt file. A tip that does not merge clean, or a first pass that
// ended with no exit code or with no row read, is refused.
fn recheck(
    l: &Lane,
    (id, tree): (&str, &Path),
    tip: &str,
    rows: &[String],
    set: &[HandIn],
) -> Rechecked {
    let (code, reds, at) = asked_at(l, (id, tree), tip, set)?;
    Ok((passed(code, &reds, rows), at))
}

// [`recheck`]'s first pass at `tip`: its exit code, -1 where none ran to its end, its reds and its attempt file.
pub(super) fn asked_at(
    l: &Lane,
    (id, tree): (&str, &Path),
    tip: &str,
    set: &[HandIn],
) -> Result<(i32, Vec<attribute::Red>, String), String> {
    let (path, file, err) = attempt_named(l, &format!("{id}-develop-{}.log", short(tip)))?;
    let at = path.to_string_lossy().into_owned();
    let todo: Vec<&HandIn> = set.iter().collect();
    let merged = onto_main(tree, tip) && !todo.is_empty();
    let code = merged
        .then(|| first_pass(tree, id, &todo, (file, err)))
        .transpose()?
        .unwrap_or(-1);
    let output = std::fs::read_to_string(&path).unwrap_or_default();
    let reds = attribute::reds(&[], ("", ""), &Place::read(tree, &[]), &output);
    Ok((code, reds, at))
}

// Whether a first pass that exited `code` with `reds` passed every check `rows` name: read, and none of them among its rows.
fn passed(code: i32, reds: &[attribute::Red], rows: &[String]) -> bool {
    let checks: Vec<&str> = rows.iter().map(|r| check_of(r)).collect();
    let still = reds
        .iter()
        .any(|r| r.is_row() && checks.contains(&check_of(&r.unit)));
    let read = code == 0 || (code > 0 && reds.iter().any(attribute::Red::is_row));
    read && !still
}

// `make land`'s first pass alone over `todo` in `tree`, into `out`: its exit code, -1 where it has none.
fn first_pass(
    tree: &Path,
    id: &str,
    todo: &[&HandIn],
    (file, err): (std::fs::File, std::fs::File),
) -> Result<i32, String> {
    let args = LandArgs::of(tree, id, todo)?;
    Ok(args
        .command(tree, id, &[(FIRST_PASS, "1")])
        .stdout(file)
        .stderr(err)
        .status()
        .map_or(-1, |x| x.code().unwrap_or(-1)))
}

#[cfg(test)]
mod tests;
