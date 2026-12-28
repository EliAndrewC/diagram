// Whether a step pays for itself, by its row's own figures: `faults`, those counted (`what` one of them is, the `count`, over how many `days`,
// whether the step `caught` each, each came `without` the step or `despite` it (`when`), the minutes each costs a builder where the step is not there, `min_each`, and the file both numbers stand in, `from`), against the minutes
// a day that builders wait on it. A program weighs them, since readers given the same row did not agree (S2582); a reader is asked only what no
// figure tells, whether the things counted are the fault.
// PROCESS: BUILDER_STEP_WEIGHED.worth_weighed

use serde_json::Value;

use super::list::{beside, minutes, name, runs};
use super::LIST;

// The seconds a byte of a page takes its reader: 9 s for 30,786 characters, at the median
// (specs/open/standalone-tasks/measurements/2026-12-25/s1840-builder-rules-reading/results.md).
// PROCESS: BUILDER_STEP_WEIGHED.worth_weighed
const BYTE_S: f64 = 9.0 / 30_786.0;
// How many faults are more than an anecdote.
// PROCESS: BUILDER_STEP_WEIGHED.worth_weighed
const FEW: f64 = 2.0;

// Whether the number `n` stands in `text`, with or without its commas.
fn stands(text: &str, n: f64) -> bool {
    let plain = text.replace(',', "");
    let mut each = plain.split(|c: char| !(c.is_ascii_digit() || c == '.'));
    each.any(|w| w.trim_matches('.').parse() == Ok(n))
}

// The minutes a day that builders wait on `r`: none for a step beside their work, and for a page no fewer than its bytes take to read.
fn price(r: &Value) -> f64 {
    if beside(r) {
        return 0.0;
    }
    let bytes = r["bytes"].as_f64().unwrap_or_default();
    minutes(r).max(bytes * BYTE_S / 60.0 * runs(r))
}

// Why the row `r` does not pay for its step, `read` giving a file of its tree; none where it does.
pub(super) fn refusal(r: &Value, read: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let step = name(r);
    let f = &r["faults"];
    let number = |k: &str| f[k].as_f64().filter(|n| *n > 0.0);
    let word = |k: &str| f[k].as_str().filter(|t| !t.trim().is_empty());
    let page = r["bytes"].as_f64().is_some_and(|b| b > 0.0);
    let when = word("when").filter(|w| ["caught", "without", "despite"].contains(w));
    let (Some(count), Some(days), Some(each), Some(_), Some(from), Some(when), false) = (
        number("count"),
        number("days"),
        number("min_each"),
        word("what"),
        word("from"),
        when,
        page && runs(r) <= 0.0,
    ) else {
        return Some(format!("{step:?} does not say what it saves: give its row \"faults\": {{\"what\": one counted fault, \"count\", \"days\" they were counted over, \"when\": \"caught\" by the step, come \"without\" it or \"despite\" it, \"min_each\": the minutes one costs a builder where the step is not there, \"from\": the file of this repository both numbers stand in}}, and a page its \"runs_day\", the briefs a day that name it (question 2 of docs/process/builder-step-checklist.md)"));
    };
    if count < FEW {
        return Some(format!("{step:?} catches a fault seen once, which is no reason for a step of every builder: take it out"));
    }
    if when == "despite" {
        return Some(format!("{step:?} counts faults that came despite it, which it does not prevent: take it out, or count those it does"));
    }
    // the row itself holds both numbers, and shows nothing
    let text = Some(from).filter(|f| *f != LIST).and_then(read);
    let text = text.unwrap_or_default();
    if !stands(&text, count) || !stands(&text, each) {
        return Some(format!("{step:?} counts {count} faults of {each} minutes each, and {from} does not hold both numbers: name the file that does"));
    }
    let (saved, price) = (count / days * each, price(r));
    (saved <= price).then(|| format!("{step:?} takes builders {price:.1} minutes a day and saves them {saved:.1} ({count} faults in {days} days, {each} minutes each): take it out, or make it cheaper"))
}
