// No shipped code is left out of the coverage build by a `cfg` that names `coverage`. `#[cfg(not(coverage))]` on code that is no test
// takes its lines out of the build `rust cover` counts, so the crate reads 100% with those lines run by nothing.
//
// PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out
// What is refused: a `#[cfg(...)]` or `#![cfg(...)]` naming `coverage` whose item stands in the build that ships (no `test`, no
// `coverage`) and not in the coverage build (both). The predicate is worked out for every value of its other words, so its spelling
// does not matter: `all(unix, not(coverage))` is refused and `any(test, not(coverage))` is not. A test is left out freely, by
// `#[test]` or a `cfg(test)` beside the attribute, or by `test` in the predicate; a test's helper says `all(test, not(coverage))`,
// which shipped code cannot carry.
//
// Not read here: `cfg!(coverage)` in an expression, whose lines are compiled and so counted either way; `#[coverage(off)]`, which the
// stable compiler refuses; a `cfg` that a `cfg_attr` brings, a form no file here has; `cfg(not(test))`, which names no `coverage`.
//
// A step of `make static`. Strings and comments are blanked first, so a mention is no use. A run is recorded under `USAGE_LOG_TOOL`.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_rustc_base::blanked;

use super::{git_text, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-coverage-marks";

fn pattern(text: &str) -> Regex {
    l7r_base::regex::build(text).unwrap()
}

// The attributes of one item together, or a file's or block's own (`#![...]`), their brackets nested two deep at most.
static ATTRIBUTES: LazyLock<Regex> = LazyLock::new(|| {
    let body = r"\[(?:[^\[\]]|\[(?:[^\[\]]|\[[^\[\]]*\])*\])*\]\s*";
    pattern(&format!(r"(?:#\s*{body})+|(?:#\s*!\s*{body})+"))
});
// One attribute that decides whether its item is built: a `cfg`, its predicate the first group, or a test's own mark (`#[test]`,
// `#[tokio::test(...)]`).
static ATTRIBUTE: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"\[\s*(?:cfg\s*\(([^\[\]]*)\)|(?:\w+\s*::\s*)*test\b[^\[\]]*)\s*\]"));
static WORD: LazyLock<Regex> = LazyLock::new(|| pattern(r"\w+|[(),]"));
static COVERAGE: LazyLock<Regex> = LazyLock::new(|| pattern(r"\bcoverage\b"));

// What decides whether an item is built.
enum Predicate {
    All(Vec<Predicate>),
    Any(Vec<Predicate>),
    Not(Vec<Predicate>),
    // `test` or `coverage`: both set in the coverage build, neither in the one that ships
    Counted,
    // any other word, by its number: two are never taken for the same one
    Other(usize),
}

impl Predicate {
    // Does it hold in the coverage build (`counted`) or the one that ships, the other words set by the bits of `others`?
    fn holds(&self, counted: bool, others: u64) -> bool {
        match self {
            Self::All(of) => of.iter().all(|p| p.holds(counted, others)),
            Self::Any(of) => of.iter().any(|p| p.holds(counted, others)),
            Self::Not(of) => !of.iter().all(|p| p.holds(counted, others)),
            Self::Counted => counted,
            Self::Other(at) => (others >> at) & 1 == 1,
        }
    }
}

// The predicates of a list, up to its closing parenthesis or the end of `words`; `others` counts the words that are neither `test` nor
// `coverage`. What follows such a word (`= "x"`, its string blanked, or a list of its own) says nothing of the coverage build.
fn list<'t>(words: &mut impl Iterator<Item = &'t str>, others: &mut usize) -> Vec<Predicate> {
    let mut out = Vec::new();
    while let Some(word) = words.next() {
        match word {
            ")" => break,
            "," => {}
            // a list no `all`, `any` or `not` opened: read past
            "(" => drop(list(words, others)),
            "test" | "coverage" => out.push(Predicate::Counted),
            "all" | "any" | "not" => {
                words.next();
                let of = list(words, others);
                out.push(match word {
                    "all" => Predicate::All(of),
                    "any" => Predicate::Any(of),
                    _ => Predicate::Not(of),
                });
            }
            _ => {
                out.push(Predicate::Other(*others));
                *others += 1;
            }
        }
    }
    out
}

// Do these attributes keep their item in the build that ships and out of the coverage build?
fn marked_out(attributes: &str) -> bool {
    let mut others = 0;
    let mut all = Vec::new();
    for found in ATTRIBUTE.captures_iter(attributes).map_while(Result::ok) {
        match found.get(1) {
            Some(cfg) => {
                let mut words = WORD
                    .find_iter(cfg.as_str())
                    .map_while(Result::ok)
                    .map(|w| w.as_str());
                all.extend(list(&mut words, &mut others));
            }
            None => all.push(Predicate::Counted),
        }
    }
    let item = Predicate::All(all);
    (0..1_u64 << others).any(|set| item.holds(false, set) && !item.holds(true, set))
}

// The 1-based lines of a Rust source on which a `cfg` naming `coverage` leaves shipped code out of the coverage build, with their text.
pub(super) fn scan(text: &str) -> Vec<(usize, String)> {
    let code = blanked(text);
    let mut out = Vec::new();
    for item in ATTRIBUTES.find_iter(&code).map_while(Result::ok) {
        let naming = ATTRIBUTE
            .captures_iter(item.as_str())
            .map_while(Result::ok)
            .filter_map(|c| c.get(1))
            .find_map(|cfg| {
                COVERAGE
                    .find_from_pos(item.as_str(), cfg.start())
                    .ok()?
                    .filter(|word| word.end() <= cfg.end())
            });
        if let Some(word) = naming.filter(|_| marked_out(item.as_str())) {
            let before = &code[..item.start() + word.start()];
            let at = before.matches('\n').count();
            let line = text.lines().nth(at).unwrap_or_default();
            out.push((at + 1, line.trim().to_owned()));
        }
    }
    out
}

// `l7r-gate check coverage-marks [--root ROOT]`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let root = args
        .iter()
        .position(|a| a == "--root")
        .and_then(|at| args.get(at + 1))
        .map_or(root, |r| Path::new(r));
    let listed = git_text(root, &["ls-files", "--", "*.rs"]);
    let mut err = String::new();
    for file in listed.lines() {
        // a file a change deleted is still listed, and holds nothing
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        if text.contains("coverage") {
            for (at, line) in scan(&text) {
                let _ = writeln!(err, "coverage-marks: {file}:{at}: {line}");
            }
        }
    }
    if err.is_empty() {
        return Outcome::out(
            "coverage-marks: no shipped Rust code is left out of the coverage build\n".to_owned(),
        );
    }
    let _ = writeln!(
        err,
        "coverage-marks: {} place(s) keep shipped code out of the coverage build, so its lines are run by no test and not counted \
         (COVERAGE_FLOOR_FULL.nothing_marked_out) - take the attribute off and test the lines, or delete them unreached; a test's own \
         helper says `#[cfg(all(test, not(coverage)))]`",
        err.lines().count()
    );
    Outcome::refuse(err)
}

#[cfg(test)]
mod tests;
