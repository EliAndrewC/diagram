// `make split-rename`: the old names of the tooling and of this repository become the factory's own in a whole tree (F532.T38, FR-030). It is
// written for one use, the move's pause, and tried on copies before it: `renaming.md` of that feature says what it leaves to a person.
//
// What a name becomes is [`names`]'. Which files it reads comes from the lists of `.settings/split/` and `renaming.json` beside them:
// records of work done stay as they are, by the spec's exception, and so do lines that quote somebody (`> `). The names of the
// project's own packages are read from its `Cargo.toml` files. A tree with changes not committed is refused, so git can always undo it.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_tree::checks::git_z;
use serde_json::Value;

use crate::sides::{Lists, Side, DIR};
use crate::ties::place;

pub mod live;
pub mod names;

use names::{Names, Whose};

const LIST: &str = "renaming.json";

struct Rules {
    names: Names,
    kept_files: Vec<String>,
    records: Vec<String>,
}

// `make split-rename INTO=<tree>`, and `live <folder>`, which is [`live`]'s.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let said = match words[..] {
        [into] if !into.is_empty() => tree(Path::new(into)),
        ["live", folder] => rules(root).and_then(|r| live::folder(Path::new(folder), &r.names, false)),
        ["live", folder, "write"] => {
            rules(root).and_then(|r| live::folder(Path::new(folder), &r.names, true))
        }
        _ => return Reply { stdout: String::new(), stderr: "usage: make split-rename INTO=<a clean tree> | LIVE=<a .git or cache folder> [WRITE=1]\n".to_owned(), code: 2 },
    };
    match said {
        Ok(stdout) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(e) => Reply {
            stdout: String::new(),
            stderr: format!("split-rename: {e}\n"),
            code: 1,
        },
    }
}

fn tracked(root: &Path) -> Result<Vec<String>, String> {
    let files = git_z(root, &["ls-files", "-z"]);
    files.ok_or_else(|| format!("git lists no files of {}", root.display()))
}

// The rules as `root` has them, the project's own packages among the names kept.
fn rules(root: &Path) -> Result<Rules, String> {
    rules_of(root, &tracked(root)?, &Lists::read(root)?)
}

fn rules_of(root: &Path, files: &[String], lists: &Lists) -> Result<Rules, String> {
    let at = root.join(DIR).join(LIST);
    let text = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{LIST}: {e}"))?;
    let list = |key: &str| -> Result<Vec<String>, String> {
        let all = v[key]
            .as_array()
            .ok_or_else(|| format!("{LIST}: no list `{key}`"))?;
        Ok(all
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect())
    };
    let word = |key: &str| {
        let said = v[key].as_str().filter(|t| t.is_ascii() && !t.is_empty());
        said.ok_or_else(|| format!("{LIST}: no name under `{key}`"))
    };
    let (to, old) = (word("to")?, [word("tooling")?, word("repository")?]);
    let mut kept = list("kept names")?;
    let theirs = files
        .iter()
        .filter(|p| p.ends_with("Cargo.toml") && lists.side(p) == Some(Side::MapProject));
    for path in theirs {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let names = text
            .lines()
            .filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'));
        kept.extend(names.map(str::to_owned));
    }
    let mut out = Rules {
        names: Names::of(to, old, &kept)?,
        kept_files: list("kept files")?,
        records: list("records")?,
    };
    for path in files {
        if whose(lists, path) == Whose::Factory && !out.stays(path) && !path.ends_with("Cargo.lock")
        {
            if let Some(text) = text_of(root, path) {
                out.names.learn(&text);
            }
        }
    }
    Ok(out)
}

fn whose(lists: &Lists, path: &str) -> Whose {
    match lists.side(path) {
        Some(Side::Factory) => Whose::Factory,
        _ => Whose::Other,
    }
}

impl Rules {
    // Whether the file is left as it is: a record, somebody's own words, or one named in the list.
    fn stays(&self, path: &str) -> bool {
        place::record(path)
            || self.records.iter().any(|r| {
                // a module may be called `history` too
                let within = r.starts_with('/') && place::document(path);
                path.starts_with(r.as_str()) || (within && path.contains(r.as_str()))
            })
            || self
                .kept_files
                .iter()
                .any(|k| path == k || (k.ends_with('/') && path.starts_with(k.as_str())))
    }

    // A file's text renamed. In a document a line that quotes stays.
    fn text(&self, path: &str, text: &str, whose: Whose) -> (String, usize) {
        if !path.ends_with(".md") {
            return self.names.renamed(text, whose);
        }
        let (mut out, mut count) = (String::with_capacity(text.len()), 0);
        for line in text.split_inclusive('\n') {
            if line.trim_start().starts_with("> ") {
                out.push_str(line);
                continue;
            }
            let (new, n) = self.names.renamed(line, whose);
            out.push_str(&new);
            count += n;
        }
        (out, count)
    }
}

// The text of a file that holds one; none for a link, whose own file is read in its place.
fn text_of(root: &Path, path: &str) -> Option<String> {
    let at = root.join(path);
    if at.is_symlink() {
        return None;
    }
    std::fs::read_to_string(at).ok()
}

// PROCESS: MAP_DECISIONS_MARKED_APART.names_renamed_by_program
fn tree(root: &Path) -> Result<String, String> {
    let changed = git_z(root, &["status", "--porcelain", "-z"]);
    if changed.is_none_or(|c| !c.is_empty()) {
        return Err(format!(
            "{}: no git tree, or one with changes not committed",
            root.display()
        ));
    }
    let files = tracked(root)?;
    let lists = Lists::read(root)?;
    let rules = rules_of(root, &files, &lists)?;
    // where each file goes, asked before anything is written, so that a clash leaves the tree as it was
    let mut moves = Vec::new();
    let mut taken: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let going: Vec<(&String, String)> = files
        .iter()
        .filter(|p| !rules.stays(p))
        .map(|p| (p, rules.names.renamed(p, whose(&lists, p)).0))
        .filter(|(p, new)| *p != new)
        .collect();
    for (old, new) in &going {
        if !taken.insert(new) {
            return Err(format!("{old} would be {new}, which another file is"));
        }
        moves.push((*old, new));
    }
    let said = |path: &str, e: std::io::Error| format!("{path}: {e}");
    let (mut texts, mut count) = (0, 0);
    for path in files.iter().filter(|p| !rules.stays(p)) {
        let at = root.join(path);
        if let Ok(target) = std::fs::read_link(&at) {
            let old = target.to_string_lossy();
            let (new, n) = rules.names.renamed(&old, whose(&lists, path));
            if n > 0 {
                std::fs::remove_file(&at)
                    .and_then(|()| std::os::unix::fs::symlink(new, &at))
                    .map_err(|e| said(path, e))?;
            }
            continue;
        }
        let Some(text) = text_of(root, path) else {
            continue;
        };
        let (new, n) = rules.text(path, &text, whose(&lists, path));
        if n > 0 {
            std::fs::write(&at, new).map_err(|e| said(path, e))?;
            texts += 1;
            count += n;
        }
    }
    for (old, new) in &moves {
        let to = root.join(new);
        let folder = to.parent().unwrap_or(root);
        std::fs::create_dir_all(folder)
            .and_then(|()| std::fs::rename(root.join(old), &to))
            .map_err(|e| said(old, e))?;
    }
    Ok(format!(
        "{count} names renamed in {texts} files, and {} files renamed\n",
        moves.len()
    ))
}

#[cfg(test)]
mod tests;
