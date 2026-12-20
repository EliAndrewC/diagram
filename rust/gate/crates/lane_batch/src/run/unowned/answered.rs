// NO BATCH FORMS TILL `develop` ANSWERS THE CHECK THAT ENDED THE LAST (494 T74): the last snapshot batch ended on a row on files no
// change holds ([`super::EVENT`], the `checks` it names), each later tip of `develop` is asked that check ONCE, by `make land`'s first
// pass alone over the changes a batch would hold ([`develop::asked_at`]), before a batch forms there. Refused still, no batch forms
// and the step says so (`declines`, the session's `owed` line once it has stood its bound); answered, the batch forms. WHY: 468 T11
// put the batch off only while `develop` stood at the snapshot, so any filing formed it again - lane-607, lane-608 and lane-609
// (2026-12-19) each ran 12 changes into the line that had ended lane-606, 10.3, 7.3 and 8.2 minutes.
//
// THE CHECK REFUSING A CHANGE OF THE SET IS NO WAIT: where the row that refuses there names one, the batch forms and ejects it - a
// wait would hold every change on a red only the batch can route. Nor is a first pass that could not be read, or a tip that does not
// merge clean: the batch forms, and its own roads read them.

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

// Why no batch forms at `develop`'s tip `d` over `set` (the module's doc), the tip asked where it was not; none where one may. The
// words name no tip, so a wait over several is one standing decline.
//
// # Errors
//
// The lane's tree could not be brought, the first pass not started, or a line that could not be written.
pub(in crate::run) fn waits(
    l: &Lane,
    lane: &[Value],
    d: &str,
    set: &[HandIn],
) -> Result<Option<String>, String> {
    let Some(end) = ended(lane) else {
        return Ok(None);
    };
    // an end written before the checks were kept is asked nothing: the batch forms, as it did
    let checks = strings(end, "checks");
    if checks.is_empty() {
        return Ok(None);
    }
    let (id, rows) = (&end["batch"], strings(end, "rows"));
    let name = id.as_str().unwrap_or_default();
    let refused = match asked(lane, id, d) {
        Some(refused) => refused,
        None => {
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
        }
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
