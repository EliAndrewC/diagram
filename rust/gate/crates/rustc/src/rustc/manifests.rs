// THE CRATES AS THE CHECKS READ THEM (moved out of `rustc.rs` at the 1,000-line bar, 497 T67): every crate's manifest under `rust/`, its
// features, its family, and the text of its Rust sources.

use std::path::{Path, PathBuf};

use super::re;

// Where the crates are, from the tree's root.
pub(super) const CRATES: &str = "rust";

pub(super) fn find_manifests(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_manifests(&path, out);
        } else if entry.file_name() == "Cargo.toml" {
            out.push(path);
        }
    }
}

// PROCESS: COVERAGE_FLOOR_FULL.every_crate_owes
// The crates: the named ones, or every package under `rust/` (a workspace root names members and builds nothing itself).
pub(super) fn crates(root: &Path, named: &[String]) -> Vec<PathBuf> {
    if !named.is_empty() {
        return named
            .iter()
            .map(|n| {
                if n.ends_with("Cargo.toml") {
                    root.join(n)
                } else {
                    root.join(n).join("Cargo.toml")
                }
            })
            .collect();
    }
    let mut found = Vec::new();
    find_manifests(&root.join(CRATES), &mut found);
    found.retain(|m| {
        std::fs::read_to_string(m)
            .unwrap_or_default()
            .contains("[package]")
    });
    found.sort();
    found
}

// The cargo feature flags naming every feature of the crate but `left_out` (none when that leaves none).
pub(super) fn features_but(manifest: &Path, left_out: &str) -> Vec<String> {
    let rest: Vec<String> = features(manifest)
        .into_iter()
        .filter(|n| n != left_out)
        .collect();
    if rest.is_empty() {
        Vec::new()
    } else {
        vec!["--features".to_owned(), rest.join(",")]
    }
}

// The names of the crate's own features (its manifest's `[features]`).
pub(super) fn features(manifest: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let section = re(r"(?ms)^\[features\]\n(.*?)(?:^\[|\z)")
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    re(r"(?m)^([A-Za-z_][\w-]*)\s*=")
        .captures_iter(&section)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// Does the crate name itself in its `[dev-dependencies]` (`path = "."`, feature 451 T325)? It does so to turn a test-only feature
// of its own on in its test build, which every pass of the lint that reads `[dev-dependencies]` then has on too.
pub(super) fn names_itself(manifest: &Path) -> bool {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let section = re(r"(?ms)^\[dev-dependencies\]\n(.*?)(?:^\[|\z)")
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    re(r#"(?m)^[\w-]+\s*=.*\bpath\s*=\s*"\.""#)
        .is_match(&section)
        .unwrap_or(false)
}

pub(super) fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if crate::checks::has_ext(&path.to_string_lossy(), "rs") {
            out.push(path);
        }
    }
}

// The outermost crate directory holding `manifest`'s: the gate binary's for each of the gate's crates (`rust/gate/crates/*`, feature
// 449 T92), a crate's own otherwise.
pub(super) fn family(manifest: &Path) -> PathBuf {
    let own = manifest.parent().unwrap_or(Path::new("."));
    own.ancestors()
        .filter(|d| {
            std::fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|t| t.contains("[package]"))
        })
        .last()
        .unwrap_or(own)
        .to_path_buf()
}

// Every `.rs` file under `dir`, their text joined in path order.
pub(super) fn rust_text(dir: &Path) -> String {
    let mut files = Vec::new();
    rust_sources(dir, &mut files);
    files.sort();
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}
