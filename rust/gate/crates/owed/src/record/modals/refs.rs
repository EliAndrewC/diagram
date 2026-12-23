// A pop-up's Guesses as its reader meets them, references filled (feature 451 T192, the GM 2026-11-23: "Yes please tag the rest of
// the record before resuming our port"). A Guesses bullet may be a reference, `- {NNNN#<id>}`, filled at build from the item's tag on
// question NNNN's page (`l7r_gate_registry::items`). What a pop-up's checks judged is the bullet's TEXT, so what owes them is read
// with each reference filled from its tag's `data-guess` whatever its label (a relabel cascades by regeneration and owes nothing, T187):
// a bullet written out turned into a reference to a tag carrying its words owes no check; a tag's `data-guess` reworded owes each
// pop-up that references it, as the bullet's own rewording would. The page's tags themselves are out of its fingerprint
// (`items::strip`), so tagging a page owes no pop-up.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_registry::items::Pages;
use l7r_gate_research::record::items::{items, Item};

use super::super::units::re;

static REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^- ((?:\[[a-z_]+=[^\]]*\]\s*)*)\{(\d{4})#([a-z0-9-]+)\}\s*$"));

// Each `(question, id)` a Guesses text references, in order, each once.
#[must_use]
pub fn references(guesses: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = guesses
        .lines()
        .filter_map(|l| REFERENCE.captures(l).ok().flatten())
        .map(|c| (c[2].to_owned(), c[3].to_owned()))
        .collect();
    out.sort();
    out.dedup();
    out
}

// The item each reference names, by `(question, id)`.
pub type Tagged = HashMap<(String, String), Item>;

// Each reference's item read from the tree now, as the registry fills it at build (`Pages::locate`, 451 T200: its own question's
// pages first, else the one other question tagging the id), so what owes a pop-up is what its reader is shown. `pages` is one
// computation's, so a page many pop-ups reference is read once for them all (502 T88).
#[must_use]
pub fn tagged_now(pages: &mut Pages, root: &Path, refs: &[(String, String)]) -> Tagged {
    refs.iter()
        .filter_map(|(n, id)| {
            pages
                .locate(root, n, id)
                .ok()
                .map(|it| ((n.clone(), id.clone()), it))
        })
        .collect()
}

// Pages as tree paths, the form a revision's files are asked in.
fn tree_paths(root: &Path, files: Vec<PathBuf>) -> Vec<String> {
    files
        .into_iter()
        .map(|p| {
            p.strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

// Each reference's item at a revision, from `texts` (the named tree paths' texts there): its own question's pages first, else the
// pages of the one question that tags the id now, read at that revision. Every question's pages are asked in one call, and parsed once.
pub fn tagged_in(
    pages: &mut Pages,
    root: &Path,
    refs: &[(String, String)],
    texts: &mut dyn FnMut(&[String]) -> Vec<String>,
) -> Tagged {
    let mut numbers: Vec<&String> = refs.iter().map(|(n, _)| n).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let files: Vec<(&String, String)> = numbers
        .into_iter()
        .flat_map(|n| {
            tree_paths(root, pages.files(root, n))
                .into_iter()
                .map(move |f| (n, f))
        })
        .collect();
    let names: Vec<String> = files.iter().map(|(_, f)| f.clone()).collect();
    let mut home: HashMap<&String, Vec<Item>> = HashMap::new();
    for ((n, _), text) in files.iter().zip(texts(&names)) {
        home.entry(n).or_default().extend(items(&text));
    }
    let mut out = Tagged::new();
    for (n, id) in refs {
        let at_home = home.get(n).and_then(|h| h.iter().find(|i| &i.id == id));
        let found = at_home.cloned().or_else(|| {
            pages.locate(root, n, id).ok()?;
            let other = tree_paths(root, pages.tagging(root, id));
            texts(&other)
                .iter()
                .flat_map(|t| items(t))
                .find(|i| &i.id == id)
        });
        if let Some(it) = found {
            out.insert((n.clone(), id.clone()), it);
        }
    }
    out
}

// The Guesses text with each reference whose item is found replaced by `- <condition><its data-guess>`, whatever its label; a
// reference naming no item is left as written.
#[must_use]
pub fn resolved(guesses: &str, tagged: &Tagged) -> String {
    guesses
        .lines()
        .map(|l| {
            let Ok(Some(c)) = REFERENCE.captures(l) else {
                return l.to_owned();
            };
            tagged
                .get(&(c[2].to_owned(), c[3].to_owned()))
                .map_or_else(|| l.to_owned(), |i| format!("- {}{}", &c[1], i.guess))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests;
