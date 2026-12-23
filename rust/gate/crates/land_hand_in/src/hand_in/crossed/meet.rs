// Where two changes meet, for `crossed.rs`: `staging`'s since the base the work was built on, and the work's on its tip. They meet
// where one side took out or altered a declaration - a function's signature, a type's or trait's body, a constant's type, a module,
// a re-export, a crate's dependency - and a file the other side changed names it more often than it did, in a place that can see
// it: the same file, the same crate naming its module, or a crate built on its crate and naming that. It is asked both ways round,
// since a hand-in that moves a function breaks `staging` as surely as one that calls a moved one. A crate whose manifest names a
// directory that is gone is met too.
//
// What it misses, left to the correctness tier: a struct's field used by code that never names the struct, a method whose module is
// not named in a crate built on it, a macro, a name reached only by a glob or a renamed import.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_core::build::closure;
use l7r_gate_core::record::repo::cat_blobs;

use super::super::super::unfinished::lines;
use super::super::{crates_of, must};
use super::code::{manifest, rust, Code, Decl, Seen};

// A crate to compile, and the first reason it is.
#[derive(Debug, PartialEq, Eq)]
pub struct Met {
    pub dir: String,
    pub why: String,
}

// A file one side changed: its path, its crate and its text before and after, read.
struct File {
    path: String,
    home: String,
    old: Code,
    new: Code,
}

impl File {
    // The directory its child modules stand in, and its module's name: none for a crate's root, whose names stand under `crate`.
    fn module(&self) -> (&str, &str) {
        let dir = self.path.trim_end_matches(".rs");
        let dir = ["/mod", "/lib", "/main"]
            .iter()
            .find_map(|root| dir.strip_suffix(root))
            .unwrap_or(dir);
        let name = dir.rsplit('/').next().unwrap_or_default();
        (dir, if name == "src" { "crate" } else { name })
    }

    // Whether its change names `decl` in more places than before, not a name of its own.
    fn adds(&self, decl: &Decl) -> bool {
        let count = |code: &Code| {
            let uses = code.uses.get(&decl.name).copied().unwrap_or_default();
            uses.plain + if decl.method() { uses.method } else { 0 }
        };
        count(&self.new) > count(&self.old)
    }
}

// The tree's crates as asked, each read once.
struct Crates<'a> {
    tree: &'a Path,
    compiled: BTreeMap<String, BTreeSet<String>>,
}

impl Crates<'_> {
    fn builds_on(&mut self, dir: &str, on: &str) -> bool {
        let tree = self.tree;
        self.compiled
            .entry(dir.to_owned())
            .or_insert_with(|| closure::compiled(tree, dir))
            .contains(on)
    }

    // The name code calls the crate at `dir` by: its library's where its manifest gives one, else its package's.
    fn called(&self, dir: &str) -> String {
        let text = std::fs::read_to_string(self.tree.join(dir).join("Cargo.toml"));
        let text = text.unwrap_or_default();
        let of = |table: &str| {
            let (_, rest) = text.split_once(table)?;
            let line = rest
                .lines()
                .skip(1)
                .take_while(|l| !l.starts_with('['))
                .find(|l| l.starts_with("name"))?;
            line.split('"').nth(1).map(|n| n.replace('-', "_"))
        };
        of("[lib]").or_else(|| of("[package]")).unwrap_or_default()
    }

    // Whether the change of `user` can mean the declaration `decl` that `from` held.
    fn sees(&mut self, user: &File, from: &File, decl: &Decl) -> bool {
        if user.path == from.path {
            return true;
        }
        if user.new.own.contains(&decl.name) {
            return false;
        }
        let names = |word: &str| user.new.words.contains(word);
        let (dir, module) = from.module();
        if user.home == from.home {
            let inside = user.path.starts_with(&format!("{dir}/"));
            return !from.path.ends_with(".rs")
                || (inside && names("super"))
                || (decl.seen != Seen::Module && (names(module) || decl.method()));
        }
        decl.seen == Seen::All
            && self.builds_on(&user.home, &from.home)
            && names(&self.called(&from.home))
            && (!decl.method() || module == "crate" || names(module))
    }
}

// The code files `paths` changed in, each read before (at `old`) and after (at `new`, or the working tree's where none).
fn files(tree: &Path, paths: Vec<String>, old: &str, new: Option<&str>) -> Vec<File> {
    let code = |p: &String| p.ends_with(".rs") || p.ends_with("/Cargo.toml");
    let paths: Vec<String> = paths.into_iter().filter(code).collect();
    let at = |rev: &str| {
        cat_blobs(
            tree,
            &paths
                .iter()
                .map(|p| format!("{rev}:{p}"))
                .collect::<Vec<_>>(),
        )
    };
    let on_disk = |p: &String| std::fs::read_to_string(tree.join(p)).unwrap_or_default();
    let after = new.map_or_else(|| paths.iter().map(on_disk).collect(), at);
    let texts = at(old).into_iter().zip(after);
    let read = |path: &str, text: &str| {
        if path.ends_with(".rs") {
            rust(text)
        } else {
            manifest(text)
        }
    };
    paths
        .iter()
        .zip(texts)
        .filter_map(|(path, (old, new))| {
            let home = crates_of(tree, std::iter::once(path.as_str())).pop()?;
            Some(File {
                path: path.clone(),
                home,
                old: read(path, &old),
                new: read(path, &new),
            })
        })
        .collect()
}

// Each crate of `users` whose change names a declaration `movers`' change took out or altered, added to `met`.
fn add(met: &mut BTreeMap<String, String>, crates: &mut Crates, movers: &[File], users: &[File]) {
    for from in movers {
        for decl in from.old.lost(&from.new) {
            for user in users.iter().filter(|u| u.adds(decl)) {
                if !met.contains_key(&user.home) && crates.sees(user, from, decl) {
                    let why = format!("{} names `{}` of {}", user.path, decl.name, from.path);
                    met.insert(user.home.clone(), why);
                }
            }
        }
    }
}

// The crates to compile of `tree`, its work applied on `tip` and last built on `from`.
pub fn met(tree: &Path, from: &str, tip: &str) -> Result<Vec<Met>, String> {
    let diff = ["diff", "--no-renames", "--name-only"];
    let work = lines(&must(tree, &[&diff[..], &[tip, "--", "rust"]].concat())?);
    let work = files(tree, work, tip, None);
    if work.is_empty() {
        return Ok(Vec::new());
    }
    let theirs = lines(&must(
        tree,
        &[&diff[..], &[from, tip, "--", "rust"]].concat(),
    )?);
    let theirs = files(tree, theirs, from, Some(tip));
    let mut crates = Crates {
        tree,
        compiled: BTreeMap::new(),
    };
    let mut met = BTreeMap::new();
    add(&mut met, &mut crates, &theirs, &work);
    add(&mut met, &mut crates, &work, &theirs);
    let homes: BTreeSet<&String> = work.iter().chain(&theirs).map(|f| &f.home).collect();
    for home in homes {
        let gone = |d: &String| !tree.join(d).join("Cargo.toml").is_file();
        if let Some(dir) = closure::named(tree, home).into_iter().find(gone) {
            met.entry(home.clone())
                .or_insert_with(|| format!("its manifest names {dir}, which is gone"));
        }
    }
    Ok(met.into_iter().map(|(dir, why)| Met { dir, why }).collect())
}
