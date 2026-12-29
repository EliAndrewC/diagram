// `make split-rename`: the old names of the tooling and of this repository become the factory's own in a whole tree (F532.T38, FR-030). It is
// written for one use, the move's pause, and tried on copies before it: `renaming.md` of that feature says what it leaves to a person.
//
// What a name becomes is [`names`]'. Which files it reads comes from the lists of `.settings/split/` and `renaming.json` beside them:
// records of work done stay as they are, by the spec's exception, and so do lines that quote somebody (`> `); of a record only the lines
// change by which a program finds a file of today (`record fields`). The names of files that stay are kept wherever they stand. The names of the
// project's own packages are read from its `Cargo.toml` files, and stay but for those that the launcher's `project` runs: it makes their
// names from their folders, the tooling's name first. A tree with changes not committed is refused, so git can always undo it.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_tree::checks::git_z;
use serde_json::Value;

use crate::sides::{Lists, Side, DIR};
use crate::ties::place;

pub mod live;
pub mod names;

use names::{Names, Whose};

const LIST: &str = "renaming.json";

struct Rules {
    names: Names,
    stay: Stay,
}

// Which files are left as they are.
struct Stay {
    kept_files: Vec<String>,
    records: Vec<String>,
    // a folder of records and how those of its lines begin that a program reads to find a file of today
    fields: Vec<(String, String)>,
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
    // the project's programs that the launcher runs by its own form of a name, which it makes from their folder
    let mut launched = Vec::new();
    for path in theirs {
        let form = match path.split('/').collect::<Vec<_>>()[..] {
            ["rust", folder, package, _] => {
                format!("{}-{folder}-{package}", old[0]).replace('_', "-")
            }
            _ => String::new(),
        };
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let names = text
            .lines()
            .filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'));
        let (by_form, own): (Vec<&str>, Vec<&str>) =
            names.partition(|n| n.replace('_', "-") == form);
        launched.extend(by_form.into_iter().map(str::to_owned));
        kept.extend(own.into_iter().map(str::to_owned));
    }
    let fields = v["record fields"].as_object().into_iter().flatten();
    let stay = Stay {
        kept_files: list("kept files")?,
        records: list("records")?,
        fields: fields
            .filter_map(|(folder, begins)| Some((folder.clone(), begins.as_str()?.to_owned())))
            .collect(),
    };
    // a file that keeps its name is still called by it
    let called = files.iter().filter(|p| stay.stays(p));
    let called = called.filter_map(|p| p.rsplit('/').next());
    let old_name = |n: &&str| old.iter().any(|o| n.to_lowercase().contains(o));
    kept.extend(called.filter(old_name).map(str::to_owned));
    let mut out = Rules {
        names: Names::of(to, old, &kept)?,
        stay,
    };
    out.names.learn(&launched.join(" "));
    for path in files {
        if whose(lists, path) == Whose::Factory
            && !out.stay.stays(path)
            && !path.ends_with("Cargo.lock")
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

impl Stay {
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

    // How the lines of a record begin that are renamed all the same, where it has any.
    fn field(&self, path: &str) -> Option<&str> {
        let its = self.fields.iter().find(|(f, _)| path.starts_with(f));
        its.map(|(_, begins)| begins.as_str())
    }
}

impl Rules {
    // A file's text renamed. In a document a line that quotes stays, and in a record all but its fields; a record with none is not
    // given here.
    fn text(&self, path: &str, text: &str, whose: Whose) -> (String, usize) {
        let field = self.stay.field(path).filter(|_| self.stay.stays(path));
        if !path.ends_with(".md") {
            return self.names.renamed(text, whose);
        }
        let (mut out, mut count) = (String::with_capacity(text.len()), 0);
        for line in text.split_inclusive('\n') {
            let stays = field.is_some_and(|f| !line.starts_with(f));
            if stays || line.trim_start().starts_with("> ") {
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
        .filter(|p| !rules.stay.stays(p))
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
    let read = |p: &&String| !rules.stay.stays(p) || rules.stay.field(p).is_some();
    for path in files.iter().filter(read) {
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
