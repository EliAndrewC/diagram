// THE FILE A SHELL CHECK'S FINDING NAMES (489 T99): `make hooks-test` runs checks that are no guard's suite (`check-tool-signals`,
// `pipe-race`), each writing `<check>: <finding>` lines and named, where red, on the run's last line, `hooks-test FAILED: <check> ...`.
// No unit was read of them, so check-3179 (2026-12-18), red on `scripts/gates/last-run.sh` which one change alone added, named no
// change and was bisected. A finding that OPENS with a path is about that file, the paths after it cited (check-3179's names
// `scripts/tool-registry.json`, where the cure is written); one that opens with words is read by every path it names, as a failing
// test's message is (468 T48) - and as there, a file no change holds is dropped.
//
// Not read here: a guard's suite (`<name>.sh`), which has its own unit, and `guard-messages`, whose wordings have theirs.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{under, Kind, Red};

// `make hooks-test`'s last line where it is red, its failed suites and checks after it.
const FAILED: &str = "hooks-test FAILED:";
// The check whose findings are guard messages, each its own unit.
const MESSAGES: &str = "guard-messages";

// The paths `text` names, from the tree's root: each word of path characters holding a `/` and a dotted last part.
pub(super) fn paths(text: &str, roots: &[PathBuf]) -> Vec<String> {
    let is_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/');
    text.split(|c: char| !is_path(c))
        .map(|word| word.trim_end_matches('.'))
        .filter(|word| {
            let dotted = word
                .rsplit('/')
                .next()
                .and_then(|last| last.rsplit_once('.'))
                .is_some_and(|(stem, ext)| !stem.is_empty() && !ext.is_empty());
            word.contains('/') && !word.starts_with("//") && dotted
        })
        .map(|word| {
            let file = under(word, roots);
            file.strip_prefix("./").unwrap_or(&file).to_owned()
        })
        .collect()
}

// The checks of `text`'s `hooks-test FAILED:` line this module reads, its colors taken out.
fn red_checks(text: &str) -> BTreeSet<&str> {
    text.lines()
        .filter_map(|l| l.strip_prefix(FAILED))
        .flat_map(str::split_whitespace)
        .filter(|c| !c.ends_with(".sh") && *c != MESSAGES)
        .collect()
}

// Each finding of a red check in `text`, its colors taken out: the check and the finding's words.
fn red_findings(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let red = red_checks(text);
    text.lines()
        .filter_map(|l| l.split_once(": "))
        .filter(move |(check, _)| red.contains(check))
}

// A red check's finding that opens with `<path>:<line>` (497 T44), as its unit and its place: `<file> named by <check>` and
// `<file>:<line>`. One that opens with words names no line, and is no case.
pub(super) fn located(text: &str) -> Vec<(String, String)> {
    red_findings(text)
        .filter_map(|(check, finding)| {
            let mut parts = finding.split(':');
            let opening = parts.next()?;
            let file = paths(opening, &[])
                .pop()
                .filter(|f| opening.ends_with(f.as_str()) && !opening.contains(' '))?;
            let line = parts
                .next()
                .filter(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_digit()))?;
            Some((format!("{file} named by {check}"), format!("{file}:{line}")))
        })
        .collect()
}

// The units of the red checks' findings in `text`, its colors taken out.
pub(super) fn units(text: &str, roots: &[PathBuf], add: &mut impl FnMut(Red)) {
    for (check, finding) in red_findings(text) {
        let opening = finding.split([':', ' ']).next().unwrap_or_default();
        let mut files = paths(opening, roots);
        if files.is_empty() {
            files = paths(finding, roots);
        }
        for file in files {
            add(Red {
                unit: format!("{file} named by {check}"),
                kind: Kind::Named {
                    file,
                    test: check.to_owned(),
                },
            });
        }
    }
}
