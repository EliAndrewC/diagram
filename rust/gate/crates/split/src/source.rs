// Where the files of the tree judged are read from: a work tree on the disk, or a commit of a repository, for a look at what has landed.

use std::path::PathBuf;

use karo_gate_core::record::repo::{cat_blobs, git_show};
use karo_gate_tree::checks::git_z;

#[derive(Debug, Clone)]
pub enum Source {
    Tree(PathBuf),
    // a repository, and the commit in it
    Commit(PathBuf, String),
}

impl Source {
    // The text of the file at `path`; none where there is no such file, or it holds no text.
    #[must_use]
    pub fn text(&self, path: &str) -> Option<String> {
        match self {
            Self::Tree(root) => std::fs::read_to_string(root.join(path)).ok(),
            Self::Commit(repo, rev) => git_show(repo, rev, path),
        }
    }

    // The text of each file of `paths`, all by one process where they are in a commit; "" for one that is not there.
    #[must_use]
    pub fn texts(&self, paths: &[&str]) -> Vec<String> {
        match self {
            Self::Tree(_) => {
                let text = |p: &&str| self.text(p).unwrap_or_default();
                paths.iter().map(text).collect()
            }
            Self::Commit(repo, rev) => {
                let objects: Vec<String> = paths.iter().map(|p| format!("{rev}:{p}")).collect();
                cat_blobs(repo, &objects)
            }
        }
    }

    // Every file git tracks there; none where git cannot say.
    #[must_use]
    pub fn tracked(&self) -> Option<Vec<String>> {
        match self {
            Self::Tree(root) => git_z(root, &["ls-files", "-z"]),
            Self::Commit(repo, rev) => git_z(repo, &["ls-tree", "-r", "-z", "--name-only", rev]),
        }
    }

    // What messages call the file at `path`.
    #[must_use]
    pub fn named(&self, path: &str) -> String {
        match self {
            Self::Tree(root) => root.join(path).display().to_string(),
            Self::Commit(_, rev) => format!("{rev}:{path}"),
        }
    }

    // The process decisions' `ident.json` files that are there, by path.
    pub(crate) fn idents(&self, folder: &str) -> Vec<String> {
        let mut found = match self {
            Self::Tree(root) => {
                let below = std::fs::read_dir(root.join(folder)).into_iter().flatten();
                let names = below.flatten().map(|f| f.file_name());
                let paths = names.map(|n| format!("{folder}/{}/ident.json", n.to_string_lossy()));
                paths.filter(|p| root.join(p).is_file()).collect()
            }
            Self::Commit(repo, rev) => {
                let below = format!("{rev}:{folder}");
                let all = git_z(repo, &["ls-tree", "-r", "-z", "--name-only", &below]);
                let mut all = all.unwrap_or_default();
                all.retain(|p| p.matches('/').count() == 1 && p.ends_with("/ident.json"));
                all.iter()
                    .map(|p| format!("{folder}/{p}"))
                    .collect::<Vec<_>>()
            }
        };
        found.sort();
        found
    }
}
