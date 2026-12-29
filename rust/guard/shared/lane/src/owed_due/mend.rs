// A MEND OF A RED PROMOTION on the owed list. A mend that waits on `staging` was four times taken for the end of a standstill on 2026-12-28.
// So it is kept as owed, with the answers it was given (`make promotion-mend`), until a batch that holds it has passed. Promotion's runner
// closes it then, or once it was ejected; it wakes nobody, since the standstill's own alarm does.
//
// PROCESS: `COORDINATOR_KEPT_AWAKE.mend_owed_till_passed`

use std::path::Path;

use serde_json::{json, Value};

use karo_base::state::field;

use super::{locked, open, stamp, FILE};

// The field of an item that is a mend: its whole commit.
pub const MEND: &str = "mend";

// The page of the questions a mend answers.
pub const PAGE: &str = "docs/process/question-lists/promotion-red.md";

// A mend as it is recorded.
pub struct Mend<'a> {
    pub commit: &'a str,
    pub subject: &'a str,
    // The red snapshots it is for.
    pub batches: &'a [String],
    pub answers: &'a str,
}

// Puts `lines` in the place of the list under `common`.
fn write(common: &Path, lines: &[String]) -> Result<(), String> {
    let path = common.join(FILE);
    let tmp = path.with_extension("jsonl.tmp");
    std::fs::write(&tmp, lines.join("\n") + "\n")
        .and_then(|()| std::fs::rename(&tmp, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn lines(common: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

// Writes `m` on the list at `now`; one of the same commit that stands open takes the new batches and answers.
//
// # Errors
// The list cannot be written.
pub fn keep(common: &Path, now: u64, m: &Mend) -> Result<(), String> {
    let short = m.commit.get(..10).unwrap_or(m.commit);
    let note = format!(
        "a mend of promotion's red {}: {short} ({}) - NOT FIXED YET",
        m.batches.join(", "),
        m.subject
    );
    let row = json!({"utc": stamp(now), "at": now, "note": note, "when": "promotion's runner closes it once a batch that holds it has passed",
        "state": "open", "reminded": 0, (MEND): m.commit, "batches": m.batches, "answers": m.answers});
    locked(common, || {
        let mut all = lines(common);
        let had = standing(common).into_iter().find(|(_, c)| c == m.commit);
        if let Some((id, _)) = had {
            all[id - 1] = row.to_string();
        } else {
            all.push(row.to_string());
        }
        write(common, &all)
    })
}

// The open mends under `common`: each its id and its commit.
#[must_use]
pub fn standing(common: &Path) -> Vec<(usize, String)> {
    let of = |(id, r): (usize, Value)| {
        let commit = field(&r, MEND).to_owned();
        (!commit.is_empty()).then_some((id, commit))
    };
    open(common).into_iter().filter_map(of).collect()
}

// The open mends' words, each as the standstill's alarm names it.
#[must_use]
pub fn open_lines(common: &Path) -> Vec<String> {
    let mut all = open(common);
    all.retain(|(_, r)| !field(r, MEND).is_empty());
    all.iter()
        .map(|(id, r)| format!("#{id} {} since {}", field(r, "note"), field(r, "utc")))
        .collect()
}

// Closes the open mend of `commit` at `now`, `why` it ended.
//
// # Errors
// The list cannot be written.
pub fn close(common: &Path, now: u64, commit: &str, why: &str) -> Result<(), String> {
    locked(common, || {
        let mut all = lines(common);
        for (id, mut row) in open(common) {
            if field(&row, MEND) == commit {
                row["state"] = json!("done");
                row["done"] = json!(stamp(now));
                row["done_note"] = json!(why);
                all[id - 1] = row.to_string();
            }
        }
        write(common, &all)
    })
}

// The snapshot of promotion that stands red at the end of the lane's `log`: its last whole run, where that was red and `develop` has not moved since.
#[must_use]
pub fn red_now(log: &[Value]) -> Option<String> {
    let last = log.iter().rfind(|l| {
        let ends = l["event"] == "moved" || (l["event"] == "run" && l["prefix"].is_null());
        l["tier"] == "check" && ends
    })?;
    let red = last["event"] == "run" && last["code"].as_i64().is_some_and(|c| c != 0);
    red.then(|| field(last, "id").to_owned())
}

#[cfg(test)]
mod tests;
