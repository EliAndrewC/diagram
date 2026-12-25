// What a commit holds, asked of git once for many paths: a filing that moves a closed feature changes hundreds, and a git process for each
// is minutes on a loaded machine.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use l7r_records::features::recent::{is_id, Recent};

use super::must_raw;

// The bytes `rev` holds at each of `paths`, in order, none where it holds no file there; git is not run for none.
pub(super) fn sizes(tree: &Path, rev: &str, paths: &[&str]) -> Result<Vec<Option<usize>>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let ask = paths
        .iter()
        .fold(String::new(), |all, p| all + rev + ":" + p + "\n");
    let mut git = Command::new("git");
    git.arg("-C").arg(tree).args(["cat-file", "--batch-check"]);
    let said = l7r_base::spawn::fed(&mut git, ask).map_err(|e| format!("git cat-file: {e}"))?;
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    // `<id> blob <bytes>`, or `<what was asked> missing`
    let out: Vec<Option<usize>> = said
        .lines()
        .map(|l| l.rsplit(' ').next()?.parse().ok())
        .collect();
    if out.len() == paths.len() {
        Ok(out)
    } else {
        Err(format!(
            "git cat-file answered {} of {} paths of {rev}",
            out.len(),
            paths.len()
        ))
    }
}

// The files of a commit, by one listing.
#[derive(Clone)]
pub(super) struct Files(Rc<BTreeSet<String>>);

thread_local! {
    // Those of the commits last asked by their ids, by the tree and the id: the checks of one filing each ask the commit it makes.
    // PROCESS: NONE
    static LISTED: RefCell<Recent<(PathBuf, String), Files>> = const { RefCell::new(Recent::new()) };
}

impl Files {
    pub(super) fn of(tree: &Path, rev: &str) -> Result<Self, String> {
        let key = (tree.to_path_buf(), rev.to_owned());
        if let Some(kept) = LISTED.with_borrow_mut(|l| l.get(&key)) {
            return Ok(kept);
        }
        let args = ["ls-tree", "-r", "-z", "--name-only", rev];
        let listed = must_raw(tree, &args)?;
        let names = listed.split('\0').filter(|p| !p.is_empty());
        let files = Self(Rc::new(names.map(str::to_owned).collect()));
        if is_id(rev) {
            LISTED.with_borrow_mut(|l| l.put(key, files.clone()));
        }
        Ok(files)
    }

    pub(super) fn has(&self, path: &str) -> bool {
        self.0.contains(path)
    }

    // Every file under the directory `dir`.
    pub(super) fn under(&self, dir: &str) -> impl Iterator<Item = String> + '_ {
        let under = format!("{dir}/");
        let from = self.0.range(under.clone()..);
        from.take_while(move |p| p.starts_with(&under)).cloned()
    }

    // Whether `path` is a file of the commit, or a directory it has a file under.
    pub(super) fn holds(&self, path: &str) -> bool {
        self.has(path) || self.under(path).next().is_some()
    }
}

#[cfg(test)]
mod tests;
