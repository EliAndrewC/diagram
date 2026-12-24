// The described repository's remotes: a bare one beside it, a clone's `origin`, pushed to and fetched from by name or by path. Only a
// remote's refs are its own: every commit is one store's, so a commit another writer pushed is known here before a fetch.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Output;

use l7r_gate_core::ci::fixtures::put;

use super::{ended, said, Files, Repo, Tree};

// A bare repository: its directory and its refs.
pub(super) struct Bare {
    dir: PathBuf,
    refs: BTreeMap<String, String>,
}

const NO_REMOTE: &str = "fatal: 'origin' does not appear to be a git repository";

impl Repo {
    // The bare repository whose directory the tree `i` is, if it is one's.
    pub(super) fn bare_at(&self, i: usize) -> Option<usize> {
        let top = &self.trees[i].top;
        self.bares.iter().position(|b| b.dir == *top)
    }

    // The refs of the bare repository `b` put in force in place of the clone's; called again, the clone's put back.
    pub(super) fn turned(&mut self, b: usize) {
        std::mem::swap(&mut self.bares[b].dir, &mut self.common);
        std::mem::swap(&mut self.bares[b].refs, &mut self.refs);
    }

    // The bare repository that `to` names: a remote's name, or its path.
    fn bare(&self, to: &str) -> Option<usize> {
        let url = self.config.get(&format!("remote.{to}.url"));
        let at = Path::new(url.map_or(to, String::as_str))
            .canonicalize()
            .ok()?;
        self.bares.iter().position(|b| b.dir == at)
    }

    // A bare repository made or named, a push or a fetch; none where the command is another.
    pub(super) fn remote(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["init", "-q", "--bare", "-b", "main", path] => {
                put(Path::new(path), "HEAD", "ref: refs/heads/main\n");
                let dir = Path::new(path).canonicalize().unwrap();
                self.trees.push(Tree {
                    top: dir.clone(),
                    dir: dir.clone(),
                    branch: Some("refs/heads/main".to_owned()),
                    at: None,
                    index: Files::new(),
                    unmerged: BTreeMap::new(),
                    locked: false,
                });
                let refs = BTreeMap::new();
                self.bares.push(Bare { dir, refs });
            }
            ["remote", "add", name, path] => {
                let key = format!("remote.{name}.url");
                self.config.insert(key, (*path).to_owned());
            }
            ["push", "-q", to, what] => {
                let Some(b) = self.bare(to) else {
                    return Some(ended(128, "", NO_REMOTE));
                };
                let (rev, name) = what.split_once(':')?;
                let at = self.commit(i, rev)?;
                let was = self.bares[b].refs.get(name).cloned();
                if was.is_some_and(|was| !self.history(Some(at.clone())).contains(&was)) {
                    let why = format!(" ! [rejected] {rev} -> {name} (non-fast-forward)\nerror: failed to push some refs to '{to}'");
                    return Some(ended(1, "", &why));
                }
                put(&self.bares[b].dir, name, &format!("{at}\n"));
                self.bares[b].refs.insert(name.to_owned(), at.clone());
                self.tracked(to, name, at);
            }
            ["fetch", "-q", from, branch] => {
                let name = format!("refs/heads/{branch}");
                let Some(b) = self.bare(from) else {
                    return Some(ended(128, "", NO_REMOTE));
                };
                let Some(at) = self.bares[b].refs.get(&name).cloned() else {
                    let why = format!("fatal: couldn't find remote ref {branch}");
                    return Some(ended(128, "", &why));
                };
                self.tracked(from, &name, at);
            }
            ["fetch", "-q", from] if self.bare(from).is_none() => {
                return Some(ended(128, "", NO_REMOTE));
            }
            _ => return None,
        }
        Some(said(""))
    }

    // The clone's own copy of the ref `name` of the remote `of`, where it names one and not a path.
    fn tracked(&mut self, of: &str, name: &str, at: String) {
        if self.config.contains_key(&format!("remote.{of}.url")) {
            let branch = name.trim_start_matches("refs/heads/");
            self.point(&format!("refs/remotes/{of}/{branch}"), at);
        }
    }
}
