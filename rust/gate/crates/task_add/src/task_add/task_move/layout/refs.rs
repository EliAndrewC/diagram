// THE REFERENCES BY PATH OF THE WHOLE TREE MADE NUMBERS, by the one reading a landing's conversion has (`features::numbered`). Left as
// written: the records it leaves, every closed feature's text, and the files whose own code or words are the pattern of a path.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_core::split_doc::BAR;
use l7r_records::features::lookup::{read_in, Unit};
use l7r_records::features::numbered::{kind, text as numbered};

use crate::write_file;

// The files that state where features stand, whose paths are their subject: the lookup, the reader and the check of references, the move, and the
// sparse checkout's pattern (498 FR-007, SC-004).
const PATTERNS: [&str; 6] = [
    "rust/guard/shared/records/src/features/lookup",
    "rust/guard/shared/records/src/features/numbered",
    "rust/guard/shared/records/src/features/spec_dir",
    "rust/gate/crates/checks/src/checks/spec_paths",
    "rust/gate/crates/task_add/src/task_add/task_move/layout",
    "scripts/take-tip.sh",
];

// The references of a tree, as the move leaves them.
#[derive(Debug, Default)]
pub(super) struct Refs {
    // the files written again
    pub written: usize,
    // `<file>:<line>: <reference>`: those whose file was not there before the move
    pub broken: Vec<String>,
    // those whose file was there before and is not after
    pub lost: Vec<String>,
    // `<file>`: the documents that a longer form of a reference took past the size bar, or further past it
    pub grown: Vec<String>,
}

// Each part of a list that the move took away, by its old path, with the old path of the list that holds its text now.
pub(super) type Gone = BTreeMap<String, String>;

// Whether the feature or file a path reference names is among `paths`, the files of a tree: a directory where one of them is in it.
fn stands(paths: &BTreeSet<String>, name: &str, file: &str, folders: &[&str]) -> bool {
    folders.iter().any(|folder| {
        let at = format!("specs/{folder}{name}/{file}");
        let at = at.trim_end_matches('/');
        let under = format!("{at}/");
        paths.contains(at)
            || paths
                .range(under.clone()..)
                .next()
                .is_some_and(|p| p.starts_with(&under))
    })
}

// `body`, the text of `path`, with its references to a part gone made ones to its list.
pub(super) fn relisted(body: &str, gone: &Gone) -> String {
    let mut out = body.to_owned();
    if !out.contains("specs/") {
        return out; // each part's path begins so, and most files name none
    }
    for (part, list) in gone {
        if out.contains(part.as_str()) {
            out = out.replace(part, list);
        }
    }
    out
}

impl Refs {
    // Each path reference in `body`, the text of `path` as it was, looked for among the files `before` the move and `after` it.
    pub(super) fn judge(
        &mut self,
        path: &str,
        body: &str,
        (before, after): (&BTreeSet<String>, &BTreeSet<String>),
    ) {
        for (n, line) in body
            .lines()
            .enumerate()
            .filter(|(_, l)| l.contains("specs/"))
        {
            for word in line.split(|c: char| c.is_whitespace() || "`'\"()[]<>,;|".contains(c)) {
                let word = word.split('#').next().unwrap_or_default();
                let word = word.trim_end_matches(['.', ':']).trim_end_matches("/*");
                let Some(read) = read_in(word) else { continue };
                let Unit::Feature(name) = read.unit else {
                    continue;
                };
                if word.contains(['*', '{', '$']) {
                    continue;
                }
                let file = read.file.split(':').next().unwrap_or_default();
                let said = format!("{path}:{}: {word}", n + 1);
                if !stands(before, name, file, &[""]) {
                    self.broken.push(said);
                } else if !stands(after, name, file, &["open/features/", "closed/features/"]) {
                    self.lost.push(said);
                }
            }
        }
    }
}

// Every file of `after`, the paths from `root` once the features stand in their folders, but those `done` answers for, whose references the move
// has turned already, with its references by path made numbers; `before` are the paths of the old layout.
//
// # Errors
// A file that cannot be written.
pub(super) fn all(
    root: &Path,
    (before, after): (&BTreeSet<String>, &BTreeSet<String>),
    done: &dyn Fn(&str) -> bool,
    shared: &dyn Fn(&str) -> bool,
    gone: &Gone,
    refs: &mut Refs,
) -> Result<(), String> {
    for path in after {
        let left =
            path.starts_with("specs/closed/") || PATTERNS.iter().any(|p| path.starts_with(p));
        let Some(kind) = kind(path).filter(|_| !left && !done(path)) else {
            continue;
        };
        let at = root.join(path);
        if !std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_file()) {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(&at) else {
            continue; // no text
        };
        let listed = relisted(&body, gone);
        let new = numbered(&listed, kind, shared, &|_, _| false);
        if new != body {
            refs.judge(path, &listed, (before, after));
            write_file(&at, new.as_bytes())?;
            refs.written += 1;
            if path.ends_with(".md") && new.len() > BAR.max(body.len()) {
                let (was, now) = (body.len(), new.len());
                refs.grown
                    .push(format!("{path}, {was} bytes and then {now}"));
            }
        }
    }
    Ok(())
}
