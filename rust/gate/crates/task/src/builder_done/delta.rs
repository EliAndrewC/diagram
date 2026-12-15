//! THE HAND-IN READS ITS OWN DELTA (468 T151) for the two defects the lane's fix-ups carried into the tier review that no check of
//! theirs could see - the tests, the lint, the format, the coverage and the line bar all pass them:
//!
//! - AN ITEM INSERTED UNDER ANOTHER'S DOC COMMENT ([`displaced`]): a new `fn` put between an existing item's `///` lines and that
//!   item, so the doc now documents the new item and the old one has none (f176 in lane-124's fix-up ee42b338c8, again as f183 in
//!   lane-125's 48c4a2da2d). Measured over develop's 4,895 commits since 2026-11-15 (the rule as written here): 8 commits did it,
//!   all 8 real, 2 of them found by a review;
//! - A SCRATCH FILE AT THE REPOSITORY'S ROOT ([`stray`]): a builder's marker or log written by a relative path into its tree (f211,
//!   lane-160's fix-up f216bf13f9 committed another task's empty `468-t147-done.log`). Every root file added since 2026-11-01 that
//!   was no project file was one of three such: `468-t147-done.log`, `.git-468-t133-done.log` and `l7r-guard-permits.jsonl`.
//!
//! Both are asked in [`super::unfit`], so a fix-up's hand-in (`land`'s `hand_in/fixup.rs`, `Found::unfit`) and a builder's alike are
//! refused with nothing done. Of the 12 findings the tier review filed as a fix-up's own from 2026-12-03 to 2026-12-04, these catch 3
//! (f176, f183, f211); the rest are a judgment only a review makes. The accounting of each is 468 T151's commit message
//! (`git log --grep="^468 T151:"`), its task line's 15 reconciled in repair r214's: the 3 beyond the 12 (f171, f172,
//! f173, 468 T100-T102) were lane-123's batch findings its fix-up 3c310de61b left open, not defects that fix-up introduced.

use std::path::Path;

use l7r_gate_core::comment_form;

/// What starts a Rust item, after any `pub`, `pub(...)` and qualifier.
const ITEMS: [&str; 10] = [
    "fn ",
    "struct ",
    "enum ",
    "impl",
    "mod ",
    "trait ",
    "type ",
    "const ",
    "static ",
    "macro_rules!",
];

/// Whether `line` starts an item (not an attribute, a doc line or a statement).
fn item(line: &str) -> bool {
    let mut rest = line.trim_start();
    if let Some(after) = rest.strip_prefix("pub") {
        rest = after
            .strip_prefix('(')
            .map_or(after, |a| a.split_once(')').map_or(a, |(_, r)| r));
        rest = rest.trim_start();
    }
    for word in ["async ", "unsafe ", "extern \"C\" "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    ITEMS.iter().any(|k| rest.starts_with(k))
}

// Each `.rs` file of `diff` (`git diff -U1` text) where a run of added lines directly under an unchanged comment line (477 T576: any form) holds a new
// item and ends at an unchanged line, said as "<path>: the doc comment <line> now stands on the inserted <item>". A doc line, an
// attribute added on the old item, or the old item's own line rewritten (a removed line breaks the run) is none.
pub(super) fn displaced(diff: &str) -> Vec<String> {
    let lines: Vec<&str> = diff.lines().collect();
    let mut file = "";
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(path) = line.strip_prefix("+++ ") {
            file = path.strip_prefix("b/").unwrap_or(path);
            continue;
        }
        let Some(doc) = line
            .strip_prefix(' ')
            .map(str::trim)
            .filter(|l| comment_form::text(l).is_some() && !l.starts_with("//!"))
        else {
            continue;
        };
        if Path::new(file).extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let run: Vec<&str> = lines[i + 1..]
            .iter()
            .map_while(|l| l.strip_prefix('+').filter(|_| !l.starts_with("+++ ")))
            .collect();
        let after = lines
            .get(i + 1 + run.len())
            .is_some_and(|l| l.starts_with(' '));
        let first = run
            .iter()
            .map(|l| l.trim())
            .find(|l| comment_form::text(l).is_none() && !l.starts_with("#["));
        if let Some(new) = first.filter(|l| after && item(l)) {
            found.push(format!(
                "{file}: the doc comment `{doc}` now stands on the inserted `{new}`"
            ));
        }
    }
    found
}

/// Whether `name`, a root file's, has a scratch file's shape: a log (`.log`, `.jsonl`) or a builder's `<feature>-t<n>-` prefix.
fn scratch(name: &str) -> bool {
    if Path::new(name)
        .extension()
        .is_some_and(|e| e == "log" || e == "jsonl")
    {
        return true;
    }
    name.match_indices("-t").any(|(at, _)| {
        let digits: String = name[at + 2..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        at > 0
            && name[..at].ends_with(|c: char| c.is_ascii_digit())
            && !digits.is_empty()
            && name[at + 2 + digits.len()..].starts_with('-')
    })
}

/// The directories at the repository's root that hold only scratch (477 T457): a new file under one is a builder's output redirected
/// by a relative path into its tree (483 T54's hand-in 2fd9ab81de committed `scratchpad/483-t54-done.log`). By directory, not by
/// name: measurement records below the root carry the `<feature>-t<n>-` prefix as work. No tracked path stood under any of them but
/// that log (2026-12-13), so none refuses work.
const SCRATCH_DIRS: [&str; 3] = ["scratchpad/", "scratch/", "tmp/"];

/// The new files (`changed`'s untracked or added paths) that are scratch: at the repository's root with a scratch file's shape, or
/// anywhere under a root scratch directory ([`SCRATCH_DIRS`]).
pub(super) fn stray(changed: &[(String, String)]) -> Vec<String> {
    changed
        .iter()
        .filter(|(xy, path)| {
            (xy == "??" || xy.starts_with('A'))
                && (!path.contains('/') && scratch(path)
                    || SCRATCH_DIRS.iter().any(|d| path.starts_with(d)))
        })
        .map(|(_, path)| path.clone())
        .collect()
}
