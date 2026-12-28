// Which file each path in the tree's Rust code leads to, so that code built on a module of the other side is seen where no `Cargo.toml`
// tells it: the module stands in a crate of its user's own side. Every crate is read from its `lib.rs` or `main.rs` down, and a path is
// followed through `use`, a re-export included, to the module that defines what it names. A file that no crate declares is one alone.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use super::code::{self, Module, Part};
use super::Manifest;
use crate::sides::{Lists, Side};

// How many `use`s are followed from one path: those of two modules can name each other without end.
// PROCESS: NONE
const FOLLOWED: usize = 12;

#[derive(Default)]
pub struct Modules {
    all: Vec<Node>,
    // the module that each file is
    of_file: HashMap<String, usize>,
    // the first module of each library, by the name code calls it
    crates: HashMap<String, usize>,
    // the folders of the packages that the `Cargo.toml` of each package's folder names
    named: HashMap<String, BTreeSet<String>>,
}

struct Node {
    file: String,
    // the folder of its crate's `Cargo.toml`
    home: String,
    root: usize,
    parent: usize,
    children: BTreeMap<String, usize>,
    code: Module,
}

// A line's ties to the other side: the file each leads to with where its last part begins, and the places of all parts.
#[derive(Default)]
pub struct Built {
    pub on: Vec<(String, usize)>,
    pub spans: Vec<(usize, usize)>,
}

impl Modules {
    // The modules of the Rust files among `tracked`, as `root` has them.
    #[must_use]
    pub fn of(root: &Path, tracked: &[String]) -> Self {
        let text = |path: &str| std::fs::read_to_string(root.join(path)).ok();
        let rust = tracked.iter().filter(|p| p.ends_with(".rs"));
        let mut unread: BTreeMap<&str, String> =
            rust.filter_map(|p| Some((p.as_str(), text(p)?))).collect();
        let mut out = Self::default();
        let mut homes = Vec::new();
        for manifest in tracked.iter().filter(|p| p.ends_with("/Cargo.toml")) {
            let home = manifest.trim_end_matches("/Cargo.toml");
            homes.push(home);
            let about = text(manifest).unwrap_or_default();
            let mut reading = Manifest::default();
            let named = about.lines().filter_map(|l| reading.package(manifest, l));
            out.named
                .insert(home.to_owned(), named.map(|(home, _)| home).collect());
            for first in ["lib", "main"] {
                let file = format!("{home}/src/{first}.rs");
                if let Some(at) = out.file(&mut unread, &file, home, None) {
                    let name = library(&about);
                    out.crates
                        .extend(name.filter(|_| first == "lib").map(|n| (n, at)));
                }
            }
        }
        while let Some(file) = unread.keys().next().map(|f| (*f).to_owned()) {
            let above = homes.iter().filter(|h| Path::new(&file).starts_with(h));
            let home = above.max_by_key(|h| h.len()).copied().unwrap_or_default();
            out.file(&mut unread, &file, home, None);
        }
        out
    }

    // The file read as a module below `parent`, with all it declares; none where it is not there or was read before.
    fn file(
        &mut self,
        unread: &mut BTreeMap<&str, String>,
        file: &str,
        home: &str,
        parent: Option<usize>,
    ) -> Option<usize> {
        let modules = code::read(&unread.remove(file)?);
        let first = self.all.len();
        self.of_file.insert(file.to_owned(), first);
        for code in modules {
            let at = self.all.len();
            // a module written out inside the file stands below the one before its last name
            let above = code.inside.split_last().map(|(name, above)| {
                let above = above.iter().fold(first, |m, n| self.all[m].children[n]);
                self.all[above].children.insert(name.clone(), at);
                above
            });
            let parent = above.or(parent).unwrap_or(at);
            self.all.push(Node {
                file: file.to_owned(),
                home: home.to_owned(),
                root: if parent == at {
                    at
                } else {
                    self.all[parent].root
                },
                parent,
                children: BTreeMap::new(),
                code,
            });
        }
        for at in first..self.all.len() {
            let code = &self.all[at].code;
            let wanted = code.declared.iter();
            let wanted: Vec<_> = wanted
                .map(|(name, given)| (name.clone(), places(file, code, name, given.as_deref())))
                .collect();
            for (name, places) in wanted {
                let mut places = places.iter();
                let child = places.find_map(|p| self.file(unread, p, home, Some(at)));
                self.all[at].children.extend(child.map(|c| (name, c)));
            }
        }
        Some(first)
    }

    // What the file at `path` is built on across the line, by line. What its own crate's `Cargo.toml` tells already is left out.
    #[must_use]
    pub fn ties(&self, path: &str, lists: &Lists) -> HashMap<usize, Built> {
        let mut out: HashMap<usize, Built> = HashMap::new();
        let Some(first) = self.of_file.get(path).copied() else {
            return out;
        };
        let side = lists.side(path);
        let home = |at: usize| &self.all[at].home;
        let of = |home: &str| lists.side(&format!("{home}/Cargo.toml"));
        let tied = |to: usize| {
            let other = lists.side(&self.all[to].file);
            let named = self.named.get(home(first));
            let told = named.is_some_and(|n| n.contains(home(to)))
                && of(home(first)) == side
                && of(home(to)) == other;
            matches!(other, Some(Side::Factory | Side::MapProject)) && other != side && !told
        };
        let own = self.all[first..].iter().enumerate();
        for (at, node) in own.take_while(|(_, node)| node.file == path) {
            for written in &node.code.paths {
                let to = self.follow(first + at, &code::names(written), FOLLOWED);
                let (Some(to), Some(last)) = (to.filter(|to| tied(to.0)), written.last()) else {
                    continue;
                };
                let on = (self.all[to.0].file.clone(), last.from);
                let line = out.entry(last.line).or_default();
                if !line.on.iter().any(|o| o.0 == on.0) {
                    line.on.push(on);
                }
                for Part { line, from, to, .. } in written {
                    out.entry(*line).or_default().spans.push((*from, *to));
                }
            }
        }
        out
    }

    // The module that `path`, written in the module `at`, leads to, and whether it is the whole path that names it; else it is the one that
    // defines the item where the path goes on. None where the path leaves the tree's code.
    fn follow(&self, at: usize, path: &[String], left: usize) -> Option<(usize, bool)> {
        let left = left.checked_sub(1)?;
        let (first, rest) = path.split_first()?;
        let (mut now, mut whole) = match first.as_str() {
            "crate" => (self.all[at].root, true),
            "self" => (at, true),
            "super" => (self.all[at].parent, true),
            name => {
                let library = || self.crates.get(name).map(|c| (*c, true));
                self.step(at, name, left).or_else(library)?
            }
        };
        for name in rest {
            if !whole {
                break;
            }
            (now, whole) = match name.as_str() {
                "super" => (self.all[now].parent, true),
                // a name not found, one that a macro makes, is the module's own
                name => self.step(now, name, left).unwrap_or((now, false)),
            };
        }
        Some((now, whole))
    }

    // What `name` is in the module `at`: a module below it, what a `use` brings in, an item of its own, or one of a module it takes all of.
    fn step(&self, at: usize, name: &str, left: usize) -> Option<(usize, bool)> {
        let node = &self.all[at];
        if let Some(child) = node.children.get(name) {
            return Some((*child, true));
        }
        if let Some(path) = node.code.brought.get(name) {
            return self.follow(at, path, left);
        }
        if node.code.items.contains(name) {
            return Some((at, false));
        }
        node.code.all_of.iter().find_map(|path| {
            let (from, whole) = self.follow(at, path, left)?;
            let left = left.checked_sub(1).filter(|_| whole && from != at)?;
            self.step(from, name, left)
        })
    }
}

// Where the file of `name` can stand, which the module `code` of `file` declares, the place that `given` says alone where it does.
fn places(file: &str, code: &Module, name: &str, given: Option<&str>) -> Vec<String> {
    let (folder, own) = file.rsplit_once('/').unwrap_or(("", file));
    if let Some(given) = given {
        return vec![below(folder, given)];
    }
    let own = own.trim_end_matches(".rs");
    let mut at = folder.to_owned();
    if !["lib", "main", "mod"].contains(&own) {
        at = format!("{at}/{own}");
    }
    for inside in &code.inside {
        at = format!("{at}/{inside}");
    }
    vec![format!("{at}/{name}.rs"), format!("{at}/{name}/mod.rs")]
}

// `to` as written from `folder`, its `.` and `..` followed.
#[must_use]
pub fn below(folder: &str, to: &str) -> String {
    let mut at: Vec<&str> = folder.split('/').collect();
    for part in to.split('/') {
        match part {
            "." => {}
            ".." => drop(at.pop()),
            name => at.push(name),
        }
    }
    at.join("/")
}

// What code calls the library of the package that the `Cargo.toml` of `text` describes.
fn library(text: &str) -> Option<String> {
    let mut names: BTreeMap<&str, String> = BTreeMap::new();
    let mut table = "";
    for line in text.lines() {
        if line.starts_with('[') {
            table = line;
        } else if let Some(name) = line.strip_prefix("name = \"") {
            let name = name.trim_end().trim_end_matches('"');
            names.insert(table, name.replace('-', "_"));
        }
    }
    names.remove("[lib]").or_else(|| names.remove("[package]"))
}

#[cfg(test)]
mod tests;
