// THE LINT FIX'S OWN REWRITES (477 T680): two pedantic lints clippy offers no machine fix for, rewritten by the call at the sites
// its strict lint names, the way the fix-up builders wrote them by hand - `format_push_string` (`s.push_str(&format!(..));` to
// `let _ = write!(s, ..);`) and `format_collect` (`.map(|x| format!(..)).collect()` to a fold that writes into one String), each
// `write!` a `writeln!` where its format string ends in one `\n` (clippy's `write_with_newline`), and `use std::fmt::Write as _;`
// added to a file that names no `fmt::Write`. WHY: 477 T672 measured what the lane's lint fix left over 2026-12-14..17
// (`docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md`): 5 format_push_string and 3 format_collect of the
// 46 sites left, each one a fix-up builder's, by a rule a machine can apply.
//
// A text rule, not a parse: a site it cannot read as one of the two forms (a `format!` in a block, a `push_str` as a block's tail,
// a fold variable the closure already names) is left as clippy named it, for the builder. A rewrite that breaks the build is put
// back by the caller ([`super::fix`]), so it is never handed on.

use std::path::{Path, PathBuf};

use super::LINK;

// The two lints the call rewrites, as clippy's pages spell them.
pub(in crate::rustc) const LINTS: [&str; 2] = ["format_push_string", "format_collect"];

// The fold's accumulator a `format_collect` rewrite names; a site whose closure already reads the word is left alone.
const FOLDED: &str = "folded";

// A site the strict lint named: its lint, the path as clippy wrote it, its line and column (both from 1).
#[derive(Debug, PartialEq, Eq)]
pub(in crate::rustc) struct Site {
    pub lint: String,
    pub path: String,
    pub line: usize,
    pub col: usize,
}

// The sites of [`LINTS`] in a red pass's rendered `stderr`: each diagnostic's first `--> <path>:<line>:<col>`, taken where the
// link of the same diagnostic names one of them.
pub(in crate::rustc) fn sites(stderr: &str) -> Vec<Site> {
    let mut out = Vec::new();
    let mut at: Option<(String, usize, usize)> = None;
    for line in stderr.lines().map(str::trim_start) {
        if line.starts_with("error") || line.starts_with("warning") {
            at = None;
        } else if let Some(loc) = line.strip_prefix("--> ") {
            if at.is_none() {
                at = located(loc.trim());
            }
        } else if let Some((_, lint)) = line
            .strip_prefix(LINK.0)
            .and_then(|u| u.rsplit_once(LINK.1))
        {
            if let (Some((path, l, c)), true) = (at.take(), LINTS.contains(&lint.trim())) {
                out.push(Site {
                    lint: lint.trim().to_owned(),
                    path,
                    line: l,
                    col: c,
                });
            }
        }
    }
    out
}

// `<path>:<line>:<col>` read from its end, so a path holding a colon still reads.
fn located(loc: &str) -> Option<(String, usize, usize)> {
    let (rest, col) = loc.rsplit_once(':')?;
    let (path, line) = rest.rsplit_once(':')?;
    Some((path.to_owned(), line.parse().ok()?, col.parse().ok()?))
}

// The file a site's path names, under `dir` (the crate's directory): the path joined to `dir` or to an ancestor of it (clippy
// writes it from the workspace's root), the first that is a file inside `dir`.
pub(in crate::rustc) fn file(dir: &Path, path: &str) -> Option<PathBuf> {
    dir.ancestors()
        .map(|a| a.join(path))
        .find(|p| p.is_file() && p.starts_with(dir))
}

// Rewrites every site of `found` in `dir`'s files (each file's from its end, so an earlier site's offset holds), the import added
// where a file needs it; the count rewritten.
pub(in crate::rustc) fn rewrite(dir: &Path, found: &[Site]) -> usize {
    let mut files: Vec<(PathBuf, Vec<&Site>)> = Vec::new();
    for site in found {
        let Some(path) = file(dir, &site.path) else {
            continue;
        };
        match files.iter_mut().find(|(p, _)| *p == path) {
            Some((_, each)) => each.push(site),
            None => files.push((path, vec![site])),
        }
    }
    let mut count = 0;
    for (path, each) in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let (new, done) = rewritten(&text, &each);
        if done > 0 && std::fs::write(&path, new).is_ok() {
            count += done;
        }
    }
    count
}

// `text` with `each` site rewritten, last first, and the import where any was and the file names no `fmt::Write`; the count.
pub(in crate::rustc) fn rewritten(text: &str, each: &[&Site]) -> (String, usize) {
    let mut at: Vec<(usize, &str)> = each
        .iter()
        .filter_map(|s| Some((offset(text, s.line, s.col)?, s.lint.as_str())))
        .collect();
    at.sort_unstable();
    at.dedup();
    let mut text = text.to_owned();
    let mut count = 0;
    for (from, lint) in at.into_iter().rev() {
        let done = if lint == LINTS[0] {
            pushed(&text, from)
        } else {
            collected(&text, from)
        };
        if let Some((span, with)) = done {
            text.replace_range(span, &with);
            count += 1;
        }
    }
    if count > 0 && !text.contains("fmt::Write") {
        text = imported(&text);
    }
    (text, count)
}

// The byte offset of `line` and `col` (both from 1, the column in characters) in `text`.
fn offset(text: &str, line: usize, col: usize) -> Option<usize> {
    let start: usize = text
        .split_inclusive('\n')
        .take(line.checked_sub(1)?)
        .map(str::len)
        .sum();
    let rest = text.get(start..)?.lines().next()?;
    let within = rest
        .char_indices()
        .nth(col.checked_sub(1)?)
        .map_or(rest.len(), |(i, _)| i);
    Some(start + within)
}

// `s.push_str(&format!(..));` from `from` to `let _ = write!(s, ..)`: the span replaced and its text.
fn pushed(text: &str, from: usize) -> Option<(std::ops::Range<usize>, String)> {
    let call = from + text[from..].find(".push_str(")?;
    let recv = text[from..call].trim();
    if recv.is_empty() || recv.contains([';', '{', '}']) {
        return None;
    }
    let after = text[call + ".push_str(".len()..]
        .trim_start()
        .strip_prefix('&')?
        .trim_start();
    let open =
        text.len() - after.len() + after.strip_prefix("format!(").map(|_| "format!".len())?;
    let close = closing(text, open)?;
    let tail = text[close + 1..].trim_start();
    let tail = tail
        .strip_prefix(',')
        .map_or(tail, str::trim_start)
        .strip_prefix(')')?;
    if !tail.trim_start().starts_with(';') {
        return None;
    }
    let end = text.len() - tail.len();
    Some((
        from..end,
        format!("let _ = {}", written(recv, &text[open + 1..close])?),
    ))
}

// `.map(|x| format!(..)).collect()` after `from` to a fold writing into one String: the span replaced and its text.
fn collected(text: &str, from: usize) -> Option<(std::ops::Range<usize>, String)> {
    let map = from + text[from..].find(".map(")?;
    if text[from..map].contains(';') {
        return None;
    }
    let bar = text[map + ".map(".len()..].trim_start().strip_prefix('|')?;
    let (params, body) = bar.split_once('|')?;
    let body = body.trim_start().strip_prefix("format!(")?;
    let open = text.len() - body.len() - 1;
    let close = closing(text, open)?;
    let args = &text[open + 1..close];
    let tail = text[close + 1..]
        .trim_start()
        .strip_prefix(')')?
        .trim_start()
        .strip_prefix(".collect")?;
    let tail = tail
        .strip_prefix("::<String>")
        .unwrap_or(tail)
        .strip_prefix("()")?;
    if params.contains(FOLDED) || args.contains(FOLDED) {
        return None;
    }
    let write = written(FOLDED, args)?;
    let with = format!(
        ".fold(String::new(), |mut {FOLDED}, {}| {{ let _ = {write}; {FOLDED} }})",
        params.trim()
    );
    Some((map..text.len() - tail.len(), with))
}

// `write!(<to>, <args>)`, or `writeln!` with the `\n` taken off where the format string ends in one; `None` where `args` holds no
// format string first.
fn written(to: &str, args: &str) -> Option<String> {
    let args = args.trim();
    if !args.starts_with('"') {
        return Some(format!("write!({to}, {args})"));
    }
    let end = literal_end(args, 0)?;
    let inner = &args[1..end];
    let rest = &args[end + 1..];
    // a `\n` whose backslash is itself escaped (`\\n`) is no newline: an even run of backslashes before it
    let newline = |c: &&str| (c.len() - c.trim_end_matches('\\').len()) % 2 == 0;
    let Some(cut) = inner.strip_suffix("\\n").filter(newline) else {
        return Some(format!("write!({to}, {args})"));
    };
    if cut.is_empty() && rest.trim().trim_start_matches(',').trim().is_empty() {
        return Some(format!("writeln!({to})"));
    }
    Some(format!("writeln!({to}, \"{cut}\"{rest})"))
}

// The index of the `"` closing the plain string literal opening at `open`.
fn literal_end(text: &str, open: usize) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in text[open + 1..].char_indices() {
        match (escaped, c) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '"') => return Some(open + 1 + i),
            _ => {}
        }
    }
    None
}

// The index of the `)` closing the `(` at `open`, string literals and char literals read past.
fn closing(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut depth, mut i) = (0usize, open);
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'"' => i = literal_end(text, i)?,
            b'\'' if bytes.get(i + 2) == Some(&b'\'') => i += 2,
            b'\'' if bytes.get(i + 1) == Some(&b'\\') => i += text[i + 2..].find('\'')? + 2,
            _ => {}
        }
        i += 1;
    }
    None
}

// `text` with `use std::fmt::Write as _;` before its first `use` at the line's start, or after its opening comments and inner
// attributes where it has none.
fn imported(text: &str) -> String {
    const USE: &str = "use std::fmt::Write as _;\n";
    let mut at = 0;
    let mut inner = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if line.starts_with("use ") {
            return format!("{}{USE}{}", &text[..at], &text[at..]);
        }
        let head = inner || t.is_empty() || t.starts_with("//") || t.starts_with("#![");
        if !head {
            break;
        }
        inner = (inner || t.starts_with("#![")) && !t.ends_with(']');
        at += line.len();
    }
    format!("{}{USE}\n{}", &text[..at], &text[at..])
}
