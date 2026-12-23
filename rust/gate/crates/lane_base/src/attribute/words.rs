// A first-pass row's own words: its refusals without the documents they cite or the notices beside them, the checks it names as
// refusing, and the files of its failing lines.

use std::collections::BTreeSet;

use super::REFUSING;

// What opens a refusing row's own lines after its fixed words, what joins those lines, and the mark of a line that is an owed
// notice and refuses nothing (`rust/gate/crates/cohort/src/push.rs`'s `run_every`, `bounded` and `NOTICE`).
const SAID: &str = " - it said: ";
const LINES: &str = " | ";
const NOTICE: &str = ": owed: ";

// Each refusal of a first-pass row in its own words, the owed notices among them left out. Of a push row, what each refusing
// check [`SAID`], since its fixed words cite documents that are not at fault, or those words where it said nothing; of any other
// row, the whole of it.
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

// The checks a first-pass row names as refusing: of a push row, each by its refusal's fixed words; of any other row, its words up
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

// The files of a row's failing lines, the places a check found wrong as against the documents its message cites: each
// `<path>:<line>` of its text, that is, a word of path characters holding a `/`, with a `:` and a digit after it.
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
