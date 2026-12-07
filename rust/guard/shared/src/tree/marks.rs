//! 467 T18 (462 T140, 451 T140): whether bash may split a word the walk holds, carried in the word itself. `bind` writes a
//! variable's value into the text before the quotes come off (`quoted::quotes_to_paths` keeps a plain quoted body without them), so
//! `"$f"` and `$f` reached `py_c`'s argv binding alike, and 451 T89's `may_split` kept HEAD's reading past both: a quoted `"$f"`,
//! one word in bash, was refused standing in the mirror (ux#2209, bx#54240, measured 2026-11-21). Now a read bash leaves BARE
//! carries a mark after its value where bash may split it - `SPLITS` for a blank, a value the walk cannot read, or a brace; the
//! glob itself, for a value cut at one, so `py_c` expands it where the shell stands (a bare `$f` over a glob whose matches hold no
//! blank is one word: bx#58694, T79's probe #2). A quoted read carries none, and a typed `_` is no blank. The marks are private-use
//! characters of plane 16 (no command a session types holds one, and `quoted`'s stand-ins are plane 15's); the walk drops them
//! wherever it reads a place (`substituted`) or shows a segment (`quoted::blanked`, `quoted::shown`).

use std::borrow::Cow;

use super::{expand, Env};

/// The mark of a bare read bash may split, wherever the shell stands.
pub(super) const SPLITS: char = '\u{10FFF0}';
/// The marks a glob travels between, each of its characters `GLOB_BASE` past itself.
const GLOB_OPEN: char = '\u{10FFF1}';
const GLOB_CLOSE: char = '\u{10FFF2}';
const GLOB_BASE: u32 = 0x10_0000;
/// The first character a glob's mark cannot carry: a glob holding one is marked `SPLITS`.
const GLOB_LIMIT: u32 = 0xFFF0;

/// How bash may split a value it expands bare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Split {
    /// Never: no blank, no glob.
    No,
    /// Perhaps, wherever the shell stands: a blank, a brace, or a value the walk cannot read.
    May,
    /// Where the glob, expanded where the shell stands, matches a name with a blank.
    Glob(String),
}

/// How bash may split this value, as written, where it expands bare: a blank splits it, and a brace is read as not known (a
/// loop's `{a,b}` is expanded before the loop, never here); a glob splits it where a match holds a blank.
pub(super) fn split_of(value: &str) -> Split {
    if value.contains(char::is_whitespace) || value.contains(['{', '}']) {
        Split::May
    } else if value.contains(['*', '?', '[']) {
        Split::Glob(value.to_owned())
    } else {
        Split::No
    }
}

/// The mark a bare read's value carries: none for `Split::No`.
pub(super) fn mark(split: &Split) -> String {
    match split {
        Split::No => String::new(),
        Split::Glob(g) if g.chars().all(|c| u32::from(c) < GLOB_LIMIT) => {
            let carried = g
                .chars()
                .filter_map(|c| char::from_u32(GLOB_BASE + u32::from(c)));
            std::iter::once(GLOB_OPEN)
                .chain(carried)
                .chain(std::iter::once(GLOB_CLOSE))
                .collect()
        }
        _ => SPLITS.to_string(),
    }
}

fn is_mark(c: char) -> bool {
    (GLOB_BASE..=u32::from(GLOB_CLOSE)).contains(&u32::from(c))
}

/// A word without its marks.
pub(super) fn unmarked(word: &str) -> Cow<'_, str> {
    if word.contains(is_mark) {
        Cow::Owned(word.chars().filter(|c| !is_mark(*c)).collect())
    } else {
        Cow::Borrowed(word)
    }
}

/// Each glob a word's marks carry.
fn globs(word: &str) -> Vec<String> {
    let (mut out, mut open) = (Vec::new(), None::<String>);
    for c in word.chars() {
        match (c, open.as_mut()) {
            (GLOB_OPEN, _) => open = Some(String::new()),
            (GLOB_CLOSE, Some(_)) => out.extend(open.take()),
            (c, Some(g)) => g.extend(char::from_u32(u32::from(c) - GLOB_BASE)),
            _ => {}
        }
    }
    out
}

/// 467 T18: whether bash may split a word of the command into more than one - a bare read marked `SPLITS`, or one whose glob,
/// expanded where the shell stands (`eff`), may match a name with a blank (`no_blank_match`).
pub(super) fn may_split(word: &str, env: &Env, home: &str, eff: Option<&str>) -> bool {
    word.contains(SPLITS)
        || globs(word)
            .iter()
            .any(|g| !no_blank_match(g, env, home, eff))
}

/// Whether no name the glob matches where the shell stands holds a blank. Only its last part may hold a glob character, its
/// directory read where the shell stands (unknown: false); a directory that cannot be listed matches nothing, and bash keeps the
/// glob as written, no blank in it. A `*` or `?` here matches a leading `.` too, which bash's does not: more names, never fewer.
fn no_blank_match(glob: &str, env: &Env, home: &str, eff: Option<&str>) -> bool {
    let Some(glob) = expand(glob, env, home) else {
        return false;
    };
    if glob.contains(char::is_whitespace) {
        return false;
    }
    let (dir, last) = glob
        .rsplit_once('/')
        .map_or((".", glob.as_str()), |(d, l)| {
            (if d.is_empty() { "/" } else { d }, l)
        });
    if dir.contains(['*', '?', '[']) {
        return false;
    }
    let dir = match (dir.starts_with('/'), eff) {
        (true, _) => dir.to_owned(),
        (false, Some(e)) => format!("{e}/{dir}"),
        (false, None) => return false,
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return true;
    };
    let pattern = tokens(last);
    !entries.map_while(Result::ok).any(|e| {
        let name: Vec<char> = e.file_name().to_string_lossy().chars().collect();
        name.iter().any(|c| c.is_whitespace()) && matches(&pattern, &name)
    })
}

/// One piece of a glob: each but `Star` matches one character.
#[derive(PartialEq)]
enum Tok {
    Star,
    Any,
    Lit(char),
    /// A bracket's ranges, and whether it is negated (`[!...]`, `[^...]`).
    Class(Vec<(char, char)>, bool),
}

fn tokens(glob: &str) -> Vec<Tok> {
    let c: Vec<char> = glob.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while let Some(&ch) = c.get(i) {
        match ch {
            '*' if out.last() == Some(&Tok::Star) => {}
            '*' => out.push(Tok::Star),
            '?' => out.push(Tok::Any),
            '[' => {
                let negated = matches!(c.get(i + 1), Some('!' | '^'));
                let start = i + 1 + usize::from(negated);
                // a `]` first in the bracket is one of its characters
                match (start + 1..c.len()).find(|&j| c[j] == ']') {
                    Some(close) => {
                        out.push(Tok::Class(ranges(&c[start..close]), negated));
                        i = close;
                    }
                    None => out.push(Tok::Lit('[')),
                }
            }
            x => out.push(Tok::Lit(x)),
        }
        i += 1;
    }
    out
}

/// A bracket's characters as ranges, `a-c` one range.
fn ranges(inside: &[char]) -> Vec<(char, char)> {
    let (mut out, mut k) = (Vec::new(), 0);
    while k < inside.len() {
        if k + 2 < inside.len() && inside[k + 1] == '-' {
            out.push((inside[k], inside[k + 2]));
            k += 3;
        } else {
            out.push((inside[k], inside[k]));
            k += 1;
        }
    }
    out
}

fn one(t: &Tok, c: char) -> bool {
    match t {
        Tok::Star => false,
        Tok::Any => true,
        Tok::Lit(x) => *x == c,
        Tok::Class(ranges, negated) => {
            ranges.iter().any(|(a, b)| (*a..=*b).contains(&c)) != *negated
        }
    }
}

/// Whether `name` matches the glob `glob` as bash matches a file name (477 T139: the plan guard's globbed operands).
#[must_use]
pub fn glob_is(glob: &str, name: &str) -> bool {
    matches(&tokens(glob), &name.chars().collect::<Vec<_>>())
}

/// Whether a name matches the glob: the last `*` taken back a character at a time, every other piece matching one character.
fn matches(pattern: &[Tok], name: &[char]) -> bool {
    let (mut p, mut s, mut star) = (0, 0, None::<(usize, usize)>);
    while s < name.len() {
        if p < pattern.len() && one(&pattern[p], name[s]) {
            (p, s) = (p + 1, s + 1);
        } else if pattern.get(p) == Some(&Tok::Star) {
            star = Some((p, s));
            p += 1;
        } else if let Some((sp, ss)) = star {
            star = Some((sp, ss + 1));
            (p, s) = (sp + 1, ss + 1);
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|t| *t == Tok::Star)
}

#[cfg(test)]
mod tests {
    use super::{glob_is, globs, mark, matches, split_of, tokens, unmarked, Split, SPLITS};

    #[test]
    fn a_glob_matches_as_bash_matches_it() {
        assert!(glob_is("plan*.md", "plan-done.md") && !glob_is("*.rs", "plan.md"));
        let m = |g: &str, n: &str| matches(&tokens(g), &n.chars().collect::<Vec<_>>());
        for (g, n) in [
            ("0005*", "0005-x.html"),
            ("*.html", "a.html"),
            ("*", ""),
            ("a*b*c", "aXbYbZc"),
            ("0053-?.htm[l]", "0053-a.html"),
            ("[!a]x", "bx"),
            ("[^a]x", "bx"),
            ("[]]", "]"),
            ("[a-c]", "b"),
            ("[", "["),
            ("a[b", "a[b"),
        ] {
            assert!(m(g, n), "{g} {n}");
        }
        for (g, n) in [
            ("0005*", "0053"),
            ("*.html", "a.htm"),
            ("?", ""),
            ("[!a]x", "ax"),
            ("[a-c]", "d"),
            ("a", "ab"),
        ] {
            assert!(!m(g, n), "{g} {n}");
        }
    }

    #[test]
    fn a_mark_carries_its_glob_and_comes_off() {
        assert_eq!(split_of("a b"), Split::May);
        assert_eq!(split_of("{a,b}"), Split::May);
        assert_eq!(split_of("sweet_potato"), Split::No);
        assert_eq!(split_of("0005*"), Split::Glob("0005*".to_owned()));
        let word = format!("/tmp/q/0005$__unread__{}.txt", mark(&split_of("0005*")));
        assert_eq!(globs(&word), ["0005*"]);
        assert_eq!(unmarked(&word), "/tmp/q/0005$__unread__.txt");
        assert_eq!(mark(&Split::No), "");
        assert_eq!(
            mark(&Split::Glob("\u{FFFF}*".to_owned())),
            SPLITS.to_string()
        );
        assert_eq!(globs("a\u{10FFF2}b"), Vec::<String>::new()); // a close with nothing open
    }

    /// 467 T18 `GUARD_EDIT_OK`: the glob's blanks read where the shell stands, each way it cannot be read a split.
    #[test]
    fn a_glob_splits_where_a_match_holds_a_blank_or_nothing_is_known() {
        let d = crate::tempdir::TempDir::new("guard-t18-marks");
        let at = d.path().to_string_lossy().into_owned();
        std::fs::write(d.path().join("a b.txt"), "").unwrap();
        std::fs::write(d.path().join("c.txt"), "").unwrap();
        let mut env = super::Env::new();
        env.insert("D".to_owned(), at.clone());
        env.insert("S".to_owned(), "x y".to_owned());
        let none = |g: &str, eff: Option<&str>| super::no_blank_match(g, &env, "/h", eff);
        assert!(none("c*", Some(&at)));
        assert!(!none("a*", Some(&at)));
        assert!(none(&format!("{at}/c*"), None)); // absolute: where the shell stands is not asked
        assert!(none("$D/c*", None));
        assert!(!none("$UNKNOWN_T18/c*", Some(&at))); // a name the walk does not know
        assert!(!none("$S*", Some(&at))); // a blank its expansion brings
        assert!(!none("*/c.txt", Some(&at))); // a glob in its directory
        assert!(!none("c*", None)); // relative, where the shell stands unknown
        assert!(none("/nonexistent-t18/*", None)); // a directory that cannot be listed matches nothing
                                                   // the root's own names are listed, not where the shell stands (whatever they hold)
        let root = none("/c*", None);
        assert_eq!(root, none("/c*", Some(&at)));
    }
}
