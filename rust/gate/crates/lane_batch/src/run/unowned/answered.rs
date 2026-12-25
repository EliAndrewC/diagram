// Holds the next batch back until `develop` answers the check that ended the last one. Where the last snapshot batch ended on a row
// about files no change holds (the [`super::EVENT`] line, with the `checks` it names), each later tip of `develop` is asked those
// checks once, by `make land`'s first pass alone over the changes a batch would hold ([`asked_at`]). While the tip refuses them, no
// batch forms and the step says so (`declines`, which becomes the session's `owed` line once it has stood its bound). Without this, any
// filing that moved `develop` would form a batch that runs for minutes into the same refusal.
//
// Where the row that refuses at the tip names a change of the set, the batch forms and ejects that change: a wait would hold every
// change on a red that only the batch can route. The batch forms too where the first pass could not be read or the tip does not merge
// clean, since its own run deals with those.

use serde_json::{json, Value};

use super::develop::{asked_at, WAIT};
use super::{by_files, EVENT};
use crate::attribute::{self, Change, Red};
use crate::log::HandIn;
use crate::run::{bring, last_wrote, Lane};

const REFUSED: &str = "refused";
const ANSWERED: &str = "answered";

// The strings of `line`'s list `key`.
fn strings(line: &Value, key: &str) -> Vec<String> {
    let of = line[key].as_array().into_iter().flatten();
    of.filter_map(|x| x.as_str().map(str::to_owned)).collect()
}

// The [`EVENT`] line that ended the last snapshot batch of `lane`, where one did.
fn ended(lane: &[Value]) -> Option<&Value> {
    let batch = |x: &&Value| x["event"] == "batch" && x["mode"] == crate::lines::MODE;
    let last = &lane.iter().rfind(batch)?["batch"];
    lane.iter()
        .rfind(|x| x["event"] == EVENT && x["batch"] == *last)
}

// Whether `develop`'s tip `d` was asked the check that ended batch `id`, and refused it still.
fn asked(lane: &[Value], id: &Value, d: &str) -> Option<bool> {
    lane.iter()
        .rfind(|x| x["event"] == WAIT && x["batch"] == *id && x["develop"] == d)
        .map(|x| x["state"] == REFUSED)
}

// Whether a first pass that exited `code` with `reds` refused on one of `checks` in a row naming none of `changes`.
fn still(code: i32, reds: &[Red], checks: &[String], changes: &[Change]) -> bool {
    code > 0
        && reds
            .iter()
            .filter(|r| r.is_row() && !changes.iter().any(|c| r.row_naming(c)))
            .filter_map(Red::row_text)
            .any(|t| attribute::checks(t).iter().any(|c| checks.contains(c)))
}

// Why no batch forms at `develop`'s tip `d` over `set`, the tip asked where it was not yet; none where one may. The words do not name
// the tip, so that a wait over several tips stays one standing decline.
//
// # Errors
//
// The lane's tree could not be brought, the first pass not started, or a line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch
pub fn waits(l: &Lane, lane: &[Value], d: &str, set: &[HandIn]) -> Result<Option<String>, String> {
    let Some(end) = ended(lane) else {
        return Ok(None);
    };
    // an end whose rows name no check leaves nothing to ask, so the batch forms
    let checks = strings(end, "checks");
    if checks.is_empty() {
        return Ok(None);
    }
    let (id, rows) = (&end["batch"], strings(end, "rows"));
    let name = id.as_str().unwrap_or_default();
    let refused = if let Some(refused) = asked(lane, id, d) {
        refused
    } else {
        let tree = bring(l, name)?;
        let (code, reds, at) = asked_at(l, (name, &tree), d, set)?;
        let shas: Vec<String> = set.iter().map(|h| h.commit.clone()).collect();
        let changes: Vec<Change> = by_files(&tree, &shas).into_iter().map(|(_, c)| c).collect();
        let shas: Vec<&str> = shas.iter().map(String::as_str).collect();
        let changes = last_wrote::narrowed(&tree, &reds, &changes, &shas);
        let refused = still(code, &reds, &checks, &changes);
        let state = if refused { REFUSED } else { ANSWERED };
        l.append(
            WAIT,
            &json!({"batch": id, "n": end["n"], "frozen": end["frozen"], "develop": d, "rows": rows, "state": state, "attempt": at}),
        )?;
        refused
    };
    Ok(refused.then(|| {
        format!(
            "batch {name} ended on a first-pass row on files no change holds ({}), and develop still refuses it: no batch forms till a tip of develop passes that check, each asked once (494 T74)",
            rows.join("; ")
        )
    }))
}

#[cfg(test)]
mod tests;
