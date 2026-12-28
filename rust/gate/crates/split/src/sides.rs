// Which side a file is on: the factory, the map project, or the project settings, which are what the factory reads to learn about the
// project it works on. The lists are read from the tree judged and never compiled in, so an older build of the tool still judges a tree by
// that tree's own lists:
//
// - `sides.json`: under each side's name, its path patterns;
// - `by-hand.json`: what no pattern places rightly, a row a placing, each with its reason. These come first.
//
// A pattern that ends in `/` fits everything below that folder, any other the one file, and a `*` stands for any run of characters inside
// one folder's or file's name. Of the patterns that fit a file the longest places it. A file that none fits, or that two of one length put
// on different sides, is unplaced: it is never guessed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

// The lists' folder in a tree.
pub const DIR: &str = ".settings/split";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Factory,
    MapProject,
    Settings,
}

impl Side {
    pub const ALL: &'static [Self] = &[Self::Factory, Self::MapProject, Self::Settings];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Factory => "factory",
            Self::MapProject => "map project",
            Self::Settings => "project settings",
        }
    }

    // The side of that name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.name() == name)
    }
}

// One list's patterns, each with its side. There are hundreds of patterns to tens of thousands of files, so a pattern without a `*` is
// looked up by the file's own folders, and only those with one are tried one by one.
#[derive(Debug, Clone, Default)]
struct Patterns {
    plain: BTreeMap<String, Side>,
    starred: BTreeMap<String, Side>,
}

#[derive(Debug, Clone, Default)]
pub struct Lists {
    patterns: Patterns,
    by_hand: Patterns,
}

impl Lists {
    // The lists as `tree` has them.
    //
    // # Errors
    // A list could not be read, or [`Lists::of`] refuses it.
    pub fn read(tree: &Path) -> Result<Self, String> {
        let text = |name: &str| {
            let at = tree.join(DIR).join(name);
            std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))
        };
        Self::of(&text("sides.json")?, &text("by-hand.json")?)
    }

    // The lists of these two texts.
    //
    // # Errors
    // A text is no JSON of its form, names a side there is not, lists a pattern twice, or places by hand without a reason.
    pub fn of(sides: &str, by_hand: &str) -> Result<Self, String> {
        Ok(Self {
            patterns: patterns(sides)?,
            by_hand: placings(by_hand)?,
        })
    }

    // The side of the file at `path`; none where it is unplaced.
    #[must_use]
    pub fn side(&self, path: &str) -> Option<Side> {
        [&self.by_hand, &self.patterns]
            .into_iter()
            .find_map(|list| list.longest(path))
            .flatten()
    }

    // The patterns of both lists that fit none of `paths`: what they placed has moved or gone.
    #[must_use]
    pub fn idle(&self, paths: &[String]) -> Vec<&str> {
        let mut out = Vec::new();
        for list in [&self.by_hand, &self.patterns] {
            let used: BTreeSet<&str> = paths
                .iter()
                .flat_map(|path| list.fitting(path).map(|(pattern, _)| pattern))
                .collect();
            let all = list.plain.keys().chain(list.starred.keys());
            out.extend(all.map(String::as_str).filter(|p| !used.contains(p)));
        }
        out
    }
}

impl Patterns {
    // A pattern added; refused where `file` lists it already.
    fn add(&mut self, file: &str, pattern: &str, side: Side) -> Result<(), String> {
        let list = if pattern.contains('*') {
            &mut self.starred
        } else {
            &mut self.plain
        };
        match list.insert(pattern.to_owned(), side) {
            Some(_) => Err(format!("{DIR}/{file}: `{pattern}` is listed twice")),
            None => Ok(()),
        }
    }

    // Every pattern that fits `path`: the path itself, each folder above it, and the starred ones.
    fn fitting<'a>(&'a self, path: &'a str) -> impl Iterator<Item = (&'a str, Side)> {
        let folders = path.match_indices('/').map(|(at, _)| &path[..=at]);
        let plain = folders
            .chain([path])
            .filter_map(|name| self.plain.get_key_value(name));
        let starred = self.starred.iter().filter(|(p, _)| fits(p, path));
        plain.chain(starred).map(|(p, side)| (p.as_str(), *side))
    }

    // What the longest patterns that fit `path` say: none where none fits, `Some(None)` where they disagree.
    fn longest(&self, path: &str) -> Option<Option<Side>> {
        let mut best: Option<(usize, Option<Side>)> = None;
        for (pattern, side) in self.fitting(path) {
            best = match best {
                Some((length, _)) if length > pattern.len() => best,
                Some((length, said)) if length == pattern.len() => {
                    Some((length, said.filter(|s| *s == side)))
                }
                _ => Some((pattern.len(), Some(side))),
            };
        }
        best.map(|(_, side)| side)
    }
}

fn fits(pattern: &str, path: &str) -> bool {
    let Some((head, rest)) = pattern.split_once('*') else {
        return path == pattern || (pattern.ends_with('/') && path.starts_with(pattern));
    };
    path.strip_prefix(head).is_some_and(|left| {
        let name_ends = left.find('/').unwrap_or(left.len());
        // a `*` that ends its name can stop at the name's end alone
        let from = if rest.starts_with('/') { name_ends } else { 0 };
        (from..=name_ends).any(|at| left.get(at..).is_some_and(|after| fits(rest, after)))
    })
}

fn json(file: &str, text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("{DIR}/{file}: {e}"))
}

fn side_named(file: &str, name: &str) -> Result<Side, String> {
    let names: Vec<&str> = Side::ALL.iter().map(|s| s.name()).collect();
    Side::named(name).ok_or_else(|| {
        format!(
            "{DIR}/{file}: no side `{name}`; there are {}",
            names.join(", ")
        )
    })
}

fn patterns(text: &str) -> Result<Patterns, String> {
    let file = "sides.json";
    let v = json(file, text)?;
    let form = || format!("{DIR}/{file}: each side's name holds a list of patterns");
    let mut out = Patterns::default();
    for (name, list) in v.as_object().ok_or_else(form)? {
        let side = side_named(file, name)?;
        for pattern in list.as_array().ok_or_else(form)? {
            out.add(file, pattern.as_str().ok_or_else(form)?, side)?;
        }
    }
    Ok(out)
}

fn placings(text: &str) -> Result<Patterns, String> {
    let file = "by-hand.json";
    let v = json(file, text)?;
    let form =
        || format!("{DIR}/{file}: a list of rows, each with a `path`, a `side` and a `reason`");
    let mut out = Patterns::default();
    for row in v.as_array().ok_or_else(form)? {
        let field = |key: &str| row[key].as_str().filter(|s| !s.trim().is_empty());
        let (Some(path), Some(side), Some(_)) = (field("path"), field("side"), field("reason"))
        else {
            return Err(format!("{}: {row}", form()));
        };
        out.add(file, path, side_named(file, side)?)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
