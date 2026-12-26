// spec-lint's check 3, and which stretches of a spec's file the checks of its operative text read.
//
// A `spec.md` past the md-size bar keeps sections in `spec/<nn>-<name>.md`. A part is titled by hand and may put its requirements straight
// under its title, with no heading that says what they are (503's four), so in a part a stretch is operative by what it holds: one
// that defines a requirement or a criterion is ([`defines`]).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use fancy_regex::Captures;

use super::{def_id, line_at, sections, CRITERION, DEF, ID, NARRATING_SECTIONS, RANGE};

// A file's stretches: what stands above its first section, under no name, then each of [`sections`].
pub(super) fn stretches(text: &str) -> Vec<(String, usize, &str)> {
    let mut found = sections(text);
    let under: usize = found.first().map_or(text.len(), |(_, line, _)| {
        text.split_inclusive('\n')
            .take(line - 1)
            .map(str::len)
            .sum()
    });
    found.insert(0, (String::new(), 1, &text[..under]));
    found
}

// Whether this stretch of a part defines a requirement or a criterion, and does not narrate.
pub(super) fn defines(name: &str, body: &str) -> bool {
    !NARRATING_SECTIONS.iter().any(|s| name.starts_with(s)) && DEF.is_match(body).unwrap_or(false)
}

// The lines of each stretch of a part that [`defines`], for check 5.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.figure_keyed
pub(in crate::checks) fn defining_lines(text: &str) -> Vec<RangeInclusive<usize>> {
    stretches(text)
        .into_iter()
        .filter(|(name, _, body)| defines(name, body))
        .map(|(_, line, body)| line..=line + body.trim_end().matches('\n').count())
        .collect()
}

// One success criterion where a file states it.
struct Stated<'t> {
    file: &'t Path,
    line: usize,
    id: String,
    // the requirements it names
    named: BTreeSet<String>,
    // it names one, or is marked `(spec-wide)`
    sound: bool,
}

// Check 3: a requirement no criterion covers, or a criterion covering nothing. `files` are the spec's, `spec.md` and then its parts, read
// as one spec: a criterion in `spec.md` covers a requirement in a part. An id may stand in two of them, a line of its own in `spec.md`
// and its whole text in the part, so a criterion is sound where either says what it covers.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.requirements_matched
pub(super) fn check_orphans(files: &[(PathBuf, String)]) -> Vec<String> {
    // each requirement at its first definition
    let mut frs: Vec<(String, &Path, usize)> = Vec::new();
    for (file, text) in files {
        for c in DEF.captures_iter(text).map_while(Result::ok) {
            let id = def_id(&c);
            if &c[1] == "FR" && !frs.iter().any(|(had, ..)| *had == id) {
                frs.push((id, file, line_at(text, c.get(0).map_or(0, |g| g.start()))));
            }
        }
    }
    frs.sort();
    let all: BTreeSet<String> = frs.iter().map(|(id, ..)| id.clone()).collect();
    let stated: Vec<Stated<'_>> = files
        .iter()
        .enumerate()
        .flat_map(|(i, (file, text))| criteria_of(file, text, i > 0, &all))
        .collect();
    let elsewhere = |s: &Stated<'_>| {
        stated
            .iter()
            .any(|o| o.sound && o.id == s.id && o.file != s.file)
    };
    let mut bad: Vec<String> = stated
        .iter()
        .filter(|s| !s.sound && !elsewhere(s))
        .map(|s| {
            format!(
                "{}:{}: {} names no FR and is not marked `(spec-wide)`",
                s.file.display(),
                s.line,
                s.id
            )
        })
        .collect();
    for (fr, file, line) in frs {
        if !stated.iter().any(|s| s.named.contains(&fr)) {
            bad.push(format!(
                "{}:{line}: {fr} is named by no success criterion",
                file.display()
            ));
        }
    }
    bad
}

// The criteria one file states, in its success criteria or, in a part, in any stretch that [`defines`]; `frs` is every requirement of
// the spec, for a range.
fn criteria_of<'t>(
    file: &'t Path,
    text: &str,
    part: bool,
    frs: &BTreeSet<String>,
) -> Vec<Stated<'t>> {
    let mut out = Vec::new();
    for (name, start, body) in stretches(text) {
        if !name.starts_with("success criteria") && !(part && defines(&name, body)) {
            continue;
        }
        let mut line = start;
        for para in body.split("\n\n") {
            for (sc, said) in criteria(para) {
                let named = requirements_named(said, frs);
                let above = &para[..sc.get(0).map_or(0, |g| g.start())];
                out.push(Stated {
                    file,
                    line: line + above.matches('\n').count(),
                    id: sc[1].to_owned(),
                    sound: !named.is_empty() || said.contains("(spec-wide)"),
                    named,
                });
            }
            line += para.matches('\n').count() + 2;
        }
    }
    out
}

// The requirements a criterion's text names, each of a range's that the spec defines among them.
fn requirements_named(said: &str, frs: &BTreeSet<String>) -> BTreeSet<String> {
    let mut named: BTreeSet<String> = ID
        .captures_iter(said)
        .map_while(Result::ok)
        .filter(|c| &c[1] == "FR")
        .map(|c| def_id(&c))
        .collect();
    for range in RANGE.captures_iter(said).map_while(Result::ok) {
        let (lo, hi): (u32, u32) = (range[1].parse().unwrap_or(0), range[2].parse().unwrap_or(0));
        named.extend(
            frs.iter()
                .filter(|fr| (lo..=hi).contains(&fr[3..6].parse().unwrap_or(0)))
                .cloned(),
        );
    }
    named
}

// Each success criterion of a paragraph with its text: from its bold span to the next criterion or the paragraph's end, so a
// criterion wrapped onto further lines names what they name.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.requirements_matched
fn criteria(para: &str) -> Vec<(Captures<'_>, &str)> {
    let found: Vec<Captures<'_>> = CRITERION
        .captures_iter(para)
        .map_while(Result::ok)
        .collect();
    let ends: Vec<usize> = found
        .iter()
        .skip(1)
        .map(|n| n.get(0).map_or(para.len(), |g| g.start()))
        .chain([para.len()])
        .collect();
    found
        .into_iter()
        .zip(ends)
        .map(|(sc, to)| {
            let from = sc.get(2).map_or(to, |g| g.start());
            (sc, &para[from..to])
        })
        .collect()
}
