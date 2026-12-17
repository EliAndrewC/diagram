// CLIPPY'S FUNCTION-LENGTH BAR, ASKED IN A BUILDER'S TREE WITH NO COMPILE (477 T677): `l7r-gate rust fn-length --base <rev>`, a
// step of `make builder-checks` on a `code` delta. Every workspace denies clippy's `too_many_lines` (its default bar, 100 lines, no
// `clippy.toml` raising it), but a builder's first tier runs no lint (464 T153), and `make lint-fix` has no machine fix for it: over
// the lane's first attempts of 2026-12-14..17 it was left after the lint-fix in 10 of 30 lint reds (lane-484 485 490 531 534 539 542
// 559 560 562), 101 to 157 lines, the only lint left in 6, each a fix-up builder's split
// (`docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md`). This asks it before the hand-in, where the split
// is the builder's own.
//
// What it counts is clippy's count (`clippy_lints/src/functions/too_many_lines.rs`), its text rule ported line for line: the body
// between its braces, a line counted where any code stands outside a `//` or `/* */` comment, so a blank or comment-only line is
// not. Which functions, and where their bodies stand, is read from the file with its strings, chars and comments blanked
// (`kept::blanked`): `fn <name>` with a `{` body, nested functions each their own and inside their outer one's count, a closure
// never (clippy leaves it to its outer function). Judged: each function holding a line the delta since the merge base changed, or
// every one of a file new to git (`kept::changed_lines`), read from the held tree's own start where the pool records one
// (`comments::own_start`, 485 T69). Left alone: a function under `#[allow(clippy::too_many_lines` or `#[expect(...` in its
// attributes (alone or in a list, over lines), a file whose inner attribute (`#![allow(` or `#![expect(`) names it, and a file of
// no crate (`in_crate`: `rust/parked/`, which nothing compiles). Label: the algorithmically easier route, a text scan, not the
// compiler's: what it can miss is an allow on an enclosing `impl` or `mod` (judged, so it errs toward refusing), and a function
// written inside a `macro_rules!` with a literal name (counted, where clippy skips an expansion). `--all` judges every function of
// every tracked `.rs` file under `rust/`: on develop of 2026-12-16 it found none past the bar, the workspace's lint green.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::kept::{blanked, changed_lines};

// The verb.
pub(super) const STEP: &str = "fn-length";

// Clippy's `too_many_lines_threshold` default: a function is refused past it, at 101 counted lines.
// PROCESS: NONE (clippy's own default, which no `clippy.toml` raises)
pub(super) const BAR: usize = 100;

// Does `joined` (whitespace taken out) hold an attribute opening `open` (`#[` or `#![`) that allows or expects the lint, alone or in a
// list: `#[expect(clippy::similar_names, clippy::too_many_lines, reason = ...)]`?
fn allows(joined: &str, open: &str) -> bool {
    joined.split(open).skip(1).any(|p| {
        let attr = p.find(")]").map_or(p, |end| &p[..end]);
        (attr.starts_with("allow(") || attr.starts_with("expect("))
            && attr.contains("clippy::too_many_lines")
    })
}

// One function past the bar: its file, its `fn` line (from 1), its name and its counted lines.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Long {
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) name: String,
    pub(super) lines: usize,
}

// Clippy's count of a body's text (its braces taken off): each line with code outside a comment, a block comment carried across
// lines.
pub(super) fn counted(body: &str) -> usize {
    let mut count = 0;
    let mut in_comment = false;
    for raw in body.lines() {
        let mut line = raw;
        let mut code = false;
        loop {
            line = line.trim_start();
            if line.is_empty() {
                break;
            }
            if in_comment {
                if let Some(i) = line.find("*/") {
                    line = &line[i + 2..];
                    in_comment = false;
                    continue;
                }
            } else {
                let multi = line.find("/*").unwrap_or(line.len());
                let single = line.find("//").unwrap_or(line.len());
                code |= multi > 0 && single > 0;
                if multi < single {
                    line = &line[multi + 2..];
                    in_comment = true;
                    continue;
                }
            }
            break;
        }
        count += usize::from(code);
    }
    count
}

fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The name after `fn` from `at`, where one follows (a function pointer type, `fn(u8)`, has none), and where it ends.
fn name_at(code: &[char], at: usize) -> Option<(String, usize)> {
    let start = at + code[at..].iter().take_while(|c| c.is_whitespace()).count();
    let len = code[start..].iter().take_while(|&&c| ident(c)).count();
    (len > 0 && start > at).then(|| (code[start..start + len].iter().collect(), start + len))
}

// A body from the signature at `at` on: its `{` and its matching `}`, none for a declaration (`;` first) or a body never closed.
fn body(code: &[char], at: usize) -> Option<(usize, usize)> {
    let mut nest = 0i64;
    let open = (at..code.len()).find(|&i| {
        match code[i] {
            '(' | '[' => nest += 1,
            ')' | ']' => nest -= 1,
            _ => {}
        }
        nest == 0 && matches!(code[i], ';' | '{')
    })?;
    let mut depth = 0i64;
    (code[open] == '{')
        .then(|| {
            (open..code.len()).find(|&i| {
                depth += i64::from(code[i] == '{') - i64::from(code[i] == '}');
                depth == 0
            })
        })
        .flatten()
        .map(|close| (open, close))
}

// Is the function whose `fn` stands on line `at` (from 0) under an allowance: its attribute lines directly above it (`code`, its
// strings and comments blanked), an attribute spread over lines read whole, a comment line passed over, up to a blank line of the
// file (`raw`) or the end of the item before (`}`, `;` or `{`)?
fn allowed(raw: &[&str], code: &[&str], at: usize) -> bool {
    let mut above: Vec<&str> = (0..at)
        .rev()
        .take_while(|&i| !raw[i].trim().is_empty())
        .map(|i| code[i].trim())
        .filter(|t| !t.is_empty())
        .take_while(|t| !t.ends_with(['}', ';', '{']))
        .collect();
    above.reverse();
    let joined: String = above.concat().split_whitespace().collect();
    allows(&joined, "#[")
}

// Each function of `text` past the bar whose lines (from 0) `judged` lets through, in the file's order.
pub(super) fn long_fns(path: &str, text: &str, judged: &dyn Fn(usize, usize) -> bool) -> Vec<Long> {
    let raw: Vec<char> = text.chars().collect();
    let code_text = blanked(text);
    let code: Vec<char> = code_text.chars().collect();
    let (raw_lines, lines): (Vec<&str>, Vec<&str>) =
        (text.lines().collect(), code_text.lines().collect());
    let whole = allows(&code_text.split_whitespace().collect::<String>(), "#![");
    let line_of = |i: usize| code[..i].iter().filter(|c| **c == '\n').count();
    let mut out = Vec::new();
    for at in 0..code.len().saturating_sub(1) {
        let word = code[at] == 'f' && code[at + 1] == 'n';
        if whole || !word || (at > 0 && ident(code[at - 1])) {
            continue;
        }
        let Some((name, after)) = name_at(&code, at + 2) else {
            continue;
        };
        let Some((open, close)) = body(&code, after) else {
            continue;
        };
        let (first, last) = (line_of(at), line_of(close));
        let n = counted(&raw[open + 1..close].iter().collect::<String>());
        if n > BAR && judged(first, last) && !allowed(&raw_lines, &lines, first) {
            out.push(Long {
                path: path.to_owned(),
                line: first + 1,
                name,
                lines: n,
            });
        }
    }
    out
}

// Is `path` a crate's, one clippy lints: the nearest directory above it holding a `Cargo.toml` declares a `[package]`? A file under
// a workspace's manifest alone (`rust/parked/`, which nothing compiles) or under none is no crate's.
fn in_crate(root: &Path, path: &str) -> bool {
    Path::new(path)
        .ancestors()
        .skip(1)
        .map(|dir| root.join(dir).join("Cargo.toml"))
        .find(|manifest| manifest.is_file())
        .and_then(|manifest| std::fs::read_to_string(manifest).ok())
        .is_some_and(|text| text.lines().any(|l| l.trim() == "[package]"))
}

// The functions past the bar the tree's change judges: its changed `.rs` files' functions holding a changed line, every one of a
// file new to git; with `all`, every tracked `.rs` file under `rust/`. Also how many files were read.
pub(super) fn found(root: &Path, base: &str, all: bool) -> (Vec<Long>, usize) {
    let files: Vec<(String, BTreeSet<usize>)> = if all {
        super::kept::git_z(root, &["ls-files", "-z", "--", "rust/*.rs"])
            .into_iter()
            .map(|p| (p, BTreeSet::from([usize::MAX])))
            .collect()
    } else {
        changed_lines(root, base, &["*.rs".to_owned()])
            .into_iter()
            .collect()
    };
    let mut out = Vec::new();
    for (path, lines) in &files {
        let Some(text) = in_crate(root, path)
            .then(|| std::fs::read_to_string(root.join(path)).ok())
            .flatten()
        else {
            continue;
        };
        let judged = |first: usize, last: usize| {
            lines.contains(&usize::MAX) || lines.range(first..=last).next().is_some()
        };
        out.extend(long_fns(path, &text, &judged));
    }
    (out, files.len())
}

// `rust fn-length --base <rev> | --all`: green with one line where no judged function is past the bar, red naming each one and the
// fix; a usage error, or a base with no merge base, exits 2.
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    let usage = |why: &str| {
        crate::Reply {
        stdout: String::new(),
        stderr: format!("{why}usage: l7r-gate rust fn-length --base REV | --all - the functions the tree's delta against REV's merge base changed, past clippy's too_many_lines bar of {BAR} lines (477 T677)\n"),
        code: 2,
    }
    };
    let all = matches!(args, [flag] if flag == "--all");
    let base = match args {
        _ if all => String::new(),
        [flag, rev] if flag == "--base" && !rev.trim().is_empty() => {
            let from = super::comments::own_start(root).unwrap_or_else(|| rev.clone());
            let merge = l7r_gate_core::plan::git_line(root, &["merge-base", &from, "HEAD"]);
            if merge.is_empty() {
                return usage(&format!(
                    "rust-checks: fn-length: {from} has no merge base with HEAD\n"
                ));
            }
            merge
        }
        _ => return usage(""),
    };
    let (long, files) = found(root, &base, all);
    if long.is_empty() {
        return crate::Reply {
            stdout: format!("rust-checks: fn-length: no function the change judges is past clippy's too_many_lines bar of {BAR} lines ({files} .rs file(s) read; 477 T677)\n"),
            stderr: String::new(),
            code: 0,
        };
    }
    let mut err = String::new();
    for l in &long {
        let _ = writeln!(
            err,
            "  {}:{} fn {}: {} lines",
            l.path, l.line, l.name, l.lines
        );
    }
    let _ = writeln!(
        err,
        "rust-checks: fn-length: {} function(s) past clippy's too_many_lines bar of {BAR} lines (blank and comment-only lines not counted), each one the lane's lint refuses and `make lint-fix` cannot mend (477 T677). Fix: split each into functions of its steps, then run this again.",
        long.len()
    );
    crate::Reply {
        stdout: String::new(),
        stderr: err,
        code: 1,
    }
}
