//! ONE KIND OF TEST (477 T574; the GM 2026-12-15, asking whether a second kind of test should exist): the checks run no doctest, and
//! a crate whose doc comment opens a block rustdoc would run is red, named at its line, with the unit-test route.
//!
//! WHY: the workspace's 34 doc-comment fences were 17 `text` pairs, which rustdoc never runs, yet two crates read as holding a doctest
//! - `claims` by a test's fixture string, the guard by an inline run of backticks - and their test run asked a `cargo test --doc` of 0
//! tests every time (measured 2026-12-15 in tree b2, `cargo test --doc --quiet` under the tree's target: `claims` 5.7 s cold, 0.38 s
//! warm; the guard 3.3 s, 0.58 s). A test is a `#[test]` in the crate's tests, so coverage, the kept results and the name filters
//! (`only.rs`) all see it.
//!
//! A FENCE, NOT AN INDENTED LINE: a doc line (`///` or `//!`, never `////`) opening ```` ``` ```` or `~~~` at most four spaces past its
//! marker; inside it, a line of the same character no shorter and with nothing after closes it, as Markdown reads one. A backtick run
//! whose rest holds a backtick is inline code, no fence (```` ```x``` ````). An indented block (four spaces in) is no fence: indented
//! prose continued a line as often as it was code (`guard`'s `suite_tools/messages.rs`), and with no doc pass rustdoc runs none of it.
//! A block is runnable unless its info string opens with `text` - the GM's rule, so `sh` or `json` is opened ```` ```text ```` too.

use std::path::Path;

use super::Ran;

/// The first runnable doc block of a crate's library: `<file>:<line>` and its opening fence as written, the file `root`-relative.
/// A crate with no `src/lib.rs` has none (rustdoc reads a library's doc comments alone).
pub(super) fn found(manifest: &Path, root: &Path) -> Option<(String, String)> {
    let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
    if !src.join("lib.rs").is_file() {
        return None;
    }
    let mut files = Vec::new();
    super::rust_sources(&src, &mut files);
    files.sort();
    files.iter().find_map(|f| {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        opened(&text).map(|(line, fence)| {
            let shown = f.strip_prefix(root).unwrap_or(f).display();
            (format!("{shown}:{line}"), fence)
        })
    })
}

/// The test run's refusal of a crate holding a runnable doc block (`found`), or `None`.
pub(super) fn refused(manifest: &Path, root: &Path) -> Option<Ran> {
    found(manifest, root).map(|(at, fence)| Ran {
        code: 1,
        stdout: String::new(),
        stderr: format!(
            "rust-checks: {at} opens a {fence} block in a doc comment, a doctest the checks never run (477 T574: tests are one kind) - \
             move its code to a #[test] in the crate's tests, or open the block ```text where it is not code\n"
        ),
    })
}

/// Does this text hold a runnable doc block (`unit_tests_only`'s reading)?
pub(super) fn holds(text: &str) -> bool {
    opened(text).is_some()
}

/// The first runnable doc block of one file: its 1-based line and its opening fence as written.
fn opened(text: &str) -> Option<(usize, String)> {
    // the open fence: its character and length
    let mut open: Option<(char, usize)> = None;
    for (i, line) in text.lines().enumerate() {
        let Some(rest) = doc_text(line) else {
            open = None;
            continue;
        };
        let Some((ch, len, info)) = fence(rest) else {
            continue;
        };
        match open {
            Some((c, n)) if c == ch && len >= n && info.is_empty() => open = None,
            Some(_) => {}
            None => {
                if info.split([' ', ',']).next() != Some("text") {
                    return Some((i + 1, rest.trim().to_owned()));
                }
                open = Some((ch, len));
            }
        }
    }
    None
}

/// A doc comment line's text past its marker, `///` (never `////`) or `//!`.
fn doc_text(line: &str) -> Option<&str> {
    let line = line.trim_start();
    line.strip_prefix("//!")
        .or_else(|| line.strip_prefix("///").filter(|r| !r.starts_with('/')))
}

/// A fence: its character, its length and its info string, where the text opens one at most four spaces in.
fn fence(rest: &str) -> Option<(char, usize, &str)> {
    let body = rest.trim_start_matches(' ');
    if rest.len() - body.len() > 4 {
        return None;
    }
    let ch = body.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = body.len() - body.trim_start_matches(ch).len();
    let info = body[len..].trim();
    (len >= 3 && !(ch == '`' && info.contains('`'))).then_some((ch, len, info))
}
