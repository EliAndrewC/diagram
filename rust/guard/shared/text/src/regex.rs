// Every `fancy_regex` pattern of the Rust tools is built here, its search given no step limit.
//
// `fancy_regex` runs a pattern with a word boundary (`\b`), a lookaround or a backreference in its own backtracking machine, which
// gives up a search with an `Err` past `backtrack_limit` steps. The default is a million, about one a character on an unanchored
// search, so an ordinary long file reaches it. A single `is_match` or `find` then quietly reads as "no match", `replace_all`
// panics, and a `find_iter` or `captures_iter` repeats the error without advancing, so a `.flatten()` over it retries forever.
//
// With no limit, a pattern must not be slow by its shape. A trigger word followed by an unbounded span to a target
// (`\bgit\b[^;&|]*\badd`) is tried from every trigger, and takes seconds on tens of kilobytes of that trigger repeated. Such a
// pattern starts at its segment's first trigger, `(?:\A|(?<=[;&|]))(?>[^;&|]*?\bgit\b)`, or runs on short text alone.
//
// Such a pattern is dear to BUILD too, and a hook call builds each one it reaches anew. The library splits it at the boundary or
// lookaround and compiles each piece left, down to a single `\s`, as an engine of its own with its own state table: 141 engines for one
// pattern on a command position (491 T86). A pattern with none of the three is one engine, so one that every command reaches is
// written without them where it can say the same: a closing `\b` or `(?![\w.-])` that nothing follows is `(?:\W|$)` or `(?:[^\w.-]|$)`.
//
// The machine's stack (`MAX_STACK`, a million entries, not configurable) still errs on a greedy span near a megabyte. So a scan
// ends on its first error: `.map_while(Result::ok)`, never `.flatten()`. The gate's check `documents/regex_scans.rs` holds the tree
// to both rules, that patterns are built here and that scans end so.

use std::borrow::Cow;
use std::sync::LazyLock;

use fancy_regex::{Captures, Error, Match, Regex, RegexBuilder, Replacer};

// A pattern built on its first use, and only for a text that could hold a match. A hook event is a process of its own and a pattern
// costs up to about 1.4 ms to build, so one that every command reached would be built at every Bash call. `could` is a necessary
// condition on the text searched, most often a literal that every match holds: a text it rules out could not have matched, and is
// answered "no match" with nothing built. Each method asks it of the same text it searches. `is_match` and `captures` read a
// search's error as no match, the two iterators pass it on, and `replace` and `replace_all` panic on it, as `Regex`'s do.
pub struct Lazy {
    could: fn(&str) -> bool,
    regex: LazyLock<Regex>,
}

impl Lazy {
    // The pattern `build` makes, built on the first search of a text `could` lets through.
    #[must_use]
    pub const fn new(could: fn(&str) -> bool, build: fn() -> Regex) -> Self {
        Self {
            could,
            regex: LazyLock::new(build),
        }
    }

    // The pattern, built on its first use, where `text` could hold a match; None, nothing built, where it cannot.
    #[must_use]
    pub fn on(&self, text: &str) -> Option<&Regex> {
        (self.could)(text).then(|| &*self.regex)
    }

    // Whether the pattern matches `text`.
    #[must_use]
    pub fn is_match(&self, text: &str) -> bool {
        self.on(text)
            .is_some_and(|r| r.is_match(text).unwrap_or(false))
    }

    // The first match's groups.
    #[must_use]
    pub fn captures<'t>(&self, text: &'t str) -> Option<Captures<'t>> {
        self.on(text).and_then(|r| r.captures(text).ok().flatten())
    }

    // Every match's groups, in order, as `Regex::captures_iter` gives them - a caller's scan ends on its first error
    // (`.map_while(Result::ok)`, the checks crate's `regex_scans`).
    pub fn captures_iter<'r, 't>(
        &'r self,
        text: &'t str,
    ) -> impl Iterator<Item = Result<Captures<'t>, Error>> + use<'r, 't> {
        self.on(text)
            .into_iter()
            .flat_map(move |r| r.captures_iter(text))
    }

    // Every match, in order, as `Regex::find_iter` gives them - a caller's scan ends on its first error.
    pub fn find_iter<'r, 't>(
        &'r self,
        text: &'t str,
    ) -> impl Iterator<Item = Result<Match<'t>, Error>> + use<'r, 't> {
        self.on(text)
            .into_iter()
            .flat_map(move |r| r.find_iter(text))
    }

    // `text` with every match replaced.
    pub fn replace_all<'t, R: Replacer>(&self, text: &'t str, rep: R) -> Cow<'t, str> {
        self.on(text)
            .map_or(Cow::Borrowed(text), |r| r.replace_all(text, rep))
    }

    // `text` with its first match replaced.
    pub fn replace<'t, R: Replacer>(&self, text: &'t str, rep: R) -> Cow<'t, str> {
        self.on(text)
            .map_or(Cow::Borrowed(text), |r| r.replace(text, rep))
    }
}

// The patterns `build` has built in this process, in order, the first [`COUNTED`] of them. A pattern is built once a process, so a test
// counts what a command builds in a process of its own (`shape/tests/builds.rs`).
pub static BUILT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

// PROCESS: NONE - how many patterns [`BUILT`] keeps: past what any one test builds (GUESS), so that a program which makes patterns at run
// time for days holds a list with an end. This file names no other of ours, since the plan's digests are hashed over it.
const COUNTED: usize = 4096;

// `pattern` compiled with no step limit. It answers as `Regex::new` does, for a pattern written in the source and for one made at
// run time alike.
//
// # Errors
//
// The pattern's own syntax error, as `Regex::new` gives it.
#[expect(
    clippy::result_large_err,
    reason = "`Regex::new`'s own signature, which every caller already handles"
)]
pub fn build(pattern: &str) -> Result<Regex, Error> {
    note(&BUILT, pattern);
    builder(pattern).build()
}

// `pattern` put at the end of `built`, where that holds fewer than [`COUNTED`].
fn note(built: &std::sync::Mutex<Vec<String>>, pattern: &str) {
    let mut built = built
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if built.len() < COUNTED {
        built.push(pattern.to_owned());
    }
}

// A builder for `pattern` with the step limit lifted, for a caller that sets another option before `build()`.
#[must_use]
pub fn builder(pattern: &str) -> RegexBuilder {
    let mut b = RegexBuilder::new(pattern);
    b.backtrack_limit(usize::MAX);
    b
}

// Whether `pattern` holds nothing the library splits it at - a lookaround, an atomic group, a word boundary - and so is built as one
// engine: what a test holds a pattern to that every hook call reaches (the header above).
#[must_use]
pub fn whole(pattern: &str) -> bool {
    !["(?=", "(?!", "(?<=", "(?<!", "(?>", r"\b", r"\B"]
        .iter()
        .any(|split| pattern.contains(split))
}

#[cfg(test)]
mod tests {
    use super::{build, note, whole, Lazy, COUNTED};

    // Would catch a program that makes patterns at run time keeping each one's text for as long as it runs.
    #[test]
    fn the_list_of_built_patterns_ends() {
        let built = std::sync::Mutex::new(vec![String::new(); COUNTED - 1]);
        note(&built, "last");
        note(&built, "past");
        let built = built.into_inner().unwrap();
        assert_eq!(
            (built.len(), built[COUNTED - 1].as_str()),
            (COUNTED, "last")
        );
    }

    #[test]
    fn a_pattern_with_a_boundary_or_a_lookaround_is_not_whole() {
        assert!(whole(r"(?:^|\W)make(?:\W|$)"));
        for split in [r"make\b", r"make(?=\s)", r"(?<!\w)make", r"(?>a+)b"] {
            assert!(!whole(split), "{split}");
        }
    }

    static DIGITS: Lazy = Lazy::new(
        |t| t.contains(|c: char| c.is_ascii_digit()),
        || build(r"(\d)(\d)?").unwrap(),
    );

    // A gated pattern answers as its `Regex` on a text its gate lets through, and "no match" on one it rules out, each method alike.
    #[test]
    fn a_lazy_pattern_answers_as_its_regex_and_no_match_where_its_gate_rules_out() {
        assert!(DIGITS.on("ab").is_none() && DIGITS.on("a1").is_some());
        assert!(DIGITS.is_match("a12") && !DIGITS.is_match("ab"));
        let first = DIGITS.captures("x12y3").unwrap();
        assert_eq!((&first[1], &first[2]), ("1", "2"));
        assert!(DIGITS.captures("xy").is_none());
        let all: Vec<String> = DIGITS
            .captures_iter("1a23")
            .map_while(Result::ok)
            .map(|c| c[0].to_owned())
            .collect();
        assert_eq!(all, ["1", "23"]);
        assert!(DIGITS.captures_iter("abc").next().is_none());
        let found: Vec<&str> = DIGITS
            .find_iter("1a23")
            .map_while(Result::ok)
            .map(|m| m.as_str())
            .collect();
        assert_eq!(found, ["1", "23"]);
        assert!(DIGITS.find_iter("abc").next().is_none());
        assert_eq!(DIGITS.replace_all("a1b23", "#"), "a#b#");
        assert_eq!(DIGITS.replace("a1b23", "#"), "a#b23");
        assert_eq!(DIGITS.replace_all("ab", "#"), "ab");
        assert_eq!(DIGITS.replace("ab", "#"), "ab");
        // one made at run time, not in a static's constant evaluation
        let x = Lazy::new(|t| t.contains('x'), || build("x+").unwrap());
        assert!(x.is_match("axxb") && !x.is_match("ab"));
    }

    // A word-boundary pattern's search past the default million steps answers, where one built with that limit errs.
    #[test]
    fn a_search_past_a_million_steps_answers() {
        let text = format!("{}the end", "plain words of a long text\n".repeat(50_000));
        let bounded = fancy_regex::RegexBuilder::new(r"\bend\b").build().unwrap();
        assert!(bounded.is_match(&text).is_err());
        // `build` goes through `builder`, so one search past the limit asks both
        assert_eq!(build(r"\bend\b").unwrap().is_match(&text).ok(), Some(true));
        assert!(build("(").is_err());
    }
}
