// The repositories of one thread as each other's remotes: `clone`, bare or not, `remote add`, `push` and `fetch`, by a remote's name or a repository's
// path. A commit is known to a repository only once it was made there, pushed to it or fetched. The `refs/remotes/<name>/HEAD` that git
// writes at a clone, and a newer git at the fetch of a whole remote, is left out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use super::state::Repo;
use super::{fails, innermost, outside, refused, said, shared, Said};

const HEADS: &str = "refs/heads/";
const NO_TAGS: &str = "--no-tags";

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
    at.tagged.clone_from(&repo.tagged);
    at.refs.extend(now);
    at.moves(&was);
    if at.mirrored {
        at.mirror(&was, &repo.head);
    }
    shared(repos, &repo.top);
}

// The bare repository `to` made with the branches, tags and commits of the one at `from`.
fn cloned_bare(repos: &mut Vec<Repo>, from: &Path, to: &Path) -> Said {
    let from = innermost(repos, &from.canonicalize().unwrap()).unwrap();
    let mut refs = from.refs.clone();
    refs.retain(|name, _| !name.starts_with("refs/remotes/"));
    let (commits, head) = (from.commits.clone(), from.head.clone());
    let tagged = from.tagged.clone();
    std::fs::create_dir_all(to).unwrap();
    let mut bare = Repo::bare(to.canonicalize().unwrap());
    let was = std::mem::replace(&mut bare.head, head);
    (bare.commits, bare.refs, bare.tagged) = (commits, refs, tagged);
    bare.mirror(&BTreeMap::new(), &was);
    repos.push(bare);
    fails(0)
}

// Whether [`remote`] answers `push -q <asked>` or `fetch -q <asked>`: no option but `--no-tags` of a fetch, and a push names its refs.
pub(super) fn knows(sub: &str, asked: &[&str]) -> bool {
    let free = asked.iter().filter(|w| **w != NO_TAGS || sub == "push");
    let free: Vec<_> = free.collect();
    free.len() > usize::from(sub == "push") && free.iter().all(|w| !w.starts_with(['-', '+']))
}

// `clone -q [--bare | --shared --no-checkout] <from> <to>`, `remote add <name> <path>`, `remote set-url <name> <path>`, `remote get-url --push <name>`,
// `remote remove <name>`, `push -q <to> <rev>:<ref>...` or
// `fetch -q [--no-tags] <from> [<ref>[:<ref>]...]`, asked in `at`.
pub(super) fn remote(repos: &mut Vec<Repo>, at: &Path, words: &[&str]) -> Said {
    if let ["clone", _, "--bare", from, to] = words {
        return cloned_bare(repos, &at.join(from), &at.join(to));
    }
    if let ["clone", _, from, to] = words {
        return cloned(repos, &at.join(from), &at.join(to), true);
    }
    if let ["clone", _, _, _, from, to] = words {
        return cloned(repos, &at.join(from), &at.join(to), false);
    }
    let Some(here) = innermost(repos, at) else {
        return outside();
    };
    if let ["remote", how, name, path] = words {
        if *how == "get-url" {
            let url = here.config.get(&format!("remote.{path}.url"));
            let none = || refused(2, format!("error: No such remote '{path}'"));
            return url.map_or_else(none, said);
        }
        let key = format!("remote.{name}.url");
        if *how == "set-url" && !here.config.contains_key(&key) {
            return refused(2, format!("error: No such remote '{name}'"));
        }
        here.config.insert(key, (*path).to_owned());
        shared(repos, at);
        return fails(0);
    }
    if let ["remote", _, name] = words {
        if here.config.remove(&format!("remote.{name}.url")).is_none() {
            return refused(2, format!("error: No such remote: '{name}'"));
        }
        let of = format!("refs/remotes/{name}/");
        let was = here.refs.clone();
        here.refs.retain(|r, _| !r.starts_with(&of));
        if here.mirrored {
            here.mirror(&was, &here.head.clone());
        }
        shared(repos, at);
        return fails(0);
    }
    let here = here.clone();
    let free = words[2..].iter().filter(|w| **w != NO_TAGS);
    let free: Vec<&str> = free.copied().collect();
    let (to, asked) = (free[0], &free[1..]);
    let url = here.config.get(&format!("remote.{to}.url"));
    let path = at.join(url.map_or(to, String::as_str)).canonicalize().ok();
    let Some(there) = repos.iter().find(|r| Some(&r.top) == path.as_ref()) else {
        let why = format!("fatal: '{to}' does not appear to be a git repository");
        return refused(128, why);
    };
    let there = there.clone();
    // the name it is kept under here, where it is asked by its name
    let name = url.is_some().then_some(to);
    if words[0] == "fetch" {
        let tags = !words.contains(&NO_TAGS);
        return fetched(repos, here, &there, name, asked, tags);
    }
    pushed(repos, here, there, name, asked)
}

// The ref a branch `full` of the remote `name` is kept at here, on the commit `id`; None for another ref, or a remote with no name.
fn kept(name: Option<&str>, full: &str, id: &str) -> Option<(String, String)> {
    let branch = full.strip_prefix(HEADS)?;
    Some((format!("refs/remotes/{}/{branch}", name?), id.to_owned()))
}

// Whether git moves the ref `name` of `repo` to the commit `id`, which `repo` holds, unforced: the ref can be written, and what it held
// is in the commit's history.
fn moves_to(repo: &Repo, name: &str, id: &str) -> bool {
    let was = repo.refs.get(name);
    let tip = repo.commit_of(id).unwrap();
    let on = was.is_none_or(|was| repo.history(tip).iter().any(|c| c.id == *was));
    on && repo.barred(name).is_none()
}

// The repository at `from` cloned to `to`: every branch of its kept under `origin`, its own branch made here, its files written
// where `files`.
fn cloned(repos: &mut Vec<Repo>, from: &Path, to: &Path, files: bool) -> Said {
    let path = from.canonicalize().ok();
    let Some(there) = repos.iter().find(|r| Some(&r.top) == path.as_ref()) else {
        let why = format!("fatal: repository '{}' does not exist", from.display());
        return refused(128, why);
    };
    let there = there.clone();
    if std::fs::read_dir(to).is_ok_and(|mut d| d.next().is_some()) {
        let why = "already exists and is not an empty directory.";
        let why = format!("fatal: destination path '{}' {why}", to.display());
        return refused(128, why);
    }
    std::fs::create_dir_all(to.join(".git")).unwrap();
    let mut new = Repo::new(to.canonicalize().unwrap());
    let url = from.to_string_lossy().into_owned();
    new.config.insert("remote.origin.url".to_owned(), url);
    let ours = there.refs.iter();
    let ours = ours.filter(|(n, _)| n.starts_with(HEADS) || n.starts_with("refs/tags/"));
    for (full, id) in ours {
        give(&there, id, &mut new);
        let at = kept(Some("origin"), full, id);
        new.refs
            .extend(at.or_else(|| Some((full.clone(), id.clone()))));
    }
    new.tagged.clone_from(&there.tagged);
    let on = there.commit_of("HEAD").unwrap().id.clone();
    give(&there, &on, &mut new);
    new.head.clone_from(&there.head);
    if new.head.starts_with(HEADS) {
        new.refs.insert(new.head.clone(), on);
    }
    new.moves(&BTreeMap::new());
    new.stands(&(String::new(), None));
    if files {
        new.fill();
        new.index_stands();
    }
    new.mirrored = there.mirrored;
    if new.mirrored {
        new.mirror(&BTreeMap::new(), "");
    }
    repos.push(new);
    fails(0)
}

// Each ref of `there` that `spec` asks, with the ref it is to be kept at: a branch by its name, `HEAD`, a whole ref, a commit by its id,
// or each ref of a `*`.
fn sought(there: &Repo, spec: &str) -> Vec<(String, String, Option<String>)> {
    let (from, to) = spec
        .split_once(':')
        .map_or((spec, None), |(f, t)| (f, Some(t)));
    let whole = |n: &str| match n.starts_with("refs/") || n == "HEAD" {
        true => n.to_owned(),
        false => format!("{HEADS}{n}"),
    };
    if let (Some(under), Some(to)) = (from.strip_suffix('*'), to.map(|t| t.trim_end_matches('*'))) {
        let each = there.refs.iter();
        let each = each.filter_map(|(n, id)| {
            let rest = n.strip_prefix(under)?;
            Some((n.clone(), id.clone(), Some(format!("{to}{rest}"))))
        });
        return each.collect();
    }
    let full = whole(from);
    let by_id = || there.commit_of(from).filter(|c| c.id == from);
    let found = there.commit_of(&full).or_else(by_id);
    let found = found.map(|c| (full, c.id.clone(), to.map(whole)));
    found.into_iter().collect()
}

// `fetch` into `here` of the refs of `there` that `asked` names, or of its every branch where it names none and has the name `name`.
fn fetched(
    repos: &mut [Repo],
    mut here: Repo,
    there: &Repo,
    name: Option<&str>,
    asked: &[&str],
    tags: bool,
) -> Said {
    let every = ["refs/heads/*:"];
    let asked = if asked.is_empty() { &every } else { asked };
    let mut now = Vec::new();
    let (mut refusal, mut tracked) = (None, name.is_some());
    for spec in asked {
        let found = sought(there, spec);
        if found.is_empty() && !spec.contains('*') {
            let why = format!("fatal: couldn't find remote ref {spec}");
            return refused(128, why);
        }
        for (full, id, to) in found {
            give(there, &id, &mut here);
            now.extend(kept(name, &full, &id));
            // the list of every branch names no ref of its own to keep one at
            let Some(to) = to.filter(|_| *spec != every[0]) else {
                continue;
            };
            tracked = true;
            if moves_to(&here, &to, &id) {
                now.push((to, id));
            } else {
                refusal = Some(format!(" ! [rejected] {full} -> {to}"));
            }
        }
    }
    // a tag on a commit held here now comes along with a ref that is kept
    let here_tag = |id: &str| {
        there
            .commit_of(id)
            .is_some_and(|c| here.commit_of(&c.id).is_some())
    };
    let own = there.refs.iter().filter(|(n, id)| {
        n.starts_with("refs/tags/") && !here.refs.contains_key(*n) && here_tag(id)
    });
    let own: Vec<_> = own.map(|(n, id)| (n.clone(), id.clone())).collect();
    if tags && tracked {
        here.tagged.extend(there.tagged.clone());
        now.extend(own);
    }
    point(repos, &here, now);
    refusal.map_or_else(|| fails(0), |why| refused(1, why))
}

// The whole name of the ref a push of `rev` to `name` writes: `name` where it is whole, a branch the other has, or a new one of the kind
// `rev` is here, a branch or a tag. None where `rev` is neither, as git then asks for a whole name.
fn pushed_to(here: &Repo, there: &Repo, rev: &str, name: &str) -> Option<String> {
    let branch = format!("{HEADS}{name}");
    if name.starts_with("refs/") {
        return Some(name.to_owned());
    }
    if there.refs.contains_key(&branch) {
        return Some(branch);
    }
    let from = if rev == "HEAD" { &here.head } else { rev };
    let is = |kind: &&str| {
        let short = from.strip_prefix(*kind).unwrap_or(from);
        here.refs.contains_key(&format!("{kind}{short}"))
    };
    let kind = [HEADS, "refs/tags/"].into_iter().find(is)?;
    Some(format!("{kind}{name}"))
}

// `push` of each `<rev>:<ref>` of `asked` from `here` to `there`, which has the name `name` here.
fn pushed(
    repos: &mut [Repo],
    here: Repo,
    mut there: Repo,
    name: Option<&str>,
    asked: &[&str],
) -> Said {
    let (mut ours, mut theirs, mut refusal) = (Vec::new(), Vec::new(), None);
    for spec in asked {
        let (rev, full) = spec.split_once(':').unwrap_or((spec, spec));
        let Some(tip) = here.commit_of(rev) else {
            return refused(1, format!("error: src refspec {rev} does not match any"));
        };
        let Some(full) = pushed_to(&here, &there, rev, full) else {
            let why = "error: The destination you provided is not a full refname";
            return refused(1, why);
        };
        let id = tip.id.clone();
        give(&here, &id, &mut there);
        if moves_to(&there, &full, &id) {
            ours.extend(kept(name, &full, &id));
            theirs.push((full, id));
        } else {
            refusal = Some(format!(" ! [rejected] {rev} -> {full} (non-fast-forward)"));
        }
    }
    point(repos, &there, theirs);
    point(repos, &here, ours);
    refusal.map_or_else(|| fails(0), |why| refused(1, why))
}
