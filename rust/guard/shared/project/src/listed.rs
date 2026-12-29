// The programs a project hands over to the tools: its commands, checks, guards and reviews, listed by name in `.settings/project/<kind>.toml`,
// `<name> = "<program and its words>"`. The tools are built on none of them: `karo_os::listed` starts each, with what it is to judge on its
// input. This reads the list alone, since that crate stands above this one.
//
// A tree older than a list is asked as its checkout has it, or that checkout's coordinator, as its names are. A list that is broken, or in
// none of the three for a tree of this project, is an error: read as empty, every check on it would pass unasked.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

// The kind of the list that holds the project's reports, which `karo-gate measure` starts.
pub const MEASURES: &str = "measures";
// The kind of the list that holds the project's commands.
pub const COMMANDS: &str = "commands";
// The kind of the list that holds the checks of the project's own work.
pub const CHECKS: &str = "checks";
// The kind of the list that holds the reviews of the project's own work.
pub const REVIEWS: &str = "reviews";
// The kind of the list that holds what a landing asks of the project.
pub const LANDING: &str = "landing";
// The kind of the list that holds what the project asks of its tasks as they start and stop.
pub const TASKS: &str = "tasks";
// The kind of the list that holds what the project runs beside the lane's builders.
pub const LANE: &str = "lane";

// The list of `kind`, from the tree's top.
#[must_use]
pub fn file(kind: &str) -> String {
    format!(".settings/project/{kind}.toml")
}

// One program that a project lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    // the program and its words, as the list has them; never blank
    pub command: String,
    // the list it stands in, for what is said of it
    pub list: PathBuf,
    // the top of the tree that list is in
    pub top: PathBuf,
}

impl Listed {
    // The program to start, and its words. One named by a path is that of the tree the list was read from, and never an older tree's own: a
    // line fits the programs that stand beside it (F532.T24: an older launcher knows no `project`).
    #[must_use]
    pub fn program(&self) -> (String, Vec<&str>) {
        let mut words = self.command.split_whitespace();
        let program = words.next().unwrap_or_default();
        let path = match program.contains('/') {
            true => self.top.join(program),
            false => PathBuf::from(program),
        };
        (path.to_string_lossy().into_owned(), words.collect())
    }

    // The folder of the package it is built from, where the gate's launcher starts it (`<launcher> project <folder> <word>...`); none for any
    // other program.
    #[must_use]
    pub fn folder(&self) -> Option<&str> {
        let mut words = self.command.split_whitespace().skip(1);
        words.next().filter(|w| *w == "project")?;
        words.next()
    }

    // What is said where it gave no answer that can be used.
    #[must_use]
    pub fn failed(&self, why: &str) -> String {
        let (name, command, list) = (&self.name, &self.command, self.list.display());
        format!("the project's `{name}` (`{command}`, in {list}) failed: {why}")
    }
}

// The text of the settings file `rel` and the top of the tree it was read from: `root`'s own, or where that is older than the file, its
// checkout's or that checkout's coordinator's; none where none of them has it.
//
// # Errors
// The file cannot be read, or is missing from a tree of this project.
pub(crate) fn text(root: &Path, rel: &str) -> Result<Option<(PathBuf, String)>, String> {
    for top in std::iter::once(root.to_path_buf()).chain(super::trees(root)) {
        match std::fs::read_to_string(top.join(rel)) {
            Ok(text) => return Ok(Some((top, text))),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{} cannot be read: {e}", top.join(rel).display())),
        }
    }
    super::settings::missing(root, rel).map_or(Ok(None), Err)
}

// The programs of `kind` that the project of the tree at `root` lists, in the list's order; none where the project has no such list.
//
// # Errors
// The list is broken, cannot be read, or is missing from a tree of this project.
pub fn read(root: &Path, kind: &str) -> Result<Vec<Listed>, String> {
    let rel = file(kind);
    let Some((top, text)) = text(root, &rel)? else {
        return Ok(Vec::new());
    };
    let list = top.join(&rel);
    let broken = |why: String| format!("{} cannot be read: {why}", list.display());
    let all: Map<String, Value> = basic_toml::from_str(&text).map_err(|e| broken(e.to_string()))?;
    let one = |(name, command): (&String, &Value)| {
        let command = command.as_str().filter(|c| !c.trim().is_empty());
        let command = command.ok_or_else(|| broken(format!("`{name}` names no program")))?;
        Ok(Listed {
            name: name.clone(),
            command: command.to_owned(),
            list: list.clone(),
            top: top.clone(),
        })
    };
    all.iter().map(one).collect()
}

// The line `name` of the list of `kind` for the tree at `root`: its own, or where its list is from before the line, that of its checkout or
// that checkout's coordinator; none where the project has no such list. For a caller that cannot judge without the answer.
//
// # Errors
// As [`read`]'s, or the project has the list and none of the three has the line.
pub fn line(root: &Path, kind: &str, name: &str) -> Result<Option<Listed>, String> {
    let own = read(root, kind)?;
    if own.is_empty() {
        return Ok(None);
    }
    let named = |all: Vec<Listed>| all.into_iter().find(|l| l.name == name);
    if let Some(found) = named(own) {
        return Ok(Some(found));
    }
    for top in super::trees(root) {
        if let Some(found) = named(read(&top, kind)?) {
            return Ok(Some(found));
        }
    }
    let list = root.join(file(kind));
    Err(format!(
        "{} has no line `{name}`, which this build of the tools asks: take develop into the tree",
        list.display()
    ))
}

#[cfg(test)]
mod tests;
