// A FIGURE THAT IS A CLOCK TIME, which the machine's load moves as well as a change does: which of a trigger's figures are, and what a look
// says of one where the load over its span was not that of the span before it.
//
// A figure says which it is by `clock`, true or false. One that does not is read by its words, so that a trigger written before this, or by
// hand, is judged with the load all the same; a hand-in is asked to say it (`finished.rs`).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use karo_lane_facts::machine_load;
use serde_json::Value;

use super::{words, Stands, LOOKS, USED};

// The words of a time measured in seconds or minutes. Hours are left out: they are nearly always the span a figure is read over.
const TIMES: &str = r"(?i)\b(seconds?|minutes?|min|ms)\b|[0-9] ?s\b|-s \(|-min \(";

// The slowdown past which a time put right by the load is not trusted: seven runs of one unchanged `make quick` came to 3.7 to 36 s so past it
// (S1435; `make quick` is judged by the same bound, `tree`'s `measure/ratchet.rs`).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const TRUSTED: f64 = 2.24;

// Whether the figure `f` reads as a time. Processor time is one: it doubles under load too, the cores being shared (feature 440).
fn reads_as_time(f: &Value) -> bool {
    let tool = !words(f, "target").is_empty();
    let text = words(f, if tool { "figure" } else { "by_hand" });
    karo_text::regex::build(TIMES).is_ok_and(|r| r.is_match(text).unwrap_or(false))
}

// Whether the figure `f`, called `name`, is a clock time. The count of use is none, whatever it is a count of, unless it says so.
#[must_use]
pub fn clocked(name: &str, f: &Value) -> bool {
    f["clock"]
        .as_bool()
        .unwrap_or_else(|| name != USED && reads_as_time(f))
}

// How a clock time `x` that stands as `how` at look `n` is judged, an unchanged step taking `times` as long as before. What a busier machine
// makes past its line, or a quieter one keeps within it, is neither a miss nor a pass: one that would stand on the other side at the load of
// before, give or take the scatter ([`machine_load::DIFFERS`]). Past [`TRUSTED`] no distance is far, since the time at the load of before
// cannot be told. Two misses are left as they are: the last look's, since no look comes after it to tell, and ongoing damage, which is no
// less for having the load as its cause.
pub(super) fn weighed(how: Stands, f: &Value, n: usize, times: Option<f64>, x: f64) -> Stands {
    let Some(longer) = machine_load::moved(times) else {
        return how;
    };
    let times = times.unwrap_or(1.0);
    let (line, over) = match (f["above"].as_f64(), f["below"].as_f64()) {
        (Some(line), _) => (line, Stands::Missed),
        (_, line) => (line.unwrap_or_default(), Stands::Good),
    };
    let excused = match how {
        Stands::Missed => n < LOOKS.len(),
        Stands::Good => true,
        _ => false,
    };
    let trusted = (1.0 / TRUSTED..=TRUSTED).contains(&times);
    let crossed = if longer {
        x / times <= line * machine_load::DIFFERS
    } else {
        x / times >= line / machine_load::DIFFERS
    };
    if excused && (how == over) == longer && (crossed || !trusted) {
        Stands::CannotTell
    } else {
        how
    }
}

// What the trigger `t` lacks at its hand-in: whether a figure that reads as a clock time is one.
#[must_use]
pub fn owed(t: &Value) -> Option<String> {
    let of = |n: &&str| {
        let f = &t["figures"][*n];
        f["clock"].is_null() && clocked(n, f)
    };
    let name = super::FIGURES.into_iter().find(of)?;
    Some(format!("on its figure `{name}`, which reads as a clock time, `\"clock\": true` (a look then sets the machine's load beside it) or, where it counts something else, `\"clock\": false`"))
}

#[cfg(test)]
mod tests;
