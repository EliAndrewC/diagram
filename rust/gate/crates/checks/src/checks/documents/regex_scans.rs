// Every `fancy_regex` pattern of the Rust tools is built with no step limit, and every scan ends on its first error.
//
// `fancy_regex` gives up a backtracking search past its step limit, a million by default. Its iterators then return an `Err` and repeat it
// without advancing, so a `.flatten()` over a `find_iter` retries forever at 100% CPU, and a single search past the limit quietly reads as
// no match. An ordinary long file is enough to reach the limit. So every pattern is built through `karo_text::regex`, which lifts it, and
// every scan ends with `.map_while(Result::ok)`; this check refuses a new site of either kind, its message the compliant call.

use std::path::Path;

use super::{files_under, read, rel};

// The files the rules do not read, each with its reason.
const EXEMPT: &[(&str, &str)] = &[
    (
        "rust/guard/shared/text/src/regex.rs",
        "the shared constructor itself, and its test of the bounded default",
    ),
    (
        "rust/guard/shared/held_git/src/extended.rs",
        "a crate that names none of ours, so it lifts the limit itself, at its one constructor",
    ),
    (
        "rust/gate/crates/checks/src/checks/documents/regex_scans.rs",
        "this check, whose self-test seeds each refused form",
    ),
];

// What a scan's iterator may be followed by: the adapter that ends on the first error (spelled in full where a crate's own `Result`
// shadows the standard one), or one item taken.
const SCAN_ENDS: [&str; 3] = [
    ".map_while(Result::ok)",
    ".map_while(std::result::Result::ok)",
    ".next()",
];

// What a regex split's iterator may not be followed by: the adapters that skip an error and ask again.
const SKIPS: [&str; 4] = [
    ".flatten()",
    ".filter_map(Result::ok)",
    ".filter_map(std::result::Result::ok)",
    ".filter_map(|r| r.ok())",
];

const BUILD_FIX: &str = "keeps fancy_regex's 1,000,000-step limit, past which a search errs (a scan spins, a single search reads as no match) - build it with `karo_text::regex::build(pattern)`, or `regex::builder(pattern)` to set another option first";
const SCAN_FIX: &str = "an error at the regex engine's limit repeats without advancing, so the scan can spin forever - end it on its first error with `.map_while(Result::ok)` (`.map_while(std::result::Result::ok)` where the crate's own `Result` shadows the standard one)";

// The index of the `)` that closes the `(` at `open`, string and character literals skipped; None where it never closes.
fn closing(src: &[u8], open: usize) -> Option<usize> {
    let (mut depth, mut i) = (0usize, open);
    while i < src.len() {
        match src[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'"' => {
                i += 1;
                while i < src.len() && src[i] != b'"' {
                    i += if src[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'\'' if src.get(i + 2) == Some(&b'\'') => i += 2,
            _ => {}
        }
        i += 1;
    }
    None
}

// Whether `next`, what follows a scan, is a loop's body that first hands its item's error on, `let m = m.map_err(..)?;`: that ends the
// scan, and says why.
fn handed_on(next: &str) -> bool {
    let first = next.strip_prefix('{').and_then(|b| b.split_once(';'));
    let set = first.and_then(|(said, _)| said.trim_start().strip_prefix("let ")?.split_once(" = "));
    set.is_some_and(|(name, of)| {
        let rest = of.strip_prefix(name);
        of.ends_with('?') && rest.is_some_and(|r| r.starts_with(['.', '?']))
    })
}

fn line_of(src: &str, at: usize) -> usize {
    src[..at].matches('\n').count() + 1
}

// Each refused construction or scan in one source file, named by `name` and its line, with its fix.
fn of_source(name: &str, src: &str) -> Vec<String> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (at, _) in src.match_indices("::new(") {
        let head = &src[..at];
        let built = ["Regex", "RegexBuilder"].into_iter().find(|t| {
            head.ends_with(t)
                && !head[..head.len() - t.len()]
                    .ends_with(|c: char| c.is_alphanumeric() || c == '_')
        });
        if let Some(t) = built {
            let line = line_of(src, at);
            out.push((line, format!("{name}:{line}: `{t}::new` {BUILD_FIX}")));
        }
    }
    let bytes = src.as_bytes();
    for call in [".find_iter(", ".captures_iter(", ".split(", ".splitn("] {
        for (at, _) in src.match_indices(call) {
            let Some(end) = closing(bytes, at + call.len() - 1) else {
                continue;
            };
            let next = src[end + 1..].trim_start();
            let scan = call.ends_with("iter(");
            let refused = if scan {
                !SCAN_ENDS.iter().any(|ok| next.starts_with(ok)) && !handed_on(next)
            } else {
                SKIPS.iter().any(|skip| next.starts_with(skip))
            };
            if refused {
                let shown: String = next.chars().take_while(|c| *c != '\n').take(40).collect();
                let line = line_of(src, at);
                let what = &call[1..call.len() - 1];
                out.push((
                    line,
                    format!("{name}:{line}: `{what}(..)` followed by `{shown}`: {SCAN_FIX}"),
                ));
            }
        }
    }
    out.sort_by_key(|(line, _)| *line);
    out.into_iter().map(|(_, problem)| problem).collect()
}

// Every refused site under `rust/` of the tree at `top`.
pub(in crate::checks) fn scan(top: &Path) -> Vec<String> {
    files_under(&top.join("rust"), ".rs")
        .iter()
        .map(|p| (rel(p, top), p))
        .filter(|(name, _)| !EXEMPT.iter().any(|(e, _)| e == name))
        .flat_map(|(name, p)| of_source(&name, &read(p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_refused_form_is_caught_with_its_fix() {
        let seeded = concat!(
        "static A: LazyLock<Regex> = LazyLock::new(|| Regex::new(r\"\\bx\").unwrap());\n",
        "let b = fancy_regex::RegexBuilder::new(p).build();\n",
        "let c = MyRegex::new(p); let d = LazyLock::new(f);\n",
        "for m in A.find_iter(&format!(\"(\")).flatten() {}\n",
        "let n = A.captures_iter(t)\n    .filter_map(Result::ok).count();\n",
        "let k = A.find_iter(t).count();\n",
        "for w in A.split(t).flatten() {}\n",
        "let fine = A.find_iter(t).map_while(Result::ok).count() + A.captures_iter(t).next().is_some() as usize;\n",
        "let full = A.find_iter(t).map_while(std::result::Result::ok);\n",
        "let words = text.split(' ').filter(|w| !w.is_empty()); let q = A.split(t).map_while(Result::ok);\n",
        "for m in A.find_iter(t) {\n    let m = m.map_err(|e| e.to_string())?;\n}\n",
        "for m in A.find_iter(t) {\n    let n = go()?;\n    let Ok(m) = m else { continue };\n}\n",
        "let c = ')'; let open = A.find_iter(t",
    );
        let got = of_source("x.rs", seeded);
        assert_eq!(got.len(), 7, "{got:#?}");
        assert!(got[0].starts_with("x.rs:1: `Regex::new` keeps fancy_regex's 1,000,000-step limit"));
        assert!(got[0].ends_with("or `regex::builder(pattern)` to set another option first"));
        assert!(got[1].starts_with("x.rs:2: `RegexBuilder::new` keeps"));
        assert!(got[2].starts_with("x.rs:4: `find_iter(..)` followed by `.flatten() {}`: an error"));
        assert!(got[2].ends_with("`.map_while(std::result::Result::ok)` where the crate's own `Result` shadows the standard one)"));
        assert!(got[3].starts_with(
            "x.rs:5: `captures_iter(..)` followed by `.filter_map(Result::ok).count();`"
        ));
        assert!(got[4].starts_with("x.rs:7: `find_iter(..)` followed by `.count();`"));
        assert!(got[5].starts_with("x.rs:8: `split(..)` followed by `.flatten() {}`"));
        // a loop that hands its error on ends there; one that goes on past it does not
        assert!(got[6].starts_with("x.rs:15: `find_iter(..)` followed by `{`"));
        assert_eq!(closing(b"(\"a\\\"b\"", 0), None);
    }
}
