// PROCESS: `STALE_TERMS_SEARCHED`
//
// After a value changed in a feature directory, where does the old value still stand? Much of what a spec's later review rounds
// find is text the session left stale, and a search finds that for far less than a review costs.
//
// For every line a change replaced, the subjects are the backticked terms the old and the new line share. The old values are the
// words the old line carried and the new one does not, of those the change touched ([`touched`]). A candidate is any other line
// of the directory that names a subject in the sense the changed line did ([`names`]) and still carries an old value. It is a
// line to look at, never a verdict.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::archive::spec_parts;

use karo_gate_core::difflib::{opcodes, Tag};
use karo_gate_core::record::{first_chars, py_lines, reply};
use karo_gate_core::Reply;

// Files whose old values are right to stand, beside those the project lists as `kept-as-tested`: they keep the value that was tested,
// and when one was searched too, 16 of 18 candidates were false.
// PROCESS: STALE_TERMS_SEARCHED.records_not_searched
const SKIP_NAMES: &[&str] = &["request.md", "gm-request.md"];
const SKIP_DIR: &str = "measure";
const ARCHIVE_DIR: &str = "archive";
const COMMON: &str = "the and for that this with from are was were has have had not but its their they them then than into onto over each when where which while will would should could may must can one two all any more most some such only also both here there what how why who does did done being been same other after before under between against about";

fn compiled(p: &str) -> Regex {
    karo_text::regex::build(p).unwrap_or_else(|e| unreachable!("{e}"))
}

static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"[A-Za-z][A-Za-z-]{2,}|\d+(?:[.,]\d+)*%?"));
// The first line of a requirement or a criterion, in each form a spec writes it: `- **FR-001**: ...`, `- **FR-001 (US1)** ...` and
// `**FR-001 - Title.** ...`, whose bold may run on to the next line.
static REQ: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"^(?:[-*+] )?\*\*(FR-\d{3}[a-z]?)(?=\*\*|[ .:])"));
static CRIT: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"^(?:[-*+] )?\*\*(SC-\d{3}[a-z]?)(?=\*\*|[ .:])"));
// The list straight after a criterion's id.
static CITED: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"^(?:[-*+] )?\*\*[^*]*\*\*\s*\(([^)]*FR-[^)]*)\)"));
static FR: LazyLock<Regex> = LazyLock::new(|| compiled(r"FR-\d{3}[a-z]?"));
static FR_RANGE: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"\bFR-(\d{3})[a-z]?\s*(?:-|to)\s*FR-(\d{3})[a-z]?\b"));
static COMMON_SET: LazyLock<HashSet<&'static str>> = LazyLock::new(|| COMMON.split(' ').collect());

// The files of a feature directory, by path relative to it.
pub type Files = BTreeMap<String, String>;

// One thing to look at.
#[derive(Debug, PartialEq, Eq)]
pub struct Candidate {
    file: String,
    line: usize,
    subject: String,
    old_values: Vec<String>,
    text: String,
    changed_in: String,
    changed_to: String,
    criterion: bool,
}

fn tokens(line: &str) -> BTreeSet<String> {
    TOKEN
        .find_iter(line)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_lowercase())
        .filter(|t| !COMMON_SET.contains(t.as_str()))
        .collect()
}

// The code spans of `line`, its backticks paired in order. A search for a short text between two backticks would skip a span of
// one letter, pair its closing backtick with the next span's opening one, and take the prose between the two for a subject.
fn spans(line: &str) -> Vec<&str> {
    let pieces: Vec<&str> = line.split('`').collect();
    let closed = pieces.len().saturating_sub(1);
    pieces.into_iter().take(closed).skip(1).step_by(2).collect()
}

fn subjects(line: &str) -> BTreeSet<String> {
    spans(line)
        .into_iter()
        .filter(|s| (2..=60).contains(&s.chars().count()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

// A subject that is one ordinary word - letters alone, capitalized at most at its start (`end`, `well`, `street`, `Done`) - which
// prose also writes in its ordinary sense. Any other term is a name: a phrase (`780 sq ft`, `make land`), a path, a number, an
// identifier (`back_lane`, `FreeGround`) or a capitalized label (`GUESS`).
fn plain_word(subject: &str) -> bool {
    let mut chars = subject.chars();
    chars.next().is_some_and(char::is_alphabetic) && chars.all(char::is_lowercase)
}

// Does `text` name `subject` in the sense the changed line did?
//
// A plain word counts only as that code span, since in prose it is the ordinary word: `end` would match every "end". Any other
// term counts wherever it is written out, in a span or not, but never inside a longer word: `GUESS` is not named by GUESSES, nor
// `make land` by `make landing`.
//
// The plain word is looked for as the literal `` `word` `` and not among [`spans`], because a line that opens inside a span
// wrapped from the line before pairs every backtick after it the wrong way.
// PROCESS: STALE_TERMS_SEARCHED.subject_in_its_sense
fn names(text: &str, subject: &str) -> bool {
    if plain_word(subject) {
        return text.contains(&format!("`{subject}`"));
    }
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let (starts, ends) = (subject.starts_with(word), subject.ends_with(word));
    text.match_indices(subject).any(|(i, _)| {
        let prefixed = starts && text[..i].chars().next_back().is_some_and(word);
        let suffixed = ends && text[i + subject.len()..].chars().next().is_some_and(word);
        !prefixed && !suffixed
    })
}

// `(old line, new line, the old line's words the change touched)` for each line the change wrote in the place of others and each old
// line it came from ([`origins`]), whether the passage came back longer or shorter. A pure insertion or deletion pairs with nothing,
// nor does a line that came from none.
//
// A new line's old lines are paired with it one by one and never joined: joined, a term of one and a word dropped from another made
// a candidate of every line holding both, 462 more over 535 past changes (2026-12-28).
// PROCESS: STALE_TERMS_SEARCHED.old_value_beside_subject
fn changed_pairs(old: &str, new: &str) -> Vec<(String, String, String)> {
    let (a, b) = (py_lines(old), py_lines(new));
    let mut out = Vec::new();
    for (tag, i1, i2, j1, j2) in opcodes(&a, &b) {
        if tag == Tag::Replace {
            let (was, is) = (&a[i1..i2], &b[j1..j2]);
            let words = touched(was, is);
            for (from, line) in origins(was, is).into_iter().zip(is) {
                let pair = |i: usize| (was[i].to_owned(), (*line).to_owned(), words[i].clone());
                out.extend(from.into_iter().map(pair));
            }
        }
    }
    out
}

// For each line of a replaced passage, the words of it the change touched. The passage is read word by word, old against new, and
// every word is touched but one kept in place with both its neighbors.
//
// So a word that only moved to the next line when the text was wrapped again is no old value, while a word kept inside a
// rewritten clause is one, even where the new passage writes it too. Taking the words the whole new passage lacks would lose that
// second kind.
//
// By convention a word here is a run of non-space characters, and its neighbors are the next word on either side. The passage's
// two ends count as kept, since the lines beyond them are unchanged.
//
// The accepted cost: where new words are inserted before a sentence that is kept whole, no word of that sentence is touched, so a
// line made stale by the insertion alone is missed. Keeping the lines with two or more words wrapped again would catch some of
// these, but 15 of the 16 candidates it added were false.
// PROCESS: STALE_TERMS_SEARCHED.touched_words_alone
fn touched(old: &[&str], new: &[&str]) -> Vec<String> {
    let (a, b) = (passage_words(old), passage_words(new));
    let (at, bt): (Vec<&str>, Vec<&str>) = (
        a.iter().map(|w| w.1).collect(),
        b.iter().map(|w| w.1).collect(),
    );
    let mut kept = vec![false; a.len()];
    for (tag, i1, i2, _, _) in opcodes(&at, &bt) {
        if tag == Tag::Equal && i2 > i1 + 1 {
            kept[i1 + 1..i2 - 1].fill(true);
        }
    }
    let mut out = vec![String::new(); old.len()];
    for ((line, word), _) in a.iter().zip(&kept).filter(|(w, k)| !**k && w.0 < old.len()) {
        out[*line].push_str(word);
        out[*line].push(' ');
    }
    out
}

// `(line index, word)` of a passage between two empty ends, which stand for the unchanged lines around it (`usize::MAX` their index).
fn passage_words<'a>(block: &[&'a str]) -> Vec<(usize, &'a str)> {
    let mut out = vec![(usize::MAX, "")];
    for (i, line) in block.iter().enumerate() {
        out.extend(line.split_whitespace().map(|w| (i, w)));
    }
    out.push((usize::MAX, ""));
    out
}

// For each line of `new` the change replaced (counted from 1), the old lines it came from, joined.
// PROCESS: STALE_TERMS_SEARCHED.rewritten_line_spared
fn rewritten_from(old: Option<&String>, new: &str) -> HashMap<usize, String> {
    let Some(old) = old else {
        return HashMap::new();
    };
    let (a, b) = (py_lines(old), py_lines(new));
    let mut out = HashMap::new();
    for (tag, i1, i2, j1, j2) in opcodes(&a, &b) {
        if tag == Tag::Replace {
            let was = &a[i1..i2];
            for (line, from) in (j1 + 1..).zip(origins(was, &b[j1..j2])) {
                let lines: Vec<&str> = from.into_iter().map(|i| was[i]).collect();
                out.insert(line, lines.join("\n"));
            }
        }
    }
    out
}

// For each line of a replaced passage's `new`, the lines of `old` it came from, by index: a passage may come back with more lines
// or fewer, so the two are read word by word and not paired by their places.
//
// A line came from every old line that a word kept in it stood on. Where it keeps none, it came from the old lines written
// over between the kept words on either side of it: those no other line kept a word of, or, where there is none, all of them.
// A line put in between two kept words that stood together came from none, so it is searched as any other.
//
// By convention a kept word is one [`tokens`] reads: "the" or a dash stands in any two lines by chance.
// PROCESS: STALE_TERMS_SEARCHED.rewritten_line_spared
fn origins(old: &[&str], new: &[&str]) -> Vec<BTreeSet<usize>> {
    let (a, b) = (passage_words(old), passage_words(new));
    let kept = kept_words(&a, &b);
    let claimed: BTreeSet<usize> = kept.iter().map(|&(i, _)| a[i].0).collect();
    (0..new.len())
        .map(|line| {
            let mut from: BTreeSet<usize> = kept
                .iter()
                .filter(|&&(_, j)| b[j].0 == line)
                .map(|&(i, _)| a[i].0)
                .collect();
            if from.is_empty() {
                from = written_over(&a, &b, &kept, line);
                if !from.is_subset(&claimed) {
                    from = from.difference(&claimed).copied().collect();
                }
            }
            from
        })
        .collect()
}

// `(place in a, place in b)` of each word two passages keep, in order, their empty ends aside.
fn kept_words(a: &[(usize, &str)], b: &[(usize, &str)]) -> Vec<(usize, usize)> {
    let (at, bt): (Vec<&str>, Vec<&str>) = (
        a.iter().map(|w| w.1).collect(),
        b.iter().map(|w| w.1).collect(),
    );
    opcodes(&at, &bt)
        .into_iter()
        .filter(|op| op.0 == Tag::Equal)
        .flat_map(|(_, i1, i2, j1, _)| (i1..i2).zip(j1..))
        .filter(|&(i, _)| !tokens(at[i]).is_empty())
        .collect()
}

// The lines of `a` with a word between the kept words on either side of `line` of `b`, which keeps none itself.
fn written_over(
    a: &[(usize, &str)],
    b: &[(usize, &str)],
    kept: &[(usize, usize)],
    line: usize,
) -> BTreeSet<usize> {
    let after = kept.partition_point(|&(_, j)| b[j].0 < line);
    let start = after.checked_sub(1).map_or(1, |k| kept[k].0 + 1);
    let end = kept.get(after).map_or(a.len() - 1, |k| k.0);
    a[start..end].iter().map(|w| w.0).collect()
}

// A file no candidate may come from: a skipped name or a skipped directory.
//
// A log only added to and the archive of what is done say what was so when they were written. They gave 223 of the 968 candidates of
// 58 refusals rebuilt on 2026-12-28, none of them mended.
// PROCESS: STALE_TERMS_SEARCHED.records_not_searched
fn skipped(name: &str) -> bool {
    let path = Path::new(name);
    let last = path.file_name().unwrap_or_default().to_string_lossy();
    SKIP_NAMES.contains(&last.as_ref())
        || karo_project::here().list("kept-as-tested").contains(&last.as_ref())
        || last.ends_with(".jsonl")
        || matches!(last.as_ref(), "plan-done.md" | "tasks-done.md")
        || path
            .parent()
            .is_some_and(|p| p.iter().any(|c| c == ARCHIVE_DIR))
        // a split request's parts, skipped as request.md is
        || path.parent().is_some_and(|p| p.ends_with("request"))
        || path
            .parent()
            .is_some_and(|p| p.iter().any(|c| c == SKIP_DIR))
}

// `(line number, line)` of `text` that may be a candidate: none of a skipped file, none of the Review history, no task's dated `verify:` note.
// PROCESS: STALE_TERMS_SEARCHED.records_not_searched
fn watched_lines<'a>(name: &str, text: &'a str) -> Vec<(usize, &'a str)> {
    if skipped(name) {
        return Vec::new();
    }
    let (mut out, mut history) = (Vec::new(), false);
    for (i, line) in py_lines(text).into_iter().enumerate() {
        if line.starts_with("## ") {
            history = line.trim().to_lowercase().starts_with("## review history");
        }
        if !history && !line.trim_start().starts_with("verify:") {
            out.push((i + 1, line));
        }
    }
    out
}

// Every line of `new` that names a changed line's subject and still carries its old value.
// PROCESS: STALE_TERMS_SEARCHED.old_value_beside_subject
pub fn stale_candidates(old: &Files, new: &Files) -> Vec<Candidate> {
    let wrote: HashMap<&String, HashMap<usize, String>> = new
        .iter()
        .map(|(n, t)| (n, rewritten_from(old.get(n), t)))
        .collect();
    let mut seen: HashSet<(String, usize)> = HashSet::new();
    let mut found = Vec::new();
    for (name, new_text) in new {
        let Some(before) = old.get(name).filter(|_| !skipped(name)) else {
            continue;
        };
        for (old_line, new_line, changed) in changed_pairs(before, new_text) {
            let subj: BTreeSet<String> = subjects(&old_line)
                .intersection(&subjects(&new_line))
                .cloned()
                .collect();
            let mut gone: BTreeSet<String> = tokens(&changed)
                .difference(&tokens(&new_line))
                .cloned()
                .collect();
            for s in &subj {
                gone = gone.difference(&tokens_all(s)).cloned().collect();
            }
            if subj.is_empty() || gone.is_empty() {
                continue;
            }
            for (other, text) in new {
                for (n, line) in watched_lines(other, text) {
                    if line == new_line || seen.contains(&(other.clone(), n)) {
                        continue;
                    }
                    let hit = subj.iter().find(|s| names(line, s));
                    // A line this change itself rewrote was revisited on purpose, so it is passed over where
                    // its old text held the subject's word in any form. The stricter `names` here adds false
                    // candidates and no real one.
                    if hit.is_some_and(|s| {
                        wrote[other].get(&n).is_some_and(|b| b.contains(s.as_str()))
                    }) {
                        continue;
                    }
                    let values: Vec<String> = gone.intersection(&tokens(line)).cloned().collect();
                    let Some(subject) = hit.filter(|_| !values.is_empty()) else {
                        continue;
                    };
                    seen.insert((other.clone(), n));
                    found.push(Candidate {
                        file: other.clone(),
                        line: n,
                        subject: subject.clone(),
                        old_values: values,
                        text: first_chars(line.trim(), 200),
                        changed_in: name.clone(),
                        changed_to: first_chars(new_line.trim(), 160),
                        criterion: false,
                    });
                }
            }
        }
    }
    found
}

// A subject's own words, COMMON ones included: they are never an old value.
fn tokens_all(line: &str) -> BTreeSet<String> {
    TOKEN
        .find_iter(line)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_lowercase())
        .collect()
}

// A requirement or a criterion where the spec states it.
struct Item<'f> {
    file: &'f str,
    line: usize,
    text: String,
}

// `{id: item}` over a feature's spec, `spec.md` and the parts in its `spec/` folder. An id in two of them has its longer text: a split
// `spec.md` keeps a line of its own for a requirement whose whole text is in a part.
fn items<'f>(files: &'f Files, pattern: &Regex) -> BTreeMap<String, Item<'f>> {
    let mut out: BTreeMap<String, Item<'f>> = BTreeMap::new();
    for (file, text) in files.iter().filter(|(name, _)| spec_parts::is_file(name)) {
        let lines = py_lines(text);
        for (i, line) in lines.iter().enumerate() {
            let Ok(Some(c)) = pattern.captures(line) else {
                continue;
            };
            let item = Item {
                file,
                line: i + 1,
                text: item_text(&lines[i..]),
            };
            if out
                .get(&c[1])
                .is_none_or(|had| had.text.len() < item.text.len())
            {
                out.insert(c[1].to_owned(), item);
            }
        }
    }
    out
}

// The item that opens `lines`: a list item with its indented lines, or a bold paragraph with all that follows it up to the next
// requirement, criterion or heading.
fn item_text(lines: &[&str]) -> String {
    let opens = |l: &str| {
        l.starts_with('#') || [&REQ, &CRIT].iter().any(|p| p.is_match(l).unwrap_or(false))
    };
    let listed = !lines[0].starts_with("**");
    let more = lines[1..].iter().take_while(|l| {
        if listed {
            l.starts_with("  ") && !l.trim_start().starts_with("- **")
        } else {
            !opens(l)
        }
    });
    let body: Vec<&str> = lines[..1].iter().chain(more).copied().collect();
    body.join("\n").trim_end().to_owned()
}

// Those of `rewritten` that a criterion cites, alone or in a range: in the list straight after its id, else anywhere in its text.
fn cited_of(criterion: &str, rewritten: &BTreeSet<&String>) -> Vec<String> {
    let list = CITED.captures(criterion).ok().flatten();
    let said = list
        .as_ref()
        .and_then(|c| c.get(1))
        .map_or(criterion, |m| m.as_str());
    let alone: BTreeSet<&str> = FR
        .find_iter(said)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect();
    let ranges: Vec<(String, String)> = FR_RANGE
        .captures_iter(said)
        .map_while(Result::ok)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect();
    let in_range = |id: &str| {
        ranges
            .iter()
            .any(|(lo, hi)| (lo.as_str()..=hi.as_str()).contains(&&id[3..6]))
    };
    rewritten
        .iter()
        .filter(|id| alone.contains(id.as_str()) || in_range(id))
        .map(|id| (*id).clone())
        .collect()
}

// Each success criterion that cites a requirement the change rewrote and was not itself touched. The spec is read whole, so a
// criterion in `spec.md` is found where the requirement was rewritten in a part, and one only moved to a part is not rewritten.
// PROCESS: STALE_TERMS_SEARCHED.criterion_left_behind
pub fn criteria_left_behind(old: &Files, new: &Files) -> Vec<Candidate> {
    let (old_req, new_req) = (items(old, &REQ), items(new, &REQ));
    let rewritten: BTreeSet<&String> = new_req
        .iter()
        .filter(|(k, v)| old_req.get(*k).is_some_and(|o| o.text != v.text))
        .map(|(k, _)| k)
        .collect();
    let old_crit = items(old, &CRIT);
    let mut found = Vec::new();
    for (sc, item) in items(new, &CRIT) {
        let cited = cited_of(&item.text, &rewritten);
        let untouched = old_crit.get(&sc).is_some_and(|o| o.text == item.text);
        let Some(first) = cited.first().filter(|_| untouched) else {
            continue;
        };
        found.push(Candidate {
            file: item.file.to_owned(),
            line: item.line,
            subject: sc,
            text: first_chars(item.text.split('\n').next().unwrap_or("").trim(), 200),
            changed_in: new_req[first].file.to_owned(),
            changed_to: format!(
                "{first} rewritten; this criterion untouched - does it still measure it?"
            ),
            old_values: cited,
            criterion: true,
        });
    }
    found
}

// The candidates as a report. With `rest`, the command that prints them all, only the first few are shown and `rest` is named for
// the others: the review-round guard's refusal asks it so, since a long list would swamp the refusal. Without it every one is
// printed.
#[must_use]
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
pub fn render(found: &[Candidate], rest: &str) -> String {
    if found.is_empty() {
        return "stale-terms: no candidate - no line names a changed line's subject and still carries its old value".to_owned();
    }
    let blocks: Vec<String> = found
        .iter()
        .map(|c| {
            let values = c
                .old_values
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            if c.criterion {
                format!("  {}:{}  `{}` cites {values}, which the change rewrote - the criterion was not touched\n      {}", c.file, c.line, c.subject, c.text)
            } else {
                format!(
                    "  {}:{}  `{}` still with {values}\n      {}\n      (changed in {} to: {})",
                    c.file, c.line, c.subject, c.text, c.changed_in, c.changed_to
                )
            }
        })
        .collect();
    let listed = if rest.is_empty() {
        blocks.join("\n")
    } else {
        karo_base::listed::capped(&blocks, "  ", rest)
    };
    format!("stale-terms: {} candidate(s):\n{listed}", found.len())
}

// Every text file under `root`, under a million bytes, `__pycache__` aside.
fn read_dir(root: &Path) -> Files {
    let (mut out, mut todo) = (Files::new(), vec![root.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        for path in std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "__pycache__") {
                    todo.push(path);
                }
            } else if std::fs::metadata(&path).is_ok_and(|m| m.len() < 1_000_000) {
                if let Some(text) = std::fs::read(&path)
                    .ok()
                    .and_then(|b| String::from_utf8(b).ok())
                {
                    out.insert(
                        path.strip_prefix(root)
                            .unwrap_or(&path)
                            .display()
                            .to_string(),
                        text,
                    );
                }
            }
        }
    }
    out
}

// The feature directory's text files as they stood at a git ref.
fn read_ref(clone: &Path, reference: &str, feature: &str) -> Files {
    // the feature may stand in another folder at that ref than in the working tree, so it is looked up there
    let base = format!(
        "{}/",
        karo_gate_core::spec_dir::rel_at(clone, reference, feature)
    );
    let names = karo_gate_core::record::repo::git(
        clone,
        &["ls-tree", "-r", "--name-only", reference, "--", &base],
    );
    let mut out = Files::new();
    for full in names.split_whitespace() {
        let mut ask = Command::new("git");
        ask.arg("-C").arg(clone);
        let shown = karo_os::spawn::output(ask.args(["show", &format!("{reference}:{full}")]));
        if let Some(text) = shown.ok().and_then(|o| String::from_utf8(o.stdout).ok()) {
            out.insert(full[base.len()..].to_owned(), text);
        }
    }
    out
}

// The criteria come first: the guard refuses on them alone, and its refusal shows only the first few.
fn all_found(old: &Files, new: &Files) -> Vec<Candidate> {
    let mut found = criteria_left_behind(old, new);
    found.extend(stale_candidates(old, new));
    found
}

fn feature_dir(clone: &Path, feature: &str) -> Option<PathBuf> {
    use karo_gate_core::spec_dir::{all, dir, name};
    let exact = dir(clone, feature);
    if exact.is_dir() {
        return Some(exact);
    }
    let mut all: Vec<PathBuf> = all(clone);
    all.retain(|p| name(p).starts_with(feature));
    all.sort_by_key(|p| name(p));
    all.into_iter().next()
}

fn refused(words: &str) -> Reply {
    reply(String::new(), format!("stale-terms: {words}\n"), 2)
}

// `record stale-terms <feature> [--clone DIR] [--against REF]`: exit 1 with candidates, as a search that found something.
// PROCESS: STALE_TERMS_SEARCHED.searched_by_hand
pub fn cli(args: &[String]) -> Reply {
    let flag = |name: &str| {
        args.windows(2)
            .find(|w| w[0] == name)
            .map(|w| w[1].as_str())
    };
    let (clone_given, against) = (
        flag("--clone").unwrap_or("."),
        flag("--against").unwrap_or(""),
    );
    let Some(feature) = args.first().filter(|a| !a.starts_with("--")) else {
        return refused("name the feature: its number or its directory's name");
    };
    let clone = std::fs::canonicalize(clone_given).unwrap_or_else(|_| PathBuf::from(clone_given));
    let Some(dir) = feature_dir(&clone, feature) else {
        return refused(&format!(
            "no feature {feature} stands in specs/, open or closed"
        ));
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    // the review-round guard keeps its snapshot in the common git directory, so `--clone` may name a linked worktree
    let snap = karo_text::layout::common_git_dir(&clone)
        .join("review-round")
        .join(&name)
        .join("snapshot");
    let old = if !against.is_empty() {
        read_ref(&clone, against, &name)
    } else if snap.is_dir() {
        read_dir(&snap)
    } else {
        return refused(&format!("no snapshot of {name} (no review round was dispatched yet) - make stale-terms F={name} AGAINST=<git ref> compares with a ref"));
    };
    let found = all_found(&old, &read_dir(&dir));
    reply(
        render(&found, "") + "\n",
        String::new(),
        i32::from(!found.is_empty()),
    )
}

// `record stale-dirs <old dir> <new dir> [<rest>]`: what the review-round guard asks. It prints `<candidates> <criteria among
// them>` and then the candidates as [`render`] shows them with `rest`, or nothing where there is none.
// PROCESS: STALE_TERMS_SEARCHED.searched_before_sent
pub fn dirs_cli(args: &[String]) -> Reply {
    let (old, new, rest) = match args {
        [old, new] => (old, new, ""),
        [old, new, rest] => (old, new, rest.as_str()),
        _ => return refused("usage: karo-gate record stale-dirs <old dir> <new dir> [<the command that lists every candidate>]"),
    };
    let found = all_found(&read_dir(Path::new(old)), &read_dir(Path::new(new)));
    let out = if found.is_empty() {
        String::new()
    } else {
        let criteria = found.iter().filter(|c| c.criterion).count();
        format!("{} {criteria}\n{}\n", found.len(), render(&found, rest))
    };
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
