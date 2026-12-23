// What a preflight red says of itself where no unit names it. `make done` can stop at `make quick`'s preflight
// ([`super::PREFLIGHT`]) on a check whose refusal [`super::reds`] does not read; it reads only md-size's. The lane's line would
// then say `red in ` and nothing after it, so it names the failing check and its first refusal line instead, read from the
// output. No unit is made of it, so the red is still placed on no change.

use super::{plain, PREFLIGHT};

// make's line for the failure of `make quick`'s recipe (the Makefile's `_quick`). The recipe's checks run one after another and
// stop at the first red, so the check whose lines stand just above it is the one that failed.
const QUICK_FAILED: &str = "_quick] Error";
// A refusal is cut to this many characters, so the owed line stays one readable line (GUESS knob, a reading aid).
// PROCESS: GUESS
const REFUSAL_CUT: usize = 240;

// What a red is said to be red in: its `units`, or, where none was read, the preflight's failing check and its first refusal line
// from `output` (`preflight <check> (<refusal>)`, or `preflight (<line>)` where the line names no check). Empty where neither is
// there.
#[must_use]
pub fn red_in(units: &[String], output: &str) -> String {
    if !units.is_empty() {
        return units.join(", ");
    }
    said(&plain(output)).unwrap_or_default()
}

// Every line the preflight's failing check refused on in `output`, whole, each with the check's name ahead of it: what a red that
// no unit names is red on, line by line. The one line above the failure where it names no check, and none where the gate did not
// stop at its preflight.
#[must_use]
pub fn refusals(output: &str) -> Vec<String> {
    let text = plain(output);
    let before = above(&text);
    let Some(last) = before.last() else {
        return Vec::new();
    };
    let Some(check) = check_of(last) else {
        return vec![(*last).to_owned()];
    };
    let head = format!("{check}: ");
    let run = before.iter().rev().take_while(|l| l.starts_with(&head));
    let mut out: Vec<String> = run.map(|l| (*l).to_owned()).collect();
    out.reverse();
    out
}

// The lines above the preflight's failing one, trimmed, the blank ones left out; none where the gate did not stop at its preflight.
fn above(text: &str) -> Vec<&str> {
    if !text.contains(PREFLIGHT) {
        return Vec::new();
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let failed = lines.iter().position(|l| l.contains(QUICK_FAILED));
    let before = lines[..failed.unwrap_or_default()].iter().copied();
    before.filter(|l| !l.is_empty()).collect()
}

// The check a refusal line opens with (`<check>: ...`), where it names one.
fn check_of(line: &str) -> Option<&str> {
    line.split_once(": ")
        .map(|(c, _)| c)
        .filter(|c| !c.is_empty() && !c.contains(char::is_whitespace))
}

// The preflight's failing check and its first refusal line, as [`red_in`] writes them; none where the gate did not stop at its
// preflight.
fn said(text: &str) -> Option<String> {
    let before = above(text);
    let last = *before.last()?;
    let Some(check) = check_of(last) else {
        return Some(format!("preflight ({})", cut(last)));
    };
    let head = format!("{check}: ");
    // the first line of the check's own run of lines that ends at its failing one
    let first = before
        .iter()
        .rev()
        .take_while(|l| l.starts_with(&head))
        .last()
        .map_or(last, |l| l);
    Some(format!(
        "preflight {check} ({})",
        cut(first.strip_prefix(&head).unwrap_or(first))
    ))
}

// `text` cut to [`REFUSAL_CUT`] characters, an ellipsis where it was cut.
fn cut(text: &str) -> String {
    if text.chars().count() <= REFUSAL_CUT {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(REFUSAL_CUT).collect();
    out.push_str("...");
    out
}
