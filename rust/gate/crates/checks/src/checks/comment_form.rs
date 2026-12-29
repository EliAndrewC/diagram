// One Rust comment form, plain `//`: more than one way of doing a thing costs a project over time. A comment
// run directly above an item is its doc, and the block at the top of a file is the module's header (`karo_gate_comments::comment_form`).
//
// - `--tree`, a step of `make static`, refuses each real `///` or `//!` (never one in a string literal) in a tracked `.rs` file under
//   `rust/`;
// - `--all` rewrites them all, the fix the refusal names;
// - `--fix` rewrites those on a line the delta adds to a `.rs` file. Its base is the hand-in's (`KARO_DELTA_BASE`), else the merge base
//   with `develop`, so only the change's own lines are touched.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_base::diff::{rows, Row};
use karo_gate_comments::comment_form::{doc_marks, plain, text};

use super::{git_text, git_z, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-comment-form";

// The lines a change added: each `.rs` path's added line numbers, None for a file wholly new to git (untracked).
type Added = BTreeMap<String, Option<BTreeSet<usize>>>;

fn added(root: &Path) -> Added {
    let base = Some(karo_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let mut out: Added = BTreeMap::new();
    let since = karo_base::untracked::since(root, &base);
    let mut args = vec!["diff", "-U0", "--no-color", "--no-ext-diff"];
    args.extend(since.iter().map(String::as_str));
    args.extend(["--", "*.rs"]);
    let diff = git_text(root, &args);
    let mut path = None;
    for row in rows(&diff) {
        match (row, path) {
            (Row::New(name), _) => path = name,
            (Row::Hunk { new, .. }, Some(path)) => {
                let (first, count) = new;
                if let Some(lines) = out
                    .entry(path.to_owned())
                    .or_insert_with(|| Some(BTreeSet::new()))
                {
                    lines.extend(first..first + count);
                }
            }
            _ => {}
        }
    }
    for name in karo_base::untracked::under(root, &["*.rs"]) {
        out.insert(name, None);
    }
    out
}

// Each real `///` or `//!` on the lines `asked` of each path: (path, line, marker).
fn found(root: &Path, asked: Added) -> Vec<(String, usize, &'static str)> {
    let mut out = Vec::new();
    for (path, lines) in asked {
        let source = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
        for (line, _, mark) in doc_marks(&source) {
            if lines.as_ref().is_none_or(|l| l.contains(&line)) {
                out.push((path.clone(), line, mark));
            }
        }
    }
    out
}

// `source` swept whole: every doc marker plain, and a `//!` header that ran straight into code given a blank line after it, since without
// one the header would now read as its first item's doc.
fn swept(source: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let run = lines.iter().take_while(|l| text(l).is_some()).count();
    let headed = lines[..run]
        .iter()
        .any(|l| l.trim_start().starts_with("//!"));
    let abuts = lines.get(run).is_some_and(|l| {
        let t = l.trim_start();
        !t.is_empty() && !t.starts_with("#![")
    });
    let out = plain(source, &|_| true);
    if !(headed && abuts) {
        return out;
    }
    let mut parts: Vec<&str> = out.split_inclusive('\n').collect();
    parts.insert(run, "\n");
    parts.concat()
}

// `path` (under `root`) written again as `rewrite` gives it, where that changes it; whether it did.
fn rewritten(root: &Path, path: &str, rewrite: &dyn Fn(&str) -> String) -> bool {
    let at = root.join(path);
    let Ok(source) = std::fs::read_to_string(&at) else {
        return false;
    };
    let new = rewrite(&source);
    new != source && std::fs::write(&at, new).is_ok()
}

// `karo-gate check comment-form --tree | --fix | --all [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    let root = std::fs::canonicalize(
        args.iter()
            .find(|a| !a.starts_with("--"))
            .map_or(".", String::as_str),
    )
    .unwrap_or_default();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let tracked = || git_z(&root, &["ls-files", "-z", "--", "rust/*.rs"]).unwrap_or_default();
    if has("--all") {
        let files = tracked();
        let changed = files.iter().filter(|f| rewritten(&root, f, &swept)).count();
        return Outcome::out(format!(
            "check-comment-form: {changed} of {} Rust file(s) under rust/ swept to the one comment form, `//`\n",
            files.len()
        ));
    }
    if has("--fix") {
        let bad = found(&root, added(&root));
        let mut by_file: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
        for (path, line, _) in &bad {
            by_file.entry(path).or_default().insert(*line);
        }
        for (path, lines) in &by_file {
            rewritten(&root, path, &|s| plain(s, &|l| lines.contains(&l)));
        }
        return Outcome::out(format!(
            "check-comment-form: {} line(s) in {} file(s) rewritten to `//`\n",
            bad.len(),
            by_file.len()
        ));
    }
    if !has("--tree") {
        return Outcome::usage(
            "usage: karo-gate check comment-form --tree | --fix | --all [ROOT]\n",
        );
    }
    // PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form
    let files = tracked();
    let read = files.len();
    let bad = found(&root, files.into_iter().map(|f| (f, None)).collect());
    if bad.is_empty() {
        return Outcome::out(format!(
            "check-comment-form: no `///` or `//!` in the {read} Rust file(s) under rust/\n"
        ));
    }
    let named: Vec<String> = bad
        .iter()
        .map(|(path, line, mark)| format!("{path}:{line}: `{mark}`"))
        .collect();
    Outcome::refuse(format!(
        "{}\n\ncheck-comment-form: {} line(s) open with `///` or `//!`. One Rust comment form, plain `//` (477 T576, the GM 2026-12-15): \
         an item's doc is the `//` run directly above it, a module's header the file's top `//` block with a blank line after it. \
         Fix: make comment-form-fix ALL=1 (rewrites them all, a mechanical change), then run this again.\n",
        named.join("\n"),
        bad.len()
    ))
}

#[cfg(test)]
mod tests;
