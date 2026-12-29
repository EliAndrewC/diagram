// What the checks alone read of a crate's manifest: its features and its family. What the lane reads too - the crates under `rust/`,
// their sources, the reads they declare - is in `karo_gate_rustc_base`, so that the lane need not build on this crate.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::re;

// The patterns a manifest is read by, each compiled once: a run reads every crate's manifest several times over.
static FEATURES: LazyLock<Regex> = LazyLock::new(|| re(r"(?ms)^\[features\]\n(.*?)(?:^\[|\z)"));
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^([A-Za-z_][\w-]*)\s*="));
static DEV: LazyLock<Regex> = LazyLock::new(|| re(r"(?ms)^\[dev-dependencies\]\n(.*?)(?:^\[|\z)"));
static ITSELF: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^[\w-]+\s*=.*\bpath\s*=\s*"\.""#));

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
    let section = FEATURES
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    NAMED
        .captures_iter(&section)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// Does the crate name itself in its `[dev-dependencies]` (`path = "."`)? It does so to turn a test-only feature of its own on in its
// test build, and every lint pass that reads `[dev-dependencies]` then has that feature on too.
pub(super) fn names_itself(manifest: &Path) -> bool {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let section = DEV
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    ITSELF.is_match(&section).unwrap_or(false)
}

// The outermost crate directory holding `manifest`'s: the gate binary's for each of the gate's crates (`rust/gate/crates/*`), and a
// crate's own otherwise.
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
