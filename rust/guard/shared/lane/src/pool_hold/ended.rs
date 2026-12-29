// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// THE HOLDS PAST THEIR END, TAKEN OUT AND SAID: the ranking sweeps each out of the hold's file ([`sweep`]) into
// `pool-hold-ended.jsonl` beside it, a line a hold, which the next `make builder-next` prints and removes ([`take`]). The ranking runs
// under the runner and the watchdog too, where nobody reads what it would say, so the record waits for the one who does.

use std::io::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::Held;

// The record, in the git common directory.
pub const FILE: &str = "pool-hold-ended.jsonl";

// The holds `past` taken out of the hold's file under `common` and recorded. One set again since it was read is another hold and stays.
//
// # Errors
// The file's path and the write's error, where one cannot be written.
pub fn sweep(common: &Path, past: &[Held]) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let (gone, kept): (Vec<Held>, Vec<Held>) = super::recorded(common)
        .into_iter()
        .partition(|h| past.contains(h));
    if gone.is_empty() {
        return Ok(());
    }
    let lines: String = gone
        .iter()
        .map(|h| json!({"name": h.name, "end": end(h)}).to_string() + "\n")
        .collect();
    let p = common.join(FILE);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .and_then(|mut f| f.write_all(lines.as_bytes()))
        .map_err(|e| format!("{}: {e}", p.display()))?;
    super::write(common, &kept)
}

// What ended `h`, as `ON=` or `UNTIL=` gives it.
fn end(h: &Held) -> String {
    h.until.map_or_else(|| h.on.join(", "), karo_os::iso::utc)
}

// The holds swept under `common` since the last call, each its name and what ended it; the record removed.
#[must_use]
pub fn take(common: &Path) -> Vec<(String, String)> {
    let p = common.join(FILE);
    let _lists = super::lock::taken(common);
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let _ = std::fs::remove_file(&p);
    text.lines()
        .filter_map(|l| {
            let v: Value = serde_json::from_str(l).ok()?;
            Some((
                v["name"].as_str()?.to_owned(),
                v["end"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
