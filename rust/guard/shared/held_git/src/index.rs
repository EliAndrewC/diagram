// The index file: the tree's own, which code copies, and one of a command's own (`GIT_INDEX_FILE`), which holds what the last command left.

use std::collections::BTreeMap;
use std::path::Path;

use super::read::id_of;
use super::state::{Aside, Repo, Tree};
use super::{fails, innermost, placed_in, shared};

// What an index file here holds while it is the tree's own, or a copy of it. One a command wrote holds its tree's id, or that of an index left
// with a path unmerged.
const OWN: &str = "the index held in memory\n";

// What `then` answers of `git <words>` in `dir` with the index in the file `index` in place of the tree's own; the tree's own, named so, is
// asked and written as it is.
pub(super) fn on_index<T>(
    dir: &Path,
    words: &[&str],
    index: &Path,
    then: impl FnOnce() -> Option<T>,
) -> Option<T> {
    let mut own = None;
    placed_in(dir, words, |repos, at, _| {
        let repo = innermost(repos, at).filter(|repo| index != repo.own.join("index"));
        own = repo.map(|repo| {
            repo.moved_in();
            repo.given(index)
        });
        fails(0)
    });
    let told = then();
    placed_in(dir, words, |repos, at, _| {
        if let Some(own) = own.take() {
            innermost(repos, at).unwrap().put_back(index, own);
            shared(repos, at);
        }
        fails(0)
    });
    told
}

impl Repo {
    // The tree's index file made, for the code that copies it. None in a tree whose `.git` is a file, as [`super::worktree`] makes it by
    // hand: its own directory is elsewhere, and a fixture that asks `init` of it reads no index.
    pub fn index_stands(&self) {
        let at = self.own.join("index");
        if self.own.is_dir() && !at.exists() {
            std::fs::write(at, OWN).unwrap();
        }
    }

    // Whether the tree's index file is a test's own spoiled one, which git cannot read: neither one written here nor a real git's, which a
    // fixture's kept files hold and which is read past.
    pub fn index_corrupt(&self) -> bool {
        let Some(held) = super::state::bytes(&self.own.join("index")) else {
            return false;
        };
        let id = held.len() == 40 && held.iter().all(u8::is_ascii_hexdigit);
        !(id || held == OWN.as_bytes() || held.starts_with(b"DIRC"))
    }

    // An index that a command wrote elsewhere and code then moved into the place of the tree's own is the tree's index from here on, as git
    // reads whatever file stands there.
    pub fn moved_in(&mut self) {
        let at = self.own.join("index");
        let held = super::state::bytes(&at).unwrap_or_default();
        let id = String::from_utf8(held).unwrap_or_default();
        // an id of no index written here is a fixture's, read past as before
        if id.len() == 40 && (self.aside.contains_key(&id) || self.files_of(&id).is_some()) {
            let _ = self.given(&at);
            std::fs::write(at, OWN).unwrap();
        }
    }

    // The index in the file `at` taken for one command, an empty one where there is no such file. The tree's own is returned, for
    // [`Repo::put_back`].
    fn given(&mut self, at: &Path) -> Aside {
        let own = (self.index.clone(), self.stages.clone());
        let text = std::fs::read_to_string(at).unwrap_or_default();
        if text != OWN {
            let held = self.aside.get(&text).cloned();
            (self.index, self.stages) = held.unwrap_or_else(|| {
                let tree = match text.is_empty() {
                    true => Tree::new(),
                    false => self
                        .files_of(&text)
                        .expect("an index written here")
                        .into_owned(),
                };
                (tree, BTreeMap::new())
            });
        }
        own
    }

    // The index the command left written to the file `at`, and the tree's `own` back in its place.
    fn put_back(&mut self, at: &Path, own: Aside) {
        let files = std::mem::replace(&mut self.index, own.0);
        let stages = std::mem::replace(&mut self.stages, own.1);
        let holds = if stages.is_empty() {
            self.kept(files).out
        } else {
            let id = id_of(&(&files, &stages));
            self.aside.insert(id.clone(), (files, stages));
            id
        };
        std::fs::write(at, holds).unwrap();
    }
}
