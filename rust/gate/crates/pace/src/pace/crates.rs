// THE CRATES, by their manifests: which one a file is in, and which stand on which, so that a compiled crate can be told as one that the
// change needed or one that it did not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::git;

#[derive(Debug, Default)]
pub struct Crates {
    // each crate's directory with its slash, and its name
    dirs: Vec<(String, String)>,
    // the crates that each crate names among its dependencies
    on: BTreeMap<String, BTreeSet<String>>,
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
            } else if table == "[dependencies]" {
                if let Some((_, name)) = all.dirs.last().filter(|(d, _)| d == dir) {
                    let on = all.on.entry(name.clone()).or_default();
                    on.insert(key.trim().to_owned());
                }
            }
        }
        Ok(all)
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

    // Whether `name` is one of ours: only those have a change of ours to stand on.
    #[must_use]
    pub fn ours(&self, name: &str) -> bool {
        self.dirs.iter().any(|(_, n)| n == name)
    }

    // Whether `name` stands on one of `own`, at any depth.
    #[must_use]
    pub fn stands_on(&self, name: &str, own: &BTreeSet<String>) -> bool {
        self.below(name).iter().any(|c| own.contains(*c))
    }

    // The crates that `name` stands on, at any depth.
    #[must_use]
    pub fn below(&self, name: &str) -> BTreeSet<&str> {
        let (mut seen, mut next) = (BTreeSet::new(), vec![name]);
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
