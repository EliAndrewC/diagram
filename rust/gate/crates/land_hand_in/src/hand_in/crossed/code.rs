// WHAT A SOURCE DECLARES AND WHAT IT USES, read by its tokens (501 T42; the caller, `crossed.rs`). Label: the algorithmically easier
// route - no parser and no types, a declaration its words up to its body, a use an identifier where one may stand - because its answer
// only picks what is compiled, and `cargo check` judges. What it misses is said in `meet.rs`.

use std::collections::{BTreeMap, BTreeSet};

use l7r_gate_core::comment_form::strip;

// Who may name a declaration: its own module and those inside it, its crate (`pub(...)`, a manifest's dependency), or any crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Seen {
    Module,
    Crate,
    All,
}

// One declaration: its words are its keyword, name and signature, a type's or trait's whole body too.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decl {
    pub name: String,
    pub seen: Seen,
    pub words: String,
}

impl Decl {
    // Whether it is a function taking `self`, which a use names after a dot.
    pub fn method(&self) -> bool {
        let first = self.words.split_once(" ( ").map_or("", |(_, rest)| rest);
        let first = first.split([',', ')']).next().unwrap_or_default();
        self.words.starts_with("fn ") && first.split(' ').any(|w| w == "self")
    }
}

// How often a file names a word: as a path, call or type, and as a method.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Uses {
    pub plain: usize,
    pub method: usize,
}

// A file's text as read.
#[derive(Debug, Default)]
pub struct Code {
    pub decls: BTreeSet<Decl>,
    pub uses: BTreeMap<String, Uses>,
    // The names it declares or binds itself: a use of one is of its own.
    pub own: BTreeSet<String>,
    // Every identifier in it.
    pub words: BTreeSet<String>,
}

// A re-export's words: the name stands there whatever it is.
const EXPORT: &str = "use";

impl Code {
    // The declarations of `self` that `new` no longer holds as they were, one `new` exports again under its name left out.
    pub fn lost<'a>(&'a self, new: &Self) -> Vec<&'a Decl> {
        let again: BTreeSet<&str> = new
            .decls
            .iter()
            .filter(|d| d.words == EXPORT)
            .map(|d| d.name.as_str())
            .collect();
        self.decls
            .iter()
            .filter(|d| !new.decls.contains(*d) && !again.contains(d.name.as_str()))
            .collect()
    }
}

fn letter(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The position past the string opening at `at` (its quote, or a raw one's first `#` or quote), `raw` where no escape counts.
fn past_string(s: &[char], at: usize, raw: bool) -> usize {
    let hashes = s[at..].iter().take_while(|c| **c == '#').count();
    let mut i = at + hashes + 1;
    while i < s.len() {
        if s[i] == '\\' && !raw {
            i += 2;
        } else if s[i] == '"' && s[i + 1..].iter().take_while(|c| **c == '#').count() >= hashes {
            return i + 1 + hashes;
        } else {
            i += 1;
        }
    }
    s.len()
}

// The tokens of a source with its comments out: identifiers and single punctuation marks, each literal and lifetime left out.
fn tokens(src: &str) -> Vec<String> {
    let s: Vec<char> = src.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < s.len() {
        let c = s[i];
        if letter(c) {
            let end = s[i..]
                .iter()
                .position(|c| !letter(*c))
                .map_or(s.len(), |n| i + n);
            let word: String = s[i..end].iter().collect();
            let quoted = s[end..].iter().find(|c| **c != '#') == Some(&'"');
            i = end;
            if quoted && (word == "r" || word == "br") {
                i = past_string(&s, end, true);
            } else if !c.is_numeric() {
                out.push(word);
            }
        } else if c == '"' {
            i = past_string(&s, i, false);
        } else if c == '\'' {
            i = match (s.get(i + 1), s.get(i + 2)) {
                (Some('\\'), _) => s[(i + 3).min(s.len())..]
                    .iter()
                    .position(|c| *c == '\'')
                    .map_or(s.len(), |n| i + 4 + n),
                (_, Some('\'')) => i + 3,
                // a lifetime, its name with it
                _ => s[i + 1..]
                    .iter()
                    .position(|c| !letter(*c))
                    .map_or(s.len(), |n| i + 1 + n),
            };
        } else {
            if !c.is_whitespace() {
                out.push(c.to_string());
            }
            i += 1;
        }
    }
    out
}

fn word(t: &str) -> bool {
    t.starts_with(letter)
}

// Who sees the declaration whose keyword is at `at`: the words before it that qualify a function passed over.
fn seen(t: &[String], at: usize) -> Seen {
    let mut i = at;
    while i > 0 && ["const", "async", "unsafe", "extern", "default"].contains(&t[i - 1].as_str()) {
        i -= 1;
    }
    match i.checked_sub(1).map(|p| t[p].as_str()) {
        Some("pub") => Seen::All,
        Some(")") => {
            let open = t[..i].iter().rposition(|w| w == "(").unwrap_or_default();
            if open > 0 && t[open - 1] == "pub" {
                Seen::Crate
            } else {
                Seen::Module
            }
        }
        _ => Seen::Module,
    }
}

// The words of the declaration at `at`: to its body or its end, a type's, an alias's or a trait's (`whole`) to the end of its body.
fn words_of(t: &[String], at: usize, whole: bool) -> String {
    let (mut depth, mut end) = (0_i32, at);
    for (i, w) in t.iter().enumerate().skip(at) {
        end = i;
        match w.as_str() {
            "{" | "=" if !whole && depth == 0 => break,
            ";" if depth == 0 => break,
            "(" | "[" | "{" => depth += 1,
            ")" | "]" => depth -= 1,
            "}" => {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    t[at..end].join(" ")
}

// The names a `pub use` at `at` exports: each leaf of its tree.
fn exported(t: &[String], at: usize) -> impl Iterator<Item = &String> {
    let end = t[at..]
        .iter()
        .position(|w| w == ";")
        .map_or(t.len(), |n| at + n);
    (at + 1..end).filter_map(move |i| {
        let leaf = t
            .get(i + 1)
            .is_none_or(|n| [";", ",", "}"].contains(&n.as_str()));
        (leaf && word(&t[i])).then(|| &t[i])
    })
}

const KEYS: [&str; 8] = [
    "fn", "struct", "enum", "trait", "type", "const", "static", "mod",
];

// Rust source `text` read; one the lexer cannot end is read as it stands.
pub fn rust(text: &str) -> Code {
    let t = tokens(&strip(text).unwrap_or_else(|| text.to_owned()));
    let mut code = Code::default();
    let at = |i: usize| t.get(i).map_or("", String::as_str);
    for (i, w) in t.iter().enumerate().filter(|(_, w)| word(w)) {
        code.words.insert(w.clone());
        let before = i.checked_sub(1).map_or("", at);
        let key = KEYS.contains(&w.as_str()) && before != "*";
        if key && word(at(i + 1)) && !KEYS.contains(&at(i + 1)) {
            let whole = ["struct", "enum", "trait", "type"].contains(&w.as_str());
            code.decls.insert(Decl {
                name: at(i + 1).to_owned(),
                seen: seen(&t, i),
                words: words_of(&t, i, whole),
            });
        }
        if w == "use" && seen(&t, i) != Seen::Module {
            code.decls.extend(exported(&t, i).map(|name| Decl {
                name: name.clone(),
                seen: seen(&t, i),
                words: EXPORT.to_owned(),
            }));
        }
        let borrowed = before == "mut" && i > 1 && at(i - 2) == "&";
        let bound = KEYS.contains(&before)
            || ["let", "mut", "ref"].contains(&before)
            || (before == "for" && at(i + 1) == "in")
            || (before == "|" && ["|", ","].contains(&at(i + 1)));
        let typed = at(i + 1) == ":" && at(i + 2) != ":" && before != ":";
        if (bound && !borrowed) || typed {
            code.own.insert(w.clone());
        } else if before != "." {
            code.uses.entry(w.clone()).or_default().plain += 1;
        } else if ["(", ":"].contains(&at(i + 1)) {
            code.uses.entry(w.clone()).or_default().method += 1;
        }
    }
    code
}

// A manifest read: each dependency a name its crate's code may use.
pub fn manifest(text: &str) -> Code {
    let mut code = Code::default();
    let mut table = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            table = line.contains("dependencies");
        } else if let Some((name, _)) = line.split_once('=').filter(|_| table) {
            code.decls.insert(Decl {
                name: name.trim().replace('-', "_"),
                seen: Seen::Crate,
                words: line.to_owned(),
            });
        }
    }
    code
}

#[cfg(test)]
mod tests;
