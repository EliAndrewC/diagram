// THE CRATES AS THE CHECKS READ THEM (moved out of `rustc.rs` at the 1,000-line bar, 497 T67): a crate's
// features and its family. What the lane reads too - the crates under `rust/`, their sources, the reads they declare - is
// `l7r_gate_rustc_base`'s (501 T98).

use std::path::{Path, PathBuf};

use super::re;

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
