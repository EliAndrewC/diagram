// THE CRATES, by their manifests: which one a file is in, and which stand on which, so that a compiled crate can be told as one that the
// change needed or one that it did not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::git;
use super::lines::Line;

#[derive(Clone, Debug, Default)]
pub struct Crates {
    // each crate's directory with its slash, and its name
    dirs: Vec<(String, String)>,
    // the crates that each crate names among its dependencies
    on: BTreeMap<String, BTreeSet<String>>,
    // those that its tests name beside them
    tests: BTreeMap<String, BTreeSet<String>>,
    // those with a program of their own, or tests beside their source, which link their library
    programs: BTreeSet<String>,
}

// Whether the file `path` is part of a program that links its crate's library.
fn links(path: &str) -> bool {
    let beside = path.contains("/tests/") && !path.contains("/src/");
    beside || path.ends_with("/src/main.rs") || path.contains("/src/bin/")
}

impl Crates {
    // The crates at `rev`.
    //
    // # Errors
    // Git's own words, which are none where no manifest stands there.
    pub fn at(common: &Path, rev: &str) -> Result<Self, String> {
        // every line that opens a table, names a crate or names a dependency, of all manifests at once
        let words = [
            "grep",
            "-E",
            r"^(\[|[A-Za-z0-9_-]+ *[=.])",
            rev,
            "--",
            "rust/**/Cargo.toml",
        ];
        let said = git(common, &words)?;
        let mut all = Self::default();
        let mut table = String::new();
        for line in said.lines() {
            let line = line.strip_prefix(rev).unwrap_or(line);
            let Some((path, text)) = line.trim_start_matches(':').split_once(':') else {
                continue;
            };
            if text.starts_with('[') {
                text.trim().clone_into(&mut table);
                continue;
            }
            let (key, value) = text.split_once(['=', '.']).unwrap_or((text, ""));
            let dir = path.trim_end_matches("Cargo.toml");
            if table == "[package]" && key.trim() == "name" {
                let name = value.trim().trim_matches('"').to_owned();
                all.dirs.push((dir.to_owned(), name));
            } else if ["[dependencies]", "[dev-dependencies]"].contains(&table.as_str()) {
                if let Some((_, name)) = all.dirs.last().filter(|(d, _)| d == dir) {
                    let on = if table == "[dependencies]" {
                        &mut all.on
                    } else {
                        &mut all.tests
                    };
                    let on = on.entry(name.clone()).or_default();
                    on.insert(key.trim().to_owned());
                }
            }
        }
        let files = git(common, &["ls-tree", "-r", "--name-only", rev, "--", "rust"])?;
        let files: Vec<String> = files
            .lines()
            .filter(|f| links(f))
            .map(str::to_owned)
            .collect();
        all.programs = all.changed(&files);
        Ok(all)
    }

    // The crates as they stood where `lines` were built: with each dependency that cargo gave as its reason to make a crate again, though the
    // manifests read name it no more. None where the reasons tell nothing new. A tree builds by the manifests it has then, and another's
    // landing may take a dependency out before the task's own commit does (S2363's and S2370's, 2026-12-28).
    // PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
    #[must_use]
    pub fn as_built<'l>(&self, lines: impl Iterator<Item = &'l Line>) -> Option<Self> {
        let mut all: Option<Self> = None;
        for (u, _) in lines.filter(|l| l.is("build")).flat_map(Line::units) {
            let Some(dep) = u.why.as_deref().and_then(|w| w.strip_prefix("dep ")) else {
                continue;
            };
            let known = all.as_ref().unwrap_or(self).names(&u.name, u.tests(), dep);
            if known || dep == u.name || !self.ours(dep) {
                continue;
            }
            let all = all.get_or_insert_with(|| self.clone());
            let on = if u.tests() {
                &mut all.tests
            } else {
                &mut all.on
            };
            on.entry(u.name.clone()).or_default().insert(dep.to_owned());
        }
        all
    }

    // Whether `name`, or its tests where `tests`, names `dep` itself among its dependencies.
    fn names(&self, name: &str, tests: bool, dep: &str) -> bool {
        let has =
            |of: &BTreeMap<String, BTreeSet<String>>| of.get(name).is_some_and(|d| d.contains(dep));
        has(&self.on) || tests && has(&self.tests)
    }

    // The crates that `files` are in, each by the deepest directory.
    #[must_use]
    pub fn changed(&self, files: &[String]) -> BTreeSet<String> {
        let of = |f: &String| {
            let held = self.dirs.iter().filter(|(d, _)| f.starts_with(d.as_str()));
            held.max_by_key(|(d, _)| d.len()).map(|(_, n)| n.clone())
        };
        files.iter().filter_map(of).collect()
    }

    // Whether `name` has a program of its own, or tests beside its source.
    #[must_use]
    pub fn has_program(&self, name: &str) -> bool {
        self.programs.contains(name)
    }

    // Whether `name` is one of ours: only those have a change of ours to stand on.
    #[must_use]
    pub fn ours(&self, name: &str) -> bool {
        self.dirs.iter().any(|(_, n)| n == name)
    }

    // Whether `name`, or its tests where `tests`, stands on one of `own`, at any depth.
    #[must_use]
    pub fn stands_on(&self, name: &str, tests: bool, own: &BTreeSet<String>) -> bool {
        self.below(name, tests).iter().any(|c| own.contains(*c))
    }

    // How many crates are built on `name`, by their libraries or their tests: a change of `name` has each compiled again. A dependency that only
    // a feature turns on counts, since test builds turn it on.
    // PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
    #[must_use]
    pub fn users(&self, name: &str) -> usize {
        let others = self.dirs.iter().filter(|(_, n)| n != name);
        others
            .filter(|(_, n)| self.below(n, true).contains(name))
            .count()
    }

    // The crates that `name`, or its tests where `tests`, stands on, at any depth.
    #[must_use]
    pub fn below(&self, name: &str, tests: bool) -> BTreeSet<&str> {
        let (mut seen, mut next) = (BTreeSet::new(), vec![name]);
        let more = self.tests.get(name).filter(|_| tests);
        for d in more.into_iter().flatten() {
            if seen.insert(d.as_str()) {
                next.push(d);
            }
        }
        while let Some(n) = next.pop() {
            for d in self.on.get(n).into_iter().flatten() {
                if seen.insert(d.as_str()) {
                    next.push(d);
                }
            }
        }
        seen
    }
}

// `make crate-users`: a line for each of `asked`, a crate's name or its directory, with how many crates are built on it at `tree`'s HEAD.
//
// # Errors
// None was asked for, one is no crate of ours, or git's own words.
pub fn report(tree: &Path, asked: &[&str]) -> Result<String, String> {
    if asked.is_empty() {
        return Err("name one crate or more: CRATE=\"<directory or name> ...\"".to_owned());
    }
    let all = Crates::at(tree, "HEAD")?;
    let mut out = String::new();
    for a in asked {
        let within = all.changed(&[format!("{}/", a.trim_end_matches('/'))]);
        let name = within.first().map_or(*a, String::as_str);
        if !all.ours(name) {
            return Err(format!("{a} is no crate of rust/ at HEAD"));
        }
        let (n, of) = (all.users(name), all.dirs.len());
        out += &format!("{name}: {n} of {of} crates are built on it\n");
    }
    Ok(out)
}
