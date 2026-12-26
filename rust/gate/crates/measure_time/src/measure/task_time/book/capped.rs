// WAITING ON THE SOFT CAP. When the weekly soft cap is reached, a main session is told to finish the step in hand and stop, and no new
// work is dispatched until the cap is raised. From that stop to the raise, all the session's time that is not its own work is booked to
// one row, [`SOFT_CAP`]: its waits, its stops between turns, and the GM's turn and idle hours. Booked as usual, these would read as tasks
// blocked by whatever happened to be in flight. Like waiting on the GM, the row is out of every working percentage, and what the work in
// flight blocked meanwhile is not booked beside it.
//
// The window is read from the event log's `soft-cap` phases. It runs from the session's `stop` to the first later `cap` line that raises
// the cap or switches it off. Lines of another account do not count where both name one. Without a raise the window ends when the week
// does (`resets`), as the cap then lifts by itself; and if the stop names no such time, it stays open.

use std::rc::Rc;

use super::super::super::events::{get, is, or_s, t_of, Lines, Raised};
use super::super::{is_gm, SOFT_CAP};
use super::{is_tier, Seg, What};

// A session's window: (session id, start, end).
pub(in super::super) type Window = (String, f64, f64);

// The window of each stop in the stream.
//
// # Errors
//
// A line has no time that can be read.
pub(in super::super) fn windows<'l>(stream: impl Into<Lines<'l>>) -> Result<Vec<Window>, Raised> {
    let lines: Vec<_> = stream
        .into()
        .each()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "soft-cap"))
        .collect();
    let mut out = Vec::new();
    for s in lines.iter().filter(|e| is(e, "step", "stop")) {
        let (t0, cap, who) = (t_of(s)?, get(s, "cap").as_f64(), or_s(s, "account"));
        let mut to = get(s, "resets").as_f64().unwrap_or(f64::INFINITY);
        for c in lines.iter().filter(|e| is(e, "step", "cap")) {
            let (t, theirs) = (t_of(c)?, or_s(c, "account"));
            let above = get(c, "cap").as_f64().zip(cap).is_some_and(|(n, o)| n > o);
            let raised = above || is(c, "cap", "off");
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

// Whether a segment is the session's own work, a turn or a run, which stays as it is inside a window.
fn own_work(what: &What) -> bool {
    match what {
        What::Run(_) => true,
        What::Own(c) => !is_gm(c) && !c.starts_with("idle"),
        What::Wait(..) => false,
    }
}

// Cuts the segments of the main session `who` at its windows and books what lies inside one and is not its own work to [`SOFT_CAP`]. Such
// a piece is a wait on nothing, so nothing in flight is booked for it. Inside a batch's span it goes under no task, since the session
// does not wait on the batch.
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
                who: s.who,
                what: s.what.clone(),
            };
            if inside {
                piece.what = What::Wait(Rc::default(), SOFT_CAP.into());
                if is_tier(&piece.key) {
                    "-".clone_into(&mut Rc::make_mut(&mut piece.key).1);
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
