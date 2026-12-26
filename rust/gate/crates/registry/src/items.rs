// A modal's Guesses bullets filled from the record's item tags, so that what is attested and what is a guess is said once, on the research
// page, and the modal follows without a review.
//
// A Guesses bullet may be a reference, `- {NNNN#<id>}` (a knob condition before it as on any bullet), to an item tagged on question NNNN's
// research or drawing page (`l7r_gate_research::record::items`). [`resolve`], which every reader of a built modal goes through
// (`about::feature` and `choices::modal`), puts the tag's own bullet in its place while the tag says GUESS or UNRESEARCHED, and drops it
// while the tag says anything else. So relabeling an item is one edit, on the page: the modal's file is unchanged and its Guesses tab
// follows.
//
// NNNN is where the item is expected, not a bond: an item moved to another question's page is still found while exactly one other question
// tags its id, so moving it breaks no modal. Where two do, the reference is refused, naming both. The home question's pages, and the page a
// moved item is found on, are told to the building maps' generation cache ([`take_read`], drained by `l7r_building_maps::reads::take`), so that a
// cached sheet is drawn again after a relabel.
//
// [`restated`] keeps the About tab honest beside it. Where a page the modal cites tags an item as a guess, and an About sentence holds the
// head of that guess's bullet (its words before the first `: `) without calling it a guess, the About states a guess as a fact.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use fancy_regex::Regex;
use l7r_gate_research::pyre::py;
use l7r_gate_research::record::items::{items, Item, GUESSED};
use l7r_gate_research::{Error, Result};

use crate::about::FeatureClass;

// The record's questions, from the tree's root.
pub const QUESTIONS: &str = "research/questions";

static REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| py(r"^((?:\[[a-z_]+=[^\]]*\]\s*)*)\{(\d{4})#([a-z0-9-]+)\}\s*$"));
static PAGE: LazyLock<Regex> =
    LazyLock::new(|| py(r"research/questions/(\d{4})-[a-z0-9-]+?(?:\.drawing)?\.html"));
static SENTENCE: LazyLock<Regex> = LazyLock::new(|| py(r"(?<=[.!?])\s+"));

// The question pages that settled a reference since the last [`take_read`] - its home question's, and the page a moved item was found on -
// for the building maps' generation cache.
static READ: LazyLock<Mutex<BTreeSet<PathBuf>>> = LazyLock::new(|| Mutex::new(BTreeSet::new()));

// The question pages noted since the last call, the log emptied.
#[must_use]
pub fn take_read() -> Vec<PathBuf> {
    std::mem::take(&mut *READ.lock().unwrap_or_else(PoisonError::into_inner))
        .into_iter()
        .collect()
}

// A question's research and drawing pages, read once per question.
#[derive(Default)]
pub struct Pages {
    // the record's research and drawing pages in name order, listed once because the folder is large
    names: Option<Vec<PathBuf>>,
    read: HashMap<String, Vec<Item>>,
    // every question's tags, by number, read once and only when first needed: for a reference that missed its home, or for
    // [`Pages::tagging`]
    all: Option<BTreeMap<String, Vec<(PathBuf, Item)>>>,
}

// A research or drawing page of the record (not its notes page), by its file name.
fn is_page(name: &str) -> bool {
    name.ends_with(".drawing.html")
        || (Path::new(name).extension().is_some_and(|e| e == "html")
            && !name.trim_end_matches(".html").contains('.'))
}

// Every research and drawing page under `tree`, in name order.
fn page_files(tree: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(tree.join(QUESTIONS))
        .into_iter()
        .flatten()
        .map_while(std::io::Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            is_page(&n)
        })
        .collect();
    out.sort();
    out
}

// A page's question number, the four characters its name opens with.
fn number_of(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |n| {
        n.to_string_lossy().chars().take(4).collect()
    })
}

fn tags_of(path: &Path) -> Vec<Item> {
    items(&std::fs::read_to_string(path).unwrap_or_default())
}

fn note(path: &Path) {
    READ.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.to_path_buf());
}

impl Pages {
    // Question `number`'s research and drawing pages, in name order.
    pub fn files(&mut self, tree: &Path, number: &str) -> Vec<PathBuf> {
        let opens = format!("{number}-");
        self.names
            .get_or_insert_with(|| page_files(tree))
            .iter()
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with(&opens))
            })
            .cloned()
            .collect()
    }

    // Every tagged item of question `number`'s two pages.
    pub fn of(&mut self, tree: &Path, number: &str) -> &[Item] {
        if !self.read.contains_key(number) {
            let found = self
                .files(tree, number)
                .iter()
                .inspect(|p| note(p))
                .flat_map(|p| tags_of(p))
                .collect();
            self.read.insert(number.to_owned(), found);
        }
        self.read.get(number).map_or(&[], Vec::as_slice)
    }

    // Every page's tags by its question's number, read at the first ask.
    fn every(&mut self, tree: &Path) -> &BTreeMap<String, Vec<(PathBuf, Item)>> {
        let names = self.names.get_or_insert_with(|| page_files(tree));
        self.all.get_or_insert_with(|| {
            let mut by: BTreeMap<String, Vec<(PathBuf, Item)>> = BTreeMap::new();
            for p in names {
                by.entry(number_of(p))
                    .or_default()
                    .extend(tags_of(p).into_iter().map(|i| (p.clone(), i)));
            }
            by
        })
    }

    // Every page that tags `id`, in name order.
    pub fn tagging(&mut self, tree: &Path, id: &str) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = self
            .every(tree)
            .values()
            .flatten()
            .filter(|(_, i)| i.id == id)
            .map(|(p, _)| p.clone())
            .collect();
        out.dedup();
        out
    }

    // The item `{number#id}` names: on its home question's pages, else on the one other question whose pages tag `id`.
    //
    // # Errors
    // No question tags `id`, or several besides its home do: the message's tail, after the reference.
    pub fn locate(
        &mut self,
        tree: &Path,
        number: &str,
        id: &str,
    ) -> std::result::Result<Item, String> {
        if let Some(it) = self.of(tree, number).iter().find(|i| i.id == id) {
            return Ok(it.clone());
        }
        let found: Vec<(&String, &(PathBuf, Item))> = self
            .every(tree)
            .iter()
            .filter(|(n, _)| n.as_str() != number)
            .filter_map(|(n, tags)| tags.iter().find(|(_, i)| i.id == id).map(|t| (n, t)))
            .collect();
        match found.as_slice() {
            [(_, (path, it))] => {
                note(path);
                Ok(it.clone())
            }
            [] => Err(format!("names no item: tag it on question {number}'s page (`<span class=\"item\" data-item=\"{id}\" data-label=\"...\" data-guess=\"...\"></span>`, research/questions/NNNN-*.drawing.html) or fix the reference")),
            many => Err(format!(
                "names no item on question {number}'s pages, and questions {} each tag `{id}` - write the one meant, `{{{}#{id}}}`",
                many.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", "),
                many[0].0
            )),
        }
    }
}

// The kind's class with each reference bullet filled from its tag, or dropped while the tag is neither GUESS nor UNRESEARCHED.
//
// # Errors
// A reference that [`Pages::locate`] cannot settle, or one to a guess whose tag carries no bullet.
pub fn resolve(tree: &Path, fc: FeatureClass) -> Result<FeatureClass> {
    resolve_in(&mut Pages::default(), tree, fc)
}

// [`resolve`], on the pages one caller reads for many kinds.
pub(crate) fn resolve_in(
    pages: &mut Pages,
    tree: &Path,
    mut fc: FeatureClass,
) -> Result<FeatureClass> {
    fc.guesses = bullets_in(pages, tree, &fc.key, std::mem::take(&mut fc.guesses))?;
    Ok(fc)
}

// Guesses bullets (each without its `- `) with each reference filled from its tag, or dropped while the tag is neither GUESS nor
// UNRESEARCHED: what [`resolve`] does to a kind's, and what a modal check's bundle shows its agent (`l7r_gate_bundle`'s modal bundle).
//
// # Errors
// A reference that [`Pages::locate`] cannot settle, or one to a guess whose tag carries no bullet.
pub fn bullets(tree: &Path, key: &str, guesses: Vec<String>) -> Result<Vec<String>> {
    bullets_in(&mut Pages::default(), tree, key, guesses)
}

// [`bullets`], on the pages one caller reads for many kinds.
fn bullets_in(
    pages: &mut Pages,
    tree: &Path,
    key: &str,
    guesses: Vec<String>,
) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for bullet in guesses {
        let Ok(Some(c)) = REFERENCE.captures(&bullet) else {
            out.push(bullet);
            continue;
        };
        let (cond, number, id) = (&c[1], &c[2], &c[3]);
        let item = pages.locate(tree, number, id).map_err(|why| {
            Error::new(
                "ValueError",
                format!("{key}: the Guesses bullet {{{number}#{id}}} {why}"),
            )
        })?;
        if GUESSED.contains(&item.label.as_str()) {
            // a guess's tag owes its bullet only once a modal refers to it, so one that has none is refused here
            if item.guess.trim().is_empty() {
                return Err(Error::new(
                    "ValueError",
                    format!("{key}: the Guesses bullet {{{number}#{id}}} names {} tag with no data-guess: add data-guess=\"<what is guessed>: <why no page says>\" to its tag, from its block's own words", a(&item.label)),
                ));
            }
            out.push(format!("{cond}{}", item.guess));
        }
    }
    Ok(out)
}

// The label with its article, as a message names it: `a GUESS`, `an UNRESEARCHED`.
fn a(label: &str) -> String {
    let an = label.starts_with(['A', 'E', 'I', 'O', 'U']);
    format!("{} {label}", if an { "an" } else { "a" })
}

// The head of a bullet: its words before the first `: `, lowercased, a leading "that " dropped.
fn head(guess: &str) -> String {
    let h = guess
        .split(": ")
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    h.strip_prefix("that ").unwrap_or(&h).to_owned()
}

// Every About sentence of the kind that states an item tagged GUESS or UNRESEARCHED, on a page it cites, without calling it a guess. A
// bullet's head of fewer than three words is passed over, as too short to match.
#[must_use]
pub fn restated(tree: &Path, fc: &FeatureClass, pages: &mut Pages) -> Vec<String> {
    let mut numbers: Vec<String> = PAGE
        .captures_iter(&format!("{} {}", fc.entry, fc.drawing))
        .map_while(std::result::Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    numbers.sort();
    numbers.dedup();
    let sentences: Vec<String> = fc
        .about
        .iter()
        .flat_map(|p| {
            SENTENCE
                .split(p)
                .map_while(std::result::Result::ok)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    let mut out = Vec::new();
    for n in numbers {
        for it in pages
            .of(tree, &n)
            .iter()
            .filter(|i| GUESSED.contains(&i.label.as_str()))
        {
            let phrase = head(&it.guess);
            if phrase.split_whitespace().count() < 3 {
                continue;
            }
            for s in &sentences {
                let low = s.to_lowercase();
                if low.contains(&phrase) && !low.contains("guess") {
                    out.push(format!(
                        "{}: its About states {n}#{} (\"{phrase}\"), tagged {}, as a fact - in \"{s}\": move it to Guesses as `- {{{n}#{}}}`, or say in the sentence that it is a guess",
                        fc.key, it.id, a(&it.label), it.id
                    ));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
