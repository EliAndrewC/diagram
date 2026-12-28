// The folders and files that a line names, and the side each is on. A name counts as a path where it holds a `/` or a `.`; one that a `{`, a
// `*` or a `$` breaks off is read up to there, so `research/questions/{slug}.html` names that folder. A name is
//
// - a path from the root, `/diagram/` or `../` before it or not: on the side that the lists give it, where the tree has its first two parts;
// - else the last parts of a path, `hold.rs` or `src/hold.rs`: on a side where every file so named is on that one, so that `CLAUDE.md`,
//   which folders of both sides have, names none.
//
// A made-up name is on no side. A pattern with a `*` places any name of its form, so what it places counts only where the tree
// has something of that name, in whatever folder: a feature that closed has moved.
// PROCESS: MAP_DECISIONS_MARKED_APART.new_tie_refused

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::sides::{Lists, Side};

pub struct Paths<'t> {
    lists: &'t Lists,
    // the folders and files at the root, each with those right below it
    roots: BTreeMap<&'t str, BTreeSet<&'t str>>,
    // the files, by each part of their path
    by_part: HashMap<&'t str, Vec<&'t str>>,
    // the sides of the files asked for so far, since a check of a few lines asks for few
    sides: HashMap<&'t str, Option<Side>>,
    asked: HashMap<String, Option<Side>>,
}

impl<'t> Paths<'t> {
    #[must_use]
    pub fn of(tracked: &'t [String], lists: &'t Lists) -> Self {
        let mut roots: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for path in tracked {
            let mut parts = path.split('/');
            let root = roots.entry(parts.next().unwrap_or(path)).or_default();
            root.extend(parts.next());
        }
        Self {
            lists,
            roots,
            by_part: by_part(tracked),
            sides: HashMap::new(),
            asked: HashMap::new(),
        }
    }

    // The side of what `name` names; none where it names nothing there is, or files of both sides.
    pub fn side(&mut self, name: &str) -> Option<Side> {
        if let Some(side) = self.asked.get(name) {
            return *side;
        }
        let side = self.look(name);
        self.asked.insert(name.to_owned(), side);
        side
    }

    fn look(&mut self, name: &str) -> Option<Side> {
        let mut name = name;
        while let Some(rest) = ["./", "../", "/"].iter().find_map(|p| name.strip_prefix(p)) {
            name = rest;
        }
        let whole = name.trim_end_matches('/');
        if whole.contains('/') || whole.len() < name.len() {
            if let Some(side) = self.from_root(name) {
                return Some(side);
            }
        }
        // a lone word such as `/map` or `work/` tells of no folder in particular, only a file's name or two parts do
        if whole.contains(['/', '.']) {
            if let Some(side) = self.anywhere(whole) {
                return side;
            }
        }
        let mut within = name.match_indices('/').map(|(at, _)| &name[at + 1..]);
        within.find_map(|rest| rest.contains('/').then(|| self.from_root(rest))?)
    }

    // The side of a path from the root. The lists place what is below a folder they name whether it stands or not, so a path whose first two
    // parts the tree lacks is no path of it: `pool/hold` is prose.
    fn from_root(&self, name: &str) -> Option<Side> {
        let (first, rest) = name.split_once('/').unwrap_or((name, ""));
        let below = self.roots.get(first)?;
        let second = rest.split('/').next().unwrap_or_default();
        if !second.is_empty() && !below.contains(second) {
            return None;
        }
        // a folder is named with its last `/` or without it
        let folder = format!("{}/", name.trim_end_matches('/'));
        let stands = |at: &&str| {
            let mut starred = self.lists.starred(at).into_iter();
            starred.all(|part| self.by_part.contains_key(part))
        };
        let side = |at: &str| Some(at).filter(stands).and_then(|at| self.lists.side(at));
        let sides = [side(name), side(&folder)];
        let map = sides.contains(&Some(Side::MapProject));
        map.then_some(Side::MapProject).or(sides[0])
    }

    // The one side of every file whose path holds `name`; none where there is no such file, `Some(None)` where they differ.
    fn anywhere(&mut self, name: &str) -> Option<Option<Side>> {
        let holding = self.by_part.get(name.rsplit('/').next()?)?;
        let (lists, known) = (self.lists, &mut self.sides);
        let mut side = |f: &'t str| *known.entry(f).or_insert_with(|| lists.side(f));
        let mut sides = holding.iter().filter(|f| holds(f, name)).map(|f| side(f));
        let first = sides.next()?;
        Some(first.filter(|_| sides.all(|s| s == first)))
    }
}

// The files, by each part of their path.
fn by_part(tracked: &[String]) -> HashMap<&str, Vec<&str>> {
    let mut out: HashMap<&str, Vec<&str>> = HashMap::new();
    for path in tracked {
        for part in path.split('/') {
            let files = out.entry(part).or_default();
            // a path can have two parts of one name
            if files.last() != Some(&path.as_str()) {
                files.push(path);
            }
        }
    }
    out
}

// Whether `name` is whole parts of `path`, one after the other. It is asked for tens of thousands of names, of up to thousands of files each.
pub(crate) fn holds(path: &str, name: &str) -> bool {
    let mut at = path.match_indices(name);
    at.any(|(from, _)| {
        let (before, after) = (&path[..from], &path[from + name.len()..]);
        (before.is_empty() || before.ends_with('/')) && (after.is_empty() || after.starts_with('/'))
    })
}

// Where each name of `line` that can be a path begins and ends.
#[must_use]
pub fn tokens(line: &str) -> Vec<(usize, usize)> {
    if !line.contains(['/', '.']) {
        return Vec::new();
    }
    let start = line.as_ptr() as usize;
    line.split(|c: char| !(c.is_ascii_alphanumeric() || "_-./".contains(c)))
        .map(|token| {
            let at = token.as_ptr() as usize - start;
            (at, at + token.trim_end_matches('.').len())
        })
        .filter(|(from, to)| {
            let token = &line[*from..*to];
            token.contains(['/', '.']) && token.contains(|c: char| c.is_ascii_alphanumeric())
        })
        .collect()
}

#[cfg(test)]
mod tests;
