// A project's own names, read from `.settings/project/names.toml` in the tree a command works in: the folders, files and lists that the tools
// must know and may not write out themselves. Code asks for one by its key, `here().file("shared-sheet")`, and gets none where the project
// names none, so a project with no such thing needs no line for it.
//
// THE TREE A COMMAND WORKS IN is the repository its working directory is in, and no other is asked, so one project's names never reach
// another's tree. Where the directory is in none, it is the project a guard's session was opened in (`CLAUDE_PROJECT_DIR`), or the tree a
// command of the gate was started from (`KARO_GATE_TREE`). A tree whose base is older than the file is read as its checkout has it, or that
// checkout's coordinator. Where none of the three has it, a tree of this project says so ([`settings::missing`]) and any other, a test's
// scratch repository say, is a project that names nothing.
//
// A FILE THAT DOES NOT PARSE is said and the next place asked, so that a merge's conflict marks in one tree take no name from the guards.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset, MAP_DECISIONS_MARKED_APART.new_tie_refused

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{Map, Value};

// The programs it hands over, a list a kind.
pub mod listed;
// The projects one container holds.
pub mod projects;
pub mod settings;
// A made-up project, for tests.
pub mod testkit;

// The file, from the tree's top.
pub const FILE: &str = ".settings/project/names.toml";

// A project's names.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Names {
    // The top of the tree they were read from; none where no project was found.
    pub top: Option<PathBuf>,
    tables: Map<String, Value>,
}

impl Names {
    // The names that `text`, the file's, holds.
    //
    // # Errors
    // Why it does not parse, or which of its values is neither a text nor a list of texts.
    pub fn read(text: &str) -> Result<Self, String> {
        let tables: Map<String, Value> = basic_toml::from_str(text).map_err(|e| e.to_string())?;
        for (name, table) in &tables {
            let entries = table.as_object();
            let entries = entries.ok_or_else(|| format!("`{name}` stands in no table"))?;
            let (key, fits): (_, fn(&Value) -> bool) = if name == "lists" {
                ("a list of texts", |v| {
                    v.as_array().is_some_and(|l| l.iter().all(Value::is_string))
                })
            } else {
                ("a text", Value::is_string)
            };
            if let Some((entry, _)) = entries.iter().find(|(_, v)| !fits(v)) {
                return Err(format!("`{entry}` of [{name}] is not {key}"));
            }
        }
        Ok(Self { top: None, tables })
    }

    // The names of the project whose tree `root` is in, for a tool told which tree it works on; a file passed over or missing is said.
    #[must_use]
    pub fn at(root: &Path) -> Self {
        let (names, said) = found(&[root.to_path_buf()]);
        said.iter().for_each(|line| eprintln!("{line}"));
        names
    }

    fn text(&self, table: &str, key: &str) -> Option<&str> {
        self.tables.get(table)?.get(key)?.as_str()
    }

    // The folder of the key `key`, with no `/` at its end.
    #[must_use]
    pub fn folder(&self, key: &str) -> Option<&str> {
        self.text("folders", key)
    }

    // The file of the key `key`.
    #[must_use]
    pub fn file(&self, key: &str) -> Option<&str> {
        self.text("files", key)
    }

    // The list of the key `key`; empty where the project has none.
    #[must_use]
    pub fn list(&self, key: &str) -> Vec<&str> {
        let list = self.tables.get("lists").and_then(|t| t.get(key));
        let list = list.and_then(Value::as_array).into_iter().flatten();
        list.filter_map(Value::as_str).collect()
    }

    // The list of the key `key`, for a reader to whom an empty one lets something by: where the file has no such key, as in a tree whose base
    // is older than the list, that of its checkout or of that checkout's coordinator; empty where none of the three has it.
    // PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
    #[must_use]
    pub fn list_kept(&self, key: &str) -> Vec<String> {
        let has = |names: &Self| {
            names
                .tables
                .get("lists")
                .is_some_and(|t| t.get(key).is_some())
        };
        let own = |names: &Self| names.list(key).into_iter().map(str::to_owned).collect();
        if has(self) {
            return own(self);
        }
        let older = self.top.as_deref().map(trees).unwrap_or_default();
        let texts = older
            .iter()
            .filter_map(|t| std::fs::read_to_string(t.join(FILE)).ok());
        let mut names = texts.filter_map(|text| Self::read(&text).ok());
        names.find(|n| has(n)).map(|n| own(&n)).unwrap_or_default()
    }
}

// The trees whose file is asked for `place`, in order: the one it is in, its checkout and that checkout's coordinator's; none where it is in
// no repository. A linked tree's `.git` is a file that names its git directory, `<checkout>/.git/worktrees/<id>`.
fn trees(place: &Path) -> Vec<PathBuf> {
    let Some(tree) = place.ancestors().find(|a| a.join(".git").exists()) else {
        return Vec::new();
    };
    let link = std::fs::read_to_string(tree.join(".git")).unwrap_or_default();
    let link = link.trim().strip_prefix("gitdir:").map(str::trim);
    let common = link.and_then(|dir| Path::new(dir).ancestors().find(|a| a.ends_with(".git")));
    let checkout = common.and_then(Path::parent).unwrap_or(tree);
    let coordinator = checkout.join(".worktrees/coordinator");
    vec![tree.to_path_buf(), checkout.to_path_buf(), coordinator]
}

// The names of the first of `places` that is in a repository, and what is to be said: of each file passed over, and of one that is missing.
fn found(places: &[PathBuf]) -> (Names, Vec<String>) {
    let mut said = Vec::new();
    let trees = places.iter().map(|p| trees(p)).find(|t| !t.is_empty());
    let trees = trees.unwrap_or_default();
    for top in &trees {
        let file = top.join(FILE);
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        match Names::read(&text) {
            Ok(names) => {
                let top = Some(top.clone());
                return (Names { top, ..names }, said);
            }
            Err(why) => {
                let line = format!("{} is passed over, mend it: {why}", file.display());
                // a tree that is its own checkout is asked twice
                said.retain(|l| *l != line);
                said.push(line);
            }
        }
    }
    said.extend(trees.first().and_then(|t| settings::missing(t, FILE)));
    (Names::default(), said)
}

// The places a project is looked for from, in order.
fn places(cwd: Option<PathBuf>, told: [Option<OsString>; 2]) -> Vec<PathBuf> {
    let told = told.into_iter().flatten().map(PathBuf::from);
    let places = cwd.into_iter().chain(told);
    places.filter(|p| p.is_absolute()).collect()
}

// What is made of the project's names, once a process: a `LazyLock` that a test's made-up project ([`testkit::shop`]) has a value of its own in.
pub struct Kept<T: 'static> {
    own: OnceLock<T>,
    shops: OnceLock<T>,
    make: fn() -> T,
}

impl<T> Kept<T> {
    pub const fn new(make: fn() -> T) -> Self {
        Self {
            own: OnceLock::new(),
            shops: OnceLock::new(),
            make,
        }
    }
}

impl<T> std::ops::Deref for Kept<T> {
    type Target = T;

    fn deref(&self) -> &T {
        let kept = if testkit::open() {
            &self.shops
        } else {
            &self.own
        };
        kept.get_or_init(self.make)
    }
}

// The names of the project this process works in, read once.
pub fn here() -> &'static Names {
    if testkit::open() {
        return testkit::names();
    }
    static HERE: OnceLock<Names> = OnceLock::new();
    HERE.get_or_init(|| {
        let told = ["CLAUDE_PROJECT_DIR", "KARO_GATE_TREE"].map(std::env::var_os);
        let (names, said) = found(&places(std::env::current_dir().ok(), told));
        said.iter().for_each(|line| eprintln!("{line}"));
        names
    })
}

#[cfg(test)]
mod tests;
