// WHAT CHANGES COMMENTS AND DOCUMENTS ALONE, shared by those that ask it, two above all: `rust comments`, which lets `make
// builder-checks` compile nothing (the rustc crate's `comments.rs`, where each file kind's reason is), and the hand-in from a
// light builder's tree, which compiles nothing and so hands in nothing else
// (`rust/gate/crates/land_hand_in/src/hand_in/light.rs`).

use std::path::Path;

use karo_text::builder_pool;
use karo_text::names::own;

use super::{opener, strip};
use karo_gate_core::plan::git_line;
use karo_gate_core::record::repo::cat_blobs;

// Where a hand-in's scratch commit is kept while it stands, `<feature>-<task>` after it.
pub const HAND_IN_REFS: &str = "refs/karo/hand-in/";

// The commit the work of the held pool tree at `tree` is read against, each caller taking its merge base with HEAD: HEAD itself
// while a hand-in of one of its tasks stands stopped, else the start the registry records; none where it records neither. A
// stopped hand-in leaves the work uncommitted on `staging`'s tip with the recorded start as it was, so read from that start
// every commit `staging` gained since would count as the tree's own.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
#[must_use]
pub fn work_base(common: &Path, tree: &Path) -> Option<String> {
    let stands = |feature: &str, task: &str| {
        let (f, t) = own(feature, task);
        let name = format!("{HAND_IN_REFS}{f}-{t}");
        !git_line(tree, &["rev-parse", "-q", "--verify", &name]).is_empty()
    };
    let stopped = builder_pool::read(common)
        .iter()
        .filter(|held| held.tree == tree)
        .any(|held| held.tasks.iter().any(|t| stands(&held.feature, t)));
    if stopped {
        return Some(git_line(tree, &["rev-parse", "HEAD"]));
    }
    builder_pool::started(common, tree).map(|at| at.base)
}

// Is `path` a file whose comments open `#` - a shell file, a Makefile, a TOML or YAML file - by the table the close-out's scope
// reads ([`opener`])?
pub(super) fn hashed(path: &str, text: &str) -> bool {
    opener(path, &|| Some(text.to_owned())) == Some("#")
}

// The lines of such a file that are neither blank nor a `#` comment, in order: a `#!` line, and a blank or `#` line after one ending
// `\` (a command it continues), kept as code.
pub(super) fn uncommented(text: &str) -> Vec<&str> {
    let (mut before, mut out) = ("", Vec::new());
    for line in text.lines() {
        let t = line.trim_start();
        let said = t.is_empty() || (t.starts_with('#') && !t.starts_with("#!"));
        if !said || before.trim_end().ends_with('\\') {
            out.push(line);
        }
        before = line;
    }
    out
}

// Is `path` a document though it is no `.md`: a data file, a page, a saved output or a patch under `docs/`, `specs/` or the tools' logs, or a script a
// saved measurement ran? No crate
// compiles one in, and a test that reads one runs at the promotion, as for a `.md`. It is told by where it stands and what kind of
// file it is, never by its name: a list of names calls each new record code until a light tree is turned back for writing it.
// `.settings/` is left out, since the tools are configured by it; a Rust source or a manifest is read as it is anywhere.
pub(super) fn document(path: &str) -> bool {
    if data(path) {
        return karo_text::logs_dir::holds(path)
            || (path.starts_with("docs/") || path.starts_with("specs/"))
                && !karo_text::settings_dir::holds(path);
    }
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    matches!(ext, Some("py" | "sh")) && measured(path)
}

// Is `path` by its kind a data file, a page, a saved output or a patch?
fn data(path: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    matches!(
        ext,
        Some(
            "json"
                | "jsonl"
                | "txt"
                | "tsv"
                | "csv"
                | "log"
                | "html"
                | "out"
                | "err"
                | "patch"
                | "diff"
        )
    )
}

// The folders of the research record that hold one file for each thing recorded: a page kept, a work cited, a question, a glossary term;
// and whether such a file may lie directly in the folder, its name opening with its number. Code finds these entries by reading the
// folder, and no crate compiles one in. A table or a frame that code opens by its name is no entry: `research/contents.json` and the map
// data's `choices.json` lie in none of the folders, `gm-copies.json` and `_front.html` directly in one whose entries lie a folder below.
static COLLECTIONS: karo_project::Kept<[(&str, bool); 4]> = karo_project::Kept::new(|| {
    [
        ("research/archive/", false),
        ("research/sources/", false),
        ("research/questions/", true),
        (
            karo_text::data_dir::path("interactive/assets/glossary/"),
            true,
        ),
    ]
});

// The last of those folders: one term a file, whose entries are no code at all.
#[must_use]
pub fn terms() -> &'static str {
    COLLECTIONS[3].0
}

// Is `path` a data file that is an entry of one of those folders? Moved from one place there to another with its text unchanged, it is no
// change of code; gone, it is still a deletion ([`super::deletes::read`]).
pub(super) fn filed(path: &str) -> bool {
    let named = karo_text::data_dir::named(path);
    let entry = |(dir, direct): &(&str, bool)| {
        named.strip_prefix(dir).is_some_and(|rest| {
            rest.contains('/') || *direct && rest.starts_with(|c: char| c.is_ascii_digit())
        })
    };
    data(path) && COLLECTIONS.iter().any(entry)
}

// Is `path` a data file of the research record: a page, its notes and originals, a source, a glossary term, or a table or log that stands
// with them? The record is documentation, so its text written or changed is a document's; a file of it that goes is a deletion, since
// code opens some of the tables by name.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
#[must_use]
pub fn of_record(path: &str) -> bool {
    data(path) && (path.starts_with("research/") || filed(path))
}

// Is `path` research data that names files without any code opening them by it: a file of those folders, or a log of past work, one
// row for each act (`research/source-attempts.jsonl`)?
pub(super) fn recorded(path: &str) -> bool {
    filed(path) || path.starts_with("research/") && path.ends_with(".jsonl")
}

// Does `path` stand under a process decision's own `measurements/`, or in a measurement saved elsewhere?
fn measured(path: &str) -> bool {
    karo_text::measurements::unit(path).is_some()
        || path
            .strip_prefix("docs/process/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(ident, rest)| !ident.is_empty() && rest.starts_with("measurements/"))
}

// The citation baseline (`check process-idents`' own, which `make builder-checks` runs whatever this says).
const BASELINE: &str = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";

// Does `new` hold only lines of `old`, in its order - rows taken out and nothing else? A file gone or emptied is no prune.
fn pruned(old: &str, new: &str) -> bool {
    let mut was = old.lines();
    !new.is_empty() && new.lines().all(|row| was.any(|o| o == row))
}

// Is the change of `path` from `old` to `new` comments or documents alone (either side empty where the file is new or gone)?
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
#[must_use]
pub fn comments_only(path: &str, old: &str, new: &str) -> bool {
    if karo_text::settings_dir::named(path) == BASELINE {
        return pruned(old, new);
    }
    Path::new(path).extension().is_some_and(|e| e == "md")
        || document(path)
        || same_code(path, old, new)
}

// Is a source file the same from `old` to `new` once its comments are taken out? False for a kind of file with no `//` or `#`
// comment form, a `.md` among them. A conversion's close-out asks this of each file it may touch by its comments alone.
#[must_use]
pub fn same_code(path: &str, old: &str, new: &str) -> bool {
    if Path::new(path).extension().is_some_and(|e| e == "rs") {
        return matches!((strip(old), strip(new)), (Some(a), Some(b)) if a == b);
    }
    (hashed(path, old) || hashed(path, new)) && uncommented(old) == uncommented(new)
}

// The paths of `files` whose change in the tree at `root` since commit `from` is more than comments or documents, in their order; a
// file that is no text is one. The old texts are read by one git process: a hand-in asks this of a tree's kept greens in turn, and one a
// file held 491 T32's for 26 minutes over some 57,000 files (2026-12-24).
pub fn more_than<'a>(
    root: &Path,
    from: &str,
    files: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let files: Vec<&str> = files.into_iter().collect();
    let objects: Vec<String> = files.iter().map(|p| format!("{from}:{p}")).collect();
    let plain = |path: &str, old: &str| {
        let new = std::fs::read(root.join(path)).unwrap_or_default();
        // what is no text is read with this mark in place of its bytes
        !old.contains(char::REPLACEMENT_CHARACTER)
            && String::from_utf8(new).is_ok_and(|new| comments_only(path, old, &new))
    };
    files
        .iter()
        .zip(cat_blobs(root, &objects))
        .filter(|(p, old)| !plain(p, old))
        .map(|(p, _)| (*p).to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
