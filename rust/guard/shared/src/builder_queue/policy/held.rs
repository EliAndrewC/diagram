//! THE HELD TREES' PATHS (470 T27, found 2026-12-02): the overlap rule (T297) held back a READY entry only from the ENTRIES in
//! flight, so a held tree whose task no queue line names held nothing back, and an unlisted task was checked against nothing. Features
//! 467 to 474 had no queues, so on 2026-12-01/02 six 467 shell-walk tasks (T12, T13, T14, T18, T19, T20) and T37/T38 edited
//! `rust/guard/shared/src/tree*` in parallel, and 5 of the night's 8 regressions came from that crate (467 T40, T45, T50, T52, T53:
//! file size, rustfmt, lint, a regex limit, an argument-count compile break). Here every piece of work but a lane repair is checked
//! against EVERY held builder's tree, by the module's overlap rule ([`super::super::overlap`]), and passed over where it overlaps one.
//!
//! WHOSE PATHS: a queue entry's are its `crates=` and `files=`, its author's; a task no queue line names has the paths its box line
//! names ([`named`]) - a path under a Rust crate's `src/` or `tests/` widened to the crate's directory, since the night's regressions
//! were crate-wide (a format, a lint, a compile break), any other repository path as written up to a glob. A held tree's paths are its
//! in-flight entry's, else its tasks' lines'. Work whose paths are none (a measurement entry, a line naming no path) overlaps nothing,
//! as T297's measurement does: the brief records no crate (its CHECKS line leaves `CRATE=` to the builder), so a line is all there is.
//!
//! A lane repair is never held back: it is the lane's own entry, answered by the task's own builder.
// GUARD_EDIT_OK: feature 470 T27 - work checked against every held tree by the paths its line names

use std::collections::BTreeMap;
use std::path::Path;

use super::super::{overlap, Entry, State};
use super::{boxes, dir_of, Board, Source, Tree, Work};

/// The repository's top directories a path in a line starts with ([`super::bundle`]'s list).
const TOPS: [&str; 11] = [
    "rust/",
    "scripts/",
    "tests/",
    "dev/",
    "docs/",
    "specs/",
    "l7r/",
    "pool/",
    "research/",
    ".claude/",
    ".specify/",
];

/// THE PATHS A BOX LINE NAMES (the module's doc), in the line's order, each once.
#[must_use]
pub fn named(line: &str) -> Vec<String> {
    let edge = |c: char| {
        matches!(
            c,
            '(' | ')' | '`' | '\'' | '"' | ',' | ';' | ':' | '.' | '[' | ']'
        )
    };
    let mut out: Vec<String> = Vec::new();
    for word in line.split_whitespace() {
        let word = word.trim_matches(edge);
        let word = word.split('*').next().unwrap_or_default();
        let word = word.trim_end_matches('/');
        if !TOPS
            .iter()
            .any(|t| word.len() > t.len() && word.starts_with(t))
        {
            continue;
        }
        let parts: Vec<&str> = word.split('/').collect();
        let at = parts.iter().position(|p| *p == "src" || *p == "tests");
        let path = match at {
            Some(i) if word.starts_with("rust/") && i > 1 => parts[..i].join("/"),
            _ => word.to_owned(),
        };
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// The open box lines of each feature asked, by key, read once.
struct Lines<'a> {
    clone: &'a Path,
    reads: &'a super::super::Reads,
    by_key: BTreeMap<String, Vec<(String, String)>>,
}

impl Lines<'_> {
    /// The paths the box lines of `tasks` in the feature keyed `key` name.
    fn of(&mut self, key: &str, tasks: &[String]) -> Vec<String> {
        let (clone, reads) = (self.clone, self.reads);
        let open = self.by_key.entry(key.to_owned()).or_insert_with(|| {
            dir_of(clone, key)
                .as_deref()
                .map(|d| boxes(d, reads).0)
                .unwrap_or_default()
        });
        let mut out = Vec::new();
        for (id, title) in open.iter().filter(|(id, _)| tasks.contains(id)) {
            for p in named(&format!("- [ ] {id} {title}")) {
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        out
    }
}

/// `paths` as an entry, so [`overlap`] reads them.
fn as_entry(paths: Vec<String>) -> Entry {
    Entry {
        files: paths,
        ..Entry::default()
    }
}

/// THE WORK NO HELD TREE OVERLAPS: `work` less each piece but a lane repair that overlaps a held builder's tree of `held` (the
/// module's doc), `boards` the queues read and `clone` the clone whose features' lines are read, through the ranking's `reads`.
pub fn unclash(
    work: &mut Vec<Work>,
    clone: &Path,
    reads: &super::super::Reads,
    held: &[Tree],
    boards: &[Board],
) {
    let mut lines = Lines {
        clone,
        reads,
        by_key: BTreeMap::new(),
    };
    let flying = |t: &Tree| {
        let b = boards.iter().find(|b| b.key == t.feature)?;
        b.entries.iter().zip(&b.states).find_map(|(e, s)| {
            let ours = e.tasks.iter().any(|x| t.tasks.contains(x));
            (ours && matches!(s, State::InFlight(_))).then(|| e.clone())
        })
    };
    let trees: Vec<(&Tree, Entry)> = held
        .iter()
        .filter(|t| !t.free() && !t.reserved())
        .map(|t| {
            let e = flying(t).unwrap_or_else(|| as_entry(lines.of(&t.feature, &t.tasks)));
            (t, e)
        })
        .collect();
    if trees.is_empty() {
        return;
    }
    let mut paths_of = |w: &Work| -> Option<Entry> {
        match w.source {
            Source::Repair(_) => None,
            Source::Entry(line) => boards
                .iter()
                .find(|b| b.key == w.key)?
                .entries
                .iter()
                .find(|e| e.line == line)
                .cloned(),
            Source::Unlisted(_) => Some(as_entry(lines.of(&w.key, &w.tasks))),
        }
    };
    work.retain(|w| {
        let Some(mine) = paths_of(w) else {
            return true;
        };
        // a tree held for this very work is no clash: its own entry or task is never offered beside it anyway
        let other = |t: &&(&Tree, Entry)| {
            !(t.0.feature == w.key && t.0.tasks.iter().any(|x| w.tasks.contains(x)))
        };
        !trees
            .iter()
            .filter(other)
            .any(|(_, e)| overlap(&mine, e).is_some())
    });
}
