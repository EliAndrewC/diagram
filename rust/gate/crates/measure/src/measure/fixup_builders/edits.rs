//! WHETHER A CRATE'S `lint --fix` HAD ANYTHING NEW TO LINT (468 T266): each crate a fix-up builder's run lint-fixed, marked against
//! the same builder's last CLEAN `lint --fix` of that crate ([`super::transcript::Lint`]) by the edits its transcript shows between.
//!
//! WHY: 468 T264's `measure fixup-builders` counted 86.5 of 142.5 fix-up builder minutes in `lint --fix` steps and 14 runs again with
//! an earlier run's targets and crates, which cannot tell a fix iterated from waste; 468 T252 told them apart by hand for r273 alone
//! (`UNCHANGED` crates, 14.4 min). 468 T262 makes `lint --fix` skip a crate whose strict lint stands green, so its saving is the
//! UNCHANGED minutes this reads.
//!
//! - AN EDIT is an `Edit`, `MultiEdit`, `Write` or `NotebookEdit` call its result did not refuse, or a write the guards' shell walk
//!   (`l7r_shared::tree::walk`: `sed -i`, `perl -pi`, `cp`, `mv`, `tee`, a redirect, a git write that names a file) finds in a Bash
//!   call no hook blocked, at the call's stamp, under the builder's tree. A relative path is read from where the shell stood: the
//!   directory a foreground call's `cd` left, kept to the next call as the harness keeps it (r274 ran `cd .../lane/src && ...` and
//!   then a bare `sed -i ... wake/pair/tests.rs`), the tree's top again where it left the tree.
//! - It BELONGS to the crate whose directory is the longest that holds it, among the crates the builder lint-fixed and those they
//!   build on.
//! - A crate's lint is FIRST with no earlier clean lint of it ending by its start; CHANGED where an edit of its own falls from that
//!   clean lint's start to its own; else UNCHANGED - with `dep` where an edit of a crate it builds on (its manifests' `path`
//!   dependencies, every table, followed through) falls there, since a lint's kept key reads a dependency's interface
//!   (`rustc/kept.rs`), so its skip is the lower figure and UNCHANGED as a whole the upper.
//! - Not seen, so an UNCHANGED may hide one: a file a make target writes (its own place is the tree), a git write of the whole tree
//!   (`git checkout .`, `git apply`), and a hand-in's carry onto a moved base. Seen but not a change to a kept key: an edit of a
//!   comment alone (a lint key reads code, `kept.rs`'s `BY_CODE`), so a CHANGED may be one T262 would skip.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use super::transcript::{at, results, Lint};

/// The tools whose call edits the file its input names.
const EDITORS: [&str; 4] = ["Edit", "MultiEdit", "Write", "NotebookEdit"];

/// The edits of a transcript under `tree`, in order: each call's stamp and the path from the tree's top.
#[must_use]
pub fn edits(rows: &[Value], tree: &str) -> Vec<(f64, String)> {
    let said = results(rows);
    let top = format!("{}/", tree.trim_end_matches('/'));
    let mut cwd = tree.to_owned();
    let mut out = Vec::new();
    for r in rows.iter().filter(|r| r["type"] == "assistant") {
        let Some(t) = at(r) else { continue };
        for c in r["message"]["content"].as_array().into_iter().flatten() {
            let name = c["name"].as_str().unwrap_or_default();
            let s = said.get(c["id"].as_str().unwrap_or_default());
            let paths: Vec<String> = if EDITORS.contains(&name) {
                if s.is_none_or(|s| s.error) {
                    continue;
                }
                let input = &c["input"];
                input["file_path"]
                    .as_str()
                    .or_else(|| input["notebook_path"].as_str())
                    .map(str::to_owned)
                    .into_iter()
                    .collect()
            } else if name == "Bash" && !s.is_some_and(|s| s.blocked) {
                let command = c["input"]["command"].as_str().unwrap_or_default();
                let walk = l7r_shared::tree::walk(command, Some(&cwd), tree, "");
                if c["input"]["run_in_background"] != true {
                    cwd = walk
                        .final_dir
                        .filter(|d| d == tree || d.starts_with(&top))
                        .unwrap_or_else(|| tree.to_owned());
                }
                walk.targets.into_iter().filter_map(|w| w.path).collect()
            } else {
                continue;
            };
            out.extend(
                paths
                    .iter()
                    .filter_map(|p| p.strip_prefix(&top))
                    .map(|p| (t, p.to_owned())),
            );
        }
    }
    out
}

/// `dir`/`rel` with its `.` and `..` steps taken.
fn join(dir: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for step in rel.split('/') {
        match step {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// The crates the crate at `krate` (a directory from `root`) builds on by `path`, in any dependency table, followed through.
#[must_use]
pub fn deps(root: &Path, krate: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut todo = vec![krate.to_owned()];
    while let Some(dir) = todo.pop() {
        let text = std::fs::read_to_string(root.join(&dir).join("Cargo.toml")).unwrap_or_default();
        let mut table = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                table = line.contains("dependencies");
            } else if let Some(rel) = line
                .split("path = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .filter(|_| table)
            {
                let dep = join(&dir, rel);
                if dep != krate && found.insert(dep.clone()) {
                    todo.push(dep);
                }
            }
        }
    }
    found
}

/// The crate of `known` whose directory is the longest that holds `path`.
fn owner<'a>(path: &str, known: &'a BTreeSet<String>) -> Option<&'a str> {
    known
        .iter()
        .filter(|k| path.starts_with(&format!("{k}/")))
        .max_by_key(|k| k.len())
        .map(String::as_str)
}

/// What a crate's lint had to lint, against its builder's last clean lint of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Was {
    First,
    Changed,
    /// Unchanged since the clean lint of run `at` (numbered from 1); `dep` where a crate it builds on was edited since.
    Unchanged {
        at: usize,
        dep: bool,
    },
}

/// Each crate lint of `lints` (each run's, in run order) marked against the latest clean lint of the crate that ended by its start,
/// by `edits`; `deps` the crates each lint-fixed crate builds on.
#[must_use]
pub fn judge(
    lints: &[&[Lint]],
    edits: &[(f64, String)],
    deps: &dyn Fn(&str) -> BTreeSet<String>,
) -> Vec<Vec<Was>> {
    let graph: Vec<(String, BTreeSet<String>)> = lints
        .iter()
        .flat_map(|l| l.iter().map(|c| c.krate.clone()))
        .collect::<BTreeSet<String>>()
        .into_iter()
        .map(|k| {
            let d = deps(&k);
            (k, d)
        })
        .collect();
    let known: BTreeSet<String> = graph
        .iter()
        .flat_map(|(k, d)| std::iter::once(k.clone()).chain(d.iter().cloned()))
        .collect();
    let owned: Vec<(f64, Option<&str>)> =
        edits.iter().map(|(t, p)| (*t, owner(p, &known))).collect();
    lints
        .iter()
        .map(|run| {
            run.iter()
                .map(|l| {
                    let before = lints
                        .iter()
                        .enumerate()
                        .flat_map(|(i, r)| r.iter().map(move |c| (i, c)))
                        .filter(|(_, c)| c.krate == l.krate && c.clean && c.end <= l.start)
                        .max_by(|a, b| a.1.end.total_cmp(&b.1.end));
                    let Some((i, clean)) = before else {
                        return Was::First;
                    };
                    let between: Vec<&str> = owned
                        .iter()
                        .filter(|(t, _)| *t >= clean.start && *t < l.start)
                        .filter_map(|(_, o)| *o)
                        .collect();
                    let on = graph.iter().find(|(k, _)| *k == l.krate).map(|(_, d)| d);
                    if between.contains(&l.krate.as_str()) {
                        Was::Changed
                    } else {
                        let dep = on.is_some_and(|d| between.iter().any(|o| d.contains(*o)));
                        Was::Unchanged { at: i + 1, dep }
                    }
                })
                .collect()
        })
        .collect()
}
