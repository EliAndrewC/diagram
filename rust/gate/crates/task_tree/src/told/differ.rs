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

    // `diff [--cached] [<rev> [<rev>]] [-- <paths>]` as names, letters or an exit; none where a word of it is not described.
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
            "-U0",
            "--no-color",
            "--diff-filter=AM",
        ];
        if !flags.iter().all(|f| known.contains(f)) {
            return None;
        }
        let has = |f: &str| flags.contains(&f);
        let mut sides = Vec::new();
        for rev in &revs {
            let Some(files) = self.files_of(i, rev) else {
                return Some(ended(128, "", &format!("fatal: bad revision '{rev}'")));
            };
            sides.push(files);
        }
        // With none of these it is the changed lines that are asked for, and they are not described; nor is a filter by letter.
        let names = ["--name-only", "--name-status", "--quiet"];
        if !names.iter().any(|f| has(f)) || has("--diff-filter=AM") {
            return None;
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
