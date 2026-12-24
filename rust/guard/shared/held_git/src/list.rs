// What a repository in memory says of its commits and refs: `log`, `rev-list`, `for-each-ref`, `diff-tree`, `grep`, and `check-attr`'s answer from
// `.gitattributes`.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::read::{blob_id, listed};
use super::state::{changes, under, Commit, Repo, Tree, Words};
use super::write::valued;
use super::{fails, said};
use crate::Said;

// `format` with each `%` placeholder of `git log` answered of `c`. One not known here stops the test.
fn formatted(format: &str, c: &Commit) -> String {
    let mut out = String::new();
    let mut rest = format;
    while let Some((before, after)) = rest.split_once('%') {
        out += before;
        let known = [
            ("x00", "\0".to_owned()),
            ("x09", "\t".to_owned()),
            ("x1e", "\x1e".to_owned()),
            ("H", c.id.clone()),
            ("ct", c.when.to_string()),
            ("at", c.authored.to_string()),
            ("an", "t".to_owned()),
            ("B", format!("{}\n", c.message.trim_end())),
            ("s", c.message.lines().next().unwrap_or_default().to_owned()),
        ];
        let named = known.iter().find(|(name, _)| after.starts_with(name));
        let Some((name, text)) = named else {
            let start: String = after.chars().take(3).collect();
            panic!("the test's git in memory does not know `%{start}` of a log");
        };
        out += text;
        rest = &after[name.len()..];
    }
    out + rest
}

impl Repo {
    // The commits `log` and `rev-list` go over by `args`: from the revisions named, without what those after `--not` or before `..` hold,
    // the newest first, two of one second in the order git meets them. With paths, those alone that changed one. None where a revision
    // names nothing or a path leaves the repository.
    fn walked(&self, from: &str, args: &[&str]) -> Option<Vec<&Commit>> {
        let w = Words::of(args);
        let specs = self.specs(from, &w.paths)?;
        let mut left: BTreeSet<&str> = BTreeSet::new();
        let mut waiting: Vec<&Commit> = Vec::new();
        let mut without = false;
        for word in args.iter().take_while(|a| **a != "--") {
            without |= *word == "--not";
            if word.starts_with('-') {
                continue;
            }
            if let Some(past) = word.strip_prefix('^') {
                let held = self.history(self.commit_of(past)?);
                left.extend(held.iter().map(|c| c.id.as_str()));
                continue;
            }
            let (past, tip) = word
                .split_once("..")
                .map_or((None, *word), |(p, t)| (Some(p), t));
            let past = past.into_iter().chain(without.then_some(tip));
            for past in past {
                let held = self.history(self.commit_of(past)?);
                left.extend(held.iter().map(|c| c.id.as_str()));
            }
            if !without {
                waiting.push(self.commit_of(tip)?);
            }
        }
        if waiting.is_empty() {
            waiting.push(self.commit_of("HEAD")?);
        }
        let mut out = Vec::new();
        while !waiting.is_empty() {
            let newest = waiting.iter().map(|c| c.when).max();
            let at = waiting.iter().position(|c| Some(c.when) == newest);
            let c = waiting.remove(at.unwrap());
            if !left.insert(&c.id) {
                continue;
            }
            let alike = |p: &&Commit| self.between(Some(p), c, &specs).is_empty();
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
            let shows = same.is_none() && !(bare && self.between(None, c, &specs).is_empty());
            let joins = c.parents.len() > 1;
            let first = parents.is_empty() || !w.has("--max-parents=0");
            if first && shows && !(w.has("--no-merges") && joins) && !(w.has("--merges") && !joins)
            {
                out.push(c);
            }
            // where a parent holds the paths as they are, git follows that one alone
            waiting.extend(same.map_or(parents, |p| vec![p]));
        }
        Some(out)
    }

    // The files `c` changes on `parent` under `specs`, or everywhere where none is named, a moved one by its new path.
    fn between(&self, parent: Option<&Commit>, c: &Commit, specs: &[String]) -> Vec<String> {
        let was = parent.map_or_else(Tree::new, |p| p.tree.clone());
        let found = changes(&was, &c.tree, specs.is_empty())
            .into_iter()
            .map(|c| c.path);
        found
            .filter(|p| specs.is_empty() || under(specs, p))
            .collect()
    }

    // Whether `c` added a file under `specs`.
    fn added(&self, c: &Commit, specs: &[String]) -> bool {
        let was = c.parents.first().and_then(|p| self.commit_of(p));
        let was = was.map_or_else(Tree::new, |p| p.tree.clone());
        let came = changes(&was, &c.tree, false);
        came.iter().any(|c| c.how == 'A' && under(specs, &c.path))
    }

    // `log`, and `show -s` of one commit: each commit in the format's words, and with `--name-only` the files it changed from its parent.
    pub fn log(&self, from: &str, args: &[&str]) -> Said {
        let w = Words::of(args);
        let Some(mut each) = self.walked(from, args) else {
            return fails(128);
        };
        let option = |name: &str| w.flags.iter().find_map(|f| f.strip_prefix(name));
        if let Some(words) = option("--grep=") {
            each.retain(|c| c.message.contains(words));
        }
        if w.has("--diff-filter=A") {
            // the commits that added a file of the paths named, a merge left out
            let specs = self.specs(from, &w.paths).unwrap();
            each.retain(|c| c.parents.len() < 2 && self.added(c, &specs));
        }
        if w.has("-1") || w.has("-s") {
            each.truncate(1);
        }
        let mut out = String::new();
        for c in each {
            let words = formatted(option("--format=").unwrap(), c);
            // an empty format says nothing, not an empty line
            let gap = if words.is_empty() { "" } else { "\n" };
            out += &format!("{words}{gap}");
            let was = c.parents.first().and_then(|p| self.commit_of(p));
            let names = self.between(was, c, &[]);
            // git names no file of a merge
            if w.has("--name-only") && c.parents.len() < 2 && !names.is_empty() {
                let _ = writeln!(out, "{gap}{}", names.join("\n"));
            }
        }
        said(out)
    }

    // `log -g -1 --date=unix --format=%gd <ref> --`: when the ref last moved, as its newest reflog entry names it.
    pub fn last_move(&self, name: &str) -> Said {
        if self.commit_of(name).is_none() {
            return fails(128);
        }
        let short = ["refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|p| name.strip_prefix(p));
        let at = self.moved.get(name).zip(short);
        said(at.map_or_else(String::new, |(at, n)| format!("{n}@{{{at}}}\n")))
    }

    pub fn rev_list(&self, from: &str, args: &[&str]) -> Said {
        let w = Words::of(args);
        let Some(mut each) = self.walked(from, args) else {
            return fails(128);
        };
        if w.has("--count") {
            return said(each.len().to_string());
        }
        if w.has("-n1") {
            each.truncate(1);
        }
        if w.has("--reverse") {
            each.reverse();
        }
        let row = |c: &&Commit| match w.has("--parents") {
            true => [&[c.id.clone()], &c.parents[..]].concat().join(" "),
            false => c.id.clone(),
        };
        said(each.iter().map(row).collect::<Vec<_>>().join("\n"))
    }

    // `for-each-ref`: each ref under one of the patterns, at `--points-at`'s commit where it is given, in the format's words.
    pub fn refs_listed(&self, args: &[&str]) -> Said {
        let (at, rest) = valued(args, "--points-at");
        let w = Words::of(&rest);
        let format = w.flags.iter().find_map(|f| f.strip_prefix("--format="));
        let at = match at.first().map(|rev| self.commit_of(rev)) {
            Some(None) => return fails(129),
            at => at.flatten(),
        };
        let mut out = Vec::new();
        for (name, id) in &self.refs {
            let under = |p: &&str| {
                let below = name.strip_prefix(p.trim_end_matches('/'));
                below.is_some_and(|r| r.is_empty() || r.starts_with('/'))
            };
            let named = w.free.is_empty() || w.free.iter().any(under);
            if !named || at.is_some_and(|c| c.id != *id) {
                continue;
            }
            let stands = self.trees.iter().find(|(_, head)| head == name);
            let format = format.unwrap_or("%(objectname) commit%09%(refname)");
            let strip = format
                .split_once("%(refname:lstrip=")
                .and_then(|(_, r)| r.split_once(')'));
            let strip = strip.map_or("0", |(n, _)| n);
            let below: Vec<&str> = name.split('/').skip(strip.parse().unwrap()).collect();
            let row = format
                .replace("%(refname)", name)
                .replace(&format!("%(refname:lstrip={strip})"), &below.join("/"))
                .replace("%(objectname)", id)
                .replace("%(worktreepath)", stands.map_or("", |(top, _)| top))
                .replace("%09", "\t");
            let known = !row.contains("%(");
            assert!(known, "the test's git in memory does not know `{row}`");
            out.push(row);
        }
        said(out.join("\n"))
    }

    // `grep` for a pattern, or each one after an `-e`, in the files of a revision or, with none named, of the disk: the lines, or with
    // `-l` the files. Where a `--` stands before the pattern itself, the revision follows it.
    pub fn grep(&self, from: &str, args: &[&str]) -> Said {
        let (mut patterns, rest) = valued(args, "-e");
        let w = Words::of(&rest);
        let (mut words, mut paths) = (&w.free[..], &w.paths[..]);
        if patterns.is_empty() {
            if words.is_empty() {
                (words, paths) = (paths, &[]);
            }
            patterns.push(words[0]);
            words = &words[1..];
        }
        if w.has("-w") {
            return self.named_in(patterns[0], &w);
        }
        assert!(!w.has("-n"), "no numbered lines known: {args:?}");
        let Some(specs) = self.specs(from, paths) else {
            return fails(128);
        };
        let (tree, before) = match words.first() {
            None if w.has("--untracked") => (self.work(), String::new()),
            None => (self.tracked(), String::new()),
            Some(rev) => match self.commit_of(rev) {
                Some(c) => (c.tree.clone(), format!("{rev}:")),
                None => return fails(128),
            },
        };
        let extended = patterns.iter().filter(|_| w.has("-E"));
        let extended: Vec<_> = extended.map(|p| super::extended::built(p)).collect();
        let holds = |line: &str| {
            extended.iter().any(|re| re.is_match(line).unwrap())
                || (extended.is_empty() && patterns.iter().any(|p| line.contains(p)))
        };
        let mut out = Vec::new();
        let taken = |p: &str| specs.is_empty() || under(&specs, p);
        for (path, text) in tree.iter().filter(|(p, _)| taken(p)) {
            let mut lines = text.lines().filter(|l| holds(l));
            if w.has("-h") {
                out.extend(lines.map(str::to_owned));
            } else if w.has("-l") || w.has("-lF") {
                out.extend(lines.next().map(|_| format!("{before}{path}")));
            } else {
                out.extend(lines.map(|l| format!("{before}{path}:{l}")));
            }
        }
        if out.is_empty() {
            return fails(1);
        }
        listed(&w, &out)
    }

    // `grep -n -z -w -E --untracked -e (<name>|<name>) -- . :(exclude)<dir>/`: each line of the files on disk that holds one of the names as
    // a whole word, as `<path> NUL <line's number> NUL <line>`.
    fn named_in(&self, pattern: &str, w: &Words) -> Said {
        let names = pattern.strip_prefix('(').and_then(|p| p.strip_suffix(')'));
        let but = w.paths.get(1).and_then(|p| p.strip_prefix(":(exclude)"));
        let known = names
            .zip(but)
            .filter(|_| w.paths[0] == "." && w.free.is_empty());
        let (names, but) = known.expect("the test's git in memory greps no other whole words");
        let names: Vec<&str> = names.split('|').collect();
        let part = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
        let mut out = String::new();
        for (path, text) in self.work().iter().filter(|(p, _)| !p.starts_with(but)) {
            for (line, n) in text.lines().zip(1..) {
                if line.split(part).any(|word| names.contains(&word)) {
                    let _ = writeln!(out, "{path}\0{n}\0{line}");
                }
            }
        }
        fails(i32::from(out.is_empty())).saying(out)
    }

    // `diff-tree`: the files a commit changed on its one parent, nothing of a merge or a first commit, or what changed between two.
    pub fn diff_tree(&self, w: &Words) -> Said {
        let sides = match w.free[..] {
            [one] => {
                let Some(c) = self.commit_of(one) else {
                    return fails(128);
                };
                match &c.parents[..] {
                    [parent] => Some((self.commit_of(parent).unwrap(), c)),
                    _ => return said(""),
                }
            }
            _ => self.commit_of(w.free[0]).zip(self.commit_of(w.free[1])),
        };
        let Some((a, b)) = sides else {
            return fails(128);
        };
        let mut found = changes(&a.tree, &b.tree, w.has("-M"));
        for (flag, how) in [("--diff-filter=A", 'A'), ("--diff-filter=R", 'R')] {
            found.retain(|c| !w.has(flag) || c.how == how);
        }
        let specs: Vec<String> = w
            .paths
            .iter()
            .map(|p| p.trim_end_matches('/').to_owned())
            .collect();
        found.retain(|c| specs.is_empty() || under(&specs, &c.path));
        let id = |text: Option<&String>| text.map_or_else(|| "0".repeat(40), |t| blob_id(t));
        let mode = |text: Option<&String>| if text.is_some() { "100644" } else { "000000" };
        let gap = if w.has("-z") { '\0' } else { '\t' };
        let row = |c: &super::state::Change| match c.how {
            _ if w.has("--name-only") => c.path.clone(),
            'R' if w.has("--name-status") => format!("R100{gap}{}{gap}{}", c.old, c.path),
            how if w.has("--name-status") => format!("{how}{gap}{}", c.path),
            how => {
                assert!(w.has("--no-abbrev"), "an id shortened");
                let (was, now) = (a.tree.get(&c.old), b.tree.get(&c.path));
                let (modes, ids) = ([mode(was), mode(now)], [id(was), id(now)]);
                format!(
                    ":{} {} {how}{gap}{}",
                    modes.join(" "),
                    ids.join(" "),
                    c.path
                )
            }
        };
        listed(w, &found.iter().map(row).collect::<Vec<_>>())
    }

    // The merge driver `.gitattributes` gives `path`, the last line that names it.
    pub fn driver(&self, path: &str) -> Option<String> {
        let rules = std::fs::read_to_string(self.top.join(".gitattributes")).ok()?;
        let mut found = None;
        for rule in rules.lines().filter(|l| !l.starts_with('#')) {
            let mut words = rule.split_whitespace();
            let pattern = words.next().unwrap_or_default();
            let driver = words.find_map(|w| w.strip_prefix("merge="));
            if let Some(driver) = driver.filter(|_| meets(pattern, path)) {
                found = Some(driver.to_owned());
            }
        }
        found
    }

    // `check-attr merge -- <path>`.
    pub fn attribute(&self, w: &Words) -> Said {
        assert_eq!(w.free, ["merge"], "the test's git in memory");
        let path = w.paths[0];
        let driver = self.driver(path);
        said(format!(
            "{path}: merge: {}",
            driver.as_deref().unwrap_or("unspecified")
        ))
    }
}

// Whether a pattern of `.gitattributes` names `path`: one with no `/` is asked of its last part, `*` stands for any run of letters but
// `/`, and a `**/` for any run of directories.
fn meets(pattern: &str, path: &str) -> bool {
    fn all(pattern: &[u8], path: &[u8]) -> bool {
        match (pattern, path) {
            ([], _) => path.is_empty(),
            ([b'*', b'*', b'/', more @ ..], _) => {
                let mut below = (0..path.len()).filter(|i| *i == 0 || path[i - 1] == b'/');
                below.any(|i| all(more, &path[i..]))
            }
            ([b'*', more @ ..], _) => {
                let end = path.iter().position(|b| *b == b'/').unwrap_or(path.len());
                (0..=end).any(|i| all(more, &path[i..]))
            }
            ([p, more @ ..], [c, rest @ ..]) => p == c && all(more, rest),
            _ => false,
        }
    }
    let path = if pattern.contains('/') {
        path
    } else {
        path.rsplit('/').next().unwrap_or(path)
    };
    all(pattern.trim_start_matches('/').as_bytes(), path.as_bytes())
}
