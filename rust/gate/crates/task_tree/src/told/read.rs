// What the described repository answers, changing nothing: its names and refs, its history, its files at a commit and a tree's work.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Output;

use super::{disk, ended, id_of, said, Repo};

impl Repo {
    // What a tree, its HEAD or a revision is named; none where the question is another.
    pub(super) fn named(&self, i: usize, args: &[&str]) -> Option<Output> {
        let tree = &self.trees[i];
        Some(match args {
            ["rev-parse", "--path-format=absolute", "--git-common-dir", "--show-toplevel"] => said(
                format!("{}\n{}\n", self.common.display(), tree.top.display()),
            ),
            ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
                said(format!("{}\n", self.common.display()))
            }
            ["rev-parse", "--show-toplevel"] => said(format!("{}\n", tree.top.display())),
            ["rev-parse", "--absolute-git-dir"] => said(format!("{}\n", tree.dir.display())),
            ["rev-parse", "--abbrev-ref", "HEAD"] => {
                let name = tree
                    .branch
                    .as_deref()
                    .map(|b| b.trim_start_matches("refs/heads/"));
                said(format!("{}\n", name.unwrap_or("HEAD")))
            }
            ["symbolic-ref", "-q", "HEAD"] => tree
                .branch
                .as_ref()
                .map_or_else(|| ended(1, "", ""), |b| said(format!("{b}\n"))),
            ["rev-parse", "--verify", "--quiet" | "-q", rev]
            | ["rev-parse", "-q", "--verify", rev] => self
                .commit(i, rev)
                .map_or_else(|| ended(1, "", ""), |c| said(format!("{c}\n"))),
            ["rev-parse", rev] if !rev.starts_with('-') => self.commit(i, rev).map_or_else(
                || ended(128, format!("{rev}\n"), "fatal: ambiguous argument"),
                |c| said(format!("{c}\n")),
            ),
            _ => return None,
        })
    }

    // A question that changes nothing; none where it is no such question.
    pub(super) fn read(&self, i: usize, args: &[&str], input: &str) -> Option<Output> {
        Some(match args {
            ["for-each-ref", format, under @ ..] => said(self.each_ref(format, under)),
            ["config", "--local", "--get", key] => self
                .config
                .get(*key)
                .map_or_else(|| ended(1, "", ""), |v| said(format!("{v}\n"))),
            ["rev-list", "--count", span] => {
                let (from, to) = span.split_once("..")?;
                let held = self.history(self.commit(i, from));
                let new = self.history(self.commit(i, to));
                said(format!(
                    "{}\n",
                    new.iter().filter(|c| !held.contains(c)).count()
                ))
            }
            ["rev-list", rest @ ..] => self.listed(i, rest)?,
            ["merge-base", "--is-ancestor", old, new] => {
                let old = self.commit(i, old)?;
                let under = self.history(self.commit(i, new)).contains(&old);
                ended(i32::from(!under), "", "")
            }
            ["log", "-1", "--format=%s", rev] => {
                let c = &self.commits[&self.commit(i, rev)?];
                said(format!(
                    "{}\n",
                    c.message.lines().next().unwrap_or_default()
                ))
            }
            ["hash-object", "--", path] => std::fs::read_to_string(self.trees[i].top.join(path))
                .map_or_else(
                    |_| {
                        ended(
                            128,
                            "",
                            &format!("fatal: could not open '{path}' for reading"),
                        )
                    },
                    |text| said(format!("{}\n", id_of(&text))),
                ),
            ["diff", "--name-only", "--diff-filter=U"] => said(self.unmerged(i)),
            ["diff", "--cached", "--quiet"] => {
                let same = self.files(i) == self.trees[i].index;
                ended(i32::from(!same), "", "")
            }
            ["log", "--no-walk=unsorted", "--ignore-missing", "--format=%H%x00%B%x1e", ids @ ..] => {
                // none named: HEAD's own, as git reads an empty list
                let ids: Vec<&str> = if ids.is_empty() {
                    vec!["HEAD"]
                } else {
                    ids.to_vec()
                };
                said(
                    ids.iter()
                        .filter_map(|c| self.commit(i, c))
                        .fold(String::new(), |all, c| {
                            format!("{all}{c}\0{}\n\x1e\n", self.commits[&c].message)
                        }),
                )
            }
            ["log", rev, "--format=>%H", "--name-only", moved, "--", paths @ ..] => {
                said(self.moved(i, rev, moved.strip_prefix("-G")?, paths))
            }
            ["show", at] => self.file(i, at).map_or_else(
                || ended(128, "", &format!("fatal: no '{at}'")),
                |text| said(text.clone()),
            ),
            ["ls-tree", rest @ ..] => self.under(i, rest),
            ["cat-file", "--batch"] => said(input.lines().fold(String::new(), |all, at| {
                self.file(i, at).map_or_else(
                    || format!("{all}{at} missing\n"),
                    |t| format!("{all}{} blob {}\n{t}\n", id_of(t), t.len()),
                )
            })),
            ["blame", "--line-porcelain", "--", path] => self.blamed(i, path),
            ["grep", "-I", "-F", words, rev, "--", path] => self.holding(i, words, rev, path),
            ["status", "--porcelain", how @ ..] => said(self.status(i, how)),
            _ => return None,
        })
    }

    // The unmerged paths of the tree `i`, a line each.
    pub(super) fn unmerged(&self, i: usize) -> String {
        let paths = self.trees[i].unmerged.keys();
        paths.fold(String::new(), |all, p| all + p + "\n")
    }

    fn each_ref(&self, format: &str, under: &[&str]) -> String {
        let format = format.strip_prefix("--format=").unwrap();
        let mut out = String::new();
        for (name, id) in &self.refs {
            if !under.iter().any(|u| name.starts_with(u)) {
                continue;
            }
            let c = &self.commits[id];
            let at = self
                .trees
                .iter()
                .find(|t| t.branch.as_ref() == Some(name))
                .map_or_else(String::new, |t| t.top.display().to_string());
            out += &format
                .replace("%09", "\t")
                .replace("%(refname)", name)
                .replace("%(objectname)", id)
                .replace("%(worktreepath)", &at)
                .replace("%(authordate:unix)", &c.at.to_string())
                .replace("%(subject)", c.message.lines().next().unwrap_or_default());
            out.push('\n');
        }
        out
    }

    // `rev-list` of the commits named, less those `--not` names (each `--not` turning the sense about), missing ones passed over.
    fn listed(&self, i: usize, args: &[&str]) -> Option<Output> {
        let (mut wanted, mut held, mut not, mut walk) = (Vec::new(), BTreeSet::new(), false, true);
        let passing = args.contains(&"--ignore-missing");
        for a in args {
            match *a {
                "--ignore-missing" => {}
                "--no-walk" => walk = false,
                "--not" => not = !not,
                rev if rev.starts_with('-') => return None,
                rev => match self.commit(i, rev) {
                    Some(c) if not => held.extend(self.history(Some(c))),
                    Some(c) if walk => wanted.extend(self.history(Some(c))),
                    Some(c) => wanted.push(c),
                    None if passing => {}
                    None => {
                        let why = format!("fatal: bad revision '{rev}'");
                        return Some(ended(128, "", &why));
                    }
                },
            }
        }
        let mut seen = BTreeSet::new();
        wanted.retain(|c| !held.contains(c) && seen.insert(c.clone()));
        Some(said(
            wanted.iter().fold(String::new(), |all, c| all + c + "\n"),
        ))
    }

    // The commits of `rev`'s history that add or drop a line of `paths` opening with the pattern `opens` (`^`, its words escaped),
    // each with the paths it does so in.
    fn moved(&self, i: usize, rev: &str, opens: &str, paths: &[&str]) -> String {
        let opens = opens.strip_prefix('^').unwrap().replace('\\', "");
        let lines = |c: Option<&String>, path: &str| -> Vec<String> {
            let text = c.and_then(|c| self.commits[c].files.get(path));
            let text = text.map_or("", String::as_str);
            let held = text.lines().filter(|l| l.starts_with(&opens));
            held.map(str::to_owned).collect()
        };
        let mut out = String::new();
        for c in self.history(self.commit(i, rev)) {
            let parent = self.commits[&c].parent.as_ref();
            let mut in_it: Vec<&str> = paths.to_vec();
            in_it.retain(|p| lines(Some(&c), p) != lines(parent, p));
            in_it.sort_unstable();
            if !in_it.is_empty() {
                out += &format!(">{c}\n\n{}\n", in_it.join("\n"));
            }
        }
        out
    }

    // `ls-tree [-z] [--full-tree] [--name-only] <rev> <dir>/ ..`: what stands directly in each directory. Git goes down into every
    // directory that is one of them or leads to one, and names what it meets there.
    fn under(&self, i: usize, args: &[&str]) -> Output {
        let (flags, named): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
        let [rev, dirs @ ..] = &named[..] else {
            panic!("ls-tree of a revision is described, not {args:?}")
        };
        let Some(c) = self.commit(i, rev) else {
            return ended(128, "", &format!("fatal: Not a valid object name {rev}"));
        };
        // a directory's entry with all it holds, so its name moves with any file in it
        let mut entries: BTreeMap<String, (bool, String)> = BTreeMap::new();
        for (path, text) in &self.commits[&c].files {
            if !dirs.iter().any(|d| path.starts_with(d)) {
                continue;
            }
            let mut ends = path.match_indices('/').map(|(at, _)| at);
            let cut = ends.find(|at| !dirs.iter().any(|d| d.starts_with(&path[..=*at])));
            let (name, deeper) = cut.map_or((path.as_str(), ""), |at| path.split_at(at));
            let e = entries
                .entry(name.to_owned())
                .or_insert((cut.is_some(), String::new()));
            if cut.is_some() {
                e.1 += &format!("{deeper}\0{text}\0");
            } else {
                // a file's name is its text's, as `cat-file` says it
                e.1.clone_from(text);
            }
        }
        let end = if flags.contains(&"-z") { '\0' } else { '\n' };
        said(
            entries
                .iter()
                .fold(String::new(), |all, (name, (is_dir, held))| {
                    let what = match (flags.contains(&"--name-only"), is_dir) {
                        (true, _) => String::new(),
                        (false, true) => format!("040000 tree {}\t", id_of(held)),
                        (false, false) => format!("100644 blob {}\t", id_of(held)),
                    };
                    format!("{all}{what}{name}{end}")
                }),
        )
    }

    // Each line of `path` as it stands on disk, by the oldest commit of HEAD's history that has held it since; an uncommitted one by
    // git's all-zero name. The lines of the porcelain form its readers read: the commit, its time and the text.
    fn blamed(&self, i: usize, path: &str) -> Output {
        let tree = &self.trees[i];
        if !tree.index.contains_key(path) {
            return ended(128, "", &format!("fatal: no such path '{path}' in HEAD"));
        }
        let history = self.history(self.head(i));
        let text = std::fs::read_to_string(tree.top.join(path)).unwrap();
        let holds = |c: &String, line: &str| {
            let f = self.commits[c].files.get(path);
            f.is_some_and(|f| f.lines().any(|l| l == line))
        };
        said(
            text.lines()
                .enumerate()
                .fold(String::new(), |all, (n, line)| {
                    let since = history.iter().take_while(|c| holds(c, line)).last();
                    let (id, at) = since.map_or_else(
                        || ("0".repeat(40), l7r_gate_task_base::now_secs()),
                        |c| (c.clone(), self.commits[c].at),
                    );
                    let n = n + 1;
                    format!("{all}{id} {n} {n}\ncommitter-time {at}\n\t{line}\n")
                }),
        )
    }

    fn holding(&self, i: usize, words: &str, rev: &str, under: &str) -> Output {
        let Some(c) = self.commit(i, rev) else {
            return ended(
                128,
                "",
                &format!("fatal: unable to resolve revision: {rev}"),
            );
        };
        // a directory, or every file of one name at any depth under one (`:(glob)specs/**/queue.txt`)
        let glob = under
            .strip_prefix(":(glob)")
            .and_then(|g| g.split_once("/**/"));
        let (dir, name) = glob.map_or((under, None), |(d, n)| (d, Some(n)));
        let named = |path: &str| name.is_none_or(|n| path.rsplit('/').next() == Some(n));
        let mut out = String::new();
        for (path, text) in &self.commits[&c].files {
            if path.starts_with(&format!("{dir}/")) && named(path) {
                for line in text.lines().filter(|l| l.contains(words)) {
                    out += &format!("{rev}:{path}:{line}\n");
                }
            }
        }
        ended(i32::from(out.is_empty()), out, "")
    }

    // `status --porcelain`, every untracked file named (`-uall`'s form, whose answer differs from the plain one's only where a whole
    // directory is untracked, so the plain one is answered where none is).
    fn status(&self, i: usize, how: &[&str]) -> String {
        let tree = &self.trees[i];
        let only = how.iter().find(|h| !h.starts_with('-'));
        let head = self.files(i);
        let work = disk(&tree.top);
        let mut names: BTreeSet<&String> = head.keys().chain(tree.index.keys()).collect();
        let end = if how.contains(&"-z") { '\0' } else { '\n' };
        let moved = |old: Option<&String>, new: Option<&String>| match (old, new) {
            (None, Some(_)) => 'A',
            (Some(_), None) => 'D',
            (a, b) if a != b => 'M',
            _ => ' ',
        };
        let asked = |n: &String| only.is_none_or(|o| o == n);
        names.retain(|n| head.get(*n) != tree.index.get(*n) || tree.index.get(*n) != work.get(*n));
        names.extend(tree.unmerged.keys());
        names.retain(|n| asked(n));
        let mut out = String::new();
        for n in names {
            if let Some(clash) = tree.unmerged.get(n) {
                let both = if clash.based { "UU" } else { "AA" };
                out += &format!("{both} {n}{end}");
                continue;
            }
            let staged = moved(head.get(n), tree.index.get(n));
            let on_disk = tree
                .index
                .get(n)
                .map_or(' ', |t| moved(Some(t), work.get(n)));
            out += &format!("{staged}{on_disk} {n}{end}");
        }
        for n in work
            .keys()
            .filter(|n| !tree.index.contains_key(*n) && !tree.unmerged.contains_key(*n) && asked(n))
        {
            let dir = n.rsplit_once('/').map_or("", |(d, _)| d);
            let known =
                dir.is_empty() || tree.index.keys().any(|k| k.starts_with(&format!("{dir}/")));
            assert!(known || how.contains(&"-uall"), "plain status of {dir}");
            out += &format!("?? {n}{end}");
        }
        out
    }
}
