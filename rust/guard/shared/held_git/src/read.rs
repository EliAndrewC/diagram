// The questions a repository in memory answers: `rev-parse`, `diff`, `status`, `show`, `cat-file`, `ls-tree`, `merge-base`,
// `ls-files`, `hash-object`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::runs::{runs, Run};
use super::state::{changes, under, Change, Commit, Repo, Tree, Words};
use super::{fails, said};
use crate::Said;

// The id git gives the tree that holds nothing, which every repository can compare with.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

// A text's id as git's object store names it.
pub(super) fn blob_id(text: &str) -> String {
    crate::sha1::hex(format!("blob {}\0{text}", text.len()).as_bytes())
}

// An id for a directory's files: alike for two that hold the same, though not the one git gives it.
pub(super) fn tree_id(files: &Tree) -> String {
    crate::sha1::hex(format!("tree {files:?}").as_bytes())
}

// One side of a hunk's place: the line it starts at and its count, the count left out where it is one.
fn side(at: usize, count: usize) -> String {
    match count {
        0 => format!("{at},0"),
        1 => format!("{}", at + 1),
        _ => format!("{},{count}", at + 1),
    }
}

// Names as a command prints them: a line each, or with `-z` each ended by a NUL.
pub(super) fn listed(w: &Words, each: &[String]) -> Said {
    if w.has("-z") || w.has("-coz") {
        return said(each.iter().map(|e| format!("{e}\0")).collect::<String>());
    }
    said(each.join("\n"))
}

// The hunks of a diff of two texts, with `around` lines that stand on each side of a change; changes whose lines meet are one hunk.
fn hunks(a: &str, b: &str, around: usize) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let mut near: Vec<Vec<Run>> = Vec::new();
    for run in runs(&a, &b) {
        match near.last_mut() {
            Some(hunk) if run.0.start - hunk.last().unwrap().0.end <= 2 * around => hunk.push(run),
            _ => near.push(vec![run]),
        }
    }
    let mut out = String::new();
    for hunk in near {
        let (first, last) = (&hunk[0], hunk.last().unwrap());
        let above = around.min(first.0.start);
        let below = around.min(a.len() - last.0.end);
        let (from, to) = (first.0.start - above, last.0.end + below);
        let (start, end) = (first.1.start - above, last.1.end + below);
        let (was, now) = (side(from, to - from), side(start, end - start));
        let _ = writeln!(out, "@@ -{was} +{now} @@");
        let mut at = from;
        for (left, came) in hunk {
            let stands = a[at..left.start].iter().map(|l| (' ', l));
            let gone = a[left.clone()].iter().map(|l| ('-', l));
            let new = b[came].iter().map(|l| ('+', l));
            for (mark, line) in stands.chain(gone).chain(new) {
                let _ = writeln!(out, "{mark}{line}");
            }
            at = left.end;
        }
        for line in &a[at..to] {
            let _ = writeln!(out, " {line}");
        }
    }
    out
}

// A change's row in `--numstat`. A rename's, which git words in a form of its own, is not known here.
fn counted(c: &Change, a: &Tree, b: &Tree) -> String {
    assert!(c.how != 'R', "the test's git in memory counts no rename");
    let text = |t: Option<&String>| t.cloned().unwrap_or_default();
    let (was, now) = (text(a.get(&c.old)), text(b.get(&c.path)));
    let (was, now): (Vec<&str>, Vec<&str>) = (was.lines().collect(), now.lines().collect());
    let runs = runs(&was, &now);
    let left: usize = runs.iter().map(|(left, _)| left.len()).sum();
    let came: usize = runs.iter().map(|(_, came)| came.len()).sum();
    format!("{came}\t{left}\t{}", c.path)
}

// One file's part of a patch.
fn patch(c: &Change, a: &Tree, b: &Tree, around: usize) -> String {
    let named = |side: &str, path: &str, there: bool| {
        if there {
            format!("{side}/{path}")
        } else {
            "/dev/null".to_owned()
        }
    };
    let head = format!("diff --git a/{} b/{}\n", c.old, c.path);
    if c.how == 'R' {
        return head;
    }
    let (was, now) = (a.get(&c.old), b.get(&c.path));
    let text = |t: Option<&String>| t.cloned().unwrap_or_default();
    format!(
        "{head}--- {}\n+++ {}\n{}",
        named("a", &c.old, was.is_some()),
        named("b", &c.path, now.is_some()),
        hunks(&text(was), &text(now), around)
    )
}

// The entry `ls-tree <dirs>` shows for the file `path` under one of them, each of `dirs` ending in `/`: git goes down into every
// directory that is one of them or leads to one, and names what it meets there.
fn shown<'a>(dirs: &[String], path: &'a str) -> &'a str {
    let mut ends = path.match_indices('/').map(|(at, _)| at);
    let cut = ends.find(|at| !dirs.iter().any(|d| d.starts_with(&path[..=*at])));
    cut.map_or(path, |at| &path[..at])
}

impl Repo {
    pub fn rev_parse(&self, from: &str, args: &[&str]) -> Said {
        let shown = |p: &Path| p.to_string_lossy().into_owned();
        let (mut out, mut args) = (Vec::new(), args.iter());
        while let Some(a) = args.next() {
            out.push(match *a {
                "--path-format=absolute" | "--quiet" | "-q" | "--verify" => continue,
                "--show-toplevel" => shown(&self.top),
                // `.git` where it is asked from the top, as git says it
                "--git-dir" if from.is_empty() && self.own == self.common => ".git".to_owned(),
                "--git-dir" | "--absolute-git-dir" => shown(&self.own),
                "--git-common-dir" => shown(&self.common),
                "--git-path" => shown(&self.own.join(args.next().unwrap())),
                "--short" => {
                    let c = args.next().and_then(|rev| self.commit_of(rev));
                    let Some(c) = c else { return fails(128) };
                    c.id[..7].to_owned()
                }
                rev if rev.contains(':') => match self.blob(rev) {
                    Some(text) => blob_id(&text),
                    None => return fails(1),
                },
                rev if rev.ends_with("^{tree}") => {
                    match self.commit_of(rev.trim_end_matches("^{tree}")) {
                        Some(c) => tree_id(&c.tree),
                        None => return fails(1),
                    }
                }
                rev => match self.commit_of(rev) {
                    Some(c) => c.id.clone(),
                    None => return fails(1),
                },
            });
        }
        said(out.join("\n"))
    }

    // The two trees a `diff` compares: HEAD and the index, the index and the disk, a revision and the disk, or two revisions.
    fn sides(&self, w: &Words) -> Option<(Tree, Tree)> {
        let tree = |rev: &str| match rev {
            EMPTY_TREE => Some(Tree::new()),
            _ => self.commit_of(rev).map(|c| c.tree.clone()),
        };
        Some(match w.free[..] {
            [] if w.has("--cached") => (self.head_tree(), self.index.clone()),
            [rev] if w.has("--cached") => (tree(rev)?, self.index.clone()),
            [] => (self.index.clone(), self.tracked()),
            [range] if range.contains("...") => {
                let (a, b) = range.split_once("...")?;
                let (a, b) = (self.commit_of(a)?, self.commit_of(b)?);
                (self.shared(a, b)?.tree.clone(), b.tree.clone())
            }
            [rev] => (tree(rev)?, self.tracked()),
            [a, b, ..] => (tree(a)?, tree(b)?),
        })
    }

    pub fn diff(&self, from: &str, w: &Words) -> Said {
        if w.has("--diff-filter=U") {
            return listed(w, &self.stages.keys().cloned().collect::<Vec<_>>());
        }
        // the index against a commit names an unmerged path `U`, and no text of it is known here
        let named = w.has("--name-only") || w.has("--name-status");
        // against a commit alone, an unmerged path is asked of its file on disk, as any other is
        let revs = !w.free.is_empty() && !w.has("--cached");
        if !revs && !(w.has("--cached") && named) {
            self.settled("diff");
        }
        let sides = self.sides(w).zip(self.specs(from, &w.paths));
        let Some(((mut a, mut b), specs)) = sides else {
            return fails(128);
        };
        a.retain(|p, _| specs.is_empty() || under(&specs, p));
        b.retain(|p, _| specs.is_empty() || under(&specs, p));
        let unmerged: Vec<String> = self.stages.keys().filter(|_| !revs).cloned().collect();
        a.retain(|p, _| !unmerged.contains(p));
        let mut found = changes(&a, &b, !w.has("--no-renames"));
        found.extend(
            unmerged
                .iter()
                .filter(|p| specs.is_empty() || under(&specs, p))
                .map(|p| Change {
                    how: 'U',
                    old: p.clone(),
                    path: p.clone(),
                }),
        );
        found.sort_by(|x, y| x.path.cmp(&y.path));
        for (flag, how) in [
            ("--diff-filter=A", 'A'),
            ("--diff-filter=D", 'D'),
            ("--diff-filter=R", 'R'),
        ] {
            if w.has(flag) {
                found.retain(|c| c.how == how);
            }
        }
        // the files where a line that came or went holds the text
        if let Some(asked) = w.flags.iter().find_map(|f| f.strip_prefix("-G")) {
            let turned = |l: &str| l.starts_with(['+', '-']) && l[1..].contains(asked);
            found.retain(|c| {
                let (was, now) = (a.get(&c.old), b.get(&c.path));
                let text = |t: Option<&String>| t.cloned().unwrap_or_default();
                hunks(&text(was), &text(now), 0).lines().any(turned)
            });
        }
        if w.has("--quiet") {
            return fails(i32::from(!found.is_empty()));
        }
        let gap = if w.has("-z") { '\0' } else { '\t' };
        let each: Vec<String> = found
            .iter()
            .map(|c| match c.how {
                _ if w.has("--name-only") => c.path.clone(),
                _ if w.has("--numstat") => counted(c, &a, &b),
                'R' if w.has("--name-status") => format!("R100{gap}{}{gap}{}", c.old, c.path),
                how if w.has("--name-status") => format!("{how}{gap}{}", c.path),
                _ => patch(c, &a, &b, usize::from(w.has("-U1"))),
            })
            .collect();
        listed(w, &each)
    }

    // `ls-files`, each tracked file - with `-s`, its blob too - or `ls-files --others`, each untracked one git does not ignore; those
    // under the paths named, or the directory asked from, each as it is named there.
    pub fn ls_files(&self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let Some(mut specs) = self.specs(from, &words) else {
            return fails(128);
        };
        if specs.is_empty() {
            specs.push(from.to_owned());
        }
        if w.has("-u") {
            let mut each = Vec::new();
            for (path, stages) in self.stages.iter().filter(|(p, _)| under(&specs, p)) {
                let held = stages.iter().zip(1..);
                each.extend(held.filter_map(|(text, n)| {
                    Some(format!("100644 {} {n}\t{path}", blob_id(text.as_ref()?)))
                }));
            }
            return listed(w, &each);
        }
        if w.has("-s") {
            self.settled("ls-files -s");
        }
        // `-co` lists the untracked files, then the tracked
        let both = w.has("-co") || w.has("-coz");
        let mut each: Vec<String> = Vec::new();
        if both || w.has("--others") {
            each.extend(self.untracked(&self.work(), &[], true));
        } else if w.has("-o") {
            // those git ignores too
            each.extend(self.untracked(&self.disk(), &[], true));
        }
        if !w.has("--others") && !w.has("-o") {
            // an unmerged path is named once for each stage it has
            let stages = self.stages.iter();
            let unmerged = stages.flat_map(|(p, s)| s.iter().flatten().map(move |_| p));
            let mut held: Vec<&String> = self.index.keys().chain(unmerged).collect();
            held.sort();
            each.extend(held.into_iter().cloned());
        }
        each.retain(|p| under(&specs, p));
        let named = |p: &String| {
            let below = p.strip_prefix(from).unwrap();
            let name = below.trim_start_matches('/');
            if w.has("-s") {
                format!("100644 {} 0\t{name}", blob_id(&self.index[p]))
            } else {
                name.to_owned()
            }
        };
        listed(w, &each.iter().map(named).collect::<Vec<_>>())
    }

    // The untracked files, a directory that holds no tracked file named once for all of its own, unless each is asked for or the
    // paths asked lie inside it.
    fn untracked(&self, work: &Tree, specs: &[String], each: bool) -> BTreeSet<String> {
        let new = work.keys().filter(|p| !self.holds(p));
        new.map(|p| {
            let dirs = p.match_indices('/').map(|(i, _)| &p[..=i]);
            let whole = |d: &&str| specs.is_empty() || under(specs, d.trim_end_matches('/'));
            let held = |d: &&str| self.index.keys().any(|k| k.starts_with(*d));
            let mut bare = dirs.filter(|d| whole(d) && !held(d));
            bare.next().filter(|_| !each).unwrap_or(p).to_owned()
        })
        .collect()
    }

    // Stops the test where a path is unmerged, which `what` would word in a way not known here.
    fn settled(&self, what: &str) {
        let left: Vec<&String> = self.stages.keys().collect();
        assert!(left.is_empty(), "{what}: unmerged {left:?}");
    }

    pub fn status(&self, from: &str, w: &Words) -> Said {
        let Some(specs) = self.specs(from, &w.paths) else {
            return fails(128);
        };
        let taken = |p: &str| specs.is_empty() || under(&specs, p);
        let mut work = self.work();
        work.retain(|p, _| taken(p));
        let (mut head, mut index) = (self.head_tree(), self.index.clone());
        head.retain(|p, _| taken(p));
        index.retain(|p, _| taken(p));
        let mut rows: std::collections::BTreeMap<String, (char, char, String)> =
            changes(&head, &index, true)
                .into_iter()
                .flat_map(|c| match c.how {
                    'R' if w.has("--no-renames") => vec![
                        (c.old.clone(), ('D', ' ', c.old)),
                        (c.path.clone(), ('A', ' ', c.path)),
                    ],
                    how => vec![(c.path, (how, ' ', c.old))],
                })
                .collect();
        for (p, text) in &index {
            let disk = match work.get(p) {
                Some(now) if now == text => continue,
                Some(_) => 'M',
                None => 'D',
            };
            rows.entry(p.clone()).or_insert((' ', ' ', p.clone())).1 = disk;
        }
        for (path, stages) in self.stages.iter().filter(|(p, _)| taken(p)) {
            let (ours, theirs) = match stages.each_ref().map(Option::is_some) {
                [true, true, true] => ('U', 'U'),
                [false, true, true] => ('A', 'A'),
                [true, false, true] => ('D', 'U'),
                [true, true, false] => ('U', 'D'),
                [_, true, _] => ('A', 'U'),
                [_, _, true] => ('U', 'A'),
                _ => ('D', 'D'),
            };
            rows.insert(path.clone(), (ours, theirs, path.clone()));
        }
        let mut each = Vec::new();
        for (path, (staged, disk, old)) in rows {
            // with -z the name it had follows as a word of its own
            each.push(match staged {
                'R' if w.has("-z") => format!("R{disk} {path}\0{old}"),
                'R' => format!("R{disk} {old} -> {path}"),
                _ => format!("{staged}{disk} {path}"),
            });
        }
        if !w.has("--untracked-files=no") {
            let whole = w.has("--untracked-files=all") || w.has("-uall");
            let new = self.untracked(&work, &specs, whole);
            each.extend(new.iter().map(|path| format!("?? {path}")));
        }
        listed(w, &each)
    }

    pub fn show(&self, spec: &str) -> Said {
        self.blob(spec).map_or_else(|| fails(128), said)
    }

    // `cat-file --batch`'s answer to `asks`, a `<rev>:<path>` a line. Of a directory only that it is one is told, not its listing.
    pub fn batch(&self, asks: &str) -> String {
        let mut out = String::new();
        for ask in asks.lines() {
            let (rev, path) = ask.split_once(':').unwrap();
            let below = format!("{path}/");
            let dir = |c: &Commit| c.tree.keys().any(|p| p.starts_with(&below));
            let _ = match self.blob(ask) {
                Some(text) => writeln!(out, "{} blob {}\n{text}", blob_id(&text), text.len()),
                None if self.commit_of(rev).is_some_and(dir) => {
                    writeln!(out, "{} tree 0\n", blob_id(""))
                }
                None => writeln!(out, "{ask} missing"),
            };
        }
        out
    }

    // `log --no-walk` in a hand-in's reader's words: each commit named, HEAD where none is, with its message; one not there passed over.
    pub fn messages(&self, w: &Words) -> Said {
        let named = if w.free.is_empty() {
            &["HEAD"][..]
        } else {
            &w.free
        };
        let held: Vec<&Commit> = named.iter().filter_map(|r| self.commit_of(r)).collect();
        if held.is_empty() && w.free.is_empty() {
            return fails(128);
        }
        let each = held
            .iter()
            .map(|c| format!("{}\0{}\n\x1e\n", c.id, c.message));
        said(each.collect::<String>())
    }

    // `cat-file --batch-check=%(objectname) %(objecttype)`'s answer to `asks`, each a commit by a name of its own.
    pub fn batch_check(&self, asks: &str) -> String {
        let told = |ask: &str| {
            let c = self.commit_of(ask);
            c.map_or_else(
                || format!("{ask} missing\n"),
                |c| format!("{} commit\n", c.id),
            )
        };
        asks.lines().map(told).collect()
    }

    // `cat-file -e` of anything at a revision, or `-t` or `-s` of a file at one.
    pub fn cat_file(&self, w: &Words) -> Said {
        let named = w.free[0];
        if w.has("-t") || w.has("-s") {
            return match self.blob(named) {
                None => fails(128),
                Some(_) if w.has("-t") => said("blob"),
                Some(text) => said(text.len().to_string()),
            };
        }
        let dir = named.split_once(':').is_some_and(|(rev, dir)| {
            let below = format!("{dir}/");
            let c = self.commit_of(rev);
            c.is_some_and(|c| c.tree.keys().any(|p| p.starts_with(&below)))
        });
        let there = dir || self.blob(named).is_some() || self.commit_of(named).is_some();
        fails(if there { 0 } else { 128 })
    }

    // `ls-tree` of a revision, or of a directory at one (`<rev>:<dir>`), whose files are named from there.
    pub fn ls_tree(&self, w: &Words) -> Said {
        let (rev, dir) = w.free[0].split_once(':').unwrap_or((w.free[0], ""));
        let Some(c) = self.commit_of(rev) else {
            return fails(128);
        };
        let mut tree = c.tree.clone();
        if !dir.is_empty() {
            let below = format!("{dir}/");
            let named = tree.into_iter();
            tree = named
                .filter_map(|(p, text)| Some((p.strip_prefix(&below)?.to_owned(), text)))
                .collect();
            if tree.is_empty() {
                return fails(128);
            }
        }
        let asked: Vec<&str> = w.free[1..].iter().chain(&w.paths).copied().collect();
        let dirs: Vec<String> = asked
            .iter()
            .map(|s| format!("{}/", s.trim_end_matches('/')))
            .collect();
        let specs: Vec<String> = dirs
            .iter()
            .map(|d| d.trim_end_matches('/').to_owned())
            .collect();
        if w.has("-d") {
            let rows = specs.iter().filter_map(|dir| {
                let mut below = tree.clone();
                below.retain(|p, _| p.starts_with(&format!("{dir}/")));
                let id = tree_id(&below);
                (!below.is_empty()).then(|| format!("040000 tree {id}\t{dir}"))
            });
            return listed(w, &rows.collect::<Vec<_>>());
        }
        let mut out = BTreeMap::new();
        let taken = |p: &str| specs.is_empty() || under(&specs, p);
        for (path, text) in tree.iter().filter(|(p, _)| taken(p)) {
            // without -r, `specs/` lists what stands in the directory, not what stands below it
            let cut = Some(shown(&dirs, path)).filter(|_| !w.has("-r"));
            let name = cut.unwrap_or(path);
            let kind = if name == path {
                "100644 blob"
            } else {
                "040000 tree"
            };
            out.insert(name, format!("{kind} {}\t", blob_id(text)));
        }
        let end = if w.has("-z") { '\0' } else { '\n' };
        let mut all = String::new();
        for (name, what) in out {
            let what = Some(what).filter(|_| !w.has("--name-only"));
            all += &format!("{}{name}{end}", what.unwrap_or_default());
        }
        said(all)
    }

    // `c` and every commit it descends from, the nearest first.
    pub fn history<'a>(&'a self, c: &'a Commit) -> Vec<&'a Commit> {
        let mut out = vec![c];
        let mut at = 0;
        while at < out.len() {
            out.extend(out[at].parents.iter().filter_map(|p| self.commit_of(p)));
            at += 1;
        }
        out
    }

    pub fn merge_base(&self, w: &Words) -> Said {
        let Some((a, b)) = self.commit_of(w.free[0]).zip(self.commit_of(w.free[1])) else {
            return fails(128);
        };
        if w.has("--is-ancestor") {
            return fails(i32::from(!self.within(a, b)));
        }
        if w.has("--all") {
            let ids: BTreeSet<&str> = self.bases(a, b).iter().map(|c| c.id.as_str()).collect();
            return match ids.is_empty() {
                true => fails(1),
                false => said(ids.into_iter().collect::<Vec<_>>().join("\n")),
            };
        }
        self.shared(a, b).map_or_else(|| fails(1), |c| said(&c.id))
    }

    // Whether `b` is `a` or descends from it.
    pub fn within(&self, a: &Commit, b: &Commit) -> bool {
        self.history(b).iter().any(|c| c.id == a.id)
    }

    // Each commit both descend from that no other of them descends from, in the order they were made.
    pub fn bases<'a>(&'a self, a: &'a Commit, b: &Commit) -> Vec<&'a Commit> {
        let held = |of: &Commit| -> BTreeSet<String> {
            let all = self.history(of).into_iter();
            all.map(|c| c.id.clone()).collect()
        };
        let (mine, other) = (held(a), held(b));
        let both = |c: &&&Commit| mine.contains(&c.id) && other.contains(&c.id);
        let every: Vec<&Commit> = self.commits.iter().map(std::rc::Rc::as_ref).collect();
        let both: Vec<&Commit> = every.iter().filter(both).copied().collect();
        let nearest = |c: &&Commit| !both.iter().any(|o| o.id != c.id && self.within(c, o));
        both.iter().copied().filter(nearest).collect()
    }

    // The nearest commit both descend from.
    pub fn shared<'a>(&'a self, a: &'a Commit, b: &Commit) -> Option<&'a Commit> {
        self.history(a).into_iter().find(|c| self.within(c, b))
    }

    // `hash-object --stdin-paths`: each path's id, a line; git stops at the first that is not there.
    pub fn hash_each(&self, from: &str, paths: &str) -> Said {
        let ids: Vec<Said> = paths.lines().map(|p| self.hash_object(from, p)).collect();
        if ids.iter().any(|s| !s.ok()) {
            return fails(128);
        }
        let ids: Vec<String> = ids.into_iter().map(|s| s.out + "\n").collect();
        said(ids.concat())
    }

    pub fn hash_object(&self, from: &str, path: &str) -> Said {
        let text = self
            .spec(from, path)
            .and_then(|p| std::fs::read_to_string(self.top.join(p)).ok());
        text.map_or_else(|| fails(128), |t| said(blob_id(&t)))
    }
}
