// ONE RUST COMMENT FORM, ASKED OF WHAT A CHANGE WROTE (477 T576, the GM 2026-12-15: "there are big costs over time to having
// multiple ways of doing things in a project"): plain `//` everywhere, the readers taking a comment run above an item as its doc and
// the top-of-file block as the module header (`l7r_gate_core::comment_form`). `--delta` refuses each real `///` or `//!` (never one in
// a string literal) on a line the delta adds to a `.rs` file - its base the hand-in's (`L7R_DELTA_BASE`), else the merge base with
// origin/main - so only the change's own lines are judged; `--fix` rewrites those lines to `//`, the fix the refusal names; `--all`
// rewrites every `.rs` file under `rust/`, a `//!` header that ran straight into code given a blank line after it so it stays the
// module's: the workspace's one-time sweep.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_core::comment_form::{doc_marks, plain, text};

use super::{git_text, git_z, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-comment-form";

// The lines a change added: each `.rs` path's added line numbers, None for a file wholly new to git (untracked).
type Added = BTreeMap<String, Option<BTreeSet<usize>>>;

fn added(root: &Path) -> Added {
    let merge = || {
        Some(
            git_text(root, &["merge-base", "HEAD", "origin/main"])
                .trim()
                .to_owned(),
        )
        .filter(|b| !b.is_empty())
    };
    let base = l7r_gate_core::delta_base::named(root)
        .or_else(merge)
        .unwrap_or_else(|| "HEAD".to_owned());
    let mut out: Added = BTreeMap::new();
    let mut path = String::new();
    for raw in git_text(
        root,
        &[
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            &base,
            "--",
            "*.rs",
        ],
    )
    .lines()
    {
        if let Some(rest) = raw.strip_prefix("+++ ") {
            rest.strip_prefix("b/")
                .unwrap_or(rest)
                .clone_into(&mut path);
        } else if let Some(hunk) = raw.strip_prefix("@@ ") {
            // `@@ -a,b +c,d @@`: lines c to c+d-1 added (d 1 when left out)
            let new = hunk
                .split(' ')
                .nth(1)
                .unwrap_or_default()
                .trim_start_matches('+');
            let (first, count) = new.split_once(',').unwrap_or((new, "1"));
            let (first, count): (usize, usize) =
                (first.parse().unwrap_or(0), count.parse().unwrap_or(0));
            if let Some(lines) = out
                .entry(path.clone())
                .or_insert_with(|| Some(BTreeSet::new()))
            {
                lines.extend(first..first + count);
            }
        }
    }
    for name in git_z(
        root,
        &[
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--",
            "*.rs",
        ],
    )
    .unwrap_or_default()
    {
        out.insert(name, None);
    }
    out
}

// Each real `///` or `//!` on a line the change added: (path, line, marker).
fn found(root: &Path) -> Vec<(String, usize, &'static str)> {
    let mut out = Vec::new();
    for (path, lines) in added(root) {
        let source = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
        for (line, _, mark) in doc_marks(&source) {
            if lines.as_ref().is_none_or(|l| l.contains(&line)) {
                out.push((path.clone(), line, mark));
            }
        }
    }
    out
}

// `source` swept whole: every doc marker plain, and a `//!` header that ran straight into code given a blank line after it, so the
// top-of-file block stays the module's header and never becomes its first item's doc.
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

// `l7r-gate check comment-form --delta | --fix | --all [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    let root = std::fs::canonicalize(
        args.iter()
            .find(|a| !a.starts_with("--"))
            .map_or(".", String::as_str),
    )
    .unwrap_or_default();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--all") {
        let files = git_z(&root, &["ls-files", "-z", "--", "rust/*.rs"]).unwrap_or_default();
        let changed = files.iter().filter(|f| rewritten(&root, f, &swept)).count();
        return Outcome::out(format!(
            "check-comment-form: {changed} of {} Rust file(s) under rust/ swept to the one comment form, `//`\n",
            files.len()
        ));
    }
    let bad = found(&root);
    if has("--fix") {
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
    if !has("--delta") {
        return Outcome::usage(
            "usage: l7r-gate check comment-form --delta | --fix | --all [ROOT]\n",
        );
    }
    if bad.is_empty() {
        return Outcome::out(
            "check-comment-form: no `///` or `//!` on a line this change wrote\n".to_owned(),
        );
    }
    let named: Vec<String> = bad
        .iter()
        .map(|(path, line, mark)| format!("{path}:{line}: `{mark}`"))
        .collect();
    Outcome::refuse(format!(
        "{}\n\ncheck-comment-form: {} line(s) this change wrote open with `///` or `//!`. One Rust comment form, plain `//` (477 T576, \
         the GM 2026-12-15): an item's doc is the `//` run directly above it, a module's header the file's top `//` block with a \
         blank line after it. Fix: make comment-form-fix (rewrites exactly these lines), then run this again.\n",
        named.join("\n"),
        bad.len()
    ))
}

#[cfg(test)]
mod tests;
