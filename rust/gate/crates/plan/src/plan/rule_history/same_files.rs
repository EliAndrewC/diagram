// THE EARLIER ATTEMPTS AT THE SAME FILES, whatever rule they name: each entry, of any decision, whose text names a file that the work
// touches, or that cites a folder of measurements holding one of that name. WHY: a script that an earlier task measured with is met again
// under another rule, where neither the rule nor its citations lead to it (S2227's review was refused for such an entry, S1811's, found
// by `split.py`).
//
// A file is looked for by its name without its folders, since an entry writes it so. It finds few: 4 of 88 attempts that reviewers found
// left out in 25 tasks (2026-12-28). So it is shown, and refuses nothing.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::left_out::{line, Said};
use super::{of_tree, Entry, HOME};

// Names that every crate, decision or folder of measurements has, which tell nothing of the work.
const COMMON: [&str; 14] = [
    "mod.rs",
    "tests.rs",
    "lib.rs",
    "main.rs",
    "results.md",
    "why.md",
    "output.txt",
    "CLAUDE.md",
    "README.md",
    "history.md",
    "ident.json",
    "refs.json",
    "Cargo.toml",
    "Makefile",
];

static FOLDER: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?:docs/process/[A-Z0-9_]+/)?measurements/[\w./-]*\w")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The names of `files` to look for. A task's own records and a decision's pages are no part of the work's code.
fn names(files: &[String]) -> BTreeSet<&str> {
    let of = |f: &&String| !f.starts_with("specs/") && !f.contains("/history/");
    let own = files.iter().filter(of).filter_map(|f| f.rsplit('/').next());
    own.filter(|n| n.contains('.') && !COMMON.contains(n))
        .collect()
}

// Does `text` name the file `name`, and not one whose name only ends or opens with it?
fn told(text: &str, name: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || "_-".contains(c));
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        !part(before) && before != Some('.') && !part(text[at + name.len()..].chars().next())
    })
}

// The names of the files in the folders of measurements that `e` cites.
fn measured(root: &Path, e: &Entry) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if !e.text.contains("measurements/") {
        return out;
    }
    for cited in FOLDER.find_iter(&e.text).map_while(Result::ok) {
        let mut at = root.join(cited.as_str());
        if cited.as_str().starts_with("measurements") {
            at = root.join(HOME).join(&e.ident).join(cited.as_str());
        }
        let found = std::fs::read_dir(at).into_iter().flatten().flatten();
        out.extend(found.map(|f| f.file_name().to_string_lossy().into_owned()));
    }
    out
}

// The entries that name one of `files`, newest first, but those of `task` itself and those that `said` names: a line each, and the file.
pub(in crate::plan) fn same_files(
    root: &Path,
    files: &[String],
    said: (&str, &str),
) -> Vec<String> {
    let names = names(files);
    if names.is_empty() {
        return Vec::new();
    }
    let entries = of_tree(root);
    let said = Said::new(said);
    let open = entries.iter().filter(|e| said.leaves_out(e));
    open.filter_map(|e| {
        let name = names.iter().find(|n| told(&e.text, n)).or_else(|| {
            let held = measured(root, e);
            names.iter().find(|n| held.contains(**n))
        })?;
        Some(format!("{} [{name}]", line(e)))
    })
    .collect()
}

#[cfg(test)]
mod tests;
