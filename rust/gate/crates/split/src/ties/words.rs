// The map project's words, `words.json`: under a heading each, the words and phrases that mean the map project's own, and under `not` the
// phrases that hold one of them in another sense. Under `not files` stand the ends of paths that a test makes up or a program writes, and
// that a file of the map project bears by chance; under `own names` this repository's names, which every crate or path bears and which are
// told apart; under `root` the folder it stands in. A name in code is read as its words, split at `_`, `-` and capitals, so `HamletSeed` holds
// `hamlet seed`. The words of a phrase stand next to each other, with one such mark or space between them at most: `.map(data` is no
// `map data`. A last word takes a plural `s` too.

use std::borrow::Cow;
use std::collections::HashMap;

use serde_json::Value;

use crate::sides::DIR;

pub const FILE: &str = "words.json";
const NOT: &str = "not";
const NOT_FILES: &str = "not files";
const OWN: &str = "own names";
const ROOT: &str = "root";

#[derive(Debug, Default)]
pub struct Words {
    // each phrase by its first word
    by_first: HashMap<String, Vec<Phrase>>,
    not_files: Vec<String>,
    roots: Vec<String>,
}

#[derive(Debug)]
struct Phrase {
    text: String,
    rest: Vec<String>,
    counts: bool,
    own: bool,
}

// A word of the list where a line holds it: the place of its first letter, and whether it is one of the repository's own names.
#[derive(Debug, PartialEq, Eq)]
pub struct Found<'w> {
    pub at: usize,
    pub name: &'w str,
    pub own: bool,
}

impl Words {
    // The words of the list `text`.
    //
    // # Errors
    // It is no JSON of its form, lists a phrase twice, or writes one otherwise than in small letters with single spaces.
    pub fn of(text: &str) -> Result<Self, String> {
        let bad = |why: String| format!("{DIR}/{FILE}: {why}");
        let v: Value = serde_json::from_str(text).map_err(|e| bad(e.to_string()))?;
        let form = || bad("each heading holds a list of words".to_owned());
        let mut out = Self::default();
        for (heading, list) in v.as_object().ok_or_else(form)? {
            for phrase in list.as_array().ok_or_else(form)? {
                let text = phrase.as_str().ok_or_else(form)?;
                if heading == ROOT {
                    out.roots.push(text.to_owned());
                    continue;
                }
                if heading == NOT_FILES {
                    out.not_files.push(format!("/{text}"));
                    continue;
                }
                let small = |w: &str| {
                    let letter = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
                    !w.is_empty() && w.chars().all(letter)
                };
                let mut parts = text.split(' ').map(str::to_owned);
                let first = parts.next().unwrap_or_default();
                if !text.split(' ').all(small) {
                    let why = "is not in small letters with single spaces";
                    return Err(bad(format!("`{text}` {why}")));
                }
                let same = out.by_first.entry(first).or_default();
                if same.iter().any(|p| p.text == text) {
                    return Err(bad(format!("`{text}` is listed twice")));
                }
                same.push(Phrase {
                    text: text.to_owned(),
                    rest: parts.collect(),
                    counts: heading != NOT,
                    own: heading == OWN,
                });
            }
        }
        // the longest is tried first, so that a phrase in another sense hides the word in it
        for same in out.by_first.values_mut() {
            same.sort_by_key(|p| std::cmp::Reverse(p.rest.len()));
        }
        Ok(out)
    }

    // Whether the path `name` begins with the folder this repository stands in, whatever it names there.
    #[must_use]
    pub fn from_root(&self, name: &str) -> bool {
        let rest = |root: &String| name.strip_prefix(root.as_str());
        let mut below = self.roots.iter().filter_map(rest);
        below.any(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    // Where the path `name` ends in one of `not files`: what stands before that end, a folder that can have a side all the same, or nothing.
    #[must_use]
    pub fn before_not_file<'n>(&self, name: &'n str) -> Option<&'n str> {
        let name = name.trim_end_matches('/');
        self.not_files.iter().find_map(|end| {
            let bare = Some("").filter(|_| end.strip_prefix('/') == Some(name));
            name.strip_suffix(end.as_str()).or(bare)
        })
    }

    // The words of the list that `line` holds outside `spans`, each once.
    #[must_use]
    pub fn found(&self, line: &str, spans: &[(usize, usize)]) -> Vec<Found<'_>> {
        let mut out: Vec<Found> = Vec::new();
        let words = split(line);
        let mut at = 0;
        while let Some(&(start, _)) = words.get(at) {
            at += 1;
            if spans.iter().any(|s| s.0 <= start && start < s.1) {
                continue;
            }
            let Some(phrase) = self.phrase(line, &words[at - 1..]) else {
                continue;
            };
            at += phrase.rest.len();
            if phrase.counts && !out.iter().any(|f| f.name == phrase.text) {
                out.push(Found {
                    at: start,
                    name: &phrase.text,
                    own: phrase.own,
                });
            }
        }
        out
    }

    // The longest phrase that `words` of `line` begin with.
    fn phrase(&self, line: &str, words: &[(usize, usize)]) -> Option<&Phrase> {
        let word = |i: usize| words.get(i).map(|w| small(&line[w.0..w.1]));
        let first = word(0)?;
        let fits = |p: &&Phrase| {
            p.rest.iter().enumerate().all(|(i, wanted)| {
                next_to(line, words, i)
                    && word(i + 1).is_some_and(|w| same(&w, wanted, i + 1 == p.rest.len()))
            })
        };
        let whole = self
            .by_first
            .get(first.as_ref())
            .and_then(|l| l.iter().find(fits));
        let single = || {
            let one = first.strip_suffix('s')?;
            self.by_first.get(one)?.iter().find(|p| p.rest.is_empty())
        };
        whole.or_else(single)
    }
}

// `word` in small letters. Most words are already, and tens of millions are asked for.
fn small(word: &str) -> Cow<'_, str> {
    if word.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(word.to_ascii_lowercase())
    } else {
        Cow::Borrowed(word)
    }
}

fn same(word: &str, wanted: &str, last: bool) -> bool {
    word == wanted || (last && word.strip_suffix('s') == Some(wanted))
}

// Whether at most one space or mark of a name stands between the word at `i` and the next.
fn next_to(line: &str, words: &[(usize, usize)], i: usize) -> bool {
    let between = words.get(i + 1).map(|next| &line[words[i].1..next.0]);
    between.is_some_and(|gap| ["", " ", "_", "-"].contains(&gap))
}

// Where each word of `line` begins and ends: a run of letters and digits, cut before a capital that follows a small letter or a digit.
fn split(line: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    let mut before = b' ';
    for (at, c) in line.bytes().enumerate() {
        let inside = c.is_ascii_alphanumeric();
        let cut = c.is_ascii_uppercase() && !before.is_ascii_uppercase();
        if let Some(from) = start.filter(|_| !inside || cut) {
            out.push((from, at));
            start = None;
        }
        if inside && start.is_none() {
            start = Some(at);
        }
        before = c;
    }
    out.extend(start.map(|from| (from, line.len())));
    out
}

#[cfg(test)]
mod tests;
