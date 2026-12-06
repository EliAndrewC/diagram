//! A HUNK `staging` ALREADY HOLDS AT ITS PLACE IS LEFT OUT OF THE CARRY (468 T265): before the fix-up's delta is merged onto
//! `staging`'s tip, each hunk of each file it changes (the delta's parent to the delta, `git diff -U0`) whose added lines `staging`
//! already holds at that place - in its text over the hunk's base lines and [`NEAR`] lines either side, though the base there lacks
//! them - and which removes nothing `staging` still holds there, is turned back in a delta of its own (one commit on the delta's
//! parent), so the merge lays it no second time. WHY: lane-224's r273 (e9df6482fe) appended a test after `runner.rs`'s last `}`;
//! `staging` had taken the same test from main laid before that `}`, beside a `drop(lock);` and another test, so git's merge read two
//! insertions one line apart and laid both - 7ed9cb4470 held the test twice (E0428), ejecting check-1352 and costing repair r275.
//! A DECISION: "at that place" is the hunk's base lines and [`NEAR`] lines either side as `staging` holds them, its own insertions
//! there included: git's merge lays a second copy only where the two sides' edits stand apart, and a copy anywhere further off may be
//! another use of the same lines.
//! ONE EXCEPTION, A WHOLE ITEM ANYWHERE (468 T270): in a `.rs` file a hunk that only inserts whole items ([`whole`]: its lines bar
//! the blank ones at either end opening at column 0 and closing on a `}` there, its braces balanced) is turned back too where
//! `staging` holds that block byte for byte anywhere in the file and the base nowhere - a second copy of a whole `fn`, `impl` or
//! `mod` is never another use of the same lines but a name defined twice (E0428). WHY: T265 left a test `staging` laid 4 or more
//! base lines from the fix-up's place to be laid twice.
//! ITEM BY ITEM (468 T272): a hunk inserting several items ([`items`]: cut after each `}` at column 0 that closes all it opened)
//! has each whole item `staging` so holds turned back alone and the rest carried, since git's `-U0` makes one hunk of a contiguous
//! insertion and a held item carried with its neighbors is the same E0428. WHY: T270 judged the hunk whole, so one held item of two
//! was laid again (lane-226's tier review, f296).

use std::path::Path;

use super::{git, indexed};

/// The base lines either side of a hunk read as its place (a GUESS knob: git's default context, 3 lines).
const NEAR: usize = 3;

/// One `@@ -a,b +c,d @@` hunk as gaps between lines: its base lines are `old.0..old.1`, its new lines `new.0..new.1` (0-based).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hunk {
    old: (usize, usize),
    new: (usize, usize),
}

/// `-a,b` (or `-a`, `b` 1) as its span: lines `a-1..a-1+b`, an empty one standing after line `a`.
fn span(side: &str) -> Option<(usize, usize)> {
    let (at, len) = side.split_once(',').unwrap_or((side, "1"));
    let (at, len): (usize, usize) = (at.parse().ok()?, len.parse().ok()?);
    let start = if len == 0 { at } else { at.checked_sub(1)? };
    Some((start, start + len))
}

/// The hunks of a `git diff -U0`'s output.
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

/// Base gap `g` as a gap of the other side, `before` or after the lines the other side inserted there; a gap inside a hunk's base
/// lines is that hunk's new start (`before`) or end.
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

/// The lines `added` bar the blank ones at either end where they are whole Rust items (the module's doc), else None: the first
/// opening at column 0 and not on a `}`, the last a `}` at column 0, and the braces never closing more than they opened, all closed.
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

/// The lines `added` cut after each `}` at column 0 that closes every brace opened since the last cut (468 T272), each piece with
/// the blank lines before it, the rest after the last cut a piece of its own; None where the braces ever close more than they
/// opened (a hunk git slid to open on a `}`).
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

/// The lines of a pure insertion `added` in a Rust file the carry keeps once each whole item ([`items`], [`whole`]) the tip holds
/// anywhere and the base nowhere is left out, the blank lines before it with it; None where none is left out. Blank lines alone
/// left are left out too, the hunk turned back whole.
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

/// The fix-up's text `fix` with each of its hunks `mine` (base to fix) that the tip's text `tip` already holds at its place turned
/// back to the base's lines (the module's doc), and in a Rust file (`rust`) each inserting whole items the tip holds anywhere;
/// `theirs` the tip's hunks (base to tip). None where no hunk is so held.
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
        // 468 T270, T272: each whole item the tip laid anywhere, the base nowhere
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

/// The delta `delta` with each hunk `tip` already holds at its place left out ([`unheld`]): a commit on `delta`'s parent and the
/// paths so narrowed, or `delta` itself and none where no hunk is held or git fails.
pub(super) fn narrowed(clone: &Path, tip: &str, delta: &str) -> (String, Vec<String>) {
    narrow(clone, tip, delta).unwrap_or_else(|| (delta.to_owned(), Vec::new()))
}

/// [`narrowed`]: None where no hunk is held or git fails.
fn narrow(clone: &Path, tip: &str, delta: &str) -> Option<(String, Vec<String>)> {
    let parent = format!("{delta}^");
    let raw = git(
        clone,
        &["diff-tree", "-r", "--no-commit-id", &parent, delta],
    )
    .1;
    let dir = l7r_shared::tempdir::TempDir::new("l7r-lane-carry-stands");
    let index = dir.path().join("index");
    (indexed(clone, &index, &["read-tree", delta]).0 == Some(0)).then_some(())?;
    let text = |b: &str| git(clone, &["cat-file", "blob", b]).1;
    let diff = |a: &str, b: &str| {
        let args = ["diff", "-U0", "--no-ext-diff", "--no-color", a, b];
        hunks(&git(clone, &args).1)
    };
    let mut paths = Vec::new();
    // `:<mode> <mode> <blob> <blob> <status>\t<path>`, a file changed in place (`M`) on both sides alone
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
