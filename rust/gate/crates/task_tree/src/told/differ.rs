// What the described repository says differs: between two commits, a commit and the index, or a commit and a tree's files.

use std::collections::BTreeSet;
use std::process::Output;

use super::walk::asked_for;
use super::{disk, ended, said, Files, Repo};

impl Repo {
    // The paths among `paths` that `from` and `to` hold differently, each with its letter.
    pub(super) fn changed(&self, from: &Files, to: &Files, paths: &[&str]) -> Vec<(char, String)> {
        let names: BTreeSet<&String> = from.keys().chain(to.keys()).collect();
        let letter = |n: &String| match (from.get(n), to.get(n)) {
            (None, _) => 'A',
            (_, None) => 'D',
            _ => 'M',
        };
        let differs = |n: &&String| from.get(*n) != to.get(*n) && asked_for(n, paths);
        let of = names.into_iter().filter(differs);
        of.map(|n| (letter(n), n.clone())).collect()
    }

    // `diff [--cached] [<rev> [<rev>]] [-- <paths>]` as names, letters, an exit or changed lines; none where a word of it is not described.
    pub(super) fn differs(&self, i: usize, args: &[&str]) -> Option<Output> {
        let (args, paths) = args
            .iter()
            .position(|a| *a == "--")
            .map_or((args, &[][..]), |at| (&args[..at], &args[at + 1..]));
        let (flags, revs): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
        let known = [
            "--cached",
            "--name-only",
            "--name-status",
            "--quiet",
            "--no-renames",
            "--find-renames",
            "--no-color",
            "--no-ext-diff",
            "-U0",
            "-U1",
            "--diff-filter=A",
            "--diff-filter=AM",
        ];
        if !flags.iter().all(|f| known.contains(f)) {
            return None;
        }
        let has = |f: &str| flags.contains(&f);
        // with none of these it is the changed lines that are asked for
        let names = ["--name-only", "--name-status", "--quiet"];
        let lines = !names.iter().any(|f| has(f));
        let mut sides = Vec::new();
        for rev in &revs {
            let Some(files) = self.files_of(i, rev) else {
                return Some(ended(128, "", &format!("fatal: bad revision '{rev}'")));
            };
            sides.push(files);
        }
        let tree = &self.trees[i];
        let index = || tree.index.clone();
        let (from, to) = match (&sides[..], has("--cached")) {
            ([from, to], false) => (from.clone(), to.clone()),
            ([from], true) => (from.clone(), index()),
            ([], true) => (self.files(i), index()),
            ([from], false) => {
                let mut work = disk(&tree.top);
                work.retain(|n, _| tree.index.contains_key(n) || tree.unmerged.contains_key(n));
                (from.clone(), work)
            }
            _ => return None,
        };
        let mut all = self.changed(&from, &to, paths);
        if let Some(only) = flags.iter().find_map(|f| f.strip_prefix("--diff-filter=")) {
            all.retain(|(letter, _)| only.contains(*letter));
        }
        if lines {
            let about = match (has("-U0"), has("-U1")) {
                (true, _) => 0,
                (_, true) => 1,
                _ => 3,
            };
            let hunk = |(_, n): &(char, String)| changed_lines(n, [from.get(n), to.get(n)], about);
            return Some(said(all.iter().map(hunk).collect::<String>()));
        }
        if has("--cached") {
            all.retain(|(_, n)| !tree.unmerged.contains_key(n));
            let unmerged = tree.unmerged.keys().filter(|n| asked_for(n, paths));
            all.extend(unmerged.map(|n| ('U', n.clone())));
            all.sort_by(|a, b| a.1.cmp(&b.1));
        }
        if has("--quiet") {
            return Some(ended(i32::from(!all.is_empty()), "", ""));
        }
        let from_of = if has("--no-renames") {
            Vec::new()
        } else {
            renamed(&from, &to, &all)
        };
        let line = |(letter, name): &(char, String)| {
            let was = from_of.iter().find(|(_, new)| new == name);
            match (has("--name-status"), was) {
                _ if from_of.iter().any(|(old, _)| old == name) => String::new(),
                (false, _) => format!("{name}\n"),
                (true, Some((old, _))) => format!("R100\t{old}\t{name}\n"),
                (true, None) => format!("{letter}\t{name}\n"),
            }
        };
        Some(said(all.iter().map(line).collect::<String>()))
    }
}

// The files of `all` moved whole, each with its old path. A file moved and changed, or one of two alike, is not described.
fn renamed(from: &Files, to: &Files, all: &[(char, String)]) -> Vec<(String, String)> {
    let of = |letter: char| {
        all.iter()
            .filter(move |(l, _)| *l == letter)
            .map(|(_, n)| n)
    };
    let mut out = Vec::new();
    for new in of('A') {
        let text = &to[new];
        let near = |old: &&String| from[*old].lines().any(|l| text.lines().any(|t| t == l));
        let old: Vec<&String> = of('D').filter(near).collect();
        let whole = old.is_empty() || old.len() == 1 && from[old[0]] == *text;
        assert!(whole, "{new}: moved and changed: not described");
        out.extend(old.first().map(|o| ((*o).clone(), new.clone())));
    }
    out
}

// How `path` is changed from one text to the other, as git's `-U<about>` prints it: the longest run of lines both hold stands, the rest
// is removed and then added. The objects' names and a new or removed file's mode are left out: no reader asks them.
pub(super) fn changed_lines(path: &str, [from, to]: [Option<&String>; 2], about: usize) -> String {
    let lines = |t: Option<&String>| -> Vec<String> {
        t.map_or_else(Vec::new, |t| t.lines().map(str::to_owned).collect())
    };
    let all = in_both(&lines(from), &lines(to));
    let side = |t: Option<&String>, mark: &str| {
        t.map_or_else(|| "/dev/null".to_owned(), |_| format!("{mark}/{path}"))
    };
    let mut out = format!(
        "diff --git a/{path} b/{path}\n--- {}\n+++ {}\n",
        side(from, "a"),
        side(to, "b")
    );
    let changed: Vec<usize> = (0..all.len()).filter(|n| all[*n].0 != ' ').collect();
    // each hunk's first and last changed line: two with no more than twice `about` between them are one
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for n in changed {
        match hunks.last_mut() {
            Some((_, last)) if n - *last <= 2 * about + 1 => *last = n,
            _ => hunks.push((n, n)),
        }
    }
    for (first, last) in hunks {
        let shown = first.saturating_sub(about)..(last + about + 1).min(all.len());
        let held = |of: &[(char, String)], not: char| of.iter().filter(|(m, _)| *m != not).count();
        let place = |not: char| {
            let (before, n) = (
                held(&all[..shown.start], not),
                held(&all[shown.clone()], not),
            );
            let at = before + usize::from(n > 0);
            if n == 1 {
                at.to_string()
            } else {
                format!("{at},{n}")
            }
        };
        out += &format!("@@ -{} +{} @@\n", place('+'), place('-'));
        for (mark, line) in &all[shown.clone()] {
            out += &format!("{mark}{line}\n");
        }
    }
    out
}

// Every line of `a` and `b` in order, each marked as standing in both, removed or added.
fn in_both(a: &[String], b: &[String]) -> Vec<(char, String)> {
    // the longest common run from each pair of places on
    let mut best = vec![vec![0_usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            best[i][j] = if a[i] == b[j] {
                best[i + 1][j + 1] + 1
            } else {
                best[i + 1][j].max(best[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push((' ', a[i].clone()));
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j == b.len() || best[i + 1][j] >= best[i][j + 1]) {
            out.push(('-', a[i].clone()));
            i += 1;
        } else {
            out.push(('+', b[j].clone()));
            j += 1;
        }
    }
    out
}
