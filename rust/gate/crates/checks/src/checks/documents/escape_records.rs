// Every place an escape token (`*_OK`) is let through keeps a record of it, and none counts out a reason floor of its own.
//
// A place is a file that reads a token's value: the guards and the gate's tools in Rust, the shell scripts and the `make` recipes. A place
// passes by itself where the same file records the escape under the token's own rule (`GATE_OK` as `gate-ok`, or `$(LOGESCAPE) GATE_OK`).
// Any other owes a row in [`places::PLACES`] naming the line that records it, or why none is owed, and the named line must
// stand in the tree beside a recording word. So a new token, a token read at a new place and a record taken away each fail here.
//
// WHAT IT DOES NOT SEE: whether the record it finds holds the reason, which the guard's own tests hold; a second branch of one file that
// already records the token, which the guard's own suite holds; an escape whose name does not end in `_OK`; and a file that reads a token
// in a form the scan does not know, such as a shell `case` pattern, where another file reads the same token in a known one. Only a token
// no file reads in a known form is told of.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{files_under, re, read, rel};

mod places;

use places::{Kept, NOT_ESCAPES, OTHER_FLOORS, PLACES};

// A row of the table: the token, the file that reads it, and where its record is kept.
type Row = (&'static str, &'static str, Kept);

static NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<![A-Za-z0-9_])[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*_OK\b"));
// A token read in Rust: a string that is the token, or a pattern that opens with it.
static READ_RUST: LazyLock<Regex> = LazyLock::new(|| {
    re(r#""(?:\\b|\(\?m\)|\(\?:|\^|\[ \\t\]\*|[A-Z_]+\|)*([A-Z][A-Z0-9_]*_OK)(?=["=:\\|\[()])"#)
});
// A token read in the shell or in a recipe: its value expanded.
static READ_SHELL: LazyLock<Regex> = LazyLock::new(|| re(r"\$[{(]?([A-Z][A-Z0-9_]*_OK)\b"));

// A reason's floor counted out in place: two words, or eight characters, whichever line the count and the bound stand on.
static OWN_FLOOR: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:split_whitespace\(\)\s*\.count\(\)|\b(?:split|words)\([^()]*\)\s*\.len\(\))\s*(?:<|>=)\s*2\b|chars\(\)\s*\.count\(\)\s*(?:<|>=)\s*8\b",
    )
});

// How many lines above the rule's own a record's call may open.
// PROCESS: GUESS
const CALL_LINES: usize = 7;

// The words a record is written with.
const RECORDS: [&str; 8] = [
    "escaped",
    "permitted",
    "passed",
    "rewrote",
    "LOGESCAPE",
    "bypass",
    "escape(",
    "record(",
];

// Whether the scan reads the file `name`: the guards', the gate's and the scripts' own code, no test and no fixture.
fn is_read(name: &str) -> bool {
    let test = name.contains("/tests/")
        || name.ends_with("/tests.rs")
        || name.ends_with("_tests.rs")
        || name.contains("/suite_tools/")
        || name.contains("/case_tables")
        || name.contains("/documents/escape_records");
    !test
}

// The code lines of `text`, a comment's blanked, up to a Rust file's own tests.
fn code(name: &str, text: &str) -> Vec<String> {
    let mark = if name.ends_with(".rs") { "//" } else { "#" };
    text.lines()
        .take_while(|l| !(mark == "//" && l.trim_start().starts_with("mod tests {")))
        .map(|l| {
            let comment = l.trim_start().starts_with(mark);
            if comment { "" } else { l }.to_owned()
        })
        .collect()
}

// The scripts and code the scan reads of the tree at `top`, by path.
fn sources(top: &Path) -> BTreeMap<String, Vec<String>> {
    let mut files = files_under(&top.join("rust/guard"), ".rs");
    files.extend(files_under(&top.join("rust/gate"), ".rs"));
    files.extend(files_under(&top.join("scripts"), ".sh"));
    files.extend(files_under(&top.join("scripts"), ".mk"));
    files.push(top.join("Makefile"));
    files
        .iter()
        .map(|p| (rel(p, top), p))
        .filter(|(name, _)| is_read(name))
        .map(|(name, p)| {
            let lines = code(&name, &read(p));
            (name, lines)
        })
        .collect()
}

// The tokens `lines` names, and those it reads.
fn tokens(name: &str, lines: &[String]) -> (BTreeSet<String>, BTreeSet<String>) {
    let reader: &Regex = if name.ends_with(".rs") {
        &READ_RUST
    } else {
        &READ_SHELL
    };
    let text = lines.join("\n");
    let named = NAMED
        .find_iter(&text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    let read = reader
        .captures_iter(&text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|g| g.as_str().to_owned()))
        .collect();
    (named, read)
}

// Whether `lines` records an escape on the line holding `rule` as a word of its own.
fn records(lines: &[String], rule: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    lines.iter().enumerate().any(|(n, line)| {
        let whole = line.match_indices(rule).any(|(at, _)| {
            !line[..at].ends_with(word) && !line[at + rule.len()..].starts_with(word)
        });
        whole
            && lines[n.saturating_sub(CALL_LINES)..=n]
                .iter()
                .any(|l| RECORDS.iter().any(|r| l.contains(r)))
    })
}

// Whether the file records `token` under its own rule.
fn records_itself(lines: &[String], token: &str) -> bool {
    records(lines, &token.to_lowercase().replace('_', "-"))
        || lines
            .iter()
            .any(|l| l.contains(&format!("$(LOGESCAPE) {token} ")))
}

// What is wrong with one row, None where its record stands.
fn row_fault(sources: &BTreeMap<String, Vec<String>>, row: &Row) -> Option<String> {
    let (token, file, kept) = row;
    let (at, rule) = match kept {
        Kept::Here(rule) => (*file, *rule),
        Kept::At(at, rule) => (*at, *rule),
        Kept::NoneOwed(why) if l7r_base::escape::enough(why) => return None,
        Kept::NoneOwed(_) => {
            return Some(format!("{token} read in {file}: its row says no record is owed and not why - say it in two words or more (documents/escape_records/places.rs)"))
        }
    };
    let stands = sources.get(at).is_some_and(|lines| records(lines, rule));
    (!stands).then(|| {
        format!("{token} read in {file}: its row says {at} records it at `{rule}`, and no record stands there - record the escape with its reason, or correct the row in PLACES (documents/escape_records/places.rs)")
    })
}

// The problems of `sources` against the table's `rows` and the names that are `no_escape`.
fn judged(
    sources: &BTreeMap<String, Vec<String>>,
    rows: &[Row],
    no_escape: &[(&str, &str)],
) -> Vec<String> {
    let mut problems: Vec<String> = rows.iter().filter_map(|r| row_fault(sources, r)).collect();
    let excused = |t: &str| no_escape.iter().any(|(n, _)| *n == t);
    let (mut named, mut read) = (BTreeMap::new(), BTreeSet::new());
    for (file, lines) in sources {
        let (names, reads) = tokens(file, lines);
        for token in names {
            named.entry(token).or_insert_with(|| file.clone());
        }
        for token in reads.into_iter().filter(|t| !excused(t)) {
            let row = rows.iter().any(|(t, f, _)| *t == token && f == file);
            if !row && !records_itself(lines, &token) {
                problems.push(format!("{token} is read in {file}, which records no escape by it - record it with its reason under the rule `{}`, or, where another line does, name that line in PLACES (documents/escape_records/places.rs)", token.to_lowercase().replace('_', "-")));
            }
            read.insert((token, file.clone()));
        }
    }
    for (token, file) in &named {
        if !excused(token) && !read.iter().any(|(t, _)| t == token) {
            problems.push(format!("{token} is named in {file} and read nowhere this scan knows - teach the scan the form it is read in, delete a name nothing reads, or list it in NOT_ESCAPES with why"));
        }
    }
    for (token, file, _) in rows {
        if !read.contains(&((*token).to_owned(), (*file).to_owned())) {
            problems.push(format!("PLACES has a row for {token} in {file}, which reads it no more - delete the row (documents/escape_records/places.rs)"));
        }
    }
    for (token, _) in no_escape {
        if !named.contains_key(*token) {
            problems.push(format!("NOT_ESCAPES lists {token}, which nothing names - delete it (documents/escape_records/places.rs)"));
        }
    }
    problems
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// The Rust files that count out a floor in place of the shared one, but those `other` says ask it of no escape: a copy goes its own way at
// the first change of either, as those of eight files had (S1353).
fn own_floors(sources: &BTreeMap<String, Vec<String>>, other: &[(&str, &str)]) -> Vec<String> {
    let counts: BTreeSet<&str> = sources
        .iter()
        .filter(|(file, lines)| {
            file.ends_with(".rs") && OWN_FLOOR.is_match(&lines.join("\n")).unwrap_or(false)
        })
        .map(|(file, _)| file.as_str())
        .collect();
    let listed: BTreeSet<&str> = other.iter().map(|(file, _)| *file).collect();
    let copies = counts.difference(&listed).map(|file| {
        format!("{file} counts a reason's words or characters itself - call l7r_base::escape::enough, or, where it is no escape's reason, list the file in OTHER_FLOORS with why (documents/escape_records/places.rs)")
    });
    let gone = listed.difference(&counts).map(|file| {
        format!("OTHER_FLOORS lists {file}, which counts none - delete it (documents/escape_records/places.rs)")
    });
    copies.chain(gone).collect()
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// Every place under `top` that lets a token through and keeps no record of it, or counts out a floor of its own.
pub(in crate::checks) fn scan(top: &Path) -> Vec<String> {
    let sources = sources(top);
    let mut problems = judged(&sources, PLACES, NOT_ESCAPES);
    problems.extend(own_floors(&sources, OTHER_FLOORS));
    problems
}

#[cfg(test)]
mod tests;
