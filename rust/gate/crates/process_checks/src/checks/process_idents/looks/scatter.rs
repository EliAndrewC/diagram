// A FIGURE THAT IS A MEAN OF FEW, which chance moves as well as a change does. A command that knows its number for one prints the number's
// standard error behind it, `138.92 ± 21.70` or `2.1% ± 0.31`; a look then calls a miss that near its line neither a miss nor a pass, and files nothing.
// S2538's first look read 138.92 against 130 over the 17 builders of one hour; over 105 the same command gave 84.62 (S2620).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at

use std::collections::BTreeMap;

use serde_json::Value;

use super::{words, Stands, FIGURES, LOOKS};

// The field of a look's record that holds the standard error of a figure's number.
pub const ERROR: &str = "error";
// How many standard errors past its line a mean must be to be a miss: chance alone goes past two about once in forty.
// PROCESS: GUESS
const SURE: f64 = 2.0;

// The standard error printed right behind the number that `pattern`'s first group finds in `out`; none where the command prints none.
pub(super) fn beside(out: &str, pattern: &str) -> Option<f64> {
    let caps = karo_text::regex::build(pattern)
        .ok()?
        .captures(out)
        .ok()??;
    let rest = &out[caps.get(1)?.end()..];
    let rest = rest.strip_prefix('%').unwrap_or(rest).strip_prefix(" ± ")?;
    // a list goes on with a comma: `news 1.0 ± 0.71, session 0.0`
    let error = rest.split_whitespace().next()?;
    error.trim_end_matches(',').parse().ok()
}

// How the figure `f` that stands as `how` at look `n` is judged, its number `x` having the standard error `error`. The last look's miss
// stays one, since no look comes after it to tell, and so does ongoing damage, which stands at twice its line.
pub(super) fn weighed(how: Stands, f: &Value, n: usize, x: f64, error: f64) -> Stands {
    let line = f["above"].as_f64().or(f["below"].as_f64());
    let near = line.is_some_and(|line| (x - line).abs() <= SURE * error);
    if how == Stands::Missed && n < LOOKS.len() && near {
        Stands::CannotTell
    } else {
        how
    }
}

// For `make process-looks COUNT=1`, of the looks `all` on record: the figures that came with a standard error; those of them let off; those
// filed as a miss that a later look of the same change found good; and those let off that a later look found a miss.
pub(super) fn counted(all: &[Value]) -> String {
    let mut before: BTreeMap<(&str, &str, &str), Vec<&str>> = BTreeMap::new();
    let (mut with, mut off, mut turned, mut borne) = (0, 0, 0, 0);
    for r in all {
        for name in FIGURES {
            let f = &r["figures"][name];
            if !f[ERROR].is_number() {
                continue;
            }
            let how = words(f, "stands");
            let had = before
                .entry((words(r, "rule"), words(r, "task"), name))
                .or_default();
            with += 1;
            off += usize::from(how == "cannottell");
            turned += usize::from(how == "good" && had.contains(&"missed"));
            borne += usize::from(how == "missed" && had.contains(&"cannottell"));
            had.push(how);
        }
    }
    format!("SCATTERED {with} LETOFF {off} TURNED {turned} BORNE {borne}")
}

#[cfg(test)]
mod tests;
