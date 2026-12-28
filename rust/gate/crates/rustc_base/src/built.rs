// What a crate is built from, read of the manifests of a checkout, and whether a set of files holds any of what its tests rest on.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::{crates, declared_reads, re, rust_text, under};

// What every crate's build reads beside its own sources: `.cargo/config.toml` holds its flags (the linker's among them), so a change to
// it runs every check again.
pub const WORKSPACE: &[&str] = &[
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    ".cargo/config.toml",
    "clippy.toml",
    "rust/clippy.toml",
    "rust-toolchain",
    "rust-toolchain.toml",
];

// A crate's directory from the tree's root, with its slash.
#[must_use]
pub fn rel_dir(manifest: &Path, root: &Path) -> String {
    format!(
        "{}/",
        manifest
            .parent()
            .unwrap_or(root)
            .strip_prefix(root)
            .unwrap_or(Path::new(""))
            .display()
    )
}

// A path relative to `base`, as a manifest writes a path dependency.
#[must_use]
pub fn relative(to: &Path, base: &Path) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (to.components().collect(), base.components().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let up = vec![".."; b.len() - same];
    let down: Vec<String> = a[same..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    [up.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), down]
        .concat()
        .join("/")
}

// The crates' places in `all` by their directories.
fn places(all: &[PathBuf]) -> BTreeMap<&Path, usize> {
    all.iter()
        .enumerate()
        .filter_map(|(i, m)| Some((m.parent()?, i)))
        .collect()
}

// The places in `all` of the crates that a manifest's `text`, in directory `dir`, names by path as [`relative`] writes one, in order.
// Each path the text holds is looked up in `places`; trying every crate's path against the text of every manifest on the way took 70 ms
// for each crate asked about, which a run over many crates paid several times over for each.
fn named_in(text: &str, dir: &Path, places: &BTreeMap<&Path, usize>) -> BTreeSet<usize> {
    text.split('"')
        .filter(|said| !said.contains('\n'))
        .filter_map(|said| {
            let mut to = dir.to_path_buf();
            for part in Path::new(said).components() {
                if part == Component::ParentDir {
                    to.pop();
                } else {
                    to.push(part);
                }
            }
            let place = places.get(to.as_path())?;
            (relative(&to, dir) == said).then_some(*place)
        })
        .collect()
}

// The crates of `all` that `manifest` builds from by path, and those they build from: a dependency's dependency's edit changes this
// crate's build too.
#[must_use]
pub fn depended<'a>(root: &Path, manifest: &Path, all: &'a [PathBuf]) -> Vec<&'a PathBuf> {
    let places = places(all);
    let mut found: Vec<&PathBuf> = Vec::new();
    let mut todo = vec![manifest.to_path_buf()];
    while let Some(at) = todo.pop() {
        let text = std::fs::read_to_string(&at).unwrap_or_default();
        let parent = at.parent().unwrap_or(root);
        for m in named_in(&text, parent, &places)
            .into_iter()
            .map(|i| &all[i])
        {
            if m.as_path() != manifest && !found.contains(&m) {
                found.push(m);
                todo.push(m.clone());
            }
        }
    }
    found
}

// The crates of `all` that `manifest` itself names by path, its dev-dependencies' with them where `dev`.
#[must_use]
pub fn built_from(root: &Path, manifest: &Path, all: &[PathBuf], dev: bool) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let mut on = true;
    let named: String = text
        .lines()
        .filter(|l| {
            if l.starts_with('[') {
                on = dev || !l.contains("dev-dependencies");
            }
            on
        })
        .map(|l| format!("{l}\n"))
        .collect();
    let dir = manifest.parent().unwrap_or(root);
    named_in(&named, dir, &places(all))
        .into_iter()
        .map(|i| &all[i])
        .filter(|m| m.as_path() != manifest)
        .cloned()
        .collect()
}

static INCLUDED: LazyLock<Regex> =
    LazyLock::new(|| re(r#"include(?:_str|_bytes)?!\(\s*"([^"]*)""#));

// Whether the tests of the crate at `dir` (from `root`) rest on any of `files`: a file of the crate or of one it is built from, a
// workspace manifest, a file their tests declare they read, or one their sources compile in, known by its name alone. A crate that is
// not there rests on all of them.
#[must_use]
pub fn rests_on(root: &Path, dir: &str, files: &[&str]) -> bool {
    let manifest = root.join(dir).join("Cargo.toml");
    if !manifest.is_file() {
        return true;
    }
    let all = crates(root, &[]);
    let mut mine = vec![&manifest];
    mine.extend(depended(root, &manifest, &all));
    let ours: Vec<String> = mine.iter().map(|m| rel_dir(m, root)).collect();
    let dirs: Vec<String> = all.iter().map(|m| rel_dir(m, root)).collect();
    // a path is of the crate whose directory holds it most nearly
    let held = |p: &str| {
        let near = dirs.iter().filter(|d| p.starts_with(d.as_str()));
        near.max_by_key(|d| d.len())
            .is_some_and(|d| ours.contains(d))
    };
    let reads = declared_reads(&manifest);
    if files
        .iter()
        .any(|p| WORKSPACE.contains(p) || held(p) || reads.iter().any(|r| under(p, r)))
    {
        return true;
    }
    let name = |p: &str| p.rsplit('/').next().unwrap_or_default().to_owned();
    let names: Vec<String> = files.iter().map(|p| name(p)).collect();
    mine.iter().any(|m| {
        let text = rust_text(&m.parent().unwrap_or(root).join("src"));
        let mut found = INCLUDED.captures_iter(&text).map_while(Result::ok);
        found.any(|c| c.get(1).is_some_and(|f| names.contains(&name(f.as_str()))))
    })
}

#[cfg(test)]
mod tests;
