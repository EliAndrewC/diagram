//! A PAIR CHANGED SINCE ITS CHECK ANSWERED IT (feature 454 T15, found by translation-check on 0358, C7 round 4): feature 292 owes a
//! translation-check when a translation or its original changes, but the listing read the change against the merge base alone. A
//! feature's work lands on main between its check rounds, so a translation fixed after its round (Liu #1's "by rough reckoning",
//! 74e9fdf2b2) stood in the base by the next round and was owed nothing. So a pair the base holds is owed too where its unit's
//! answers are all at other words than the note's now, and the latest commit of the note whose words one of them answered holds no
//! such pair in that notes file: only the changed pairs of a note, not every pair beside them.
//!
//! The commit is found by the answered fingerprints, never by an answer's `builds`: those name the commit the gate binary was built
//! from, not the record it read (0018's `wuhurec-wanchun-5`, answered 2026-11-24 under a build of 686a56c2b4, whose notes file did not
//! hold that note yet). A note no commit holds at answered words (answered uncommitted, then changed) owes nothing more than the base.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use serde_json::{Map, Value};

use super::{fingerprint, pairs_in, unit_of, File, Pairs, Row, Where, GLOSS_KEY};
use crate::record::delta::Delta;
use crate::record::owed::answers::{answered, read_answer};
use crate::record::repo::{cat_blobs, git, Fail};
use crate::record::units::{Keyed, Record};

/// The commits of a note's history read at most: a note answered further back than this owes nothing more than the base.
/// PROCESS: GUESS (a bound on the walk, no process decision behind its size).
const DEPTH: usize = 200;

/// A notes file and its two neighbors' names: (notes, originals, page).
fn names_of(notes: &str) -> [String; 3] {
    let base = notes.strip_suffix(".notes.html").unwrap_or(notes);
    [
        notes.to_owned(),
        format!("{base}.originals.html"),
        format!("{base}.html"),
    ]
}

/// The names a unit's words are read from: its notes file's with the originals put back, and a gloss unit's page too.
fn read_of(slug: &str, notes: &str) -> Vec<String> {
    let names = names_of(notes);
    let read = if slug.ends_with("#gloss") { 3 } else { 2 };
    names[..read].to_vec()
}

/// The notes files as `Record::of` reads them: each question file by its own name, its folder dropped, the pages parsed side by side
/// (one parse of the record, where one a unit cost more).
fn record_of(files: &[File]) -> Record {
    let mut texts: Keyed<String> = Keyed::default();
    for file in files {
        let names = names_of(file.0.rsplit_once('/').map_or(file.0.as_str(), |p| p.1));
        for (name, text) in names.into_iter().zip([&file.1, &file.2, &file.3]) {
            texts.insert(name, text.clone());
        }
    }
    Record::of(&texts, &Keyed::default())
}

/// The fingerprint of `slug`'s note in `now`, a record holding its notes file.
fn fingerprint_in(now: &Record, file: &File, slug: &str) -> String {
    let (stem, _) = unit_of(&file.0, "").unwrap_or_default();
    let key = slug.rsplit_once('#').map_or("", |p| p.1);
    let key = if key == "gloss" { GLOSS_KEY } else { key };
    fingerprint(now, &stem, key)
}

/// Each commit of HEAD's history touching `names`, newest first, with the names it touched: one walk for every stale unit, where
/// one a unit took 0.46 s each on the real record (measured 2026-12-07, a `rev-list` limited to one notes file).
fn history(root: &Path, names: &[String]) -> Vec<(String, HashSet<String>)> {
    let mut args = vec![
        "log",
        "--format=%x00%H",
        "--name-only",
        "--no-renames",
        "HEAD",
        "--",
    ];
    args.extend(names.iter().map(String::as_str));
    git(root, &args)
        .split('\0')
        .filter_map(|entry| {
            let mut lines = entry.lines().filter(|l| !l.is_empty());
            Some((lines.next()?.to_owned(), lines.map(str::to_owned).collect()))
        })
        .collect()
}

/// The latest commit of `history` whose words for `slug`'s note an answer read; None where no commit within [`DEPTH`] holds them.
fn last_read(
    root: &Path,
    store: &Path,
    (slug, file): (&str, &File),
    history: &[(String, HashSet<String>)],
) -> Option<String> {
    let names = read_of(slug, &file.0);
    let revs: Vec<&String> = history
        .iter()
        .filter(|(_, touched)| names.iter().any(|n| touched.contains(n)))
        .map(|(rev, _)| rev)
        .take(DEPTH)
        .collect();
    let objects: Vec<String> = revs
        .iter()
        .flat_map(|rev| names.iter().map(move |n| format!("{rev}:{n}")))
        .collect();
    let mut blobs = cat_blobs(root, &objects).into_iter();
    revs.into_iter()
        .find(|_| {
            let mut next = || blobs.next().unwrap_or_default();
            let (notes, originals) = (next(), next());
            let page = if names.len() == 3 {
                next()
            } else {
                String::new()
            };
            let then = (file.0.clone(), notes, originals, page);
            let at = record_of(std::slice::from_ref(&then));
            answered(store, slug, &fingerprint_in(&at, &then, slug), "")
        })
        .cloned()
}

/// Each pair `then` holds that its unit's last answer did not read: (notes file, key, language, translation, original), one row a pair.
///
/// # Errors
///
/// Where what it reads fails: the error says which and why.
pub(super) fn changed(
    delta: &mut Delta,
    files: &[File],
    now: &[Pairs],
    then: &HashSet<(String, String)>,
    parser: &str,
    cache: &mut Map<String, Value>,
) -> Result<Vec<Row>, Fail> {
    let (root, store) = (delta.root().to_path_buf(), delta.store());
    let by_name: HashMap<&str, &File> = files.iter().map(|f| (f.0.as_str(), f)).collect();
    // the units answered, but none at the note's words now: a unit never answered owes nothing more than the base, and the record
    // is parsed once, at the first answered
    let mut stale: BTreeMap<String, Option<&File>> = BTreeMap::new();
    let mut record: Option<Record> = None;
    let mut candidates: Vec<(String, &(String, String), &Where)> = Vec::new();
    for (pair, wheres) in now.iter().filter(|(p, _)| then.contains(p)) {
        for w in wheres {
            let (Some((_, slug)), Some(file)) = (unit_of(&w.0, &w.1), by_name.get(w.0.as_str()))
            else {
                continue;
            };
            let file = *stale.entry(slug.clone()).or_insert_with(|| {
                let fresh = read_answer(&store, &slug).is_empty() || {
                    let now = record.get_or_insert_with(|| record_of(files));
                    answered(&store, &slug, &fingerprint_in(now, file, &slug), "")
                };
                (!fresh).then_some(*file)
            });
            if file.is_some() {
                candidates.push((slug, pair, w));
            }
        }
    }
    let units: Vec<(&str, &File)> = stale
        .iter()
        .filter_map(|(slug, file)| Some((slug.as_str(), (*file)?)))
        .collect();
    let mut names: Vec<String> = units.iter().flat_map(|(s, f)| read_of(s, &f.0)).collect();
    names.sort_unstable();
    names.dedup();
    let walked = if names.is_empty() {
        Vec::new()
    } else {
        history(&root, &names)
    };
    let read: HashMap<&str, String> = units
        .into_iter()
        .filter_map(|unit| Some((unit.0, last_read(&root, &store, unit, &walked)?)))
        .collect();
    let mut asked: BTreeMap<&String, Vec<(&(String, String), &Where)>> = BTreeMap::new();
    for (slug, pair, w) in &candidates {
        if let Some(c) = read.get(slug.as_str()) {
            asked.entry(c).or_default().push((pair, w));
        }
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut seen: HashSet<&(String, String)> = HashSet::new();
    for (commit, items) in asked {
        let mut names: Vec<&str> = items.iter().map(|(_, w)| w.0.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        let mut at: Vec<File> = Vec::new();
        let objects: Vec<String> = names
            .iter()
            .flat_map(|name| names_of(name).map(|n| format!("{commit}:{n}")))
            .collect();
        let mut blobs = cat_blobs(&root, &objects).into_iter();
        for name in names {
            let mut next = || blobs.next().unwrap_or_default();
            let (notes, originals, page) = (next(), next(), next());
            at.push((name.to_owned(), notes, originals, page));
        }
        let held: HashSet<(String, (String, String))> = pairs_in(&at, parser, cache)
            .into_iter()
            .flat_map(|(p, ws)| ws.into_iter().map(move |w| (w.0, p.clone())))
            .collect();
        for (pair, w) in items {
            if !held.contains(&(w.0.clone(), pair.clone())) && seen.insert(pair) {
                rows.push((
                    w.0.clone(),
                    w.1.clone(),
                    w.2.clone(),
                    pair.0.clone(),
                    pair.1.clone(),
                ));
            }
        }
    }
    Ok(rows)
}
