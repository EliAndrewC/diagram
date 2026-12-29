// A COMMIT CUT BEFORE THE FEATURES MOVED, WRITTEN AS THE MOVE WOULD HAVE LEFT IT, so that it is picked onto a tip that has the move as any
// commit is (498 T11): [`onto`]. Where the tip has `specs/open/features/` and the commit's parent has not, both the parent and the commit
// are written again in the new layout, and the commit given back holds the same work there. Every rule of the carry then runs on it
// unchanged, and nothing is left at an old place. On any other tip it is the commit itself, for one `git ls-tree`.
//
// WHAT EACH CHANGE BECOMES. A path outside `specs/` stays where it is, its references by path made numbers (`features::numbered`). One in a
// feature goes to that feature's place at the tip, or to `specs/open/features/` where the tip lacks it; of a feature closed at the tip,
// by its path alone, its text as written. A change of a feature's lists is [`feature`]'s: a task's line, its plan section and its tick
// are its own file. A standalone task's file, which stands at one place in both layouts, is laid over the tip's as a feature's is.
//
// Both sides are written the same way, over the tip's own `specs/`, so what the work did not change is equal on both and is never touched
// at the tip. The builder's own commit is not moved, and the rewritten one is the same each time it is asked for: its author, times
// and message are the builder's, by which the lane knows a carried commit.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use karo_queue::builder_queue::policy::held::Crates;
use karo_records::features::lookup::{self, At, Feature, Folder, PathRead, Unit, Which};
use karo_records::features::numbered::{self, Kind};

use super::super::unfinished::git;

mod feature;
mod followed;
mod store;

use store::{Entry, Store};

// The mode of a file these rules write.
const FILE: &str = "100644";

// `sha` as it is to be picked onto `rev`: itself unless `rev` has the move and `sha`'s parent has not, or a task's file it changes
// stands elsewhere there ([`followed`]).
//
// # Errors
// git that cannot be run or fails.
pub fn onto(root: &Path, sha: &str, rev: &str) -> Result<String, String> {
    let parent = format!("{sha}^");
    if moved(root, rev)? != Some(true) || moved(root, &parent)? != Some(false) {
        return followed::onto(root, sha, rev);
    }
    let store = Store::new(root);
    let of = |rev: &str| store.line(&["rev-parse", "--verify", &format!("{rev}^{{commit}}")]);
    let (before, after, tip) = (of(&parent)?, of(sha)?, of(rev)?);
    let homes = lookup::features(At::Rev(root, &tip), Which::All)?;
    let (mut seen, mut shared) = (BTreeSet::new(), BTreeSet::new());
    for home in &homes {
        let number = number(&home.name).to_owned();
        if !seen.insert(number.clone()) {
            shared.insert(number);
        }
    }
    let mut work = Work {
        store,
        root,
        revs: [before, after],
        tip,
        homes,
        shared,
        crates: OnceCell::new(),
        puts: [Vec::new(), Vec::new()],
    };
    work.laid()?;
    work.commit()
}

// Whether `rev` has the features' new folders; none where there is no such revision.
fn moved(root: &Path, rev: &str) -> Result<Option<bool>, String> {
    let dirs = ["specs/open/features", "specs/closed/features"];
    let (rc, out) = git(root, &["ls-tree", "-d", rev, dirs[0], dirs[1]])?;
    Ok((rc == 0).then(|| !out.trim().is_empty()))
}

// The number a feature's name opens with.
fn number(name: &str) -> &str {
    name.split('-').next().unwrap_or_default()
}

// A path as the parent and the commit have it, none where a side lacks it.
type Sides = [Option<Entry>; 2];

struct Work<'a> {
    store: Store<'a>,
    root: &'a Path,
    // the parent and the commit
    revs: [String; 2],
    tip: String,
    // the features at the tip
    homes: Vec<Feature>,
    // the numbers two of them hold
    shared: BTreeSet<String>,
    // the tree's crates, read once and only where a line that arrives names its paths by them
    crates: OnceCell<Crates>,
    // what is written over the tip's `specs/`, and over the parent's files outside it, for each side
    puts: [Vec<(String, Option<Entry>)>; 2],
}

impl Work<'_> {
    // Every path the commit changes, as each side is to have it.
    fn laid(&mut self) -> Result<(), String> {
        let mut features: BTreeMap<String, BTreeMap<String, Sides>> = BTreeMap::new();
        let mut standalone: BTreeMap<String, Sides> = BTreeMap::new();
        for (path, sides) in self.store.changes(&self.revs[0], &self.revs[1])? {
            match lookup::read(&path) {
                Some(PathRead {
                    unit: Unit::Feature(name),
                    file,
                    folder: None,
                    ..
                }) => {
                    let files = features.entry(name.to_owned()).or_default();
                    files.insert(file.to_owned(), sides);
                }
                Some(PathRead {
                    unit: Unit::Standalone(_),
                    ..
                }) => {
                    standalone.insert(path, sides);
                }
                _ => self.at_path(&path, sides)?,
            }
        }
        self.standalone_tasks(standalone)?;
        for (name, files) in features {
            let home = self.homes.iter().find(|f| f.name == name);
            let folder = home.map_or(Folder::Open, |f| f.folder);
            let home =
                home.map_or_else(|| format!("specs/open/features/{name}"), |f| f.path.clone());
            if folder == Folder::Open {
                self.open_feature(&name, &home, files)?;
                continue;
            }
            for (file, sides) in files {
                self.put(&format!("{home}/{file}"), sides);
            }
        }
        Ok(())
    }

    fn put(&mut self, path: &str, sides: Sides) {
        for (puts, side) in self.puts.iter_mut().zip(sides) {
            puts.push((path.to_owned(), side));
        }
    }

    // The text of each side written at `path`, "" as no file.
    fn put_texts(&mut self, path: &str, texts: [&str; 2]) -> Result<(), String> {
        let mut sides = [None, None];
        for (side, text) in sides.iter_mut().zip(texts) {
            if !text.is_empty() {
                *side = Some(self.store.entry(FILE, text)?);
            }
        }
        self.put(path, sides);
        Ok(())
    }

    // `sides` put at `path`, the references by path in their text made numbers where a file of its kind takes them.
    fn at_path(&mut self, path: &str, sides: Sides) -> Result<(), String> {
        let Some(kind) = numbered::kind(path) else {
            self.put(path, sides);
            return Ok(());
        };
        let texts = sides.each_ref().map(|side| {
            let side = side.as_ref().filter(|e| e.mode.starts_with("100"))?;
            self.store.blob(&side.blob)
        });
        if texts.iter().flatten().all(|t| !t.contains("specs/")) {
            self.put(path, sides);
            return Ok(());
        }
        let tip = self.store.text(&self.tip, path).unwrap_or_default();
        let as_was = as_was(texts[0].as_deref().unwrap_or_default(), &tip);
        let mut laid = [None, None];
        for ((laid, side), text) in laid.iter_mut().zip(sides).zip(&texts) {
            *laid = match (side, text) {
                (Some(side), Some(text)) => Some(
                    self.store
                        .entry(&side.mode, &self.turned(text, kind, &as_was))?,
                ),
                (side, _) => side,
            };
        }
        self.put(path, laid);
        Ok(())
    }

    // `text` with its references by path made numbers, but in the lines `as_was` holds.
    fn turned(&self, text: &str, kind: Kind, as_was: &HashSet<&str>) -> String {
        let shared = |number: &str| self.shared.contains(number);
        numbered::text(text, kind, &shared, &|line, _| as_was.contains(line))
    }

    // The two trees and the two commits: the commit's id.
    fn commit(&self) -> Result<String, String> {
        let base = self.store.base(&self.revs[0], &self.tip)?;
        let before = self.store.tree(&base, &self.puts[0])?;
        let after = self.store.tree(&before, &self.puts[1])?;
        let parent = self
            .store
            .commit(&self.revs[1], &before, &self.revs[0], Some(PARENT))?;
        self.store.commit(&self.revs[1], &after, &parent, None)
    }
}

// The message of the rewritten parent, which no branch holds.
const PARENT: &str = "the tree before this work, in the features' new layout (498 T11)\n";

// The lines the work found in `before` that the tip's own text `tip` has as written: the move left them so, as an exception, and so are
// they left here.
fn as_was<'t>(before: &'t str, tip: &str) -> HashSet<&'t str> {
    let tip: HashSet<&str> = tip.split_inclusive('\n').collect();
    let before = before.split_inclusive('\n');
    before.filter(|l| tip.contains(l)).collect()
}

#[cfg(test)]
mod tests;
