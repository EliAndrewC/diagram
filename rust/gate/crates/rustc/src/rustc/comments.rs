// A COMMENT-ONLY CHANGE COMPILES NOTHING IN A BUILDER'S TREE (485 T58; the GM 2026-12-15: "if we're only updating comments then we
// should probably not even have the builders recompile, since that can happen at the promotion phase"). `l7r-gate rust comments
// --base <rev>` reads the tree's delta against `rev` (`changed::delta`: the diff, the work tree and the untracked files) and prints
// one line, which `make builder-checks` reads before its build steps. A held pool tree's delta is read from its own start, the
// commit the pool's registry records it taken at, in `rev`'s place (485 T69: a tree on `staging`'s tip read against develop's merge
// base took other tasks' staged work as its own):
//
// - `comments`: every change is a comment - a `.rs` file the same once its comments are taken out, doc comments (`///`, `//!`,
//   `/** */`, `/*! */`) as well as plain ones (and the whitespace between tokens read as one space), a shell file's or a Makefile's
//   changed lines each a `#` comment, a `.md` file's any line, a process decision's own `docs/process/<IDENT>/ident.json` or
//   `refs.json` any line as its `.md` is (490 T67: check process-idents, which runs whatever this says, reads them; 490 T02's
//   conversion of comment lines, .md and those two ran every test of two crates), a saved measurement's data (`.txt`, `.tsv`, `.csv`,
//   `.json`, `.log` under `docs/process/<IDENT>/measurements/` or `docs/records/measurements/`) any line too (490 T90: 490 T81's
//   conversion saved its run's two such files and compiled and tested, 21.1 of its 31.2 minutes), its scripts (`.py`, `.sh`) there
//   too, and a change of the citation baseline that only takes rows out, `check process-idents --prune`'s (490 T95: 490 T92's
//   conversion saved two scripts and pruned one row, and 5 crates' checks ran past 10 minutes). No build, test or lint runs; the
//   correctness tier's promotion runs them as always, so a doc line clippy refuses (lane-486's r530, `doc_lazy_continuation` on a
//   `//!` line) is red there, not here (the plan review of 2026-12-15: the GM's words part no comment from another).
// - `code`: anything else, so every check runs as before. A file it cannot read or a base it cannot find is `code` too: the answer
//   that skips is given only where it is sure.
//
// The `.rs` reading is a comparison of the file's two sides with the comments taken out, never a line's look: a line opening `//`
// inside a string literal is the string's, so a lexer (`strip`) tells strings, raw strings, byte strings and char literals from
// comments and lifetimes. A shell file or Makefile is the same where its lines but its `#` comments are, in order; a `#` line after
// a line ending `\` continues a command, so it is code. What it cannot tell: a `#` line inside a shell heredoc is the heredoc's
// data, read as a comment - the promotion's checks run over it all the same.

use std::path::Path;

// The verb.
pub(super) const STEP: &str = "comments";

// Is `c` a char a Rust identifier holds, so `r#` or `b'` after it is not a literal's opening?
fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// `src` with its comments taken out, each run of whitespace outside a literal read as one space; None where a literal or block
// comment never ends, read as code by its caller.
pub(super) fn strip(src: &str) -> Option<String> {
    let s: Vec<char> = src.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    let gap = |out: &mut String| {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    };
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied();
        let prev_ident = i > 0 && ident(s[i - 1]);
        if c.is_whitespace() {
            gap(&mut out);
            i += 1;
        } else if c == '/' && next == Some('/') {
            gap(&mut out);
            i = s[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(s.len(), |n| i + n);
        } else if c == '/' && next == Some('*') {
            let (mut depth, mut j) = (1, i + 2);
            while depth > 0 {
                match (s.get(j), s.get(j + 1)) {
                    (None, _) => return None,
                    (Some('/'), Some('*')) => (depth, j) = (depth + 1, j + 2),
                    (Some('*'), Some('/')) => (depth, j) = (depth - 1, j + 2),
                    _ => j += 1,
                }
            }
            gap(&mut out);
            i = j;
        } else if !prev_ident
            && (c == 'r' || (c == 'b' && next == Some('r')))
            && raw(&s, i).is_some()
        {
            let j = raw(&s, i)?;
            out.extend(&s[i..j]);
            i = j;
        } else if c == '"' || (!prev_ident && c == 'b' && next == Some('"')) {
            let mut j = if c == '"' { i + 1 } else { i + 2 };
            loop {
                match s.get(j) {
                    None => return None,
                    Some('\\') => j += 2,
                    Some('"') => break,
                    _ => j += 1,
                }
            }
            out.extend(&s[i..=j]);
            i = j + 1;
        } else if c == '\'' || (!prev_ident && c == 'b' && next == Some('\'')) {
            let quote = if c == '\'' { i } else { i + 1 };
            let j = match (s.get(quote + 1), s.get(quote + 2)) {
                // an escape: to the closing quote
                (Some('\\'), _) => s[quote + 3..]
                    .iter()
                    .position(|&x| x == '\'')
                    .map(|n| quote + 3 + n)?,
                // one char, then its quote
                (Some(_), Some('\'')) => quote + 2,
                // a lifetime or a label: the quote alone
                _ => quote,
            };
            out.extend(&s[i..=j]);
            i = j + 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    Some(out.trim_end().to_owned())
}

// The end of the raw string `r#"..."#` (or `br`) opening at `i`, None where none opens there or it never closes.
fn raw(s: &[char], i: usize) -> Option<usize> {
    let mut j = if s[i] == 'b' { i + 2 } else { i + 1 };
    let hashes = s[j..].iter().take_while(|&&x| x == '#').count();
    j += hashes;
    if s.get(j) != Some(&'"') {
        return None;
    }
    let close: Vec<char> = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    (j + 1..=s.len().saturating_sub(close.len()))
        .find(|&k| s[k..k + close.len()] == close[..])
        .map(|k| k + close.len())
}

// Is `path` a shell file or a Makefile, read by its name or its first line?
fn shell(path: &str, text: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let first = text.lines().next().unwrap_or("");
    name == "Makefile"
        || std::path::Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mk") || ext.eq_ignore_ascii_case("sh"))
        || (first.starts_with("#!") && (first.contains("sh") || first.contains("bash")))
}

// The lines of a shell file or Makefile that are not a `#` comment, in order: a `#!` line, and a `#` line after one ending `\` (a
// command it continues), kept as code.
fn uncommented(text: &str) -> Vec<&str> {
    let (mut before, mut out) = ("", Vec::new());
    for line in text.lines() {
        let t = line.trim_start();
        if !t.starts_with('#') || t.starts_with("#!") || before.trim_end().ends_with('\\') {
            out.push(line);
        }
        before = line;
    }
    out
}

// Is `path` a process decision's own `ident.json` or `refs.json`, directly in its `docs/process/<IDENT>/` (490 T67)? No other .json.
fn decision(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(ident, name)| {
            !ident.is_empty() && (name == "ident.json" || name == "refs.json")
        })
}

// Is `path` a saved measurement's data (490 T90) or a script it ran (490 T95), by its extension, under a process decision's own
// `measurements/` or `docs/records/measurements/`? No crate builds on a script there and no test runs one; a Rust source or a
// manifest there is read as it is anywhere.
fn measured(path: &str) -> bool {
    let held = path.starts_with("docs/records/measurements/")
        || path
            .strip_prefix("docs/process/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(ident, rest)| !ident.is_empty() && rest.starts_with("measurements/"));
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    held && matches!(
        ext,
        Some("txt" | "tsv" | "csv" | "json" | "log" | "py" | "sh")
    )
}

// The citation baseline (`check process-idents`' own, which `make builder-checks` runs whatever this says).
const BASELINE: &str = "docs/settings/process-citation-baseline.jsonl";

// Does `new` hold only lines of `old`, in its order - rows taken out and nothing else (490 T95)? A file gone or emptied is no prune.
fn pruned(old: &str, new: &str) -> bool {
    let mut was = old.lines();
    !new.is_empty() && new.lines().all(|row| was.any(|o| o == row))
}

// Is the change of `path` from `old` to `new` comments alone (either side empty where the file is new or gone)?
pub(super) fn comments_only(path: &str, old: &str, new: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    match ext {
        Some("md") => true,
        _ if measured(path) => true,
        _ if path == BASELINE => pruned(old, new),
        Some("json") => decision(path),
        Some("rs") => matches!((strip(old), strip(new)), (Some(a), Some(b)) if a == b),
        _ => (shell(path, old) || shell(path, new)) && uncommented(old) == uncommented(new),
    }
}

// The line the verb prints for the tree at `root` against `base`, and why on a second line.
pub(super) fn verdict(root: &Path, base: &str) -> (String, String) {
    let files = match super::changed::delta(root, "test", base) {
        Ok(files) => files,
        Err(why) => return ("code".to_owned(), why.trim_end().to_owned()),
    };
    let from = l7r_gate_core::plan::git_line(root, &["merge-base", base, "HEAD"]);
    let mut code = Vec::new();
    for path in &files {
        let old = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["show", &format!("{from}:{path}")])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
            .unwrap_or_default();
        let new = std::fs::read(root.join(path)).unwrap_or_default();
        let plain = match (String::from_utf8(old), String::from_utf8(new)) {
            (Ok(old), Ok(new)) => comments_only(path, &old, &new),
            _ => false,
        };
        if !plain {
            code.push(path.as_str());
        }
    }
    let n = files.len();
    if code.is_empty() {
        return ("comments".to_owned(), format!("rust-checks: comments: the {n} changed file(s) change only comments, .md lines, a process decision's ident.json and refs.json, a saved measurement's data or scripts or the citation baseline's pruned rows - no build, test or lint runs here; the correctness tier's promotion runs them (485 T58)"));
    }
    let shown: Vec<&str> = code.iter().take(3).copied().collect();
    let more = if code.len() > 3 { " ..." } else { "" };
    (
        "code".to_owned(),
        format!(
            "rust-checks: comments: {} of {n} changed file(s) change more than comments ({}{more}) - every check runs",
            code.len(),
            shown.join(", ")
        ),
    )
}

// The commit a held pool tree was taken at, as the pool's registry records it (`builder_pool::started`), none for a tree it
// records no start for (the coordinator's, a tree outside the pool). 485 T69: a tree started on `staging`'s tip ahead of `develop`
// read against develop's merge base counted the staged work of other tasks as its own (b1 on 2026-12-15, 15 commits past develop:
// a one-line comment edit read `code`, 22 of 56 files), so its own start is read first and `--base` stands only where none is.
pub(super) fn own_start(root: &Path) -> Option<String> {
    let common = l7r_gate_core::codeid::common_git_dir(root)?;
    l7r_base::builder_pool::started(&common, root).map(|at| at.base)
}

// `rust comments --base <rev>`: the verdict on stdout, why on stderr; a usage error exits 2.
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    let base = match args {
        [flag, rev] if flag == "--base" && !rev.trim().is_empty() => rev,
        _ => {
            return crate::Reply {
                stdout: String::new(),
                stderr: "usage: l7r-gate rust comments --base REV - prints comments or code for the tree's delta against REV's merge base (485 T58)\n".to_owned(),
                code: 2,
            }
        }
    };
    let (line, why) = verdict(root, &own_start(root).unwrap_or_else(|| base.clone()));
    crate::Reply {
        stdout: format!("{line}\n"),
        stderr: format!("{why}\n"),
        code: 0,
    }
}
