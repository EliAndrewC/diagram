// PROCESS: `GUARD_CRATE_NOT_DEPENDED_ON`
//
// No crate builds on the guard, so that a hook edit rebuilds the guard alone. What the gate's crates, the building-map engine, the
// browser and the embedder read of the guard's stands in the shared crates (`rust/guard/shared/<piece>`). A crate that named `karo_guard`
// again would be rebuilt by every hook edit, with everything above it, and nothing else would fail. So every `Cargo.toml` under `rust/`
// that names it as a dependency - `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, a target's or the workspace's, or a
// rename through `package`, in a table, a dotted key or an inline table alike (`keys.rs`) - is refused, naming the shared crates and
// their path from that crate.
//
// The guard's own manifest and its seven families' are exempt: the guard is built of them. No other crate needs the guard binary through
// a dependency, since `karo-guard.sh` and `hookbench` build it with `-p karo_guard`.
//
// The manifests are walked, not listed by git, because the workspace's `gate/crates/*` builds an untracked crate too. A run is recorded by
// `usage_log` under `USAGE_LOG_TOOL`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{named_root, Outcome};

// The name its runs are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-guard-deps";
// The guard's package, which no crate but its own may name.
const GUARD: &str = "karo_guard";
// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
// The crates the guard is split into, so that an edit of one guard rebuilds its family and not them all. Only the guard and one another
// may name them.
const FAMILIES: &[&str] = &[
    "run_state",
    "command_rules",
    "upkeep",
    "session",
    "builders",
    "questions",
    "tree_rules",
];

// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.every_manifest_read
// Every `Cargo.toml` under `dir`, in order; a `target` or hidden directory and a symbolic link are not walked.
fn manifests(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut found: Vec<(PathBuf, bool)> = entries
        .map_while(Result::ok)
        .map(|e| (e.path(), e.file_type().is_ok_and(|t| t.is_dir())))
        .collect();
    found.sort();
    for (path, is_dir) in found {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if is_dir && name != "target" && !name.starts_with('.') {
            manifests(&path, out);
        } else if !is_dir && name == "Cargo.toml" {
            out.push(path);
        }
    }
}

// `line` with its comment cut: from the first `#` outside a string.
fn uncommented(line: &str) -> &str {
    let mut quote = None;
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '#') => return &line[..at],
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
    }
    line
}

// Is this a name for the guard's package or a family's? Cargo's `-` and `_` read alike.
fn is_guard(name: &str) -> bool {
    let name = name.replace('-', "_");
    let rest = name.strip_prefix(GUARD);
    rest.is_some_and(|r| r.is_empty() || r.strip_prefix('_').is_some_and(|f| FAMILIES.contains(&f)))
}

// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.guard_exempt
// Is `rel` the manifest of the guard or of a family? Those alone are exempt: the guard is built of them.
fn own(rel: &str) -> bool {
    let dir = rel
        .strip_prefix("rust/guard/")
        .and_then(|r| r.strip_suffix("Cargo.toml"));
    dir.is_some_and(|d| d.is_empty() || FAMILIES.contains(&d.trim_end_matches('/')))
}

// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
// The 1-based lines of `text` that make its crate depend on the guard.
fn guard_lines(text: &str) -> Vec<usize> {
    dependency_lines(text, |_| true, is_guard)
}

// The 1-based lines of `text` that name a dependency `is` holds of, in a table whose name `counted` does: the first of each such
// dependency, or its `package`.
fn dependency_lines(
    text: &str,
    counted: impl Fn(&str) -> bool,
    is: impl Fn(&str) -> bool,
) -> Vec<usize> {
    let mut seen: Vec<Vec<String>> = Vec::new();
    let mut out = Vec::new();
    for key in keys::keys(text) {
        let Some(at) = key.path.iter().position(|p| p.ends_with("dependencies")) else {
            continue;
        };
        if !counted(&key.path[at]) {
            continue;
        }
        let (dependency, own) = key.path.split_at(key.path.len().min(at + 2));
        let named = dependency.len() == at + 2 && is(&dependency[at + 1]);
        let renamed = own == ["package"] && is(&key.value);
        if (named || renamed) && !seen.iter().any(|s| s == dependency) {
            seen.push(dependency.to_vec());
            out.push(key.line);
        }
    }
    out.dedup();
    out
}

// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.shared_crate_instead
// The shared crates' directory from the crate whose manifest is `rel` (relative to the tree), as its manifest would name it.
fn shared_path(rel: &Path) -> String {
    let depth = rel.components().count().saturating_sub(2);
    format!("{}guard/shared", "../".repeat(depth))
}

// Each manifest line under `root/rust` that names the guard, as `<path>:<line>` with the path relative to `root`.
fn problems(root: &Path) -> (usize, Vec<(String, usize, String)>) {
    let mut found = Vec::new();
    manifests(&root.join("rust"), &mut found);
    let mut out = Vec::new();
    for manifest in &found {
        let rel = manifest.strip_prefix(root).unwrap_or(manifest);
        let shown = rel.display().to_string();
        if own(&shown) {
            continue;
        }
        let text = std::fs::read_to_string(manifest).unwrap_or_default();
        for line in guard_lines(&text) {
            out.push((shown.clone(), line, shared_path(rel)));
        }
    }
    (found.len(), out)
}

// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.shared_crate_instead
// `karo-gate check guard-deps [--root ROOT]`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let root = match named_root(args, root) {
        Ok(root) => root,
        Err(said) => return said,
    };
    let (read, bad) = problems(root);
    let mut err = held_git::told(root);
    if bad.is_empty() && err.is_empty() {
        return Outcome::out(format!(
            "guard-deps: no crate under rust/ depends on {GUARD} but the guard itself, and no library on karo_held_git ({read} manifests read)\n"
        ));
    }
    if bad.is_empty() {
        return Outcome::refuse(err);
    }
    for (path, line, shared) in &bad {
        let _ = writeln!(err, "guard-deps: {path}:{line}: names {GUARD} as a dependency - take the shared crate that holds the piece, as `karo_base = {{ path = \"{shared}/base\" }}`, instead");
    }
    let _ = writeln!(err, "guard-deps: what a crate reads of the guard is in karo_base, karo_records, karo_tree_walk, karo_check_rounds, karo_hooks, karo_lane, karo_lane_facts, karo_paths, karo_event_log, karo_queue or karo_set_down (rust/guard/shared/<piece>), so a hook edit rebuilds the guard alone, 1 crate where a dependent put back 32 (feature 451 T58); a piece only the guard holds moves into one of them, as T58 moved the five guards the gate calls");
    Outcome::refuse(err)
}

pub(super) mod feature_sets;
mod held_git;
mod keys;
pub(super) mod outside_sets;
#[cfg(test)]
mod tests;
