// A commit's Rust contents as the replay reads them: the workspace files' key, each crate's key over its own files, its manifest's blob
// and the crates and dependency lines its manifest names. Only one hash a crate is kept for a commit, not its list of files.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::measure::events::re;

// The workspace's own files: a move of any is a move of every crate's key.
pub const WORKSPACE: [&str; 7] = [
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    ".cargo/config.toml",
    "clippy.toml",
    "rust/clippy.toml",
    "rust-toolchain",
    "rust-toolchain.toml",
];
// The paths a commit's contents are read from.
pub const READ: [&str; 4] = ["rust", ".cargo", "clippy.toml", "rust-toolchain.toml"];

static PATH: LazyLock<Regex> = LazyLock::new(|| re(r#"path\s*=\s*"([^"]+)""#));
static PATH_WORDS: LazyLock<Regex> = LazyLock::new(|| re(r#"path\s*=\s*"[^"]*"\s*,?\s*"#));

// What a manifest names: its path crates outside its dev-dependencies (`normal`) and in all (`all`), each a directory from the
// tree's top, itself left out; and its dependency lines, the path's words taken out, the same two ways.
#[derive(Debug, Default, PartialEq)]
pub struct Deps {
    pub normal: BTreeSet<String>,
    pub all: BTreeSet<String>,
    pub lines: BTreeSet<String>,
    pub all_lines: BTreeSet<String>,
}

// `a/b/../c` as `a/c`.
#[must_use]
pub fn normpath(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for w in p.split('/') {
        match w {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| *l != "..") => {
                parts.pop();
            }
            w => parts.push(w),
        }
    }
    parts.join("/")
}

// The manifest `text` of the crate at `dir`.
#[must_use]
pub fn manifest(text: &str, dir: &str) -> Deps {
    let (mut d, mut dep, mut normal) = (Deps::default(), false, false);
    for l in text.lines().map(str::trim) {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') {
            dep = l.contains("dependencies");
            normal = !l.contains("dev-dependencies");
            continue;
        }
        if !dep {
            continue;
        }
        for c in PATH.captures_iter(l).map_while(Result::ok) {
            let p = normpath(&format!("{dir}/{}", &c[1]));
            if normal {
                d.normal.insert(p.clone());
            }
            d.all.insert(p);
        }
        let e = PATH_WORDS.replace_all(l, "").into_owned();
        if normal {
            d.lines.insert(e.clone());
        }
        d.all_lines.insert(e);
    }
    d.normal.remove(dir);
    d.all.remove(dir);
    d
}

// A key over anything hashable.
pub fn key(x: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

// A commit's contents: the workspace files' key, each crate's key over its files (by its directory), its manifest's blob and what
// its manifest names.
#[derive(Debug, Default)]
pub struct Contents {
    pub base: u64,
    pub crates: HashMap<String, u64>,
    pub manifests: HashMap<String, String>,
    pub deps: HashMap<String, Rc<Deps>>,
}

fn parent(p: &str) -> &str {
    p.rsplit_once('/').map_or("", |(d, _)| d)
}

// The contents of a commit's files (`ls-tree -r` of `READ`: each path and its blob), `manifest` the parse of a crate's manifest
// blob at its directory.
pub fn of(
    files: &[(String, String)],
    mut manifest: impl FnMut(&str, &str) -> Rc<Deps>,
) -> Contents {
    let manifests: HashMap<String, String> = files
        .iter()
        .filter(|(p, _)| p.ends_with("/Cargo.toml") && p != "rust/Cargo.toml")
        .map(|(p, h)| (parent(p).to_owned(), h.clone()))
        .collect();
    let mut acc: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for (p, h) in files {
        let mut d = parent(p);
        while !d.is_empty() && !manifests.contains_key(d) {
            d = parent(d);
        }
        if !d.is_empty() {
            acc.entry(d).or_default().push((p, h));
        }
    }
    let base = key(files
        .iter()
        .filter(|(p, _)| WORKSPACE.contains(&p.as_str()))
        .collect::<Vec<_>>());
    Contents {
        base,
        crates: acc
            .into_iter()
            .map(|(d, v)| (d.to_owned(), key(v)))
            .collect(),
        deps: manifests
            .iter()
            .map(|(d, h)| (d.clone(), manifest(h, d)))
            .collect(),
        manifests,
    }
}

// The path crates `d` builds on, its dev-dependencies' among them where `dev`, and theirs (never their dev-dependencies), each a
// crate of the commit.
#[must_use]
pub fn closure<S: std::hash::BuildHasher>(
    deps: &HashMap<String, Rc<Deps>, S>,
    d: &str,
    dev: bool,
) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut q: Vec<String> = deps.get(d).map_or_else(Vec::new, |x| {
        (if dev { &x.all } else { &x.normal })
            .iter()
            .cloned()
            .collect()
    });
    while let Some(x) = q.pop() {
        if let Some(n) = deps.get(&x) {
            if seen.insert(x) {
                q.extend(n.normal.iter().cloned());
            }
        }
    }
    seen
}
