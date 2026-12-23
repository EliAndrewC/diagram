// The questions a repository in memory answers: `rev-parse`, `diff`, `status`, `show`, `cat-file`, `ls-tree`, `merge-base`,
// `ls-files`, `hash-object`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::state::{changes, under, Change, Commit, Repo, Tree, Words};
use super::{fails, said};
use crate::tool::Said;

// A text's id as git's object store names it.
fn blob_id(text: &str) -> String {
    crate::sha1::hex(format!("blob {}\0{text}", text.len()).as_bytes())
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
fn listed(w: &Words, each: &[String]) -> Said {
    if w.has("-z") {
        return said(each.iter().map(|e| format!("{e}\0")).collect::<String>());
    }
    said(each.join("\n"))
}

// The hunks of a `-U0` diff of two texts: each run of lines that left and came, by the longest lines in common.
fn hunks(a: &str, b: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let mut common = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut out, mut i, mut j) = (String::new(), 0, 0);
    while i < a.len() || j < b.len() {
        let (from, to) = (i, j);
        while (i < a.len() || j < b.len()) && !(i < a.len() && j < b.len() && a[i] == b[j]) {
            if j == b.len() || (i < a.len() && common[i + 1][j] >= common[i][j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        if (from, to) == (i, j) {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let _ = writeln!(out, "@@ -{} +{} @@", side(from, i - from), side(to, j - to));
        a[from..i].iter().for_each(|l| {
            let _ = writeln!(out, "-{l}");
        });
        b[to..j].iter().for_each(|l| {
            let _ = writeln!(out, "+{l}");
        });
    }
    out
}

// One file's part of a patch.
fn patch(c: &Change, a: &Tree, b: &Tree) -> String {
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
        hunks(&text(was), &text(now))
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
                "--path-format=absolute" | "-q" | "--verify" => continue,
                "--show-toplevel" => shown(&self.top),
                // `.git` where it is asked from the top, as git says it
                "--git-dir" if from.is_empty() && self.own == self.common => ".git".to_owned(),
                "--git-dir" | "--absolute-git-dir" => shown(&self.own),
                "--git-common-dir" => shown(&self.common),
                "--git-path" => shown(&self.own.join(args.next().unwrap())),
                rev if rev.contains(':') => match self.blob(rev) {
                    Some(text) => blob_id(&text),
                    None => return fails(1),
                },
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
        let tree = |rev: &str| self.commit_of(rev).map(|c| c.tree.clone());
        Some(match w.free[..] {
            [] if w.has("--cached") => (self.head_tree(), self.index.clone()),
            [] => (self.index.clone(), self.tracked()),
            [rev] => (tree(rev)?, self.tracked()),
            [a, b, ..] => (tree(a)?, tree(b)?),
        })
    }

    pub fn diff(&self, from: &str, w: &Words) -> Said {
        let sides = self.sides(w).zip(self.specs(from, &w.paths));
        let Some(((mut a, mut b), specs)) = sides else {
            return fails(128);
        };
        a.retain(|p, _| specs.is_empty() || under(&specs, p));
        b.retain(|p, _| specs.is_empty() || under(&specs, p));
        let mut found = changes(&a, &b);
        if w.has("--diff-filter=D") {
            found.retain(|c| c.how == 'D');
        }
        let each: Vec<String> = found
            .iter()
            .map(|c| match c.how {
                _ if w.has("--name-only") => c.path.clone(),
                'R' if w.has("--name-status") => format!("R100\t{}\t{}", c.old, c.path),
                how if w.has("--name-status") => format!("{how}\t{}", c.path),
                _ => patch(c, &a, &b),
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
        let mut each: Vec<String> = if w.has("--others") {
            self.untracked(&self.work(), &[], true)
                .into_iter()
                .collect()
        } else {
            self.index.keys().cloned().collect()
        };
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
        let new = work.keys().filter(|p| !self.index.contains_key(*p));
        new.map(|p| {
            let dirs = p.match_indices('/').map(|(i, _)| &p[..=i]);
            let whole = |d: &&str| specs.is_empty() || under(specs, d.trim_end_matches('/'));
            let held = |d: &&str| self.index.keys().any(|k| k.starts_with(*d));
            let mut bare = dirs.filter(|d| whole(d) && !held(d));
            bare.next().filter(|_| !each).unwrap_or(p).to_owned()
        })
        .collect()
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
            changes(&head, &index)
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
            let whole = w.has("--untracked-files=all");
            let new = self.untracked(&work, &specs, whole);
            each.extend(new.iter().map(|path| format!("?? {path}")));
        }
        listed(w, &each)
    }

    pub fn show(&self, spec: &str) -> Said {
        self.blob(spec).map_or_else(|| fails(128), said)
    }

    pub fn cat_file(&self, w: &Words) -> Said {
        fails(if self.blob(w.free[0]).is_some() {
            0
        } else {
            128
        })
    }

    pub fn ls_tree(&self, w: &Words) -> Said {
        let Some(c) = self.commit_of(w.free[0]) else {
            return fails(128);
        };
        let asked: Vec<&str> = w.free[1..].iter().chain(&w.paths).copied().collect();
        let dirs: Vec<String> = asked
            .iter()
            .map(|s| format!("{}/", s.trim_end_matches('/')))
            .collect();
        let specs: Vec<String> = dirs
            .iter()
            .map(|d| d.trim_end_matches('/').to_owned())
            .collect();
        let mut out = BTreeMap::new();
        for (path, text) in c.tree.iter().filter(|(p, _)| under(&specs, p)) {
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
    fn history<'a>(&'a self, c: &'a Commit) -> Vec<&'a Commit> {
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
        let of_b = self.history(b);
        let within = |c: &&Commit| of_b.iter().any(|o| o.id == c.id);
        if w.has("--is-ancestor") {
            return fails(i32::from(!within(&a)));
        }
        let shared = self.history(a).into_iter().find(within);
        shared.map_or_else(|| fails(1), |c| said(&c.id))
    }

    pub fn hash_object(&self, from: &str, path: &str) -> Said {
        let text = self
            .spec(from, path)
            .and_then(|p| std::fs::read_to_string(self.top.join(p)).ok());
        text.map_or_else(|| fails(128), |t| said(blob_id(&t)))
    }
}
