//! `check process-idents --refs <IDENT>`, `make process-refs IDENT=` (feature 483 T06; spec US5 scenario 8, FR-017, SC-011; plan
//! D10): an ident's references, printed on demand from the files and written nowhere, in place of a hand-kept list in why.md.
//!
//! Three lists, a line each: every `PROCESS:` citation of the ident (`cite.rs`'s reader: file, line, the line as written); every
//! tracked file outside `docs/process/<IDENT>/` naming it as a whole word (`git grep -l -w`); and what the ident's own tracked files
//! name - each path `git ls-files` holds (a tracked file, or a directory holding one), written from the tree's top and outside its
//! own directory, and each feature and task id, `<three digits> T<digits>` - with the file naming it. An ident with no directory
//! exits 2.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{cite, place, DIR};
use crate::checks::{git_z, Outcome};

/// A feature and task id, `461 T148` (plan D10's choice of pattern).
static ID: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\b(\d{3}) T(\d+)\b").unwrap_or_else(|e| unreachable!("{e}"))
});

/// One reference an ident's own file names: a tracked path, or a feature and task id sorted by its numbers, `461 T9` before `461 T10`,
/// and printed as written.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    Path(String),
    Id(u32, u32, String),
}

impl std::fmt::Display for Named {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path(p) => f.write_str(p),
            Self::Id(.., written) => f.write_str(written),
        }
    }
}

/// The tracked paths of the tree at `root`: each file and each directory holding one.
fn tracked(root: &Path) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for file in git_z(root, &["ls-files", "-z"]).unwrap_or_default() {
        let mut at = file.as_str();
        while let Some((dir, _)) = at.rsplit_once('/') {
            all.insert(dir.to_owned());
            at = dir;
        }
        all.insert(file);
    }
    all
}

/// What `text` names: each word holding a `/` that is a tracked path outside `own`, a trailing `/` or `.` dropped, and each id.
fn names(text: &str, paths: &BTreeSet<String>, own: &str) -> BTreeSet<Named> {
    let mut out = BTreeSet::new();
    let word = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    for w in text.split(|c: char| !word(c)) {
        let w = w.trim_end_matches(['.', '/']);
        if w.contains('/')
            && paths.contains(w)
            && !w.starts_with(own)
            && w != own.trim_end_matches('/')
        {
            out.insert(Named::Path(w.to_owned()));
        }
    }
    for caps in ID.captures_iter(text).map_while(Result::ok) {
        let num = |i: usize| caps.get(i).and_then(|m| m.as_str().parse().ok());
        if let (Some(feature), Some(task), Some(all)) = (num(1), num(2), caps.get(0)) {
            out.insert(Named::Id(feature, task, all.as_str().to_owned()));
        }
    }
    out
}

/// A list's lines under its heading, `none` where it is empty.
fn list(out: &mut String, heading: &str, lines: &[String]) {
    let _ = writeln!(out, "{heading}:");
    if lines.is_empty() {
        out.push_str("  none\n");
    }
    for line in lines {
        let _ = writeln!(out, "  {line}");
    }
}

/// `name`'s references in the tree at `root`.
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let own = place(name);
    if !super::super::process_coverage::ledger::ident_form(name) || !root.join(&own).is_dir() {
        return Outcome::usage(&format!(
            "check-process-idents: {name} has no directory {own} - name an ident that stands (ls {DIR}/)\n"
        ));
    }
    let cited: Vec<String> = cite::read(root)
        .into_iter()
        .filter(|c| c.names.iter().any(|n| n == name))
        .map(|c| {
            let text = std::fs::read_to_string(root.join(&c.path)).unwrap_or_default();
            let line = text.lines().nth(c.line - 1).unwrap_or("").trim();
            format!("{}:{}: {line}", c.path, c.line)
        })
        .collect();
    let exclude = format!(":(exclude){own}");
    let named = git_z(
        root,
        &[
            "grep", "-l", "-z", "-w", "-F", "-e", name, "--", ".", &exclude,
        ],
    )
    .unwrap_or_default();
    let paths = tracked(root);
    let mut referenced = Vec::new();
    for file in git_z(root, &["ls-files", "-z", "--", &own]).unwrap_or_default() {
        let Ok(text) = std::fs::read_to_string(root.join(&file)) else {
            continue;
        };
        for n in names(&text, &paths, &own) {
            referenced.push(format!("{file}: {n}"));
        }
    }
    let mut out = String::new();
    list(&mut out, "cited by", &cited);
    list(&mut out, "named by", &named);
    list(&mut out, "names", &referenced);
    let _ = writeln!(
        out,
        "check-process-idents: {name} - {} citation(s), {} file(s) naming it outside {own}, {} reference(s) in its own tracked files; read now from the files, nothing written",
        cited.len(),
        named.len(),
        referenced.len()
    );
    Outcome::out(out)
}
