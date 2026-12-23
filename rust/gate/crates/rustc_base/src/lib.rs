// WHAT THE LANE READS OF THE RUST CHECKS (501 T98): the crates' manifests and sources as the checks read them, and the mark of a build
// on the critical path. The checks themselves are the crate above, `l7r_gate_rustc`, which reads these too.
//
// WHY ITS OWN CRATE: `lane_base`, `lane_tier` and `lane_snapshot` built on all of `rustc` (35.7k lines) for three names -
// `BUILD_CRITICAL`, `declared` and `unit_tests_only` - so each edit of the checks rebuilt eleven crates, 134.8k lines a commit against
// 38.8k without them (501 T90, `docs/records/measurements/2026-12-22/501-t90-four-crate-splits/results.md`). Only what those names
// call is here; what the checks alone read stays above, where an edit rebuilds nothing of the lane.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::checks::has_ext;

mod blank;
#[cfg(test)]
mod tests;

pub use blank::blanked;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Set (to anything not blank) on a run whose builds are on the critical path: the correctness tier's checks and, since 477 T700,
// the lane gate's makes (`lane_base::ask::in_tree`); nothing else sets it, and `rustc`'s `slot/critical.rs` reads it as set in the tree of a
// repair promotion waits for. Develop's tool refresh takes the slot without it, by `build_slot_take`'s own argument (497 T11).
pub const BUILD_CRITICAL: &str = "L7R_BUILD_CRITICAL";

// THE BUILDER COUNTS OF A SHELL (502 T28): each is one command's word over the clone's recorded setting, so neither a test, which
// records its own count in its own fixture, nor the lane's runner, which serves the recorded one, takes it from the shell that
// started it. On 2026-12-22 a hand-in's shell exporting them restarted promotion's runner, and check-3590 ended red after 44
// minutes on two tests alone.
pub const BUILDER_COUNTS: [&str; 3] = ["L7R_BUILDERS", "L7R_BUILDER_POOL", "L7R_BUILDERS_LIGHT"];

// The compiler-token pool's size, a shell's word as those are (`rustc`'s `slot/pool.rs` reads it). The runner's start drops it with
// them; a check's cargo keeps it, for `lane_watch`'s token split reads each cargo's beside its `make`'s.
pub const BUILD_TOKENS: &str = "L7R_BUILD_TOKENS";

// What makes a binary a test target of its own: a test (`#[test]`, `#[tokio::test]`), code under `cfg(test)`, or a module file it
// declares (`mod x;`), whose tests the coverage run (`--lib`) never builds (T57).
static BIN_TEST: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?m)#\[\s*(?:\w+::)*test\b|\bcfg(?:_attr)?!?\s*\([^)]*\btest\b|^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;",
    )
});
// Code that reads the coverage build's own cfg: `cfg(coverage)`, `cfg(not(coverage))`, `cfg!(...)` and `cfg_attr(...)` forms.
static COVERAGE_CFG: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bcfg(?:_attr)?!?\s*\([^)]*\bcoverage\b"));

// Where the crates are, from the tree's root.
pub const CRATES: &str = "rust";

fn find_manifests(dir: &Path, out: &mut Vec<PathBuf>) {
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
#[must_use]
pub fn crates(root: &Path, named: &[String]) -> Vec<PathBuf> {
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

// Every `.rs` file under `dir`, added to `out`.
pub fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if has_ext(&path.to_string_lossy(), "rs") {
            out.push(path);
        }
    }
}

// Every `.rs` file under `dir`, their text joined in path order.
#[must_use]
pub fn rust_text(dir: &Path) -> String {
    let mut files = Vec::new();
    rust_sources(dir, &mut files);
    files.sort();
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

// The paths a crate's tests read of the tree at run time (`[package.metadata.l7r] reads = ["scripts/", ...]`, `"."` the whole tree,
// the other crates' files too, but the append-only records): a change to one runs its tests again. Before T93 every crate's tests were keyed on the whole tree, so editing a
// spec ran all eighteen.
#[must_use]
pub fn declared_reads(manifest: &Path) -> Vec<String> {
    metadata_list(manifest, "reads")
}

// A list of the manifest's `[package.metadata.l7r]`: `reads`, or `readers` (477 T122, `kept/readers.rs`).
#[must_use]
pub fn metadata_list(manifest: &Path, key: &str) -> Vec<String> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let section = re(r"(?ms)^\[package\.metadata\.l7r\]\n(.*?)(?:^\[|\z)")
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    let list = re(&format!(r"(?ms)^{key}\s*=\s*\[(.*?)\]"))
        .captures(&section)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    re(r#""([^"]*)""#)
        .captures_iter(&list)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// Does `path` lie under a declared read (`"."` the whole tree)?
#[must_use]
pub fn under(path: &str, read: &str) -> bool {
    read == "." || path.starts_with(read)
}

// Does a crate under `root` declare that its tests read one of `paths`, by a path of its own? The whole tree (`"."`) names no file.
// The correctness tier asks it of a hand-in's documents (494 T52, `lane_tier/src/snapshot/waits.rs`).
#[must_use]
pub fn declared(root: &Path, paths: &[&str]) -> bool {
    crates(root, &[]).iter().any(|m| {
        declared_reads(m)
            .iter()
            .any(|d| d != "." && paths.iter().any(|p| under(p, d)))
    })
}

// Is the crate's `cargo test` its unit tests alone - no binary holding a test, no integration test, example, bench or doctest beside
// its library, which `cargo test` builds and runs and a coverage run (`--lib`) does not (T111)? No doctest can stand since the one
// comment form's sweep (477 T580), and no test run asks one (477 T574).
//
// A BINARY THAT HOLDS NO TEST ADDS NONE (feature 451 T57; the GM 2026-11-20, FR-013): `cargo test` builds a binary target in its test
// cfg and runs its harness, which with no test in it runs nothing - every binary of the workspace's (`src/main.rs`, `src/bin/`, a
// `[[bin]]`'s path) held none, observed 2026-11-21, method: each read for `#[test]`, `cfg(test)` and `mod x;`. Its compiling is
// `make static`'s lint (`clippy --all-targets`, the binary's test cfg too) and the launchers' own builds. So the guard, the gate's
// binary, `pool`, the engines, the browser and the embedder, and the crates whose only fences are `text` ones, have their whole
// `cargo test` in the coverage run, and a green pass answers for their plain run: before T57 the guard's plain test binary was built
// and run again after its coverage pass, 25 builds (4.5 min) and 23 runs (2.1 min) after a green coverage run with no edit between,
// measured 2026-11-21 (the event log's Phase lines since 2026-11-20T12:35Z; an upper bound, as an edit made by the shell, or of the
// tree its tests read, is not seen there).
#[must_use]
pub fn unit_tests_only(manifest: &Path) -> bool {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    // the premise a coverage pass rests on, held where it could break: code reading the coverage build's own cfg - code alone, its
    // comments and strings blanked: a comment naming the attribute cost the lane's crate and this one the rule (489 T61)
    let sources = blanked(&rust_text(&dir.join("src")));
    library_tests_only(manifest) && !COVERAGE_CFG.is_match(&sources).unwrap_or(true)
}

// Does the crate hold its tests in its library alone: no test, example or bench target, and no binary holding a test?
#[must_use]
pub fn library_tests_only(manifest: &Path) -> bool {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let targets = ["tests", "examples", "benches"];
    let declared = ["[[test]]", "[[example]]", "[[bench]]"];
    !targets.iter().any(|t| dir.join(t).exists())
        && !declared.iter().any(|d| text.contains(d))
        && !BIN_TEST.is_match(&bin_text(dir, &text)).unwrap_or(true)
}

// The text of the crate's binaries: `src/main.rs`, every file under `src/bin/`, and each `[[bin]]`'s `path`.
fn bin_text(dir: &Path, manifest: &str) -> String {
    let mut text = std::fs::read_to_string(dir.join("src/main.rs")).unwrap_or_default();
    text.push_str(&rust_text(&dir.join("src/bin")));
    let mut in_bin = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_bin = line == "[[bin]]";
        } else if let Some(path) = line
            .strip_prefix("path")
            .filter(|_| in_bin)
            .and_then(|rest| rest.split('"').nth(1))
        {
            text.push_str(&std::fs::read_to_string(dir.join(path)).unwrap_or_default());
        }
    }
    text
}
