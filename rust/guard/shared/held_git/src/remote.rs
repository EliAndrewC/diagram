// The repositories of one thread as each other's remotes: `clone --bare`, `remote add`, `push` and `fetch`, by a remote's name or a repository's path. A
// commit is known to a repository only once it was made there, pushed to it or fetched. The `refs/remotes/<name>/HEAD` that a newer git
// writes at the fetch of a whole remote is left out.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use super::state::Repo;
use super::{fails, innermost, outside, refused, shared, Said};

// The commits of `from` that `tip` descends from and `to` lacks, given to it.
fn give(from: &Repo, tip: &str, to: &mut Repo) {
    let of = from.history(from.commit_of(tip).unwrap());
    let of: BTreeSet<&str> = of.iter().map(|c| &c.id[..]).collect();
    let mut new: Vec<_> = from.commits.iter().map(Arc::clone).collect();
    new.retain(|c| of.contains(&c.id[..]) && !to.commits.iter().any(|t| t.id == c.id));
    to.commits.extend(new);
}

// The refs `now` moved in `repo`, one of `repos`, and in each tree it shares them with.
fn point(repos: &mut [Repo], repo: &Repo, now: Vec<(String, String)>) {
    let at = repos.iter_mut().find(|r| r.own == repo.own).unwrap();
    let was = repo.refs.clone();
    at.commits.clone_from(&repo.commits);
    at.refs.extend(now);
    at.moves(&was);
    if at.mirrored {
        at.mirror(&was, &repo.head);
    }
    shared(repos, &repo.top);
}

// The bare repository `to` made with the branches, tags and commits of the one at `from`.
fn cloned(repos: &mut Vec<Repo>, from: &Path, to: &Path) -> Said {
    let from = innermost(repos, &from.canonicalize().unwrap()).unwrap();
    let mut refs = from.refs.clone();
    refs.retain(|name, _| !name.starts_with("refs/remotes/"));
    let (commits, head) = (from.commits.clone(), from.head.clone());
    std::fs::create_dir_all(to).unwrap();
    let mut bare = Repo::bare(to.canonicalize().unwrap());
    let was = std::mem::replace(&mut bare.head, head);
    (bare.commits, bare.refs) = (commits, refs);
    bare.mirror(&std::collections::BTreeMap::new(), &was);
    repos.push(bare);
    fails(0)
}

// `clone -q --bare <from> <to>`, `remote add <name> <path>`, `remote set-url <name> <path>`, `push -q <to> <rev>:<ref>` or
// `fetch -q <from> [<branch>]`, asked in `at`.
pub(super) fn remote(repos: &mut Vec<Repo>, at: &Path, words: &[&str]) -> Said {
    let Some(here) = innermost(repos, at) else {
        return outside();
    };
    if let ["remote", how, name, path] = words {
        let key = format!("remote.{name}.url");
        if *how == "set-url" && !here.config.contains_key(&key) {
            return refused(2, format!("error: No such remote '{name}'"));
        }
        here.config.insert(key, (*path).to_owned());
        shared(repos, at);
        return fails(0);
    }
    if let ["clone", _, _, from, to] = words {
        return cloned(repos, &at.join(from), &at.join(to));
    }
    let mut here = here.clone();
    let to = words[2];
    let url = here.config.get(&format!("remote.{to}.url"));
    let path = at.join(url.map_or(to, String::as_str)).canonicalize().ok();
    let Some(there) = repos.iter().find(|r| Some(&r.top) == path.as_ref()) else {
        let why = format!("fatal: '{to}' does not appear to be a git repository");
        return refused(128, why);
    };
    let mut there = there.clone();
    let named = url.is_some();
    // the ref of a remote's branch kept here, where the remote is asked by its name
    let kept = |name: &str, id: &str| {
        let branch = name.strip_prefix("refs/heads/").filter(|_| named)?;
        Some((format!("refs/remotes/{to}/{branch}"), id.to_owned()))
    };
    if words[0] == "fetch" {
        let asked = words.get(3).map(|b| format!("refs/heads/{b}"));
        let mut found = there.refs.clone();
        found.retain(|n, _| {
            asked
                .as_ref()
                .map_or(n.starts_with("refs/heads/"), |a| a == n)
        });
        if asked.is_some() && found.is_empty() {
            let why = format!("fatal: couldn't find remote ref {}", words[3]);
            return refused(128, why);
        }
        for id in found.values() {
            give(&there, id, &mut here);
        }
        let now = found.iter().filter_map(|(n, id)| kept(n, id)).collect();
        point(repos, &here, now);
        return fails(0);
    }
    let (rev, name) = words[3].split_once(':').unwrap();
    let Some(tip) = here.commit_of(rev) else {
        return refused(1, format!("error: src refspec {rev} does not match any"));
    };
    let was = there.refs.get(name);
    if was.is_some_and(|was| !here.history(tip).iter().any(|c| c.id == *was)) {
        let why = format!(" ! [rejected] {rev} -> {name} (non-fast-forward)");
        return refused(1, why);
    }
    let id = tip.id.clone();
    give(&here, &id, &mut there);
    let now = kept(name, &id).into_iter().collect();
    point(repos, &there, vec![(name.to_owned(), id)]);
    point(repos, &here, now);
    fails(0)
}
