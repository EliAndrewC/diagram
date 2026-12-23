// A hunk that `staging` already holds is left out of the carry. `staging` may have taken the same lines from main, laid a line or
// two from where the fix-up puts them. Git's merge then reads two insertions that stand apart and lays both, and a function laid
// twice does not compile. So before the fix-up's delta is merged onto `staging`'s tip, a delta of its own is made of it with every
// hunk (`git diff -U0`, the delta's parent to the delta) that `staging` holds turned back: one commit on the delta's parent.
//
// - A hunk is held at its place where `staging` has its added lines among the hunk's base lines and the [`NEAR`] lines either side,
//   `staging`'s own insertions there included, the base lacks them there, and the hunk removes nothing that `staging` still holds
//   there. It looks no further away, because the same lines elsewhere may be another use of them.
// - In a `.rs` file a whole item is held wherever it stands: a second copy of a whole `fn`, `impl` or `mod` is never another use of
//   the same lines but a name defined twice. A hunk that only inserts is cut into its items ([`items`], [`whole`]), and each that
//   `staging` holds byte for byte anywhere in the file, and the base nowhere, is turned back, the rest carried. They are judged one
//   by one because `-U0` makes one hunk of a contiguous insertion, and judging it whole would lay a held item again beside its
//   neighbors.

use std::path::Path;

use super::{git, scratch::indexed};

// The base lines either side of a hunk read as its place (a GUESS knob: git's default context, 3 lines).
const NEAR: usize = 3;

// One `@@ -a,b +c,d @@` hunk as gaps between lines: its base lines are `old.0..old.1`, its new lines `new.0..new.1` (0-based).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hunk {
    old: (usize, usize),
    new: (usize, usize),
}

// `-a,b` (or `-a`, `b` 1) as its span: lines `a-1..a-1+b`, an empty one standing after line `a`.
fn span(side: &str) -> Option<(usize, usize)> {
    let (at, len) = side.split_once(',').unwrap_or((side, "1"));
    let (at, len): (usize, usize) = (at.parse().ok()?, len.parse().ok()?);
    let start = if len == 0 { at } else { at.checked_sub(1)? };
    Some((start, start + len))
}

// The hunks of a `git diff -U0`'s output.
pub(super) fn hunks(diff: &str) -> Vec<Hunk> {
    diff.lines()
        .filter_map(|l| {
            let mut w = l.strip_prefix("@@ ")?.split(' ');
            let old = span(w.next()?.strip_prefix('-')?)?;
            let new = span(w.next()?.strip_prefix('+')?)?;
            Some(Hunk { old, new })
        })
        .collect()
}

// Base gap `g` as a gap of the other side, `before` or after the lines the other side inserted there; a gap inside a hunk's base
// lines is that hunk's new start (`before`) or end.
fn at(g: usize, by: &[Hunk], before: bool) -> usize {
    let (mut added, mut removed) = (0usize, 0usize);
    for h in by {
        if h.old.0 < g && g < h.old.1 {
            return if before { h.new.0 } else { h.new.1 };
        }
        let past = h.old.1 < g || (h.old.1 == g && (!before || h.old.0 < g));
        if past {
            added += h.new.1 - h.new.0;
            removed += h.old.1 - h.old.0;
        }
    }
    g.saturating_add(added).saturating_sub(removed)
}

fn holds(text: &[&str], run: &[&str]) -> bool {
    !run.is_empty() && text.windows(run.len()).any(|w| w == run)
}

// The lines `added` bar the blank ones at either end where they are whole Rust items, else None: the first opens at column 0 and
// not on a `}`, the last is a `}` at column 0, and the braces never close more than they opened and all close.
fn whole<'a>(added: &'a [&'a str]) -> Option<&'a [&'a str]> {
    let blank = |l: &&str| l.trim().is_empty();
    let from = added.iter().position(|l| !blank(l))?;
    let to = added.iter().rposition(|l| !blank(l))? + 1;
    let core = &added[from..to];
    let (first, last) = (core[0], core[core.len() - 1]);
    let opens = !first.starts_with(char::is_whitespace) && !first.starts_with('}');
    let mut depth = 0isize;
    let balanced = core.iter().flat_map(|l| l.chars()).all(|c| {
        depth += match c {
            '{' => 1,
            '}' => -1,
            _ => 0,
        };
        depth >= 0
    }) && depth == 0;
    (opens && last.trim_end() == "}" && balanced).then_some(core)
}

// The lines `added` cut after each `}` at column 0 that closes every brace opened since the last cut, each piece with the blank
// lines before it, and the rest after the last cut a piece of its own. None where the braces ever close more than they opened, as
// in a hunk that git slid to open on a `}`.
fn items<'a>(added: &'a [&'a str]) -> Option<Vec<&'a [&'a str]>> {
    let (mut pieces, mut from, mut depth) = (Vec::new(), 0, 0isize);
    for (i, l) in added.iter().enumerate() {
        for c in l.chars() {
            depth += match c {
                '{' => 1,
                '}' => -1,
                _ => 0,
            };
            (depth >= 0).then_some(())?;
        }
        if depth == 0 && l.trim_end() == "}" {
            pieces.push(&added[from..=i]);
            from = i + 1;
        }
    }
    pieces.push(&added[from..]);
    Some(pieces)
}

// The lines of a pure insertion `added` in a Rust file the carry keeps once each whole item ([`items`], [`whole`]) the tip holds
// anywhere and the base nowhere is left out, the blank lines before it with it; None where none is left out. Blank lines alone
// left are left out too, the hunk turned back whole.
fn far<'a>(added: &'a [&'a str], tip: &[&str], base: &[&str]) -> Option<Vec<&'a str>> {
    let mut out = false;
    let mut kept = Vec::new();
    for piece in items(added)? {
        if whole(piece).is_some_and(|core| holds(tip, core) && !holds(base, core)) {
            out = true;
        } else {
            kept.extend(piece.iter().copied());
        }
    }
    if kept.iter().all(|l| l.trim().is_empty()) {
        kept.clear();
    }
    out.then_some(kept)
}

// The fix-up's text `fix` with each of its hunks `mine` (base to fix) that the tip's text `tip` already holds turned back to the
// base's lines: held at its place or, in a Rust file (`rust`), whole items the tip holds anywhere (the opening comment). `theirs`
// are the tip's hunks (base to tip). None where no hunk is held.
pub(super) fn unheld(
    base: &str,
    tip: &str,
    fix: &str,
    mine: &[Hunk],
    theirs: &[Hunk],
    rust: bool,
) -> Option<String> {
    let base: Vec<&str> = base.split_inclusive('\n').collect();
    let tip: Vec<&str> = tip.split_inclusive('\n').collect();
    let fix: Vec<&str> = fix.split_inclusive('\n').collect();
    let mut out = String::new();
    let (mut from, mut changed) = (0, false);
    for h in mine {
        let added = fix.get(h.new.0..h.new.1).unwrap_or_default();
        let removed = base.get(h.old.0..h.old.1).unwrap_or_default();
        let (lo, hi) = (
            h.old.0.saturating_sub(NEAR),
            (h.old.1 + NEAR).min(base.len()),
        );
        let there = tip
            .get(at(lo, theirs, true)..at(hi, theirs, false).min(tip.len()))
            .unwrap_or_default();
        let held = added.iter().any(|l| !l.trim().is_empty())
            && holds(there, added)
            && !holds(&base[lo..hi], added)
            && !holds(there, removed);
        // each whole item that the tip holds anywhere and the base nowhere
        let kept = if held {
            Some(removed.to_vec())
        } else if rust && removed.is_empty() {
            far(added, &tip, &base)
        } else {
            None
        };
        if let Some(kept) = kept {
            out.extend(fix.get(from..h.new.0).unwrap_or_default().iter().copied());
            out.extend(kept);
            (from, changed) = (h.new.1, true);
        }
    }
    changed.then(|| {
        out.extend(fix.get(from..).unwrap_or_default().iter().copied());
        out
    })
}

// The delta `delta` with each hunk that `tip` already holds left out ([`unheld`]): a commit on `delta`'s parent and the paths so
// narrowed, or `delta` itself and no path where no hunk is held or git fails.
pub(super) fn narrowed(clone: &Path, tip: &str, delta: &str) -> (String, Vec<String>) {
    narrow(clone, tip, delta).unwrap_or_else(|| (delta.to_owned(), Vec::new()))
}

// [`narrowed`]: None where no hunk is held or git fails.
fn narrow(clone: &Path, tip: &str, delta: &str) -> Option<(String, Vec<String>)> {
    let parent = format!("{delta}^");
    let raw = git(
        clone,
        &["diff-tree", "-r", "--no-commit-id", &parent, delta],
    )
    .1;
    let dir = l7r_base::tempdir::TempDir::new("l7r-lane-carry-stands");
    let index = dir.path().join("index");
    (indexed(clone, &index, &["read-tree", delta]).0 == Some(0)).then_some(())?;
    let text = |b: &str| git(clone, &["cat-file", "blob", b]).1;
    let diff = |a: &str, b: &str| {
        let args = ["diff", "-U0", "--no-ext-diff", "--no-color", a, b];
        hunks(&git(clone, &args).1)
    };
    let mut paths = Vec::new();
    // `:<mode> <mode> <blob> <blob> <status>\t<path>`: only a file that the delta changes in place (`M`) and the tip still has is
    // read
    for (meta, p) in raw.lines().filter_map(|l| l.split_once('\t')) {
        let m: Vec<&str> = meta.split_whitespace().collect();
        let Some(was) = git(
            clone,
            &["rev-parse", "--verify", "-q", &format!("{tip}:{p}")],
        )
        .1
        .lines()
        .next()
        .filter(|_| m.len() == 5 && m[4] == "M")
        .map(str::to_owned) else {
            continue;
        };
        let (mode, old, new) = (m[1], m[2], m[3]);
        let mine = diff(old, new);
        let (base, tip) = (text(old), text(&was));
        let rust = Path::new(&p).extension().is_some_and(|e| e == "rs");
        let Some(fix) = unheld(&base, &tip, &text(new), &mine, &diff(old, &was), rust) else {
            continue;
        };
        let at = dir.path().join("blob");
        std::fs::write(&at, fix).ok()?;
        let sha = git(clone, &["hash-object", "-w", &at.to_string_lossy()]).1;
        let info = format!("{mode},{},{p}", sha.trim());
        let args = ["update-index", "--add", "--cacheinfo", &info];
        (indexed(clone, &index, &args).0 == Some(0)).then_some(())?;
        paths.push(p.to_owned());
    }
    (!paths.is_empty()).then_some(())?;
    let (rc, tree) = indexed(clone, &index, &["write-tree"]);
    (rc == Some(0)).then_some(())?;
    let (rc, made) = git(
        clone,
        &["commit-tree", tree.trim(), "-p", &parent, "-m", "unheld"],
    );
    (rc == Some(0)).then(|| (made.trim().to_owned(), paths))
}

#[cfg(test)]
mod tests;
