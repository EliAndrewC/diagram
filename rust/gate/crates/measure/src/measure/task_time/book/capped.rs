//! WAITING ON THE SOFT CAP (471 T15, from 462 T642): from the weekly soft cap's stop of a main session to the cap's raise, the session's
//! time that is not its own work - its waits on work in flight, its stops between turns, the GM's turn and idle hours - is booked
//! [`SOFT_CAP`], one row, apart like waiting on the GM (`task_time::is_gm`): out of every working percentage, never a task's
//! blocking. WHY: on 2026-12-01 the cap stopped every dispatch from about 12:22Z to 13:12Z (the GM raised it to 80%), and the
//! hand-ins and the owed lane-66 fix-up check waiting across it were booked as ordinary blocking.
//!
//! THE WINDOW, from the event log's `Phase` lines of `src` `soft-cap` (`l7r_shared::guards::event_log_hooks`' `soft_cap.rs` writes
//! them): a session's `stop` (the wind-down note's time) to the first `cap` line after it whose cap is past the stop's, of the same
//! account where both name one; else the week's end the stop names (`resets`, when the cap lifts by itself); else the session's last
//! line. The session's own turns and runs inside it stay its own: it is told to finish the step in hand. The time is booked once, the
//! session's clock: what its work in flight blocked meanwhile is not booked beside it (the window is the cap's).

use super::super::super::events::{get, is, or_s, t_of, Event, Raised};
use super::super::{is_gm, SOFT_CAP};
use super::{is_tier, Seg, What};

/// One session's window: `(sid, from, to)`.
pub(in super::super) type Window = (String, f64, f64);

/// Each stop's window, from the stream's soft-cap lines (the module's doc).
///
/// # Errors
///
/// A line's time the reader cannot read.
pub(in super::super) fn windows(stream: &[Event]) -> Result<Vec<Window>, Raised> {
    let lines: Vec<&Event> = stream
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "soft-cap"))
        .collect();
    let mut out = Vec::new();
    for s in lines.iter().filter(|e| is(e, "step", "stop")) {
        let (t0, cap, who) = (t_of(s)?, get(s, "cap").as_f64(), or_s(s, "account"));
        let mut to = get(s, "resets").as_f64().unwrap_or(f64::INFINITY);
        for c in lines.iter().filter(|e| is(e, "step", "cap")) {
            let (t, theirs) = (t_of(c)?, or_s(c, "account"));
            let raised = get(c, "cap").as_f64().zip(cap).is_some_and(|(n, o)| n > o);
            if t > t0 && raised && (who.is_empty() || theirs.is_empty() || who == theirs) {
                to = to.min(t);
            }
        }
        if to > t0 {
            out.push((or_s(s, "sid"), t0, to));
        }
    }
    Ok(out)
}

/// Whether a segment is the session's own work (a turn or a run), kept inside a window.
fn own_work(what: &What) -> bool {
    match what {
        What::Run(_) => true,
        What::Own(c) => !is_gm(c) && !c.starts_with("idle"),
        What::Wait(..) => false,
    }
}

/// A main session `who`'s segments with each piece inside one of its windows that is not its own work booked [`SOFT_CAP`]: a wait on
/// nothing, so it books the session's clock to the row alone, under no batch (a segment inside a batch's span the session's own, as
/// the GM's is, 451 T403).
pub(super) fn split(segs: Vec<Seg>, who: &str, windows: &[Window]) -> Vec<Seg> {
    let Some(sid) = who.strip_prefix("s:") else {
        return segs;
    };
    let mine: Vec<(f64, f64)> = windows
        .iter()
        .filter(|w| w.0 == sid)
        .map(|w| (w.1, w.2))
        .collect();
    if mine.is_empty() {
        return segs;
    }
    let mut out = Vec::with_capacity(segs.len());
    for s in segs {
        if own_work(&s.what) {
            out.push(s);
            continue;
        }
        let mut cuts = vec![s.t0, s.t1];
        for (a, b) in &mine {
            cuts.extend([*a, *b].into_iter().filter(|t| s.t0 < *t && *t < s.t1));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            let (x, y) = (w[0], w[1]);
            let inside = mine.iter().any(|(a, b)| *a <= x && y <= *b);
            let mut piece = Seg {
                t0: x,
                t1: y,
                key: s.key.clone(),
                who: s.who.clone(),
                what: s.what.clone(),
            };
            if inside {
                piece.what = What::Wait(Vec::new(), SOFT_CAP.to_owned());
                if is_tier(&piece.key) {
                    "-".clone_into(&mut piece.key.1);
                }
            }
            out.push(piece);
        }
    }
    out
}

#[cfg(test)]
#[path = "capped_tests.rs"]
mod tests;
