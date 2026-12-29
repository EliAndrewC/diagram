// WHAT THE LANE READS OF THE RUST CHECKS: the crates' manifests and sources as the checks read them, and the mark of a build on the
// critical path. The checks themselves are the crate above, `karo_gate_rustc`, which reads these too. Here too is what a compile's line
// says of the crates it compiled (`why.rs`), and a wait's line of the line it stood in (`line.rs`), read by the checks and by the writer of
// the tool builds' lines.
//
// WHY ITS OWN CRATE: the lane's crates need only a few names of the checks. Built on all of `karo_gate_rustc` for them, they would be
// rebuilt at each edit of the checks. So only what those names call is here; what the checks alone read stays above, where an edit
// rebuilds nothing of the lane.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::checks::has_ext;

mod blank;
pub mod built;
pub mod line;
pub mod specs;
#[cfg(test)]
mod tests;
pub mod why;

pub use blank::{blanked, uncommented};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Set (to anything not blank) on a run whose builds are on the critical path: the correctness tier's checks and the lane gate's makes
// (`lane_base::ask::in_tree`). No other run is started with it; the launchers and `rustc`'s `slot/critical.rs` treat the tree of a repair
// promotion waits for as if it were set. Develop's tool refresh takes the slot without it, by `build_slot_take`'s own argument.
pub const BUILD_CRITICAL: &str = "KARO_BUILD_CRITICAL";

// What opens the refusal of a check that another live run holds the tree of (`rustc`'s `runlock.rs`).
pub const RUN_REFUSED: &str = "rust-checks: REFUSED - ";

// The pid of the run that such a refusal in `output` names to be stopped; none where no line is one.
#[must_use]
pub fn refused_by(output: &str) -> Option<u32> {
    output.lines().find_map(|l| {
        let (_, named) = l.strip_prefix(RUN_REFUSED)?.rsplit_once("`kill ")?;
        named.split_once('`')?.0.parse().ok()
    })
}

// The compiler-token pool's size, a shell's word (`rustc`'s `slot/pool.rs` reads it). The runner's start drops it with
// them; a check's cargo keeps it, for `lane_watch`'s token split reads each cargo's beside its `make`'s.
pub const BUILD_TOKENS: &str = "KARO_BUILD_TOKENS";

// What makes a binary a test target of its own: a test (`#[test]`, `#[tokio::test]`), code under `cfg(test)`, or a module file it
// declares (`mod x;`), whose tests the coverage run (`--lib`) never builds.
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

// Whether a listing's entry is a directory, or a link to one: the listing itself says so of all but a link.
fn directory(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(t) if !t.is_symlink() => t.is_dir(),
        _ => entry.path().is_dir(),
    }
}

fn find_manifests(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if directory(&entry) {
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
        if directory(&entry) {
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

// The paths a crate's tests read of the tree at run time (`[package.metadata.karo] reads = ["scripts/", ...]`, `"."` the whole tree,
// the other crates' files too, but the append-only records): a change to one runs its tests again, and a change to a file that is
// neither declared nor part of the crate's build does not.
#[must_use]
pub fn declared_reads(manifest: &Path) -> Vec<String> {
    metadata_list(manifest, "reads")
}

// The patterns a manifest's list is read by, each compiled once: a run asks every crate's lists several times over.
static METADATA: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?ms)^\[package\.metadata\.karo\]\n(.*?)(?:^\[|\z)"));
static LIST: LazyLock<Regex> = LazyLock::new(|| re(r"(?ms)^(\w+)\s*=\s*\[(.*?)\]"));
static QUOTED: LazyLock<Regex> = LazyLock::new(|| re(r#""([^"]*)""#));

// A list of the manifest's `[package.metadata.karo]`: `reads`, or `readers` (`rustc`'s `kept/readers.rs`).
#[must_use]
pub fn metadata_list(manifest: &Path, key: &str) -> Vec<String> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let section = METADATA
        .captures(&text)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    let list = LIST
        .captures_iter(&section)
        .map_while(Result::ok)
        .find(|c| &c[1] == key)
        .map_or(String::new(), |c| c[2].to_owned());
    QUOTED
        .captures_iter(&list)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// Does `path` lie under a declared read (`"."` the whole tree)? A file under `specs/` lies under none (`specs.rs`). A read
// names a settings file by either of its folder's names ([`karo_text::settings_dir`]).
#[must_use]
pub fn under(path: &str, read: &str) -> bool {
    let named = karo_text::settings_dir::named;
    !specs::holds(path) && (read == "." || named(path).starts_with(&*named(read)))
}

// Does a crate under `root` declare that its tests read one of `paths`, by a path of its own? The whole tree (`"."`) names no file.
// The correctness tier asks it of a hand-in's documents (`lane_tier/src/snapshot/waits.rs`).
#[must_use]
pub fn declared(root: &Path, paths: &[&str]) -> bool {
    crates(root, &[]).iter().any(|m| {
        declared_reads(m)
            .iter()
            .any(|d| d != "." && paths.iter().any(|p| under(p, d)))
    })
}

// Is the crate's `cargo test` its unit tests alone - no binary holding a test, no integration test, example or bench beside its
// library, which `cargo test` builds and runs and a coverage run (`--lib`) does not? Where it is, a green coverage pass answers for the
// crate's plain test run too, which is then not built and run a second time. No doctest is asked about: comments here are `//` alone,
// so none stands, and no test run asks for one.
//
// A BINARY THAT HOLDS NO TEST ADDS NONE: `cargo test` builds a binary target in its test cfg and runs its harness, which with no test
// in it runs nothing. That the binary compiles is held by `make static`'s lint (`clippy --all-targets`, the binary's test cfg too) and
// by the launchers' own builds.
#[must_use]
pub fn unit_tests_only(manifest: &Path) -> bool {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    // the premise a coverage pass rests on, held where it could break: code reading the coverage build's own cfg - code alone, its
    // comments and strings blanked, so that a comment naming the attribute does not cost a crate the rule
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
