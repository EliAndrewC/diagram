// WHAT MOVED IN THE WORKSPACE'S MANIFEST AND LOCK (502 T34). Until it, any change of `rust/Cargo.toml` or `rust/Cargo.lock` was every
// crate's own input: check-3583 (2026-12-22, 501 T93, one crate split off) tested all 76 crates over 110.8 min against the usual 9
// to 14, for three entries of the lock; check-3510 (501 T46's split of the guard) and check-3551 (one comment line in the manifest) all 75.
//
// So both files are read at the delta's two ends, and a crate is left out where it is PROVEN THE SAME:
//
// - its entry in the lock stands at both ends and resolves to the same packages, and each outside package it reaches, through the
//   workspace's crates or not, is the same entry (its version, source, checksum and dependencies);
// - no `[workspace.dependencies]` entry and no `[profile.<p>.package.<name>]` that moved names a package it reaches.
//
// A package, an entry or an override's package at one end alone moves nothing by itself: the crate that names it has its own
// manifest moved, or an outside package's entry that names it moved. A member line (`members`, `exclude`, `default-members`) and a
// comment move nothing. Anything else of the manifest (`[workspace.lints]`, a profile, `resolver`, `[patch]`) is every crate's still,
// and so is a file that cannot be read at an end or holds a line this reads no form of, and each other workspace file
// (`kept::WORKSPACE`: the toolchain, `.cargo/config.toml`, clippy's).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::cover::package_name;
use super::super::kept::{git_z, WORKSPACE};

const MANIFEST: &str = "rust/Cargo.toml";
const LOCK: &str = "rust/Cargo.lock";
// The table a crate's `{ workspace = true }` reads.
const SHARED: &str = "workspace.dependencies";

// What the workspace's files moved: none of them, or some, and the packages proven the same over it.
pub(in crate::rustc) struct Shift(Option<BTreeSet<String>>);

// A file at the delta's two ends.
struct Ends(String, String);

impl Ends {
    // `path` at `base` and at `head`, the work tree where it names none; none where an end cannot be read.
    fn of(root: &Path, path: &str, (base, head): (&str, Option<&str>)) -> Option<Self> {
        let at = |rev: &str| {
            git_z(root, &["show", &format!("{rev}:{path}")])
                .into_iter()
                .next()
        };
        let now = match head {
            Some(rev) => at(rev),
            None => std::fs::read_to_string(root.join(path)).ok(),
        };
        Some(Self(at(base)?, now?))
    }
}

impl Shift {
    // What `files`, the delta from `base` to `head` (the work tree where it names none), moved of the workspace.
    pub(in crate::rustc) fn of(
        root: &Path,
        ends: (&str, Option<&str>),
        files: &BTreeSet<String>,
    ) -> Self {
        let mut moved = WORKSPACE.iter().filter(|w| files.contains(**w)).peekable();
        if moved.peek().is_none() {
            return Self(None);
        }
        let read = moved.all(|w| [MANIFEST, LOCK].contains(w));
        let same = || {
            let lock = Ends::of(root, LOCK, ends)?;
            let manifest = Ends::of(root, MANIFEST, ends)?;
            same(&lock, &manifest)
        };
        Self(Some(read.then(same).flatten().unwrap_or_default()))
    }

    // Did it move something `manifest`'s crate builds from?
    pub(in crate::rustc) fn reaches(&self, manifest: &Path) -> bool {
        self.0.as_ref().is_some_and(|same| {
            package_name(manifest).is_none_or(|name| !same.contains(name.as_str()))
        })
    }

    // Did it move any of the workspace's files?
    pub(in crate::rustc) fn moved(&self) -> bool {
        self.0.is_some()
    }
}

// The workspace's packages both ends of the lock and the manifest prove the same; none where either cannot be read or moved for all.
fn same(lock: &Ends, manifest: &Ends) -> Option<BTreeSet<String>> {
    let (was, now) = (Lock::read(&lock.0)?, Lock::read(&lock.1)?);
    let named = named(&items(&manifest.0)?, &items(&manifest.1)?)?;
    let members = now.0.values().filter(|p| p.source.is_empty());
    Some(
        members
            .filter(|p| {
                let (Some(before), Some(after)) = (was.reach(&p.name), now.reach(&p.name)) else {
                    return false;
                };
                before.own == after.own
                    && before
                        .all
                        .iter()
                        .all(|(n, e)| after.all.get(n).is_none_or(|a| a == e))
                    && !named
                        .iter()
                        .any(|n| before.all.contains_key(n) && after.all.contains_key(n))
            })
            .map(|p| p.name.clone())
            .collect(),
    )
}

// One package of a lock, its dependencies as the names the lock resolved them to.
#[derive(Default)]
struct Package {
    name: String,
    version: String,
    source: String,
    checksum: String,
    deps: Vec<String>,
}

impl Package {
    // The name a dependency's words are the start of: `serde`, `serde 1.0.1` or `serde 1.0.1 (registry+...)`.
    fn full(&self) -> String {
        format!("{} {} ({})", self.name, self.version, self.source)
    }

    // One line of the package's entry; none where it is no form an entry has.
    fn take(&mut self, line: &str) -> Option<()> {
        let word = |s: &str| {
            s.trim_end_matches(',')
                .strip_prefix('"')?
                .strip_suffix('"')
                .map(str::to_owned)
        };
        match line.split_once(" = ") {
            Some(("name", v)) => self.name = word(v)?,
            Some(("version", v)) => self.version = word(v)?,
            Some(("source", v)) => self.source = word(v)?,
            Some(("checksum", v)) => self.checksum = word(v)?,
            Some(("dependencies", "[")) => {}
            None if line == "]" => {}
            None => self.deps.push(word(line.trim_start())?),
            Some(_) => return None,
        }
        Some(())
    }
}

// What a package builds from: the packages its entry names, and by name every one it reaches, itself among them - an outside one
// with its whole entry, a workspace crate by name alone, as its own entry is its own.
struct Reach {
    own: BTreeSet<String>,
    all: BTreeMap<String, BTreeSet<String>>,
}

// A lock's packages by their full names.
struct Lock(BTreeMap<String, Package>);

impl Lock {
    // None where a line of it is no form the lock has, or a dependency names no one package.
    fn read(text: &str) -> Option<Self> {
        let mut found: Vec<Package> = Vec::new();
        for line in text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            if line == "[[package]]" {
                found.push(Package::default());
            } else if let Some(at) = found.last_mut() {
                at.take(line)?;
            } else if !line.starts_with("version = ") {
                return None;
            }
        }
        let all: Vec<String> = found.iter().map(Package::full).collect();
        for package in &mut found {
            for dep in &mut package.deps {
                let start = format!("{dep} ");
                let mut hits = all.iter().filter(|f| *f == dep || f.starts_with(&start));
                let hit = hits.next()?.clone();
                if hits.next().is_some() {
                    return None;
                }
                *dep = hit;
            }
        }
        Some(Self(all.into_iter().zip(found).collect()))
    }

    // What the workspace's crate `name` builds from; none where the lock holds no such crate.
    fn reach(&self, name: &str) -> Option<Reach> {
        let crate_of = |p: &&Package| p.source.is_empty() && p.name == name;
        let start = self.0.values().find(crate_of)?;
        let mut all: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut todo = vec![start];
        while let Some(at) = todo.pop() {
            let entry = if at.source.is_empty() {
                at.name.clone()
            } else {
                format!("{} {} {:?}", at.full(), at.checksum, at.deps)
            };
            if all.entry(at.name.clone()).or_default().insert(entry) {
                todo.extend(at.deps.iter().filter_map(|d| self.0.get(d)));
            }
        }
        Some(Reach {
            own: start.deps.iter().cloned().collect(),
            all,
        })
    }
}

// A manifest's entries, `(table, key)` to its value, comments left out. None where a line of it is neither a table's header nor a
// key's value.
fn items(text: &str) -> Option<BTreeMap<(String, String), String>> {
    let mut found: BTreeMap<(String, String), String> = BTreeMap::new();
    let (mut table, mut open) = (String::new(), None::<((String, String), i32)>);
    for line in text.lines() {
        let (line, depth) = bare(line)?;
        if line.is_empty() {
            continue;
        }
        let (at, value, depth) = if let Some((at, before)) = open.take() {
            (at, line, before + depth)
        } else if line.starts_with('[') {
            table = line.trim_matches(['[', ']']).to_owned();
            // a table's presence is an entry too: one with no key still says something
            found.entry((table.clone(), String::new())).or_default();
            continue;
        } else {
            let (key, value) = line.split_once('=')?;
            ((table.clone(), key.trim().to_owned()), value.trim(), depth)
        };
        found.entry(at.clone()).or_default().push_str(value);
        open = (depth > 0).then_some((at, depth));
    }
    open.is_none().then_some(found)
}

// `line` without its comment and the white space about it, and how many brackets it leaves open; none where a string is left open or
// is a multi-line one.
fn bare(line: &str) -> Option<(&str, i32)> {
    let (mut quote, mut depth, mut end) = (None, 0, line.len());
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (Some(q), _) if q == c => quote = None,
            (Some('"'), '\\') => return None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '#') => {
                end = at;
                break;
            }
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth -= 1,
            _ => {}
        }
    }
    let multi = line.contains("\"\"\"") || line.contains("'''");
    (quote.is_none() && !multi).then(|| (line[..end].trim(), depth))
}

// The packages whose shared entry or profile override differs between two manifests; none where something of every crate's does.
fn named(
    was: &BTreeMap<(String, String), String>,
    now: &BTreeMap<(String, String), String>,
) -> Option<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let keys: BTreeSet<_> = was.keys().chain(now.keys()).collect();
    for at in keys.into_iter().filter(|k| was.get(*k) != now.get(*k)) {
        let (table, key) = (at.0.as_str(), at.1.as_str());
        if table == "workspace" && ["members", "exclude", "default-members"].contains(&key) {
            continue;
        }
        if table == SHARED && !key.is_empty() {
            // added or gone, it reaches only the crates whose own manifests name it
            if let (Some(a), Some(b)) = (was.get(at), now.get(at)) {
                for value in [a, b] {
                    found.insert(shared(key, value)?.to_owned());
                }
            }
            continue;
        }
        found.insert(overridden(table)?.to_owned());
    }
    Some(found)
}

// The package a shared entry asks for: its `package`, or its key; none where it is written another way.
fn shared<'a>(key: &'a str, value: &'a str) -> Option<&'a str> {
    if value.contains("package") {
        let rest = value.split_once("package = \"")?.1;
        return rest.split_once('"').map(|(name, _)| name);
    }
    plain(key).then_some(key)
}

fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// The one package `[profile.<p>.package.<name>]` sets; none for any other table, `"*"` or a name with a version.
fn overridden(table: &str) -> Option<&str> {
    let (_, name) = table.strip_prefix("profile.")?.split_once(".package.")?;
    let name = name.trim_matches('"');
    plain(name).then_some(name)
}
