// The file a shell check's finding names. `make hooks-test` also runs checks that are no guard's suite (`check-tool-signals`,
// `pipe-race`). Each writes `<check>: <finding>` lines and, where red, is named on the run's last line,
// `hooks-test FAILED: <check> ...`. A finding that opens with a path is about that file, and the paths after it are only cited,
// such as the file where the cure is written. One that opens with words is read by every path it names, as a failing test's
// message is. A file no change holds is dropped, there as here.
//
// Not read here: a guard's suite (`<name>.sh`) and `guard-messages`, which have units of their own.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{under, Kind, Red};

// `make hooks-test`'s last line where it is red, its failed suites and checks after it.
const FAILED: &str = "hooks-test FAILED:";
// The check whose findings are guard messages, each a unit of its own.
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

// The checks that `text`'s `hooks-test FAILED:` line names and this module reads. `text` has its colors taken out.
fn red_checks(text: &str) -> BTreeSet<&str> {
    text.lines()
        .filter_map(|l| l.strip_prefix(FAILED))
        .flat_map(str::split_whitespace)
        .filter(|c| !c.ends_with(".sh") && *c != MESSAGES)
        .collect()
}

// Each finding of a red check in `text`, whose colors are taken out: the check and the finding's words.
fn red_findings(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let red = red_checks(text);
    text.lines()
        .filter_map(|l| l.split_once(": "))
        .filter(move |(check, _)| red.contains(check))
}

// Each red check's finding that opens with `<path>:<line>`, as its unit and its place: `<file> named by <check>` and
// `<file>:<line>`. A finding that opens with words names no line, so it is no case.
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

// The units of the red checks' findings in `text`, whose colors are taken out.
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
