// What the described repository answers, changing nothing: its names and refs, its history, its files at a commit and a tree's work.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Output;

use super::differ::changed_lines;
use super::walk::asked_for;
use super::{disk, ended, id_of, said, Repo};

// How a `grep` prints what it finds: the files alone, each line after its file, or the two cut by a NUL.
#[derive(Clone, Copy)]
enum Shown {
    Names,
    Lines,
    Cut,
}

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
            // asked of a tree on a branch alone
            ["symbolic-ref", "HEAD"] => said(format!("{}\n", tree.branch.as_ref()?)),
            ["symbolic-ref", "-q", "HEAD"] => tree
                .branch
                .as_ref()
                .map_or_else(|| ended(1, "", ""), |b| said(format!("{b}\n"))),
            // asked of the checkout itself git answers by a path from where it is asked
            ["rev-parse", "--git-common-dir"] if tree.dir != self.common => {
                said(format!("{}\n", self.common.display()))
            }
            ["rev-parse", "--short=10", rev] => said(format!("{}\n", &self.commit(i, rev)?[..10])),
            ["rev-parse", "--verify", "--quiet" | "-q", rev]
            | ["rev-parse", "-q", "--verify", rev] => self
                .object(i, rev)
                .map_or_else(|| ended(1, "", ""), |c| said(format!("{c}\n"))),
            ["rev-parse", "--verify", rev] => self.object(i, rev).map_or_else(
                || ended(128, "", "fatal: Needed a single revision"),
                |c| said(format!("{c}\n")),
            ),
            ["rev-parse", rev] if !rev.starts_with('-') => self.object(i, rev).map_or_else(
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
            ["config", "--local", "--get", key] | ["config", key] => self
                .config
                .get(*key)
                .map_or_else(|| ended(1, "", ""), |v| said(format!("{v}\n"))),
            ["rev-list", "--count", span] => {
                let all = self.logged(i, &[span], true)?;
                let n = all.stdout.iter().filter(|b| **b == b'\n').count();
                said(format!("{n}\n"))
            }
            ["rev-list", rest @ ..] => self.logged(i, rest, true)?,
            ["merge-base", a, b] if !a.starts_with('-') => {
                let of = self.bases(&self.commit(i, a)?, &self.commit(i, b)?);
                // of two it prints the first, which hangs on their times: no comparison with git asks that
                of.first()
                    .map_or_else(|| ended(1, "", ""), |c| said(format!("{c}\n")))
            }
            ["merge-base", "--is-ancestor", old, new] => {
                let (Some(old), Some(new)) = (self.commit(i, old), self.commit(i, new)) else {
                    return Some(ended(128, "", "fatal: Not a valid commit name"));
                };
                let under = self.history(Some(new)).contains(&old);
                ended(i32::from(!under), "", "")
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
            ["log", rest @ ..] => self.logged(i, rest, false)?,
            _ => return self.held_in(i, args, input),
        })
    }

    // What a commit, the index or a tree's files hold; none where the question is another.
    fn held_in(&self, i: usize, args: &[&str], input: &str) -> Option<Output> {
        Some(match args {
            ["diff-tree", "--no-commit-id", "--name-only", "-r", rev] => {
                let c = &self.commits[&self.commit(i, rev)?];
                // a merge names nothing, and neither does a first commit
                let one = if c.parents.len() == 1 {
                    self.changed(&self.before(c), &c.files, &[])
                } else {
                    Vec::new()
                };
                said(one.iter().fold(String::new(), |all, (_, n)| all + n + "\n"))
            }
            ["diff-tree", "--name-only", "-r", from, to] => {
                let all = self.changed(&self.files_of(i, from)?, &self.files_of(i, to)?, &[]);
                said(all.iter().fold(String::new(), |all, (_, n)| all + n + "\n"))
            }
            ["diff-tree", "--no-commit-id", "--name-only", "--diff-filter=A", "-r", rev, "--", paths @ ..] =>
            {
                let c = &self.commits[&self.commit(i, rev)?];
                let one = if c.parents.len() == 1 {
                    self.changed(&self.before(c), &c.files, paths)
                } else {
                    Vec::new()
                };
                let made = one.iter().filter(|(letter, _)| *letter == 'A');
                said(made.fold(String::new(), |all, (_, n)| all + n + "\n"))
            }
            ["cat-file", "-e", at] => {
                ended(if self.object(i, at).is_some() { 0 } else { 128 }, "", "")
            }
            ["cat-file", "blob", id] => {
                let mut all = self.commits.values().flat_map(|c| c.files.values());
                let text = all.find(|t| id_of(t) == *id)?;
                said(text.clone())
            }
            ["cat-file", "-t", at] => {
                let (rev, path) = at.split_once(':')?;
                let dir = format!("{path}/");
                let held = self.files_of(i, rev).unwrap_or_default();
                if held.contains_key(path) {
                    said("blob\n")
                } else if held.keys().any(|n| n.starts_with(&dir)) {
                    said("tree\n")
                } else {
                    ended(128, "", &format!("fatal: Not a valid object name {at}"))
                }
            }
            ["ls-files", "-o", "-z", "--", paths @ ..] => {
                let tree = &self.trees[i];
                let mut work = disk(&tree.top);
                work.retain(|n, _| !tree.index.contains_key(n) && !tree.unmerged.contains_key(n));
                let asked = work.keys().filter(|n| asked_for(n, paths));
                said(asked.fold(String::new(), |all, n| all + n + "\0"))
            }
            ["ls-files", "--", paths @ ..] => {
                let tree = &self.trees[i];
                // an unmerged path is named once a side
                let sides = tree
                    .unmerged
                    .iter()
                    .flat_map(|(n, c)| c.stages().map(move |_| n));
                let mut named: Vec<&String> = tree.index.keys().chain(sides).collect();
                named.retain(|n| asked_for(n, paths));
                named.sort();
                said(named.iter().fold(String::new(), |all, n| all + n + "\n"))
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
            // a commit's words, or its change against its first parent
            ["show", "-s", format, rev] => {
                match self.commit(i, rev).filter(|c| self.commits.contains_key(c)) {
                    Some(c) => said(self.shown(&c, format.strip_prefix("--format=")?) + "\n"),
                    None => ended(128, "", &format!("fatal: bad object {rev}")),
                }
            }
            ["show", "--format=", "--first-parent", "-p", rev] => {
                let c = &self.commits[&self.commit(i, rev)?];
                let from = self.before(c);
                let all = self.changed(&from, &c.files, &[]);
                let of =
                    |(_, n): &(char, String)| changed_lines(n, [from.get(n), c.files.get(n)], 3);
                said(all.iter().map(of).collect::<String>())
            }
            ["check-attr", "merge", "--", path] => said(format!("{path}: merge: unspecified\n")),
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
            ["diff", rest @ ..] => self.differs(i, rest)?,
            ["blame", "--line-porcelain", "--", path] => self.blamed(i, path),
            ["grep", how @ ("-I" | "-l"), "-F", words, rev, "--", paths @ ..] => {
                let how = if *how == "-l" {
                    Shown::Names
                } else {
                    Shown::Lines
                };
                self.holding(i, how, (words, rev), paths)
            }
            ["grep", "-I", "-z", "--no-color", "--no-line-number", "-F", "-e", words, rev] => {
                self.holding(i, Shown::Cut, (words, rev), &[])
            }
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
                .replace("%(authordate:unix)", &c.authored.to_string())
                .replace("%(subject)", c.message.lines().next().unwrap_or_default());
            out.push('\n');
        }
        out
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
            let parent = self.commits[&c].parents.first();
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
        let whole = flags.contains(&"-r");
        // `-d`: the directories named themselves, none under them
        if flags.contains(&"-d") {
            let files = &self.commits[&c].files;
            return said(dirs.iter().fold(String::new(), |all, d| {
                let held = files
                    .iter()
                    .filter(|(p, _)| p.starts_with(&format!("{d}/")));
                let held: String = held
                    .map(|(p, t)| format!("{}\0{t}\0", &p[d.len()..]))
                    .collect();
                if held.is_empty() {
                    return all;
                }
                format!("{all}040000 tree {}\t{d}\n", id_of(&held))
            }));
        }
        // a directory's entry with all it holds, so its name moves with any file in it
        let mut entries: BTreeMap<String, (bool, String)> = BTreeMap::new();
        for (path, text) in &self.commits[&c].files {
            // no directory named is the whole tree
            if !dirs.is_empty() && !dirs.iter().any(|d| path.starts_with(d)) {
                continue;
            }
            let mut ends = path.match_indices('/').map(|(at, _)| at);
            let cut = ends.find(|at| !whole && !dirs.iter().any(|d| d.starts_with(&path[..=*at])));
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

    // The lines of `paths` at `rev` that hold `words`, as `how` prints them.
    fn holding(&self, i: usize, how: Shown, of: (&str, &str), paths: &[&str]) -> Output {
        let (words, rev) = of;
        let Some(c) = self.commit(i, rev) else {
            return ended(
                128,
                "",
                &format!("fatal: unable to resolve revision: {rev}"),
            );
        };
        let mut out = String::new();
        for (path, text) in &self.commits[&c].files {
            if !asked_for(path, paths) {
                continue;
            }
            let mut lines = text.lines().filter(|l| l.contains(words));
            match how {
                Shown::Names if lines.next().is_some() => out += &format!("{rev}:{path}\n"),
                Shown::Names => {}
                Shown::Lines => lines.for_each(|l| out += &format!("{rev}:{path}:{l}\n")),
                Shown::Cut => lines.for_each(|l| out += &format!("{rev}:{path}\0{l}\n")),
            }
        }
        ended(i32::from(out.is_empty()), out, "")
    }

    // `status --porcelain`, every untracked file named (`-uall`'s form, whose answer differs from the plain one's only where a whole
    // directory is untracked, so the plain one is answered where none is).
    pub(super) fn status(&self, i: usize, how: &[&str]) -> String {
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
                let both = match (&clash.base, &clash.ours, &clash.theirs) {
                    (None, ..) => "AA",
                    (_, None, _) => "DU",
                    (.., None) => "UD",
                    _ => "UU",
                };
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
        if how.contains(&"--untracked-files=no") {
            return out;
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
