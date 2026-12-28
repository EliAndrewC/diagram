// Which file each path in the tree's Rust code leads to, so that code built on a module of the other side is seen where no `Cargo.toml`
// tells it: the module stands in a crate of its user's own side. A path is followed through `use`, a re-export included, to the module that
// defines what it names. A file is read when a path first leads to it, below its crate's `lib.rs` or `main.rs`, so that a check of a few lines
// reads a few files. One that no crate declares is one alone.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::code::{self, Module, Part};
use super::Manifest;
use crate::sides::{Lists, Side};
use crate::source::Source;

// How many `use`s are followed from one path: those of two modules can name each other without end.
// PROCESS: NONE
const FOLLOWED: usize = 12;

pub struct Modules {
    source: Source,
    // the Rust files there are
    rust: HashSet<String>,
    // the folder of each `Cargo.toml`, and those whose crates were read whole
    homes: Vec<String>,
    whole: BTreeSet<String>,
    all: Vec<Node>,
    // the module that each file read so far is
    of_file: HashMap<String, usize>,
    // the folder of each library's package, by the name code calls the library
    crates: HashMap<String, String>,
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
    // The modules of the Rust files among `tracked`, as `source` has them.
    #[must_use]
    pub fn of(source: Source, tracked: &[String]) -> Self {
        let homes = tracked.iter().filter_map(|p| p.strip_suffix("/Cargo.toml"));
        let homes: Vec<String> = homes.map(str::to_owned).collect();
        let manifests: Vec<String> = homes.iter().map(|h| format!("{h}/Cargo.toml")).collect();
        let asked: Vec<&str> = manifests.iter().map(String::as_str).collect();
        let (mut crates, mut named) = (HashMap::new(), HashMap::new());
        for ((home, manifest), about) in homes.iter().zip(&asked).zip(source.texts(&asked)) {
            let mut reading = Manifest::default();
            let on = about.lines().filter_map(|l| reading.package(manifest, l));
            named.insert(home.clone(), on.map(|(home, _)| home).collect());
            crates.extend(library(&about).map(|name| (name, home.clone())));
        }
        let rust = tracked.iter().filter(|p| p.ends_with(".rs"));
        Self {
            source,
            rust: rust.cloned().collect(),
            homes,
            whole: BTreeSet::new(),
            all: Vec::new(),
            of_file: HashMap::new(),
            crates,
            named,
        }
    }

    // The module that `file` is, read as one below `parent` where it was not read yet; none where there is no such file.
    fn file(&mut self, file: &str, home: &str, parent: Option<usize>) -> Option<usize> {
        if let Some(at) = self.of_file.get(file) {
            return Some(*at);
        }
        let text = self.rust.contains(file).then(|| self.source.text(file))?;
        let first = self.put(file, &text?, home, parent);
        self.of_file.insert(file.to_owned(), first);
        Some(first)
    }

    // The modules of `text`, which `file` holds or held, put below `parent`; the first is the file's own.
    fn put(&mut self, file: &str, text: &str, home: &str, parent: Option<usize>) -> usize {
        let first = self.all.len();
        for code in code::read(text) {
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
        first
    }

    // The module `name` that the module `at` declares.
    fn child(&mut self, at: usize, name: &str) -> Option<usize> {
        let node = &self.all[at];
        if let Some(child) = node.children.get(name) {
            return Some(*child);
        }
        let given = node.code.declared.get(name)?;
        let places = places(&node.file, &node.code, name, given.as_deref());
        let home = node.home.clone();
        let mut places = places.iter();
        let child = places.find_map(|p| self.file(p, &home, Some(at)))?;
        self.all[at].children.insert(name.to_owned(), child);
        Some(child)
    }

    // The folder of the package that the file at `path` belongs to.
    fn home(&self, path: &str) -> String {
        let above = self.homes.iter().filter(|h| Path::new(path).starts_with(h));
        above.max_by_key(|h| h.len()).cloned().unwrap_or_default()
    }

    // The module of the package at `home` that its folders say `path` is, and how many of its names no module declares.
    fn down(&mut self, path: &str, home: &str) -> Option<(usize, usize)> {
        let below = path.strip_prefix(home)?.strip_prefix("/src/")?;
        let names: Vec<&str> = below.trim_end_matches(".rs").split('/').collect();
        let names: Vec<&str> = names.into_iter().filter(|n| *n != "mod").collect();
        let mut nearest = None;
        for first in ["lib", "main"] {
            let Some(mut at) = self.file(&format!("{home}/src/{first}.rs"), home, None) else {
                continue;
            };
            let mut left = names.len();
            for name in &names {
                let Some(child) = self.child(at, name) else {
                    break;
                };
                (at, left) = (child, left - 1);
            }
            if nearest.is_none_or(|(_, l)| left < l) {
                nearest = Some((at, left));
            }
        }
        nearest
    }

    // The module that the file at `path` is: where its folders say, else where a `#[path]` of its crate puts it, else one alone.
    fn at(&mut self, path: &str) -> Option<usize> {
        if !self.rust.contains(path) {
            return None;
        }
        let home = self.home(path);
        if !self.of_file.contains_key(path) {
            self.down(path, &home);
        }
        if !self.of_file.contains_key(path) && self.whole.insert(home.clone()) {
            self.read_whole(&home);
        }
        self.file(path, &home, None)
    }

    // Every file that the crates of the package at `home` declare, read.
    fn read_whole(&mut self, home: &str) {
        for first in ["lib", "main"] {
            self.file(&format!("{home}/src/{first}.rs"), home, None);
        }
        let mut at = 0;
        while let Some(node) = self.all.get(at) {
            let ours = node.home == home;
            let names: Vec<String> = node.code.declared.keys().cloned().collect();
            for name in names.iter().filter(|_| ours) {
                self.child(at, name);
            }
            at += 1;
        }
    }

    // The module that the file at `path` was with the text `gone`, put where its folders say it stood.
    fn before(&mut self, path: &str, gone: &str) -> usize {
        let home = self.home(path);
        let parent = self.down(path, &home).map(|(at, left)| {
            // the file still stands, or its folder's module does
            if left == 0 {
                self.all[at].parent
            } else {
                at
            }
        });
        self.put(path, gone, &home, parent)
    }

    // What the file at `path` is built on across the line, on the lines that `wanted` takes: as it stands, or by its earlier text `gone`. What
    // its own crate's `Cargo.toml` tells already is left out.
    #[must_use]
    pub fn ties(
        &mut self,
        path: &str,
        lists: &Lists,
        gone: Option<&str>,
        wanted: &dyn Fn(usize) -> bool,
    ) -> HashMap<usize, Built> {
        let mut out: HashMap<usize, Built> = HashMap::new();
        if !path.ends_with(".rs") {
            return out;
        }
        let first = gone.map(|text| self.before(path, text));
        let Some(first) = first.or_else(|| self.at(path)) else {
            return out;
        };
        let side = lists.side(path);
        let home = self.all[first].home.clone();
        let of = |home: &str| lists.side(&format!("{home}/Cargo.toml"));
        let named = self.named.get(&home).cloned().unwrap_or_default();
        let ours = of(&home) == side;
        let own = self.all[first..].iter().take_while(|n| n.file == path);
        // the paths are taken out while they are followed, which reads more files into the list
        let own: Vec<Vec<Vec<Part>>> = own.map(|n| n.code.paths.clone()).collect();
        for (at, paths) in own.iter().enumerate() {
            for written in paths {
                let Some(last) = written.last().filter(|last| wanted(last.line)) else {
                    continue;
                };
                let Some((to, _)) = self.follow(first + at, &code::names(written), FOLLOWED) else {
                    continue;
                };
                let to = &self.all[to];
                let other = lists.side(&to.file);
                let told = named.contains(&to.home) && ours && of(&to.home) == other;
                let across = matches!(other, Some(Side::Factory | Side::MapProject));
                if !across || other == side || told {
                    continue;
                }
                let line = out.entry(last.line).or_default();
                if !line.on.iter().any(|o| o.0 == to.file) {
                    line.on.push((to.file.clone(), last.from));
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
    fn follow(&mut self, at: usize, path: &[String], left: usize) -> Option<(usize, bool)> {
        let left = left.checked_sub(1)?;
        let (first, rest) = path.split_first()?;
        let (mut now, mut whole) = match first.as_str() {
            "crate" => (self.all[at].root, true),
            "self" => (at, true),
            "super" => (self.all[at].parent, true),
            name => match self.step(at, name, left) {
                Some(found) => found,
                None => (self.library(name)?, true),
            },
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

    // The first module of the library that code calls `name`.
    fn library(&mut self, name: &str) -> Option<usize> {
        let home = self.crates.get(name)?.clone();
        self.file(&format!("{home}/src/lib.rs"), &home, None)
    }

    // What `name` is in the module `at`: a module below it, what a `use` brings in, an item of its own, or one of a module it takes all of.
    fn step(&mut self, at: usize, name: &str, left: usize) -> Option<(usize, bool)> {
        if let Some(child) = self.child(at, name) {
            return Some((child, true));
        }
        let code = &self.all[at].code;
        if let Some(path) = code.brought.get(name).cloned() {
            return self.follow(at, &path, left);
        }
        if code.items.contains(name) {
            return Some((at, false));
        }
        let all_of = code.all_of.clone();
        all_of.iter().find_map(|path| {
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
