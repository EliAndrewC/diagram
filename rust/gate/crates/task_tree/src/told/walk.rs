// The described repository's history: a revision's commit, its ancestors in git's order, the best common one, and what `log` and
// `rev-list` print of them.

use std::collections::BTreeSet;
use std::process::Output;

use super::{ended, id_of, said, Files, Repo};

// What a `log` or a `rev-list` asks for, read from its words.
#[derive(Default)]
struct Asked<'a> {
    wanted: Vec<String>,
    held: BTreeSet<String>,
    first: bool,
    reverse: bool,
    still: bool,
    merges_out: bool,
    most: Option<usize>,
    since: u64,
    greps: Vec<&'a str>,
    any_case: bool,
    all_match: bool,
    // `-G`'s pattern or `-S`'s words, and whether it is the pattern
    moves: Option<(bool, &'a str)>,
    format: Option<&'a str>,
    paths: Vec<&'a str>,
}

// Whether the words of a `:(glob)` path name `path`'s: `**` any directories, a `*` anything within one.
fn globbed(pattern: &[&str], path: &[&str]) -> bool {
    match (pattern, path) {
        (["**", rest @ ..], _) => (0..=path.len()).any(|n| globbed(rest, &path[n..])),
        ([p, rest @ ..], [name, under @ ..]) => {
            let named = p.split_once('*').map_or(p == name, |(a, z)| {
                let left = name.strip_prefix(a);
                left.is_some_and(|l| l.ends_with(z))
            });
            named && globbed(rest, under)
        }
        ([], left) => left.is_empty(),
        _ => false,
    }
}

// Whether `path` is one of `paths` or lies under one; with none named, every path is. One of them may be a `:(glob)` path, or a `*`
// before an ending, which any directory's file may have.
pub(super) fn asked_for(path: &str, paths: &[&str]) -> bool {
    let under = |p: &str| {
        if let Some(glob) = p.strip_prefix(":(glob)") {
            let (glob, path): (Vec<&str>, Vec<&str>) =
                (glob.split('/').collect(), path.split('/').collect());
            return globbed(&glob, &path);
        }
        if let Some(ending) = p.strip_prefix('*') {
            return path.ends_with(ending);
        }
        let dir = p.trim_end_matches('/');
        path == p || path.strip_prefix(dir).is_some_and(|r| r.starts_with('/'))
    };
    paths.is_empty() || paths.iter().any(|p| under(p))
}

impl Repo {
    // The commit `rev` names, asked in `tree`.
    pub(super) fn commit(&self, tree: usize, rev: &str) -> Option<String> {
        if let Some(of) = rev.strip_suffix("^{commit}") {
            return self
                .commit(tree, of)
                .filter(|c| self.commits.contains_key(c));
        }
        if let Some((of, back)) = rev.rsplit_once('~') {
            let mut at = self.commit(tree, of)?;
            for _ in 0..back.parse::<usize>().ok()? {
                at = self.commits[&at].parents.first()?.clone();
            }
            return Some(at);
        }
        if let Some((of, nth)) = rev.rsplit_once('^') {
            let nth = if nth.is_empty() {
                1
            } else {
                nth.parse::<usize>().ok()?
            };
            let of = self.commit(tree, of)?;
            return self.commits[&of].parents.get(nth.checked_sub(1)?).cloned();
        }
        if rev == "HEAD" {
            return self.head(tree);
        }
        let named = ["", "refs/", "refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|under| self.refs.get(&format!("{under}{rev}")));
        named.cloned().or_else(|| {
            let short = rev.len() >= 7 && rev.bytes().all(|b| b.is_ascii_hexdigit());
            let mut of = self.commits.keys().filter(|c| short && c.starts_with(rev));
            of.next().filter(|_| of.next().is_none()).cloned()
        })
    }

    // The name of what `rev` names: a commit, a commit's tree (`^{tree}`) or a file of one (`<rev>:<path>`).
    pub(super) fn object(&self, tree: usize, rev: &str) -> Option<String> {
        if let Some(of) = rev.strip_suffix("^{tree}") {
            return self.files_of(tree, of).map(|f| id_of(&format!("{f:?}")));
        }
        if rev.contains(':') {
            return self.file(tree, rev).map(|t| id_of(t));
        }
        self.commit(tree, rev)
    }

    // Every file of the commit or the tree `rev` names.
    pub(super) fn files_of(&self, tree: usize, rev: &str) -> Option<Files> {
        let rev = rev.strip_suffix("^{tree}").unwrap_or(rev);
        if let Some(c) = self.commit(tree, rev) {
            return Some(self.commits[&c].files.clone());
        }
        let of_a_commit = || {
            let mut all = self.commits.values().map(|c| &c.files);
            all.find(|f| id_of(&format!("{f:?}")) == rev).cloned()
        };
        self.written.get(rev).cloned().or_else(of_a_commit)
    }

    // `at` and every commit under it, newest first.
    pub(super) fn history(&self, at: Option<String>) -> Vec<String> {
        self.walked(at.as_slice(), &BTreeSet::new(), false, &[])
    }

    // The commits under `from`, less `held`: the newest first, those of one second in the order they are reached, as git walks them. With
    // `paths` only those that change one, a merge that has them as a parent does being passed by toward that parent.
    fn walked(
        &self,
        from: &[String],
        held: &BTreeSet<String>,
        first: bool,
        paths: &[&str],
    ) -> Vec<String> {
        let (mut line, mut seen, mut out) = (Vec::<String>::new(), BTreeSet::new(), Vec::new());
        let mut reach = |c: &String, line: &mut Vec<String>| {
            if !held.contains(c) && seen.insert(c.clone()) {
                let older = |o: &String| self.commits[o].at < self.commits[c].at;
                let at = line.iter().position(older).unwrap_or(line.len());
                line.insert(at, c.clone());
            }
        };
        from.iter().for_each(|c| reach(c, &mut line));
        while !line.is_empty() {
            let c = line.remove(0);
            let of = &self.commits[&c];
            let parents = &of.parents[..of.parents.len().min(if first { 1 } else { 2 })];
            let same = |p: &&String| {
                self.changed(&self.commits[*p].files, &of.files, paths)
                    .is_empty()
            };
            if let Some(p) = parents.iter().find(|p| !paths.is_empty() && same(p)) {
                reach(p, &mut line);
                continue;
            }
            parents.iter().for_each(|p| reach(p, &mut line));
            let touched = paths.is_empty() || of.files.keys().any(|f| asked_for(f, paths));
            if touched || !parents.is_empty() {
                out.push(c);
            }
        }
        out
    }

    // The best common ancestors of `a` and `b`: those under no other, in the order git reaches them from both.
    pub(super) fn bases(&self, a: &str, b: &str) -> Vec<String> {
        let of_b: BTreeSet<String> = self.history(Some(b.to_owned())).into_iter().collect();
        let of_a: BTreeSet<String> = self.history(Some(a.to_owned())).into_iter().collect();
        let mut common = self.walked(&[a.to_owned(), b.to_owned()], &BTreeSet::new(), false, &[]);
        common.retain(|c| of_a.contains(c) && of_b.contains(c));
        let under = |c: &String| {
            let mut over = common.iter().filter(|o| *o != c);
            over.any(|o| self.history(Some(o.clone())).contains(c))
        };
        common.iter().filter(|c| !under(c)).cloned().collect()
    }

    // The words of a `log` or a `rev-list` read; none where one of them is not described.
    fn walk_asked<'a>(&self, i: usize, args: &[&'a str]) -> Option<Result<Asked<'a>, Output>> {
        let (mut a, mut not, mut topo) = (Asked::default(), false, false);
        let passing = args.contains(&"--ignore-missing");
        let mut left = args.iter();
        while let Some(arg) = left.next() {
            let (key, value) = arg.split_once('=').unwrap_or((arg, ""));
            match key {
                "--ignore-missing" | "-F" => {}
                "--topo-order" => topo = true,
                "--no-walk" => a.still = true,
                "--first-parent" => a.first = true,
                "--reverse" => a.reverse = true,
                "--no-merges" => a.merges_out = true,
                "--not" => not = !not,
                "-1" => a.most = Some(1),
                "--since" => a.since = value.strip_prefix('@')?.parse().ok()?,
                "--grep" => a.greps.push(value),
                "-i" => a.any_case = true,
                "--all-match" => a.all_match = true,
                "--format" => a.format = Some(value),
                "-G" => a.moves = Some((true, left.next()?)),
                words if words.starts_with("-S") && words.len() > 2 => {
                    a.moves = Some((false, &arg[2..]));
                }
                "--" => a.paths = left.by_ref().copied().collect(),
                rev if rev.starts_with('-') => return None,
                _ => {
                    // `^<rev>`: what `--not <rev>` leaves out
                    let (named, not) = arg.strip_prefix('^').map_or((*arg, not), |r| (r, !not));
                    let (out, of) = named
                        .split_once("..")
                        .map_or((None, named), |(o, n)| (Some(o), n));
                    for (rev, no) in out.map(|o| (o, true)).into_iter().chain([(of, not)]) {
                        match self.commit(i, rev) {
                            Some(c) if no => a.held.extend(self.history(Some(c))),
                            Some(c) => a.wanted.push(c),
                            None if passing => {}
                            None => {
                                let why = format!("fatal: bad revision '{arg}'");
                                return Some(Err(ended(128, "", &why)));
                            }
                        }
                    }
                }
            }
        }
        if topo {
            let all = self.walked(&a.wanted, &a.held, false, &[]);
            let line = all.iter().all(|c| self.commits[c].parents.len() < 2);
            assert!(line, "--topo-order past a merge is not described");
        }
        Some(Ok(a))
    }

    // `log` or `rev-list` (`names`: each commit's name alone) of `args`.
    pub(super) fn logged(&self, i: usize, args: &[&str], names: bool) -> Option<Output> {
        let a = match self.walk_asked(i, args)? {
            Ok(a) => a,
            Err(no) => return Some(no),
        };
        let mut all = if a.still {
            let mut seen = BTreeSet::new();
            let mut named = a.wanted.clone();
            named.retain(|c| !a.held.contains(c) && seen.insert(c.clone()));
            named.sort_by_key(|c| std::cmp::Reverse(self.commits[c].at));
            named
        } else {
            self.walked(&a.wanted, &a.held, a.first, &a.paths)
        };
        all.retain(|c| {
            let of = &self.commits[c];
            let read = |t: &str| {
                if a.any_case {
                    t.to_lowercase()
                } else {
                    t.to_owned()
                }
            };
            let message = read(&of.message);
            let mut found = a.greps.iter().map(|w| message.contains(&read(w)));
            let said = a.greps.is_empty()
                || if a.all_match {
                    found.all(|f| f)
                } else {
                    found.any(|f| f)
                };
            let merge = of.parents.len() > 1;
            // of a merge `log` reads no lines, so neither form finds one
            let moves = a.moves.is_none_or(|m| !merge && self.moves(c, m, &a.paths));
            of.at >= a.since && said && moves && !(a.merges_out && merge)
        });
        all.truncate(a.most.unwrap_or(all.len()));
        if a.reverse {
            all.reverse();
        }
        let format = if names { "%H" } else { a.format? };
        let line = |c: &String| self.shown(c, format) + "\n";
        Some(said(all.iter().map(line).collect::<String>()))
    }

    // Whether the commit `c` adds or drops, in one of `paths`, a line the pattern `words` finds (`-G`), or changes how often a file
    // holds `words` (`-S`).
    fn moves(&self, c: &str, (pattern, words): (bool, &str), paths: &[&str]) -> bool {
        let of = &self.commits[c];
        let was = self.before(of);
        let found = pattern.then(|| l7r_base::regex::build(words).unwrap());
        let held = |files: &Files, path: &String| -> Vec<String> {
            let text = files.get(path).map_or("", String::as_str);
            found.as_ref().map_or_else(
                || text.matches(words).map(str::to_owned).collect(),
                |f| {
                    let lines = text.lines().filter(|l| f.is_match(l).unwrap());
                    lines.map(str::to_owned).collect()
                },
            )
        };
        let changed = self.changed(&was, &of.files, paths);
        changed
            .iter()
            .any(|(_, n)| held(&was, n) != held(&of.files, n))
    }

    // The commit `c` in the `log` format `format`.
    pub(super) fn shown(&self, c: &str, format: &str) -> String {
        let known = [
            "%H", "%h", "%at", "%aI", "%ct", "%an", "%x09", "%x00", "%s", "%B",
        ];
        let left = known
            .iter()
            .fold(format.to_owned(), |f, k| f.replace(k, ""));
        assert!(!left.contains('%'), "undescribed: {format}");
        let of = &self.commits[c];
        format
            .replace("%H", c)
            .replace("%h", &c[..7])
            .replace("%aI", &l7r_base::iso::utc(of.authored))
            .replace("%x00", "\0")
            .replace("%at", &of.authored.to_string())
            .replace("%ct", &of.at.to_string())
            .replace(
                "%an",
                self.config.get("user.name").map_or("t", String::as_str),
            )
            .replace("%x09", "\t")
            .replace("%s", of.message.lines().next().unwrap_or_default())
            .replace("%B", &format!("{}\n", of.message))
    }
}
