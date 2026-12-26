// The history of a repository in memory: a commit's ancestors, the commits `log` and `rev-list` go over, the best commits two share, and
// the lines of a file by the commit each came with.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::read::changes_id;
use super::state::{changes, under, Commit, Repo, Tree, Words};
use super::{fails, refused, said};
use crate::Said;

impl Repo {
    // `c` and every commit it descends from, each once, the nearest first.
    pub fn history<'a>(&'a self, c: &'a Commit) -> Vec<&'a Commit> {
        let (mut out, mut seen) = (vec![c], BTreeSet::from([&c.id]));
        let mut at = 0;
        while at < out.len() {
            let parents = out[at].parents.iter().filter_map(|p| self.commit_of(p));
            out.extend(parents.filter(|p| seen.insert(&p.id)));
            at += 1;
        }
        out
    }

    // Whether `b` is `a` or descends from it.
    pub fn within(&self, a: &Commit, b: &Commit) -> bool {
        self.history(b).iter().any(|c| c.id == a.id)
    }

    // The best commits both descend from: those under no other, in the order git meets them from the two.
    pub fn bases<'a>(&'a self, a: &'a Commit, b: &'a Commit) -> Vec<&'a Commit> {
        let mut both = self.over(vec![a, b], BTreeSet::new(), &Words::of(&[]), &[]);
        both.retain(|c| self.within(c, a) && self.within(c, b));
        let best = |c: &&&Commit| !both.iter().any(|o| o.id != c.id && self.within(c, o));
        both.iter().filter(best).copied().collect()
    }

    // The first of [`Repo::bases`].
    pub fn shared<'a>(&'a self, a: &'a Commit, b: &'a Commit) -> Option<&'a Commit> {
        self.bases(a, b).first().copied()
    }

    pub fn merge_base(&self, w: &Words) -> Said {
        if w.has("--octopus") {
            let every: Option<Vec<&Commit>> = w.free.iter().map(|r| self.commit_of(r)).collect();
            let Some(every) = every else {
                return refused(128, "fatal: Not a valid commit name");
            };
            let all = every[1..]
                .iter()
                .try_fold(every[0], |a, b| self.shared(a, b));
            return all.map_or_else(|| fails(1), |c| said(&c.id));
        }
        let Some((a, b)) = self.commit_of(w.free[0]).zip(self.commit_of(w.free[1])) else {
            return refused(128, "fatal: Not a valid commit name");
        };
        if w.has("--is-ancestor") {
            return fails(i32::from(!self.within(a, b)));
        }
        let mut best = self.bases(a, b);
        if !w.has("--all") {
            best.truncate(1);
        }
        if best.is_empty() {
            return fails(1);
        }
        let ids: Vec<&str> = best.iter().map(|c| c.id.as_str()).collect();
        said(ids.join("\n"))
    }

    // The commits `log` and `rev-list` go over by `args`: from the revisions named, without what those a `--not` turns over, after a `^` or
    // before `..` hold, or both sides of a `...`. HEAD's where none is named, every ref's with `--all`. With `--ignore-missing` a revision that names nothing is passed over; without it,
    // none is answered, nor where a path leaves the repository.
    pub fn walked(&self, from: &str, args: &[&str]) -> Option<Vec<&Commit>> {
        let w = Words::of(args);
        let specs = self.specs(from, &w.paths)?;
        let mut left: BTreeSet<&str> = BTreeSet::new();
        let mut tips: Vec<&Commit> = Vec::new();
        let (mut without, mut named) = (false, false);
        let end = args.iter().position(|a| *a == "--end-of-options");
        for (at, word) in args.iter().enumerate().take_while(|(_, a)| **a != "--") {
            without ^= *word == "--not";
            if *word == "--glob=refs/*" {
                named = true;
                let every = self.refs.values().filter_map(|id| self.commit_of(id));
                if without {
                    let past = every.flat_map(|c| self.history(c));
                    left.extend(past.map(|c| &c.id[..]));
                } else {
                    tips.extend(every);
                }
                continue;
            }
            if word.starts_with('-') && end.is_none_or(|end| at <= end) {
                continue;
            }
            named = true;
            if let Some((a, b)) = word.split_once("...") {
                let (a, b) = (self.commit_of(a)?, self.commit_of(b)?);
                let both = self.bases(a, b).into_iter().flat_map(|c| self.history(c));
                left.extend(both.map(|c| &c.id[..]));
                tips.extend([a, b]);
                continue;
            }
            let (word, not) = word
                .strip_prefix('^')
                .map_or((*word, without), |r| (r, !without));
            let (past, tip) = word
                .split_once("..")
                .map_or((None, word), |(p, t)| (Some((p, true)), t));
            for (rev, not) in past.into_iter().chain([(tip, not)]) {
                match self.commit_of(rev) {
                    Some(c) if not => left.extend(self.history(c).iter().map(|c| &c.id[..])),
                    Some(c) => tips.push(c),
                    None if w.has("--ignore-missing") => {}
                    None => return None,
                }
            }
        }
        // every ref and HEAD, of which a repository with no commit has none
        if w.has("--all") {
            named = true;
            let refs = self.refs.values().map(String::as_str);
            let each = refs.chain(["HEAD"]).filter_map(|r| self.commit_of(r));
            tips.extend(each);
        }
        if !named {
            tips.push(self.commit_of("HEAD")?);
        }
        let unsorted = w.has("--no-walk=unsorted");
        if unsorted || w.has("--no-walk") {
            tips.retain(|c| left.insert(&c.id));
            if !unsorted {
                tips.sort_by_key(|c| std::cmp::Reverse(c.when));
            }
            return Some(tips);
        }
        let all = self.over(tips, left, &w, &specs);
        let line = !w.has("--topo-order") || all.iter().all(|c| c.parents.len() < 2);
        assert!(line, "the test's git in memory: --topo-order past a merge");
        Some(all)
    }

    // `each` as `--right-only` leaves it: without the left side's of the `...` in `args`, and with `--cherry-pick` without a commit whose
    // change the left side holds too.
    pub fn picked<'a>(&self, args: &[&str], each: Vec<&'a Commit>) -> Vec<&'a Commit> {
        let Some((a, _)) = args.iter().find_map(|a| a.split_once("...")) else {
            return each;
        };
        let known = args.contains(&"--right-only");
        assert!(known, "two sides listed so: {args:?}");
        let of_left = self.commit_of(a).unwrap();
        let (left, mut right): (Vec<_>, Vec<_>) =
            each.into_iter().partition(|c| self.within(c, of_left));
        let id = |c: &Commit| (c.parents.len() < 2).then(|| changes_id(&self.before(c), &c.tree));
        if !args.contains(&"--cherry-pick") {
            return right;
        }
        let there: Vec<_> = left.into_iter().filter_map(id).collect();
        right.retain(|c| id(c).is_none_or(|own| !there.contains(&own)));
        right
    }

    // The commits under `waiting` that `left` does not hold: the newest first, two of one second in the order git meets them. With
    // `specs`, those alone that changed a path under one.
    fn over<'a>(
        &'a self,
        mut waiting: Vec<&'a Commit>,
        mut left: BTreeSet<&'a str>,
        w: &Words,
        specs: &[String],
    ) -> Vec<&'a Commit> {
        let mut out = Vec::new();
        while !waiting.is_empty() {
            let newest = waiting.iter().map(|c| c.when).max();
            let at = waiting.iter().position(|c| Some(c.when) == newest);
            let c = waiting.remove(at.unwrap());
            if !left.insert(&c.id) {
                continue;
            }
            let alike = |p: &&Commit| self.between(Some(p), c, specs).is_empty();
            let mut parents: Vec<&Commit> =
                c.parents.iter().filter_map(|p| self.commit_of(p)).collect();
            if w.has("--first-parent") {
                parents.truncate(1);
            }
            let same = parents
                .iter()
                .copied()
                .find(|p| !specs.is_empty() && alike(p));
            let bare = parents.is_empty() && !specs.is_empty();
            // with `--full-history` a merge is named where any one parent holds the paths otherwise, and every parent is followed
            let full = w.has("--full-history");
            let differs = same.is_none() || (full && !parents.iter().all(alike));
            let shows = differs && !(bare && self.between(None, c, specs).is_empty());
            let joins = c.parents.len() > 1;
            let root = c.parents.is_empty() || !w.has("--max-parents=0");
            if root && shows && !(w.has("--no-merges") && joins) && !(w.has("--merges") && !joins) {
                out.push(c);
            }
            // where a parent holds the paths as they are, git follows that one alone
            let one = same.filter(|_| !full);
            waiting.extend(one.map_or(parents, |p| vec![p]));
        }
        out
    }

    // The files `c` changes on `parent` under `specs`, or everywhere where none is named, a moved one by its new path.
    pub fn between(&self, parent: Option<&Commit>, c: &Commit, specs: &[String]) -> Vec<String> {
        let was = parent.map_or_else(Tree::new, |p| p.tree.clone());
        let found = changes(&was, &c.tree, specs.is_empty())
            .into_iter()
            .map(|c| c.path);
        found
            .filter(|p| specs.is_empty() || under(specs, p))
            .collect()
    }

    // `blame --line-porcelain -- <path>`: each line of the file on disk by the oldest commit of HEAD's history that has held it since, one
    // not committed by git's all-zero name. Of a line's headers, its commit and that commit's time, which are the ones read.
    pub fn blame(&self, from: &str, path: &str) -> Said {
        let named = self.spec(from, path);
        let path = named.as_deref().unwrap_or(path);
        if !self.index.contains_key(path) {
            let why = format!("fatal: no such path '{path}' in HEAD");
            return refused(128, why);
        }
        let head = self.commit_of("HEAD").map(|c| self.history(c));
        let head = head.unwrap_or_default();
        let holds = |c: &&&Commit, line: &str| {
            let text = c.tree.get(path);
            text.is_some_and(|t| t.lines().any(|l| l == line))
        };
        let text = std::fs::read_to_string(self.top.join(path)).unwrap();
        let now = std::time::SystemTime::UNIX_EPOCH.elapsed();
        let (nobody, now) = ("0".repeat(40), now.unwrap().as_secs());
        let mut out = String::new();
        for (line, n) in text.lines().zip(1..) {
            let since = head.iter().take_while(|c| holds(c, line)).last();
            let (id, at) = since.map_or((&nobody, now), |c| (&c.id, c.when));
            let _ = writeln!(out, "{id} {n} {n}\ncommitter-time {at}\n\t{line}");
        }
        said(out)
    }
}
