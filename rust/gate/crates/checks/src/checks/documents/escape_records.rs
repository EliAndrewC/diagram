// Every place an escape token (`*_OK`) is let through keeps a record of it, and none counts out a reason floor of its own.
//
// A place is a file that reads a token's value: the guards and the gate's tools in Rust, the shell scripts and the `make` recipes. A place
// passes by itself where the same file records the escape under the token's own rule (`GATE_OK` as `gate-ok`, or `$(LOGESCAPE) GATE_OK`).
// Any other says so in the code, by a mark: a comment line directly above the statement or item it speaks of (`marks.rs`), which moves and
// goes with it. So a new token, a token read at a new place and a record taken away each fail here, and so does a mark left behind.
//
// - `ESCAPE RECORDED HERE: <token>[, <token>]`, above a record written under a rule of another name, or for several tokens. The statement
//   must hold a recording word.
// - `ESCAPE RECORDED ELSEWHERE: <token>[, <token>]`, where the token is read and another file records it. One other file must. Where
//   several do, the reading and its own record carry one label, `<token> as <label>`, so that the scan tells when that record goes.
// - `ESCAPE OWES NO RECORD: <token> - <why>`, where it is read and nothing is let through on it.
// - `FLOOR OF NO ESCAPE: <why>`, above a count of two words asked of a text that is no escape's reason.
//
// The one list left is of names, not of places ([`NOT_ESCAPES`]), so moved code leaves it true.
//
// WHAT IT DOES NOT SEE: whether the record it finds holds
// the reason, which the guard's own tests hold; a second branch of one file that already records the token, which the guard's own suite
// holds; an escape whose name does not end in `_OK`; and a file that reads a token in a form the scan does not know, such as a shell
// `case` pattern, where another file reads the same token in a known one. Only a token no file reads in a known form is told of.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{files_under, re, read, rel};
use crate::checks::marks::{marks, sign, Mark};

// What the marks open with, as the top of this file tells each.
const HERE: &str = "ESCAPE RECORDED HERE";
const ELSEWHERE: &str = "ESCAPE RECORDED ELSEWHERE";
const NONE_OWED: &str = "ESCAPE OWES NO RECORD";
const FLOOR: &str = "FLOOR OF NO ESCAPE";

// Names of the same shape that let nothing through, each with its reason.
const NOT_ESCAPES: &[(&str, &str)] = &[
    ("FOO_OK", "a seeded name of the close-out's dry run"),
    ("KWARG_OK", "a pattern of the Python reader's"),
    (
        "KARO_GATE_STALE_OK",
        "a launcher's setting: run the gate binary there is",
    ),
    ("NOT_OK", "the words of a red test run"),
    (
        "OWED_OK",
        "read no more: a message that carries it is told so",
    ),
    (
        "REVIEW_ROUNDS_OK",
        "retired: read of old transcripts alone, for the event log",
    ),
    ("SAID_OK", "a pattern for what a suite prints"),
    (
        "STALE_OK",
        "short for KARO_GATE_STALE_OK in a recipe's note",
    ),
    (
        "UNFILED_OK",
        "read no more: a message that carries it is told so",
    ),
    ("X_OK", "Python's test for an executable file"),
];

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

// A file the scan reads, up to a Rust file's own tests: its lines with every comment blanked, and as they stand where one may be a mark,
// none otherwise, since few files hold one and each kind of mark is a walk over them.
struct Source {
    text: Vec<String>,
    code: Vec<String>,
}

impl Source {
    fn of(name: &str, text: &str) -> Self {
        let rust = name.ends_with(".rs");
        let lines = || {
            text.lines()
                .take_while(|l| !(rust && l.trim_start().starts_with("mod tests {")))
        };
        let comment = |l: &str| l.trim_start().starts_with(sign(rust));
        let code = lines().map(|l| if comment(l) { "" } else { l }.to_owned());
        let marked = [HERE, ELSEWHERE, NONE_OWED, FLOOR]
            .iter()
            .any(|words| text.contains(words));
        Self {
            text: lines().filter(|_| marked).map(str::to_owned).collect(),
            code: code.collect(),
        }
    }

    // The marks of the file `name` that open with `words`.
    fn marks(&self, name: &str, words: &str) -> Vec<Mark<'_>> {
        let lines: Vec<&str> = self.text.iter().map(String::as_str).collect();
        marks(name.ends_with(".rs"), &lines, words)
    }
}

type Sources = BTreeMap<String, Source>;

// The scripts and code the scan reads of the tree at `top`, by path.
fn sources(top: &Path) -> Sources {
    let mut files = files_under(&top.join("rust/guard"), ".rs");
    files.extend(files_under(&top.join("rust/gate"), ".rs"));
    for tools in karo_project::Names::at(top).list("tools") {
        files.extend(files_under(&top.join(tools), ".rs"));
    }
    files.extend(files_under(&top.join("scripts"), ".sh"));
    files.extend(files_under(&top.join("scripts"), ".mk"));
    files.push(top.join("Makefile"));
    files
        .iter()
        .map(|p| (rel(p, top), p))
        .filter(|(name, _)| is_read(name))
        .map(|(name, p)| {
            let source = Source::of(&name, &read(p));
            (name, source)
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
    records(lines, &token.to_lowercase().replace('_', "-")) || logs(lines, token)
}

// A token a mark names, and the label that ties a reading to its record, "" where it has none.
type Named<'a> = (&'a str, &'a str);

fn named_by<'a>(m: &Mark<'a>) -> impl Iterator<Item = Named<'a>> {
    let names = m.says.split(',').map(str::trim);
    names.map(|n| n.split_once(" as ").unwrap_or((n, "")))
}

// The problems of the marks of `source`, the file `name`, which reads the tokens `reads`; and the tokens its marks answer for. `kept` counts
// the files other than this one that record a token, those alone whose mark carries the label where there is one.
fn marked<'a>(
    name: &str,
    source: &'a Source,
    reads: &BTreeSet<String>,
    kept: impl Fn(Named) -> usize,
) -> (Vec<String>, BTreeSet<&'a str>) {
    let (mut problems, mut answered) = (Vec::new(), BTreeSet::new());
    for m in source.marks(name, HERE) {
        if !records_under(name, source, &m) {
            problems.push(format!("{name}:{}: its `{HERE}:` stands over no record - set it directly above the statement that records the escape with its reason, or delete it", m.line));
        }
        answered.extend(named_by(&m).map(|(token, _)| token));
    }
    let mut read_here = |m: &Mark<'a>, token: &'a str| {
        if !reads.contains(token) {
            problems.push(format!("{name}:{}: its mark names `{token}`, which this file does not read - delete the name", m.line));
        }
        answered.insert(token)
    };
    let mut lost = Vec::new();
    for m in source.marks(name, ELSEWHERE) {
        for (token, label) in named_by(&m) {
            read_here(&m, token);
            let tied = if label.is_empty() {
                String::new()
            } else {
                format!(" as {label}")
            };
            match kept((token, label)) {
                0 => lost.push(format!("{name}:{}: its `{ELSEWHERE}:` names `{token}{tied}`, which no other file records - record the escape with its reason, and mark that line `{HERE}: {token}{tied}`", m.line)),
                1 => {}
                n => lost.push(format!("{name}:{}: its `{ELSEWHERE}:` names `{token}{tied}`, which {n} other files record - say which: give this mark and the one over its own record a label no other has, `{token} as <label>`", m.line)),
            }
        }
    }
    for m in source.marks(name, NONE_OWED) {
        let (token, why) = m.says.split_once(" - ").unwrap_or((m.says, ""));
        read_here(&m, token);
        if !karo_base::escape::enough(why) {
            lost.push(format!("{name}:{}: its `{NONE_OWED}:` does not say why - `{NONE_OWED}: <token> - <why, in two words or more>`", m.line));
        }
    }
    problems.extend(lost);
    (problems, answered)
}

// Whether a record is written in the lines of the file `name` that the mark `m` covers: in a recipe, one of each token it names.
fn records_under(name: &str, source: &Source, m: &Mark) -> bool {
    let lines = &source.code[m.covers.clone()];
    if name.ends_with(".mk") {
        return named_by(m).all(|(token, _)| logs(lines, token));
    }
    lines.iter().any(|l| RECORDS.iter().any(|r| l.contains(r)))
}

// Whether a recipe among `lines` logs the escape `token`.
fn logs(lines: &[String], token: &str) -> bool {
    let call = format!("$(LOGESCAPE) {token} ");
    lines.iter().any(|l| l.contains(&call))
}

// The problems of `sources`, but for the names that are `no_escape`.
fn judged(sources: &Sources, no_escape: &[(&str, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    let excused = |t: &str| no_escape.iter().any(|(n, _)| *n == t);
    // each file with the tokens a mark says it records, and whether it holds a record under some token's own rule: few do, and only
    // those are searched for a token, once for each reading of it
    let here: Vec<(&String, &Source, Vec<Named>, bool)> = sources
        .iter()
        .map(|(file, source)| {
            let found = source.marks(file, HERE);
            let own = |l: &String| l.contains("-ok") || l.contains("LOGESCAPE");
            let marks = found.iter().flat_map(named_by).collect();
            (file, source, marks, source.code.iter().any(own))
        })
        .collect();
    let (mut named, mut read) = (BTreeMap::new(), BTreeSet::new());
    for (file, source) in sources {
        let (names, reads) = tokens(file, &source.code);
        for token in names {
            named.entry(token).or_insert_with(|| file.clone());
        }
        let (faults, answered) = marked(file, source, &reads, |(token, label)| {
            let others = here.iter().filter(|(at, ..)| *at != file);
            let kept = others.filter(|(_, other, marks, by_rule)| {
                let mut own = marks.iter().filter(|(t, _)| *t == token);
                if label.is_empty() {
                    own.next().is_some() || *by_rule && records_itself(&other.code, token)
                } else {
                    own.any(|(_, l)| *l == label)
                }
            });
            kept.count()
        });
        problems.extend(faults);
        for token in reads.into_iter().filter(|t| !excused(t)) {
            if !answered.contains(token.as_str()) && !records_itself(&source.code, &token) {
                problems.push(format!("{token} is read in {file}, which records no escape by it - record it with its reason under the rule `{}`; or, in a comment line directly above the code, mark the record `{HERE}: {token}` where its rule has another name, or the reading `{ELSEWHERE}: {token}` where another file records it", token.to_lowercase().replace('_', "-")));
            }
            read.insert(token);
        }
    }
    for (file, _, marks, _) in &here {
        for (token, _) in marks.iter().filter(|(t, _)| !read.contains(*t)) {
            problems.push(format!(
                "{file}: its `{HERE}:` names `{token}`, which nothing reads - delete the name"
            ));
        }
    }
    for (token, file) in &named {
        if !excused(token) && !read.contains(token) {
            problems.push(format!("{token} is named in {file} and read nowhere this scan knows - teach the scan the form it is read in, delete a name nothing reads, or list it in NOT_ESCAPES (documents/escape_records.rs) with why"));
        }
    }
    for (token, _) in no_escape {
        if !named.contains_key(*token) {
            problems.push(format!("NOT_ESCAPES lists {token}, which nothing names - delete it (documents/escape_records.rs)"));
        }
    }
    problems
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// The Rust files that count out a floor in place of the shared one, but under a mark that says it is asked of no escape: a copy goes its
// own way at the first change of either, as those of eight files had (S1353).
fn own_floors(sources: &Sources) -> Vec<String> {
    let mut problems = Vec::new();
    for (file, source) in sources.iter().filter(|(file, _)| file.ends_with(".rs")) {
        let mut code = source.code.clone();
        for m in source.marks(file, FLOOR) {
            let said = karo_base::escape::enough(m.says);
            if !said
                || !OWN_FLOOR
                    .is_match(&code[m.covers.clone()].join("\n"))
                    .unwrap_or(false)
            {
                problems.push(format!("{file}:{}: its `{FLOOR}:` stands over no count of a text's words, or does not say what the text is - say it in two words or more, or delete the mark", m.line));
            }
            code[m.covers].fill(String::new());
        }
        if OWN_FLOOR.is_match(&code.join("\n")).unwrap_or(false) {
            problems.push(format!("{file} counts a reason's words or characters itself - call karo_base::escape::enough, or, where it is no escape's reason, mark the statement `{FLOOR}: <what the text is>`"));
        }
    }
    problems
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// Every place under `top` that lets a token through and keeps no record of it, or counts out a floor of its own.
pub(in crate::checks) fn scan(top: &Path) -> Vec<String> {
    let sources = sources(top);
    let mut problems = judged(&sources, NOT_ESCAPES);
    problems.extend(own_floors(&sources));
    problems
}

#[cfg(test)]
mod tests;
