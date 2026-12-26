// The lookup's two readers: a working tree's files, or a revision's through git.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use l7r_text::py_text::is_standalone;

use super::words::same_standalone;
use super::{At, Feature, Folder, FEATURES, SPECS, STANDALONE};
use crate::features::archive::tasks_parts;
use crate::features::recent::{is_id, Recent};
use crate::features::tasks::{blobs, listed, TextsAt};
use crate::features::{self, closed_by_texts};

impl fmt::Display for At<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            At::Tree(_) => f.write_str("in this tree"),
            At::Rev(_, rev) => write!(f, "at {rev}"),
        }
    }
}

// A folder of features or of standalone tasks in the new layout, from the root.
fn folder_path(folder: Folder, kind: &str) -> String {
    format!("{SPECS}/{}/{kind}", folder.name())
}

// The names in directory `dir` of a working tree, each with whether it is a directory; none where it is none.
pub(super) fn entries(dir: &Path) -> Vec<(String, bool)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            // the listing says what most entries are; only a link is followed, a read of the disk for each
            let dir = match e.file_type() {
                Ok(t) if !t.is_symlink() => t.is_dir(),
                _ => e.path().is_dir(),
            };
            (name, dir)
        })
        .collect()
}

// `git ls-tree -z <words>` under `dir`, the revision `rev` among the words: each entry's path, with whether it is a directory.
fn ls_tree(dir: &Path, rev: &str, words: &[&str]) -> Result<Vec<(String, bool)>, String> {
    let mut git = Command::new("git");
    // `--full-tree`: paths from the root wherever under it `dir` stands
    git.arg("-C")
        .arg(dir)
        .args(["ls-tree", "-z", "--full-tree"])
        .args(words);
    // its start retried, as the revision's other reads are
    let out = l7r_os::spawn::output(&mut git);
    if !out.as_ref().is_ok_and(|o| o.status.success()) {
        listed::failed();
    }
    let out = out.map_err(|e| format!("git cannot list {rev}: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(format!("git cannot list {rev}: {why}"));
    }
    // `<mode> <type> <oid>\t<path>`
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter_map(|line| line.split_once('\t'))
        .map(|(head, path)| (path.to_owned(), head.contains(" tree ")))
        .collect())
}

// The features of the spec root `specs` as a working tree holds them, in number order, their paths from the root.
pub(super) fn tree_features(specs: &Path) -> Vec<Feature> {
    let top = entries(specs);
    let mut found = flat(top.iter().map(|(n, d)| (n.as_str(), *d)));
    for folder in Folder::ALL {
        let within = entries(&specs.join(folder.name()).join(FEATURES));
        let dirs = within.into_iter().filter(|(_, dir)| *dir);
        found.extend(dirs.map(|(name, _)| moved(folder, name)));
    }
    in_order(found)
}

// The directories of the flat layout among the spec root's entries.
fn flat<'a>(entries: impl Iterator<Item = (&'a str, bool)>) -> Vec<Feature> {
    entries
        .filter(|(name, dir)| *dir && Folder::ALL.iter().all(|f| f.name() != *name))
        .map(|(name, _)| Feature {
            name: name.to_owned(),
            path: format!("{SPECS}/{name}"),
            folder: None,
        })
        .collect()
}

fn moved(folder: Folder, name: String) -> Feature {
    Feature {
        path: format!("{}/{name}", folder_path(folder, FEATURES)),
        name,
        folder: Some(folder),
    }
}

// By number, then by name; a name that opens with no number last.
fn in_order(mut found: Vec<Feature>) -> Vec<Feature> {
    found.sort_by_cached_key(|f| {
        let end = f.name.bytes().take_while(u8::is_ascii_digit).count();
        let n = f.name[..end].parse().unwrap_or(u64::MAX);
        (n, f.name.clone(), f.path.clone())
    });
    found
}

type OfCommits = Recent<(PathBuf, String), Rc<Vec<Feature>>>;

thread_local! {
    // The features of the commits last asked by their ids, by the directory and the id: a filing asks both its ends for each feature it moves.
    // PROCESS: NONE
    static OF_COMMITS: RefCell<OfCommits> = const { RefCell::new(Recent::new()) };
}

// The features of `rev`, in number order, a commit's kept: a branch's too while a reading of the branches stands, as the commit it stood at.
fn rev_features(dir: &Path, rev: &str) -> Result<Vec<Feature>, String> {
    let rev = &l7r_os::ref_tips::pinned(dir, rev);
    if !is_id(rev) {
        return listed_features(dir, rev);
    }
    let key = (dir.to_path_buf(), rev.to_owned());
    if let Some(kept) = OF_COMMITS.with_borrow_mut(|k| k.get(&key)) {
        return Ok(kept.to_vec());
    }
    let found = listed_features(dir, rev)?;
    OF_COMMITS.with_borrow_mut(|k| k.put(key, Rc::new(found.clone())));
    Ok(found)
}

// The features of `rev`, in number order: one `git ls-tree`, a second only where it holds the new layout.
fn listed_features(dir: &Path, rev: &str) -> Result<Vec<Feature>, String> {
    let under = format!("{SPECS}/");
    let top = ls_tree(dir, rev, &[rev, &under])?;
    let names: Vec<(&str, bool)> = top
        .iter()
        .map(|(p, d)| (p.strip_prefix(&under).unwrap_or(p), *d))
        .collect();
    let mut found = flat(names.iter().copied());
    let new = |n: &str| Folder::ALL.iter().any(|f| f.name() == n);
    if names.iter().any(|(n, _)| new(n)) {
        let folders = Folder::ALL.map(|f| (f, format!("{}/", folder_path(f, FEATURES))));
        let listed = ls_tree(dir, rev, &[rev, &folders[0].1, &folders[1].1])?;
        for (path, _) in listed.iter().filter(|(_, is_dir)| *is_dir) {
            for (folder, at) in &folders {
                if let Some(name) = path.strip_prefix(at) {
                    found.push(moved(*folder, name.to_owned()));
                }
            }
        }
    }
    Ok(in_order(found))
}

// The paths of those of `flat` that the revision's own texts close.
fn rev_closed(dir: &Path, rev: &str, flat: &[&Feature]) -> BTreeSet<String> {
    let names: Vec<&str> = flat.iter().map(|f| f.name.as_str()).collect();
    let mut tasks = TextsAt::new(dir, rev);
    tasks.prefetch(&names);
    let specs: Vec<String> = names.iter().map(|n| format!("{n}/spec.md")).collect();
    let read = blobs(dir, rev, SPECS, &specs);
    let mut closed = BTreeSet::new();
    for (f, at) in flat.iter().zip(&specs) {
        let spec = read.get(at).cloned().flatten().unwrap_or_default();
        if closed_by_texts(&spec, tasks.get(&f.name)) {
            closed.insert(f.path.clone());
        }
    }
    closed
}

impl At<'_> {
    // Every feature, in number order.
    pub(super) fn listed(self) -> Result<Vec<Feature>, String> {
        match self {
            At::Tree(root) => Ok(tree_features(&root.join(SPECS))),
            At::Rev(dir, rev) => rev_features(dir, rev),
        }
    }

    // The paths of those of `flat`, features of the flat layout, that are closed.
    pub(super) fn closed(self, flat: &[&Feature]) -> Result<BTreeSet<String>, String> {
        let root = match self {
            At::Tree(root) => root,
            At::Rev(dir, rev) => return Ok(rev_closed(dir, rev, flat)),
        };
        let mut closed = BTreeSet::new();
        for f in flat {
            if features::state(&root.join(&f.path))? == "closed" {
                closed.insert(f.path.clone());
            }
        }
        Ok(closed)
    }

    // Whether the path `rel`, from the root, stands.
    pub(super) fn holds(self, rel: &str) -> Result<bool, String> {
        match self {
            At::Tree(root) => Ok(root.join(rel).exists()),
            At::Rev(dir, rev) => Ok(!ls_tree(dir, rev, &[rev, rel])?.is_empty()),
        }
    }

    // The files `rels` of directory `d`, from the root: each one's text, none where it does not stand.
    pub(in crate::features) fn texts(
        self,
        d: &str,
        rels: &[String],
    ) -> HashMap<String, Option<String>> {
        let root = match self {
            At::Tree(root) => root.join(d),
            At::Rev(dir, rev) => return blobs(dir, rev, d, rels),
        };
        let text = |r: &String| {
            let bytes = std::fs::read(root.join(r)).ok()?;
            Some(String::from_utf8_lossy(&bytes).into_owned())
        };
        rels.iter().map(|r| (r.clone(), text(r))).collect()
    }

    // The files of directory `d`, from the root, and of its `closed/`: each one's path from `d`, in order.
    pub(in crate::features) fn files_of(self, d: &str) -> Result<Vec<String>, String> {
        let closed = format!("{}/", Folder::Closed.name());
        let mut found: Vec<String> = match self {
            At::Tree(root) => ["", &closed]
                .into_iter()
                .flat_map(|under| {
                    let files = entries(&root.join(d).join(under)).into_iter();
                    files
                        .filter(|(_, dir)| !dir)
                        .map(move |(n, _)| format!("{under}{n}"))
                })
                .collect(),
            At::Rev(..) => {
                let under = format!("{d}/");
                self.under(std::slice::from_ref(&under))?
                    .iter()
                    .map(|p| p.strip_prefix(&under).unwrap_or(p).to_owned())
                    .filter(|p| !p.strip_prefix(&closed).unwrap_or(p).contains('/'))
                    .collect()
            }
        };
        found.sort();
        Ok(found)
    }

    // The files anywhere under the directories `dirs` of a revision, each path from the root, by a kept listing of the spec root
    // ([`listed::under`]), else by one `git ls-tree`; none for a tree.
    pub(in crate::features) fn under(self, dirs: &[String]) -> Result<Vec<String>, String> {
        let At::Rev(dir, rev) = self else {
            return Ok(Vec::new());
        };
        // asked for no path, git lists the whole tree: a ranking with nothing left to load read every `.md` of the spec root, 70 MB
        if dirs.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(found) = listed::under(dir, rev, dirs) {
            return Ok(found);
        }
        let mut words = vec!["-r", rev];
        words.extend(dirs.iter().map(String::as_str));
        let found = ls_tree(dir, rev, &words)?;
        Ok(found.into_iter().map(|(path, _)| path).collect())
    }

    // The directories [`Self::files_of`] finds task files in: feature `home`'s `tasks/`, whose own `closed/` tells the open ones from
    // the closed, or with none the two folders of standalone tasks, each with which it is.
    pub(in crate::features) fn task_dirs(
        self,
        home: Option<&Feature>,
    ) -> Vec<(String, Option<Folder>)> {
        match home {
            Some(f) => vec![(format!("{}/{}", f.path, tasks_parts::DIR), None)],
            None => Folder::ALL
                .map(|f| (folder_path(f, STANDALONE), Some(f)))
                .to_vec(),
        }
    }

    // Where the standalone task `id` stands: its path from the root and its folder, every place.
    pub(super) fn standalone(self, id: &str) -> Result<Vec<(String, Folder)>, String> {
        let mut found = Vec::new();
        for folder in Folder::ALL {
            let dir = folder_path(folder, STANDALONE);
            for name in self.files_of(&dir)? {
                let own = name.strip_suffix(".md").filter(|n| is_standalone(n));
                if own.is_some_and(|n| same_standalone(n, id)) {
                    found.push((format!("{dir}/{name}"), folder));
                }
            }
        }
        Ok(found)
    }
}
