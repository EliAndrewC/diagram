// THE TASK INDEX (477 T356, the GM's ask 477#1, 2026-12-10: "an index that we consult and have that index allow us to check only
// the still open features and new features since the last time that the index was updated"): `<common>/l7r-cache/task-index.json`
// keeps, per feature directory `staging` holds, its GENERATION - the directory's git tree id at `staging` - and the facts its
// `spec.md` gives the walks: open and FAITHFUL ([`super::unqueued::ready`]) and closed by its Status
// ([`l7r_records::features::closed_text`]). A reading asks `staging`'s `specs/` tree once (`git ls-tree`, one line a feature) and reads
// the spec of only the features whose generation moved or is new; every other feature, the 360-odd closed ones among them, is
// answered from the index without a read.
//
// WHO KEEPS IT: every writer of a feature's files - `make task-add`, the tick, `make builder-done`'s hand-in, `make file-staged` -
// commits onto `staging`, and that commit is what moves the generation: a writer cannot forget to bump it, and a hand edit landed
// there moves it too. The reader writes the index back (a scratch file and a rename), so a torn, missing or foreign file reads as
// empty and is written whole again. The pool's take and release and a hold change no feature's files: they are the ranking's
// shared inputs, which the kept ranking's print (`policy::kept`) keys.
//
// Where `hand-in-base` is not `staged`, or `staging` cannot be read, every spec is read from where `facts::spec_texts` reads it,
// as before, and nothing is kept.
// GUARD_EDIT_OK: feature 477 T356 - a new operation: the GM's queryable task index (477#1)

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// Where the index is kept, under the git common directory. PROCESS: NONE - a cache's path, no process decision behind it; what
// it keeps is content-addressed (a feature's tree id), so it carries no setting to tune.
pub const FILE: &str = "l7r-cache/task-index.json";

thread_local! {
    // PROCESS: NONE - a test-only counter, no process decision lies behind it: the `spec.md` texts this thread read.
    static READ: Cell<usize> = const { Cell::new(0) };
}

// The `spec.md` texts this thread has read for the features' facts.
#[must_use]
pub fn reads() -> usize {
    READ.get()
}

// `n` more texts read.
fn count(n: usize) {
    READ.set(READ.get() + n);
}

// What a feature's `spec.md` tells the walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Facts {
    // Open and its last verdict FAITHFUL ([`super::unqueued::ready`]).
    pub ready: bool,
    // Its Status closes it ([`l7r_records::features::closed_text`]).
    pub closed: bool,
}

impl Facts {
    // The facts of the spec text `spec` ("" where there is none).
    fn of(spec: &str) -> Self {
        Self {
            ready: super::unqueued::ready(spec),
            closed: l7r_records::features::closed_text(spec),
        }
    }
}

// The index as kept: each feature's name to its generation and facts.
#[derive(Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Index {
    features: BTreeMap<String, (String, Facts)>,
}

// The facts of each feature directory `dirs` (`<clone>/specs/<feature>`, one clone), in their order: from the index where the
// feature's generation at `staging` is the one kept, its spec read otherwise (the module's doc).
#[must_use]
pub fn spec_facts(dirs: &[PathBuf]) -> Vec<Facts> {
    let Some(first) = dirs.first() else {
        return Vec::new();
    };
    let clone = &l7r_records::features::spec_dir::tree_of(first).0;
    let staged = super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged");
    let Some((commit, gens)) = staged.then(|| generations(clone)).flatten() else {
        count(dirs.len());
        return super::facts::spec_texts(dirs, "spec.md")
            .iter()
            .map(|s| Facts::of(s))
            .collect();
    };
    let file = super::common_of(clone).join(FILE);
    let kept: Index = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let names: Vec<String> = dirs
        .iter()
        .map(|d| {
            d.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    // a feature `staging` holds at a generation the index does not: read; one it lacks reads as no spec, as `spec_texts` reads it
    let moved: Vec<&String> = names
        .iter()
        .filter(|n| {
            gens.get(*n)
                .is_some_and(|g| kept.features.get(*n).is_none_or(|(k, _)| k != g))
        })
        .collect();
    let rels: Vec<String> = moved.iter().map(|n| format!("{n}/spec.md")).collect();
    count(rels.len());
    let texts = l7r_records::features::spec_dir::blobs(clone, &commit, &rels);
    let mut index = Index {
        features: kept
            .features
            .iter()
            .filter(|(n, (k, _))| gens.get(*n) == Some(k))
            .map(|(n, e)| (n.clone(), e.clone()))
            .collect(),
    };
    // a spec git did not return (none in the tree, or git failed) is answered as none and kept nowhere: read again next time
    for (n, r) in moved.into_iter().zip(&rels) {
        if let (Some(Some(t)), Some(g)) = (texts.get(r), gens.get(n)) {
            index.features.insert(n.clone(), (g.clone(), Facts::of(t)));
        }
    }
    let out = names
        .iter()
        .map(|n| {
            index
                .features
                .get(n)
                .map_or_else(|| Facts::of(""), |(_, f)| *f)
        })
        .collect();
    if index != kept {
        write(&file, &index);
    }
    out
}

// `staging`'s commit and its feature directories' tree ids by name, read by one `rev-parse` and one `ls-tree`: `None` where
// either fails. GUARD_EDIT_OK: feature 477 T640 - read by the closes' cache (`policy::closed`) too
pub(crate) fn generations(clone: &Path) -> Option<(String, BTreeMap<String, String>)> {
    let at = format!("{}^{{commit}}", super::facts::STAGING);
    let commit = super::facts::git_ok(clone, &["rev-parse", "--verify", "-q", &at])?
        .trim()
        .to_owned();
    // the new layout's folders listed beside the spec root (498 T05): git names what stands in them, not the folders
    let homes = l7r_records::features::spec_dir::folders();
    let mut args = vec!["ls-tree", commit.as_str()];
    args.extend(homes.iter().map(String::as_str));
    let listed = super::facts::git_ok(clone, &args)?;
    let gens = listed
        .lines()
        .filter_map(|l| {
            let (head, path) = l.split_once('\t')?;
            let mut w = head.split_whitespace().skip(1);
            let (kind, id) = (w.next()?, w.next()?);
            let (name, _) = l7r_records::features::spec_dir::feature_of(path)?;
            (kind == "tree").then(|| (name.to_owned(), id.to_owned()))
        })
        .collect();
    Some((commit, gens))
}

// `index` kept at `file` through a scratch file and a rename, so a reader never meets a torn file; a write that fails keeps
// nothing, and the next reading reads its moved features again.
// GUARD_EDIT_OK: feature 477 T640 - the closes' cache (`policy::closed`) written the same way
pub(crate) fn write(file: &Path, index: &impl serde::Serialize) {
    let scratch = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = serde_json::to_string(index)
        .map_err(std::io::Error::from)
        .and_then(|t| {
            file.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&scratch, t))
        })
        .and_then(|()| std::fs::rename(&scratch, file));
}

#[cfg(test)]
mod tests;
