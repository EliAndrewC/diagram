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
//
// ONCE REFUSED, A LOWER BAR (497 T37, `fn_length/split.rs`): the tree remembers each function refused here or past the bar where the
// tree started, and it, and each one split from it, is refused again past [`split::LOWER`] unless a comment directly above it states
// why it is one step ([`split::ONE_STEP`]). `--held` is the same ask for `make lint-fix` and `make crate-checks`, a fix-up builder's
// checks: it reads the delta from the held tree's own start, and judges nothing in a tree no builder holds, so the lane's lint head
// start, which runs `make lint-fix` in the lane's tree, is answered as before.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::kept::{blanked, changed_lines};

pub(super) mod split;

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

// One function refused: its file, its `fn` line (from 1), its name, its counted lines, and the refused function it is or was split
// from where it is past the lower bar alone.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Long {
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) name: String,
    pub(super) lines: usize,
    pub(super) of: Option<String>,
}

// One function of a file: its name, its first and last lines (from 0), its counted lines, its body's text, and whether a comment
// directly above it states why it is one step.
#[derive(Debug)]
pub(super) struct Fun {
    pub(super) name: String,
    pub(super) span: (usize, usize),
    pub(super) lines: usize,
    pub(super) body: String,
    pub(super) one_step: bool,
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

// The lines (from 0, the nearest first) directly above the function whose `fn` stands on line `at`: its attributes and comments, up to
// a blank line of the file (`raw`) or the end of the item before (`}`, `;` or `{` closing a line of `code`, its strings and comments
// blanked).
fn above(raw: &[&str], code: &[&str], at: usize) -> Vec<usize> {
    (0..at)
        .rev()
        .take_while(|&i| !raw[i].trim().is_empty() && !code[i].trim().ends_with(['}', ';', '{']))
        .collect()
}

// Is the function of the lines `above` under an allowance of the lint, an attribute spread over lines read whole?
fn allowed(code: &[&str], above: &[usize]) -> bool {
    let joined: String = above.iter().rev().map(|&i| code[i]).collect();
    allows(&joined.split_whitespace().collect::<String>(), "#[")
}

// Does a comment of the lines `above` state why the function is one step (497 T37)?
fn one_step(raw: &[&str], above: &[usize]) -> bool {
    above
        .iter()
        .filter_map(|&i| raw[i].trim().strip_prefix(split::ONE_STEP))
        .any(|why| l7r_base::escape::enough(why.trim()))
}

// Each function of `text` with a body, in the file's order, those under an allowance left out.
pub(super) fn functions(text: &str) -> Vec<Fun> {
    let raw: Vec<char> = text.chars().collect();
    let code_text = blanked(text);
    let code: Vec<char> = code_text.chars().collect();
    let (raw_lines, lines): (Vec<&str>, Vec<&str>) =
        (text.lines().collect(), code_text.lines().collect());
    if allows(&code_text.split_whitespace().collect::<String>(), "#![") {
        return Vec::new();
    }
    let line_of = |i: usize| code[..i].iter().filter(|c| **c == '\n').count();
    let mut out = Vec::new();
    for at in 0..code.len().saturating_sub(1) {
        let word = code[at] == 'f' && code[at + 1] == 'n';
        if !word || (at > 0 && ident(code[at - 1])) {
            continue;
        }
        let Some((name, after)) = name_at(&code, at + 2) else {
            continue;
        };
        let Some((open, close)) = body(&code, after) else {
            continue;
        };
        let span = (line_of(at), line_of(close));
        let above = above(&raw_lines, &lines, span.0);
        if !allowed(&lines, &above) {
            let body: String = raw[open + 1..close].iter().collect();
            out.push(Fun {
                name,
                span,
                lines: counted(&body),
                body,
                one_step: one_step(&raw_lines, &above),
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

// `f` of `path` refused: past the bar, or past the lower one where `memory` holds it or the function it was split from and nothing
// states why it is one step.
fn refused(path: &str, f: &Fun, memory: Option<&split::Memory>) -> Option<Long> {
    let of = if f.lines > BAR {
        None
    } else {
        let lower = f.lines > split::LOWER && !f.one_step;
        Some(memory.filter(|_| lower)?.origin(path, f)?.to_owned())
    };
    Some(Long {
        path: path.to_owned(),
        line: f.span.0 + 1,
        name: f.name.clone(),
        lines: f.lines,
        of,
    })
}

// The functions the tree's change judges and refuses: its changed `.rs` files' functions holding a changed line, every one of a file
// new to git, each refusal kept in `memory`; with no memory (`--all`), every tracked `.rs` file's under `rust/`, by clippy's bar
// alone. Also how many files were read.
pub(super) fn found(
    root: &Path,
    base: &str,
    mut memory: Option<&mut split::Memory>,
) -> (Vec<Long>, usize) {
    let files: Vec<(String, BTreeSet<usize>)> = if memory.is_none() {
        super::kept::git_z(root, &["ls-files", "-z", "--", "rust/*.rs"])
            .into_iter()
            .map(|p| (p, BTreeSet::from([usize::MAX])))
            .collect()
    } else {
        changed_lines(root, base, &["*.rs".to_owned()])
            .into_iter()
            .collect()
    };
    let mut out: Vec<(Long, Fun)> = Vec::new();
    for (path, lines) in &files {
        let text = in_crate(root, path)
            .then(|| std::fs::read_to_string(root.join(path)).ok())
            .flatten()
            .unwrap_or_default();
        for f in functions(&text) {
            let judged =
                lines.contains(&usize::MAX) || lines.range(f.span.0..=f.span.1).next().is_some();
            let long = refused(path, &f, memory.as_deref()).filter(|_| judged);
            out.extend(long.map(|l| (l, f)));
        }
    }
    for (long, f) in &out {
        if let Some(m) = memory.as_mut() {
            m.add(&long.path, f);
        }
    }
    (out.into_iter().map(|(l, _)| l).collect(), files.len())
}

// What the verb is asked: every tracked file, or the delta since a merge base.
enum Ask {
    All,
    Since(String),
}

// The ask `args` make, or the reply that ends it here: a usage error, a base with no merge base, or `--held` in a tree no builder
// holds, which judges nothing.
fn ask_of(root: &Path, args: &[String]) -> Result<Ask, crate::Reply> {
    let usage = |why: &str| {
        crate::Reply {
        stdout: String::new(),
        stderr: format!("{why}usage: l7r-gate rust fn-length --base REV | --held | --all - the functions the tree's delta against REV's merge base, or a held tree's against its own start, changed, past clippy's too_many_lines bar of {BAR} lines (477 T677), or past {} once refused (497 T37)\n", split::LOWER),
        code: 2,
    }
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let own = super::comments::own_start(root);
    let from = match words[..] {
        ["--all"] => return Ok(Ask::All),
        ["--held"] => own.ok_or(crate::Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        })?,
        ["--base", rev] if !rev.trim().is_empty() => own.unwrap_or_else(|| rev.to_owned()),
        _ => return Err(usage("")),
    };
    let merge = l7r_gate_core::plan::git_line(root, &["merge-base", &from, "HEAD"]);
    if merge.is_empty() {
        let why = format!("rust-checks: fn-length: {from} has no merge base with HEAD\n");
        return Err(usage(&why));
    }
    Ok(Ask::Since(merge))
}

// A refusal's words: each function and its lines, then each bar passed with its fix.
fn said(long: &[Long]) -> String {
    let mut err = String::new();
    for l in long {
        let from = match &l.of {
            Some(of) if *of == l.name => ", refused before".to_owned(),
            Some(of) => format!(", split from fn {of}, refused before"),
            None => String::new(),
        };
        let _ = writeln!(
            err,
            "  {}:{} fn {}: {} lines{from}",
            l.path, l.line, l.name, l.lines
        );
    }
    let lower = long.iter().filter(|l| l.of.is_some()).count();
    let past = long.len() - lower;
    let (how, step) = (split::HOW, split::ONE_STEP);
    if past > 0 {
        let _ = writeln!(
            err,
            "rust-checks: fn-length: {past} function(s) past clippy's too_many_lines bar of {BAR} lines (blank and comment-only lines not counted), each one the lane's lint refuses and `make lint-fix` cannot mend (477 T677). Fix: {how}. Once refused, it and each one split from it pass at {} lines or fewer (497 T37).",
            split::LOWER
        );
    }
    if lower > 0 {
        let _ = writeln!(
            err,
            "rust-checks: fn-length: {lower} function(s) a check refused as too long, or split from one, still past {} lines (497 T37). Fix: {how}. One that is truly one step says why directly above it: `{step} <reason>`, two words or more.",
            split::LOWER
        );
    }
    err
}

// `rust fn-length --base <rev> | --held | --all`: green with one line where no judged function is refused, red naming each one and the
// fix, the refusals kept for the next ask; a usage error, or a base with no merge base, exits 2.
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    let (base, mut memory) = match ask_of(root, args) {
        Ok(Ask::All) => (String::new(), None),
        Ok(Ask::Since(base)) => {
            let memory = split::Memory::read(root, &base);
            (base, Some(memory))
        }
        Err(reply) => return reply,
    };
    let (long, files) = found(root, &base, memory.as_mut());
    if long.is_empty() {
        return crate::Reply {
            stdout: format!("rust-checks: fn-length: no function the change judges is past clippy's too_many_lines bar of {BAR} lines, nor one refused before past {} ({files} .rs file(s) read; 477 T677, 497 T37)\n", split::LOWER),
            stderr: String::new(),
            code: 0,
        };
    }
    let mut stderr = said(&long);
    if let Some(Err(why)) = memory.map(|m| m.keep()) {
        let _ = writeln!(stderr, "rust-checks: fn-length: the refusal could not be kept for this tree's next check: {why}");
    }
    crate::Reply {
        stdout: String::new(),
        stderr,
        code: 1,
    }
}
