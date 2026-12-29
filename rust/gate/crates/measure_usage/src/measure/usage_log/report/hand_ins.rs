// THE HAND-INS WHOSE LINE WAS NEVER WRITTEN WHOLE, counted over the window: a second hand-in of the same task may not hide the first.

use std::collections::BTreeMap;

use super::super::after::{key_of, time_of, Key, EVERY_S, QUIET_S};
use super::{fixed, secs, Row, HOUR};

// The sentence of it. A hand-in counts once the sampler has had two hours for its line, and one is made again where the same tasks
// have another before the sweep that makes the first one's line whole, which can come `EVERY_S` past `QUIET_S`.
// PROCESS: TASK_USAGE_LOGGED.logged_as_task_finishes
pub(super) fn said(rows: &[Row], (lo, hi): (f64, f64), now: f64) -> String {
    // each hand-in by its task and its second, and whether a line of it says its parts, `unknown` or not
    let mut each: BTreeMap<(Key, String), (f64, bool)> = BTreeMap::new();
    for row in rows.iter().filter(|r| !r.contains_key("after")) {
        if let (Some(key), Some(at)) = (key_of(row), time_of(row)) {
            let one = each.entry((key, super::utc_of(at))).or_insert((at, false));
            one.1 |= row.contains_key("parts");
        }
    }
    let old = |at: f64| at >= lo && at < hi && now - at > 2.0 * HOUR;
    let again = |key: &Key, at: f64| {
        let mut same = each.iter().filter(|((k, _), _)| k == key);
        same.any(|(_, (t, _))| *t > at && *t - at < QUIET_S + secs(EVERY_S))
    };
    let (mut all, mut lack, mut twice) = (0_u32, 0_u32, 0_u32);
    for ((key, _), (at, whole)) in each.iter().filter(|(_, (at, _))| old(*at)) {
        all += 1;
        lack += u32::from(!whole);
        twice += u32::from(again(key, *at));
    }
    let share = fixed(100.0 * f64::from(lack) / f64::from(all.max(1)), 1);
    format!(
        "\nHand-ins over two hours old whose line was never written whole: {lack} of {all} ({share} in 100); {twice} of the {all} were \
         handed in again within fifteen minutes.\n"
    )
}
