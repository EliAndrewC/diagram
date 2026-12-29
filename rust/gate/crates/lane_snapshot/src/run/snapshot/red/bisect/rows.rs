// A first-pass refusal's rows traced to the change that brought them, before the change they name is ejected. A row names the change that
// last wrote the file it finds wrong, and an earlier commit of the candidate may have brought the refusal by altering the check. Each
// named change is asked of the prefix just before it ([`super::ahead`] says which prefix that is), by the landing's first pass over the
// changes that prefix holds, or by `make quick` for a file past its size bar, which the first pass does not say. A row that does not stand
// there is asked of the prefix that ends with the change too: not standing there either, a later change brought it. In both cases the row
// is searched for its first prefix, and the change of that one is ejected in the named one's place. No search follows a refusal
// otherwise, as one does a red of the gate, so it is made here.
//
// Asked are the parts of the rows that name a file of the change ([`parts`]); all of them must stand for the change to be spared. Not
// asked is a change that a row names in no such part, as by its task, or whose file the prefix lacks: nothing before it can have brought
// that. Nor is a prefix that holds no change to land, for the first pass is told its tasks. Where the commit found is no change to
// eject, the batch ends as the bisection ends on such a commit, once nothing else is left to eject.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;

use super::super::{base, main_red, placed_at, Out, Snap, ASKS};
use super::ahead::{after, before};
use super::step::{blamed, cuts, Desc};
use super::{cannot, laid, read};
use crate::attribute::{Change, MD_SIZE};
use crate::run::attempt::attempt_named;
use crate::run::snapshot::rows_again::ROWS_AGAIN;
use crate::run::unowned::develop::first_pass;
use crate::run::{change_of, git, last_wrote, HandIn, LandArgs, Lane, Redden, REFUSAL};

// A commit of the chain that brought a row and is no change to eject: its place, and the rows.
type Stuck = (usize, Vec<String>);

// The changes `named` by the refusal `r`, whose candidate the tree holds, ejected, each row on the change that brought it.
//
// # Errors
//
// A call's own.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked
pub(in crate::run) fn refused(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    named: &[(usize, Vec<String>)],
    fix: Option<&str>,
) -> Result<Out, String> {
    let mixed = LandArgs::of(s.tree, s.id, todo)?.mixed;
    let changes: Vec<Change> = todo.iter().map(|h| change_of(s.tree, h, mixed)).collect();
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    // a failing line's file is its last writer's alone, as the attempt's reading has it
    let changes = last_wrote::narrowed(s.tree, &r.reds, &changes, &shas);
    let mut asked = Asked {
        l,
        s,
        todo,
        fix,
        n: r.n,
        d: &read(l, s, todo, fix),
        said: BTreeMap::new(),
    };
    let mut on: Vec<(usize, Vec<String>)> = Vec::new();
    let mut stuck: Option<Stuck> = None;
    for (i, rows) in named {
        let to = match asked.brought_by(*i, rows, &changes[*i].files)? {
            None => *i,
            Some((_, Some(j))) => j,
            Some((at, None)) => {
                stuck.get_or_insert((at, Vec::new())).1.extend(rows.clone());
                continue;
            }
        };
        match on.iter_mut().find(|(k, _)| *k == to) {
            Some((_, all)) => all.extend(rows.clone()),
            None => on.push((to, rows.clone())),
        }
    }
    if let Some((at, rows)) = stuck.filter(|_| on.is_empty()) {
        let bad = &asked.d.chain[at];
        let red = base::over(r, &rows);
        let filed = bad
            .merge
            .then(|| main_red(l, s, todo, &bad.sha, &red, &ASKS));
        return Ok(Out {
            end: Some(filed.unwrap_or_else(|| Ok(cannot(s, &red, &bad.sha)))?),
            ..Out::default()
        });
    }
    placed_at(l, s, todo, &r.attempt, &on, REFUSAL, false)
}

// What the prefixes are asked with, and what each said, by its length and whether `make quick` was run.
struct Asked<'a> {
    l: &'a Lane<'a>,
    s: &'a Snap<'a>,
    todo: &'a [&'a HandIn],
    fix: Option<&'a str>,
    // the refused attempt
    n: usize,
    d: &'a Desc,
    said: BTreeMap<(usize, bool), String>,
}

impl Asked<'_> {
    // The commit that brought `rows`, which name the change `todo[i]` of `files`, by its place in the chain with the change it is read on;
    // none where the rows are the change's own: they do not stand before it, and stand with it.
    fn brought_by(
        &mut self,
        i: usize,
        rows: &[String],
        files: &[String],
    ) -> Result<Option<(usize, Option<usize>)>, String> {
        let change = &self.todo[i].commit;
        let Some(parts) = parts(rows, files) else {
            return Ok(None);
        };
        let held = |k: &usize| {
            let at = &self.d.chain[k - 1].sha;
            let mut files = parts.iter().map(|(_, file)| file);
            files.all(|f| holds_file(self.s.tree, at, f))
        };
        let earlier = before(self.d, change).filter(held);
        let later = after(self.d, change).filter(held);
        let mut cuts = cuts(self.d.chain.len(), &self.d.chains);
        // how many of the cuts are known not to show the rows
        let mut green = 0;
        let (k, later) = match (earlier, later) {
            (Some(k), _) if self.shows(k, &parts)? => {
                cuts.retain(|&c| c <= k);
                (k, false)
            }
            (_, Some(k)) if self.silent(k, &parts)? => {
                green = cuts.iter().filter(|&&c| c <= k).count();
                (k, true)
            }
            _ => return Ok(None),
        };
        let found = crate::bisect::first_red_from(green, cuts.len(), &[], &mut |c| {
            Ok(!self.shows(cuts[c - 1], &parts)?)
        })?;
        let from = found.checked_sub(1).map_or(0, |c| cuts[c]);
        let place = cuts[found] - 1;
        let by = blamed(self.d, &[], from, place).filter(|_| !self.d.chain[place].merge);
        let by = by.and_then(|c| self.todo.iter().position(|h| h.commit == *c));
        self.l.append(
            "spared",
            &json!({"batch": self.s.id, "change": change, "units": rows, "k": k, "by": self.d.chain[place].sha, "later": later}),
        )?;
        Ok(Some((place, by)))
    }

    // Whether the prefix of length `k` was asked and does not say every one of `parts`; one that could not be asked said nothing at all.
    fn silent(&mut self, k: usize, parts: &[(String, String)]) -> Result<bool, String> {
        if self.shows(k, parts)? {
            return Ok(false);
        }
        let mut said = self.said.iter().filter(|((at, _), _)| *at == k);
        Ok(said.all(|(_, text)| !text.is_empty()))
    }

    // Whether the prefix of length `k` says every one of `parts`.
    fn shows(&mut self, k: usize, parts: &[(String, String)]) -> Result<bool, String> {
        for (part, _) in parts {
            let quick = part.starts_with(MD_SIZE);
            if !self.said.contains_key(&(k, quick)) {
                let said = unnumbered(&self.run(k, quick)?);
                self.said.insert((k, quick), said);
            }
            if !self.said[&(k, quick)].contains(&unnumbered(part)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // What the first pass, or `make quick`, says of the prefix of length `k`; nothing where it holds no change to land or cannot be brought.
    fn run(&self, k: usize, quick: bool) -> Result<String, String> {
        let (l, s) = (self.l, self.s);
        let held = |c: &str| {
            let in_prefix = self.d.chain[..k].iter();
            in_prefix
                .filter_map(|p| p.change.as_deref())
                .any(|x| x == c)
        };
        let set: Vec<&HandIn> = self
            .todo
            .iter()
            .copied()
            .filter(|h| held(&h.commit))
            .collect();
        let sha = &self.d.chain[k - 1].sha;
        if set.is_empty() || !laid(l, s, sha, self.fix)? {
            return Ok(String::new());
        }
        let began = (l.now)();
        let target = if quick { "quick" } else { "first-pass" };
        let name = format!("{}-{}-before-{k}-{target}.log", s.id, self.n);
        let (path, file, err) = attempt_named(l, &name)?;
        let code = if quick {
            let make = || crate::ask::in_tree(s.tree, &["--no-print-directory", "quick"], &[]);
            crate::ask::settled(make, (file, err))
        } else {
            first_pass(s.tree, s.id, &set, (file, err))?
        };
        let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
        l.append(
            ROWS_AGAIN,
            &json!({"batch": s.id, "n": self.n, "prefix": sha, "k": k, "target": target, "code": code, "minutes": minutes,
                    "attempt": path.to_string_lossy()}),
        )?;
        Ok(std::fs::read_to_string(&path).unwrap_or_default())
    }
}

// The parts of `rows`, split as a check joins its lines, that name one of `files`, each with that file; none where a row has no such part.
fn parts(rows: &[String], files: &[String]) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    for row in rows {
        let before = out.len();
        for part in row.split(" | ").flat_map(|p| p.split(" - it said: ")) {
            if let Some(f) = files.iter().find(|f| part.contains(f.as_str())) {
                out.push((part.trim().to_owned(), f.clone()));
            }
        }
        if out.len() == before {
            return None;
        }
    }
    Some(out)
}

// Whether the commit `at` holds `file`.
fn holds_file(tree: &Path, at: &str, file: &str) -> bool {
    git(tree, &["cat-file", "-e", &format!("{at}:{file}")]).0 == Some(0)
}

// `text` with each number a `#`, for the named change moved the lines and the sizes a row says. Digits after a letter are kept: they are
// an id's.
fn unnumbered(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut kept = false;
    for c in text.chars() {
        if !c.is_ascii_digit() || kept {
            kept = c.is_alphabetic() || (kept && c.is_ascii_digit());
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}

#[cfg(test)]
mod tests;
