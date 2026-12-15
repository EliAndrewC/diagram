//! AN OWED ITEM COMES DUE (feature 470 T114; the owed list itself is the escalation guard's `owed.rs`, 461 T143): when an item of
//! `l7r-owed.jsonl` in the git common directory is due ([`due`], 468 T106, T142 - moved here from that module so the lane crate's
//! `make lane-wait` asks the same rule), and the open items due at a moment ([`due_open`]). WHY: on 2026-12-04 owed #158 came due
//! while the coordinator was stopped, and only its next prompt named it - the Stop rule names a due item only at a Stop - so the wait
//! wakes the session when an item comes due ([`due_open`] asked at its start and each poll).
// GUARD_EDIT_OK: feature 470 T114 - adding an operation, the owed list's due rule shared with make lane-wait

use std::path::Path;

use serde_json::Value;

use crate::log::civil;
use crate::state::field;

/// The owed list's file, in the git common directory.
pub const FILE: &str = "l7r-owed.jsonl";

/// CONVENTION knob (`L7R_OWED_UTC_OFFSET_HOURS` overrides): the GM's clock against UTC, his standard time (`America/New_York`, UTC-5).
/// A date-only `when` is his date (468 T142: #140's `2026-12-04` held a Stop at 2026-12-04T04:08:25Z, 23:08 on the 3rd by his clock).
/// Standard time all year: under daylight time an item comes due an hour late, never early.
const UTC_OFFSET_HOURS: i64 = -5;

/// [`UTC_OFFSET_HOURS`], or its knob.
#[must_use]
pub fn utc_offset_hours() -> i64 {
    let set = crate::env::opt("L7R_OWED_UTC_OFFSET_HOURS");
    set.and_then(|v| v.parse().ok()).unwrap_or(UTC_OFFSET_HOURS)
}

/// `secs` since the epoch as the list's stamp, `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn stamp(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Whether `row`'s trigger has come by `now`: its `when` opens with a date (`YYYY-MM-DD`, optionally `THH:MM` or ` HH:MM`) at or
/// before `now`'s stamp - a date alone read on the GM's clock ([`utc_offset_hours`], 468 T142), a time as UTC, the clock of every
/// stamp the list writes. A `when` that names an event is never due here - the hook cannot see an event come.
#[must_use]
pub fn due(row: &Value, now: u64) -> bool {
    let when = field(row, "when").trim().as_bytes();
    let digit = |i: usize| when.get(i).is_some_and(u8::is_ascii_digit);
    let shape = |n: &[usize], sep: &[(usize, u8)]| {
        n.iter().all(|&i| digit(i)) && sep.iter().all(|&(i, c)| when.get(i) == Some(&c))
    };
    if !shape(&[0, 1, 2, 3, 5, 6, 8, 9], &[(4, b'-'), (7, b'-')]) {
        return false;
    }
    let timed =
        matches!(when.get(10), Some(b'T' | b' ')) && shape(&[11, 12, 14, 15], &[(13, b':')]);
    let mut at = String::from_utf8_lossy(&when[..10]).into_owned();
    let mut clock = now;
    if timed {
        at.push('T');
        at.push_str(&String::from_utf8_lossy(&when[11..16]));
    } else {
        let shifted = i64::try_from(now).unwrap_or(i64::MAX) + utc_offset_hours() * 3600;
        clock = u64::try_from(shifted).unwrap_or(0);
    }
    let today = stamp(clock);
    at.as_str() <= &today[..at.len()]
}

/// The open items of the owed list under `common` that are due at `now`, each its id (its line number) and its line as `make owed`
/// names it - `#<id> <note> (when: <when>)`; none where the list cannot be read. A line that does not parse keeps its number.
#[must_use]
pub fn due_open(common: &Path, now: u64) -> Vec<(usize, String)> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i + 1, serde_json::from_str::<Value>(l).ok()?)))
        .filter(|(_, r)| field(r, "state") == "open" && due(r, now))
        .map(|(id, r)| {
            let line = format!("#{id} {} (when: {})", field(&r, "note"), field(&r, "when"));
            (id, line)
        })
        .collect()
}

// GUARD_EDIT_OK: feature 477 T385 - adding an operation: the open items' ids, which pool-idle's Stop asks for a wake source
/// The ids (line numbers) of every open item of the owed list under `common`, due or not (477 T385: an item that waits on an event
/// needs the session woken when the event comes); none where the list cannot be read. A line that does not parse keeps its number.
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn open_ids(common: &Path) -> Vec<usize> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i + 1, serde_json::from_str::<Value>(l).ok()?)))
        .filter(|(_, r)| field(r, "state") == "open")
        .map(|(id, _)| id)
        .collect()
}

#[cfg(test)]
mod tests;
