// A batch that waits on `develop`. A snapshot batch's first pass may be refused on rows that name no change of the batch and no file,
// with no other row that names a change of it ([`super::beside`]). No run of the frozen snapshot can pass then, while `develop` may
// answer the rows. So the batch waits ([`WAIT`], `pending`): the runner stops, and no resume or hand-in runs the snapshot again. Once
// `develop`'s tip is past the snapshot - looked at in a resume and at each step's poll of the open batch - the rows' checks run once on
// each tip ([`recheck`]: `make land`'s first pass alone, `KARO_LAND_FIRST_PASS`, over the refused attempt's set, in the lane's tree
// brought onto `origin/main` at that tip):
//
// - Where none of those checks refuses there, the batch ends, nothing landed or ejected, with one [`REFORMED`] line naming the rows and
//   the answering tip, and the next step forms its changes again on `develop`'s tip without a hand.
// - Where one refuses there too (`refused`), it goes on waiting. The first such tip stops the runner, its line waking no one, since the
//   wait's own first line woke the session with its hold-and-ask as the fallback; each later tip is checked once, and the batch forms
//   again on the first that answers, whose line wakes no one either ([`ANSWERS`]).
// - A batch that was itself formed again so, and is refused so once more (`rebuilt`), waits in the same way but is not formed again a
//   second time: when a tip answers it, one `owed` line wakes the session (`answered`), which ends it with `make lane-end`.
//
// Where `develop` is past the snapshot already when the rows refuse, there is nothing to wait for, and a wait's first pass over the tip
// would be run again by the batch formed there. The batch ends at once as one on a stale snapshot does ([`super::past`]), unless it was
// itself formed again for such a row.
//
// A check is known by its row's unit up to the first `:` (`first-pass plan-gate.sh`), so a row whose words differ at the tip, naming
// another feature say, is still the same check refusing.

use std::path::Path;

use karo_gate_land_base::branches::{self, short, DEVELOP};
use karo_gate_land_run::FIRST_PASS;
use serde_json::{json, Value};

use super::super::snapshot_base::onto::onto_main;
use super::super::{
    all_hand_ins, attempt_named, bring, ended_batch, fixup, stopped, stopped_quietly, Attempt,
    HandIn, LandArgs, Lane,
};
use crate::attribute;
use crate::log::{self, Batch};
use crate::place::Place;

// The lane log's event of a batch waiting on `develop` (its `state` is `pending`, `refused`, `rebuilt` or `answered`).
pub const WAIT: &str = "develop-wait";
// The lane log's event of a batch ended to form again on `develop`'s tip, which answered its rows or is only past its snapshot
// ([`super::past`]).
pub const REFORMED: &str = "reformed";
// The words of the end line of a batch that a tip answered: it forms again by itself, so the line owes the session nothing (`landed.rs`'s
// `ended_batch`).
// PROCESS: COORDINATOR_KEPT_AWAKE.woken_only_to_act
pub const ANSWERS: &str = "re-forms on it by itself once (477 T151)";
const PENDING: &str = "pending";
const REBUILT: &str = "rebuilt";
const ANSWERED: &str = "answered";

// The check a row's unit names: its words up to the first `:` (`first-pass plan-gate.sh`).
fn check_of(unit: &str) -> &str {
    unit.split(':').next().unwrap_or(unit)
}

// Whether batch `id` is one that the snapshot batch before it formed again ([`REFORMED`]): the wait here does not form it again a
// second time.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop
#[must_use]
pub fn rebuilt(lines: &[Value], id: &str) -> bool {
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

// Starts the wait of batch `id`, frozen at `d` and refused at attempt `n` on `rows` (attempt file `at`), and stops the runner.
//
// # Errors
//
// The stop's own, or a line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop
pub fn waits(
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
    stopped(l, id, format!("{head} - the runner stopped, the batch open, nothing ejected, and it waits for develop to move past its snapshot: no resume runs the snapshot again, and each tip of develop past it runs those rows' checks once, the batch re-forming by itself on the first where they pass (477 T151); should none, {}: {at}", hold_and_ask(id)))
}

// The session's hold-and-ask, the route a wait falls back to.
fn hold_and_ask(id: &str) -> String {
    format!("the session's hold-and-ask - `make arbiter-ask` with this line, then `make lane-end BATCH={id}` on its ruling")
}

// The last [`WAIT`] line of open batch `b`, where it waits on `develop`. A change asked ejected since (`make lane-eject`) ends the
// wait: it is the session acting on a ruling, which the batch's next run carries out.
fn state(b: &Batch) -> Option<&Value> {
    let at = b.lines.iter().rposition(|x| x["event"] == WAIT)?;
    let asked = b.lines[at..]
        .iter()
        .any(|x| x["event"] == crate::lines::EVENT);
    (!asked).then(|| &b.lines[at])
}

// Whether open batch `b` waits on `develop`: no attempt of it runs.
#[must_use]
pub fn held(b: &Batch) -> bool {
    state(b).is_some()
}

// Checks an open batch that waits, once for each tip of `develop` past its snapshot; true where a tip was asked. A wait already
// `answered` is left to the session. The caller holds the lock of the lane's tree.
//
// # Errors
//
// `develop` unreadable, the re-check's own, the stop, or a line that could not be written.
pub fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some(wait) = state(b).filter(|x| x["state"] != ANSWERED) else {
        return Ok(false);
    };
    let tip = branches::tip(&l.coordinator_tree(), DEVELOP)?.unwrap_or_default();
    let ask = |rows: &[String], set: &[HandIn]| brought(l, &b.id, &tip, rows, set);
    polled(l, b, wait, &tip, &ask)
}

// Whether the wait `wait` has yet to ask `develop`'s tip `tip`. False where no tip was read, and where `tip` is the one last asked or,
// with none asked yet, the snapshot itself.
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

// Asks `develop`'s tip `tip` the rows of the wait `wait` of open batch `b` where it is [`unasked`]: the batch is formed again, or its
// session woken, or the wait goes on. True where the tip was asked. The tip and `recheck` are handed in so that the tests need no `make
// land`.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop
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
    // a batch is formed again only once: the session is woken and the wait is over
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
        let line = format!("{head}, and develop's tip {} answers it (those rows' checks run there: {recheck}) - the batch ended, nothing landed, nothing ejected, and {ANSWERS}: its changes wait for the next step's batch", short(tip));
        fixup::ended(l, &b.id);
        let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
        ended_batch(l, &b.id, &set, &[], Some(line), runs, None)?;
        return Ok(true);
    }
    let now = if rebuilt { REBUILT } else { "refused" };
    let refused = json!({"batch": b.id, "n": n, "frozen": frozen, "develop": tip, "rows": rows, "state": now, "attempt": recheck});
    l.append(WAIT, &refused)?;
    // the first tip refusing it stops the runner, waking no one: the wait's first line gave the session its route; a later one is said
    // by its line alone
    if wait["state"] != PENDING {
        return Ok(true);
    }
    stopped_quietly(l, &b.id, format!("{head}, and develop's tip {} refuses it too (those rows' checks run there: {recheck}) - it waits, no hand-in running it again, each later tip of develop re-checked once and the batch re-forming on the first that answers it; should none, {}", short(tip), hold_and_ask(&b.id)))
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

// Whether none of `rows`' checks refuses at `tip`, and the attempt file: `make land`'s first pass alone over `set`, in the lane's
// `tree` brought onto `origin/main` at that tip. A tip that does not merge clean counts as refusing, as does a first pass that ended
// with no exit code, or that failed with no row to read.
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
pub fn asked_at(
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
//
// # Errors
//
// A set whose landing's arguments cannot be told.
pub fn first_pass(
    tree: &Path,
    id: &str,
    todo: &[&HandIn],
    (file, err): (std::fs::File, std::fs::File),
) -> Result<i32, String> {
    let args = LandArgs::of(tree, id, todo)?;
    let pass = || args.command(tree, id, &[(FIRST_PASS, "1")]);
    Ok(crate::ask::settled(pass, (file, err)))
}

#[cfg(test)]
mod tests;
