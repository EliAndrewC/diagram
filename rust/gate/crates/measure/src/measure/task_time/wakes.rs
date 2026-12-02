//! THE COORDINATOR'S CALLS PER WAKE (feature 470 T77): the window's `coordinator-wake` `Phase` lines - one a wake's end, written by
//! 470 T60's `wake-calls-hooks` at the coordinating session's Stop, `step` the wake's kind (`task-notification`, `gm`, `stop`,
//! `compact`), `turns` its tool-calling turns and `calls` its model calls - read as ONE line of wakes by kind, each kind's median and
//! mean turns and calls a wake, and the window's all together. WHY: the reviewer notes' fiftieth entry measured 8.6-10.1 calls a wake
//! from the session's transcript by a hand script, and T60 wrote the count with no reader, so whether calls per wake fell could be
//! seen only by another hand script.
//!
//! A WAKE is in the window by its line's `t` (stamped at the wake's end, the line having no `t1`). The lines are `Phase` lines and
//! so set aside from the stream every reader books (`events::ASIDE`): they book no minutes here either. A window with none prints
//! nothing, as the lane's moves line does.

use std::fmt::Write as _;

use super::super::events::{fixed, get, is, or_s, ts, Event, Raised};
use super::reuse::median;

/// The `src` 470 T60's lines carry (`wake_calls_hooks::SRC`, in the guard crate this one does not depend on).
pub const SRC: &str = "coordinator-wake";

/// One kind's wakes over the window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kind {
    /// The wake's kind, the line's `step`.
    pub kind: String,
    /// Each wake's tool-calling turns.
    pub turns: Vec<f64>,
    /// Each wake's model calls.
    pub calls: Vec<f64>,
}

/// The window's wakes, one [`Kind`] a kind, the most wakes first (then by name).
pub type Wakes = Vec<Kind>;

/// A line's count field, 0 where it has none.
#[expect(
    clippy::cast_precision_loss,
    reason = "a wake's turns and calls, far under 2^52"
)]
fn count(e: &Event, key: &str) -> f64 {
    get(e, key).as_u64().unwrap_or(0) as f64
}

/// The window `(lo, hi)`'s wake lines, from the set-aside lines.
///
/// # Errors
///
/// A wake line's `t` the reader cannot read.
pub fn of(aside: &[Event], (lo, hi): (f64, f64)) -> Result<Wakes, Raised> {
    let mut out: Wakes = Vec::new();
    for e in aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", SRC))
    {
        let t = ts(&or_s(e, "t"))?;
        if t < lo || t > hi {
            continue;
        }
        let kind = or_s(e, "step");
        let i = if let Some(i) = out.iter().position(|k| k.kind == kind) {
            i
        } else {
            out.push(Kind {
                kind,
                ..Kind::default()
            });
            out.len() - 1
        };
        out[i].turns.push(count(e, "turns"));
        out[i].calls.push(count(e, "calls"));
    }
    out.sort_by(|a, b| b.turns.len().cmp(&a.turns.len()).then(a.kind.cmp(&b.kind)));
    Ok(out)
}

/// `turns median M, mean A; calls median M, mean A`.
fn figures(turns: &[f64], calls: &[f64]) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a count of wakes")]
    let mean = |xs: &[f64]| xs.iter().sum::<f64>() / xs.len() as f64;
    let med = |xs: &[f64]| median(xs).unwrap_or(0.0);
    format!(
        "turns median {}, mean {}; calls median {}, mean {}",
        fixed(med(turns), 1),
        fixed(mean(turns), 1),
        fixed(med(calls), 1),
        fixed(mean(calls), 1)
    )
}

/// The line: nothing where the window holds no wake line.
pub fn line(out: &mut String, w: &Wakes) {
    if w.is_empty() {
        return;
    }
    let (turns, calls): (Vec<f64>, Vec<f64>) = w
        .iter()
        .flat_map(|k| k.turns.iter().copied().zip(k.calls.iter().copied()))
        .unzip();
    let each: Vec<String> = w
        .iter()
        .map(|k| {
            format!(
                "{} {} ({})",
                k.kind,
                k.turns.len(),
                figures(&k.turns, &k.calls)
            )
        })
        .collect();
    let _ = write!(
        out,
        "\nThe coordinator's calls per wake (470 T77, from 470 T60's lines): {} {} - {}; all ({}).\n",
        turns.len(),
        if turns.len() == 1 { "wake" } else { "wakes" },
        each.join(", "),
        figures(&turns, &calls)
    );
}

#[cfg(test)]
#[path = "wakes_tests.rs"]
mod tests;
