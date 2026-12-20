// A FIRST-PASS ROW'S OWN WORDS (494 T74, out of `attribute.rs` at the 1,000-line bar): its refusals without the documents they cite or
// the notices beside them, the checks it names refusing, and the files of its failing lines (477 T194).

use std::collections::BTreeSet;

use super::REFUSING;

// What opens a refusing row's own lines after its fixed words, the lines joined by [`LINES`], and the mark of one that is an owed
// notice, refusing nothing (`cohort/src/push.rs`'s `run_every`, `bounded` and `NOTICE`).
const SAID: &str = " - it said: ";
const LINES: &str = " | ";
const NOTICE: &str = ": owed: ";

// Each refusal of a first-pass row in its own words (494 T74): a push row's every refusing check's, what it [`SAID`] where it said
// anything; another row whole; the owed notices among its lines left out.
#[must_use]
pub fn refusals(row: &str) -> Vec<String> {
    row.split(REFUSING)
        .map(|r| {
            let own = r.split_once(SAID).map_or(r, |(_, own)| own);
            let lines: Vec<&str> = own.split(LINES).filter(|l| !l.contains(NOTICE)).collect();
            lines.join(LINES)
        })
        .collect()
}

// The checks a first-pass row names refusing (494 T74): a push row's, each by its refusal's fixed words; another row's, its words up
// to the first `:`.
#[must_use]
pub fn checks(row: &str) -> Vec<String> {
    if !row.contains(REFUSING) {
        return row.split(':').take(1).map(str::to_owned).collect();
    }
    row.split(REFUSING)
        .skip(1)
        .map(|r| r.split(SAID).next().unwrap_or(r))
        .map(|r| r.trim_end_matches(LINES).to_owned())
        .collect()
}

// Whether one of the failing lines' paths `failing` is `file`, from the tree's root or under a root the check printed.
pub(super) fn places(failing: &BTreeSet<String>, file: &str) -> bool {
    failing.iter().any(|p| {
        p.strip_suffix(file)
            .is_some_and(|r| r.is_empty() || r.ends_with('/'))
    })
}

// The files of a row's failing lines (477 T194): each `<path>:<line>` of its text, a word of path characters holding a `/` with
// a `:` and a digit after it - the place a check found wrong, beside the documents its message cites.
#[must_use]
pub fn failing_lines(row: &str) -> BTreeSet<String> {
    let is_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/');
    let mut out = BTreeSet::new();
    let mut rest = row;
    while let Some(at) = rest.find(|c: char| is_path(c)) {
        let word_len = rest[at..]
            .find(|c: char| !is_path(c))
            .unwrap_or(rest.len() - at);
        let (word, after) = rest[at..].split_at(word_len);
        if word.contains('/')
            && after
                .strip_prefix(':')
                .is_some_and(|a| a.starts_with(|c: char| c.is_ascii_digit()))
        {
            out.insert(word.to_owned());
        }
        rest = after;
    }
    out
}
