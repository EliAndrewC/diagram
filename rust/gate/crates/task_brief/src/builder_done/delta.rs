// The hand-in reads its own delta for two defects that the tests, the lint, the format, the coverage and the line bar all pass:
//
// - an item inserted under another's doc comment ([`displaced`]): a new `fn` put between an existing item's comment and that item, so
//   that the doc now documents the new item and the old one has none;
// - a scratch file in the tree ([`stray`]): a builder's marker or log written there by a relative path.
//
// Both are asked in [`super::unfit`], so a batch's fix-up and a builder's hand-in alike are refused with nothing done.

use std::path::Path;

use karo_base::diff::{rows, Row};
use karo_gate_comments::comment_form;
use karo_text::names::STANDALONE;

// What starts a Rust item, after any `pub`, `pub(...)` and qualifier.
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

// Whether `line` starts an item (not an attribute, a doc line or a statement).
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

// Each `.rs` file of `diff` (`git diff -U1` text) where a run of added lines directly under an unchanged comment line, of any form,
// holds a new item and ends at an unchanged line, said as "<path>: the doc comment <line> now stands on the inserted <item>". A doc
// line, an attribute added on the old item, or the old item's own line rewritten (a removed line breaks the run) is none.
pub(super) fn displaced(diff: &str) -> Vec<String> {
    let lines: Vec<Row> = rows(diff).collect();
    let mut file = "";
    let mut found = Vec::new();
    for (i, row) in lines.iter().enumerate() {
        let doc = match row {
            Row::New(path) => {
                file = path.unwrap_or_default();
                continue;
            }
            Row::Kept(text) => text.trim(),
            _ => continue,
        };
        if comment_form::text(doc).is_none() {
            continue;
        }
        if Path::new(file).extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let run: Vec<&str> = lines[i + 1..]
            .iter()
            .map_while(|row| match row {
                Row::Added(_, text) => Some(*text),
                _ => None,
            })
            .collect();
        let after = matches!(lines.get(i + 1 + run.len()), Some(Row::Kept(_)));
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

// Whether `name`, a root file's, has a scratch file's shape: a log (`.log`, `.jsonl`) or a builder's `<feature>-t<n>-` or
// `standalone-s<n>-` prefix.
// PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused
fn scratch(name: &str) -> bool {
    if Path::new(name)
        .extension()
        .is_some_and(|e| e == "log" || e == "jsonl")
    {
        return true;
    }
    let numbered = |mark: &str, whose: &dyn Fn(&str) -> bool| {
        name.match_indices(mark).any(|(at, _)| {
            let rest = &name[at + mark.len()..];
            let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
            whose(&name[..at]) && after.len() < rest.len() && after.starts_with('-')
        })
    };
    numbered("-t", &|f| f.ends_with(|c: char| c.is_ascii_digit()))
        || numbered("-s", &|f| f.ends_with(STANDALONE))
}

// The directories at the repository's root that hold only scratch: a new file under one is a builder's output redirected by a relative
// path into its tree. They are told by directory and not by name, because measurement records below the root carry the
// `<feature>-t<n>-` prefix as work. No tracked work stands under any of them.
// PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused
const SCRATCH_DIRS: [&str; 3] = ["scratchpad/", "scratch/", "tmp/"];

// The new files (`changed`'s untracked or added paths) that are scratch: at the repository's root with a scratch file's shape, or
// anywhere under a root scratch directory ([`SCRATCH_DIRS`]).
// PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused
pub(super) fn stray(changed: &[(String, String)]) -> Vec<String> {
    changed
        .iter()
        .filter(|(xy, path)| {
            // ` A` is `git add -N`'s: named to the index, its content not yet there
            (xy == "??" || xy.contains('A'))
                && (!path.contains('/') && scratch(path)
                    || SCRATCH_DIRS.iter().any(|d| path.starts_with(d)))
        })
        .map(|(_, path)| path.clone())
        .collect()
}
