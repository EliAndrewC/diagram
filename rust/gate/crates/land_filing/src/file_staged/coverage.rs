// The process reviewer notes and their ledger, checked where they are filed. A filing whose commit changes
// `docs/process/reviewer-notes.md`, one of its parts (`docs/process/reviewer-notes/`) or `docs/process/coverage.jsonl` is asked
// `l7r-gate check process-coverage`'s judgment over the commit `staging` would move to, and stopped, `staging` unmoved, on any refusal.
// The ratchet is read against `staging`'s tip, so it judges what this filing changes. The check stands here because no check of the
// promotion asks it: at the push alone, a note added without an id would first be seen with a whole batch behind it. It is asked again of
// a filing laid onto `develop` ([`super::super::fast_track`]).
//
// The commit judged is the one after the hold-back ([`super::held`]). Judged before it, a note pointing into a held directory would
// pass and then stand on a `staging` that lacks the directory, turning the next promotion red. A refusal that comes only of a held
// directory holds the changed notes and ledger files back with it ([`pointing`]), and a later filing files them together.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use l7r_gate_core::record::repo::cat_blobs;
use l7r_gate_core::spec_dir;
use l7r_gate_process_checks::checks::process_coverage::{
    judge, Tree, LEDGER, NOTES, PARTS, RULINGS,
};
use l7r_records::features::lookup::{self, in_numbered, At, Which};

use l7r_gate_checks::checks::introduced;
use l7r_gate_land_carry::carry::{is_notes_part, notes_hold_themselves};

use super::super::unfinished::git;
use super::objects::Files;
use super::whole::Moved;

// A file's text at `at`, none where the commit has none.
fn show(tree: &Path, at: &str, path: &str) -> Option<String> {
    git(tree, &["show", &format!("{at}:{path}")])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .map(|(_, text)| text)
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.asked_at_filing
// The refusals of the commit `to` that `staging`, at `tip`, would move to - where `tip..to` changes neither the notes (head
// or part) nor the ledger, [`pointed_at`]'s alone.
pub fn refusals(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let changed = super::must(
        tree,
        &["diff", "--name-only", tip, to, "--", NOTES, PARTS, LEDGER],
    )?;
    if changed.is_empty() {
        return pointed_at(tree, tip, to);
    }
    let mut refused = judged(tree, tip, to)?;
    refused.extend(
        changed
            .lines()
            .filter_map(|p| carried(p, &show(tree, to, p)?)),
    );
    Ok(refused)
}

// Every path of a `git diff --raw -z`, and those of them whose words changed: all but a feature's file that went from one of its places to
// another as it was, the same blob taken away at one and added at the other.
pub(super) fn changed(raw: &str) -> (Vec<String>, BTreeSet<String>) {
    // `:<mode> <mode> <blob> <blob> <status>`, then the path
    let mut parts = raw.split('\0');
    let mut all: Vec<(&str, [&str; 2])> = Vec::new();
    while let (Some(head), Some(path)) = (parts.next(), parts.next()) {
        let mut words = head.split(' ').skip(2);
        let blobs = [(); 2].map(|()| words.next().unwrap_or_default());
        all.push((path, blobs));
    }
    // of one file at its two places, each has the other's blob on its other side
    let sides: BTreeSet<_> = all
        .iter()
        .filter_map(|(p, blobs)| Some((spec_dir::feature_of(p)?, *blobs)))
        .collect();
    let moved = |p: &str, [was, now]: [&str; 2]| {
        spec_dir::feature_of(p).is_some_and(|f| was != now && sides.contains(&(f, [now, was])))
    };
    let edited = all.iter().filter(|(p, blobs)| !moved(p, *blobs));
    let edited = edited.map(|(p, _)| (*p).to_owned()).collect();
    (all.iter().map(|(p, _)| (*p).to_owned()).collect(), edited)
}

// The refusals `tip..to` brings by changing the ledger's rulings, or a file the notes or the ledger points at, neither of those two
// changed: the check reads the quoted words there. What it refuses at `tip` already is left out.
fn pointed_at(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let args = [
        "diff",
        "--no-renames",
        "--no-abbrev",
        "--raw",
        "-z",
        tip,
        to,
    ];
    let raw = super::must_raw(tree, &args)?;
    let (paths, edited) = changed(&raw);
    let ruled = paths.iter().any(|p| p == RULINGS);
    if !ruled
        && !super::whole::named(
            tree,
            to,
            &paths,
            Moved::ByNumber(&edited),
            &[NOTES, PARTS, LEDGER],
        )?
    {
        return Ok(Vec::new());
    }
    let found = judged(tree, tip, to)?;
    if found.is_empty() {
        return Ok(found);
    }
    Ok(introduced(found, &judged(tree, tip, tip)?))
}

// The refusal of a notes part `to` changes that the carry's merge by item (`land_carry`'s `carry/notes.rs`) would not carry as it
// stands: merged with itself, it must be itself. None for any other path. Asked here, the filing that broke the part is refused within
// seconds, not a promotion after its whole run.
fn carried(path: &str, text: &str) -> Option<String> {
    if !is_notes_part(path) {
        return None;
    }
    notes_hold_themselves(text).err().map(|why| {
        format!("{path}: {why} - the carry's merge by item would not carry it as it stands - an id held twice: give each item its own; a part merged otherwise is the carry's fault, filed by make task-add - then run make file-staged again")
    })
}

// The texts of the notes, their ledger and its rulings at `to`, and of each document they name, by their paths there (`at`), read by two
// git processes: the ledger's rows quote some hundreds of files.
fn quoted(
    tree: &Path,
    to: &str,
    files: &Files,
    at: &dyn Fn(&str) -> String,
) -> HashMap<String, Option<String>> {
    let read = |paths: BTreeSet<String>| -> HashMap<String, Option<String>> {
        let named: Vec<String> = paths.iter().map(|p| format!("{to}:{p}")).collect();
        let texts = cat_blobs(tree, &named).into_iter().map(Some);
        paths.into_iter().zip(texts).collect()
    };
    let own = [NOTES, LEDGER, RULINGS].map(str::to_owned);
    let own = own.into_iter().filter(|p| files.has(p));
    let mut out = read(own.chain(files.under(PARTS)).collect());
    let word = |c: char| !(c.is_ascii_alphanumeric() || "_./-".contains(c));
    let named: BTreeSet<String> = out
        .values()
        .flatten()
        .flat_map(|text| text.split(word))
        .filter(|w| w.ends_with(".md"))
        .map(at)
        .filter(|p| files.has(p))
        .collect();
    out.extend(read(named));
    out
}

// The refusals of `to`, judged whatever `tip..to` changes: a commit with the notes held back holds the tip's own notes and ledger, and a
// file the filing removes can leave those pointing at nothing.
pub fn judged(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let files = Files::of(tree, to)?;
    let homes = lookup::features(At::Rev(tree, to), Which::All).unwrap_or_default();
    // a feature's file by its number, `F498/request.md`, where the commit has the feature
    let at = |p: &str| match in_numbered(p) {
        Some(_) => spec_dir::placed(&homes, p),
        None => p.to_owned(),
    };
    // each file once, whatever the rows that quote it
    let texts = RefCell::new(quoted(tree, to, &files, &at));
    let read = |p: &str| {
        let p = at(p);
        let kept = texts.borrow().get(&p).cloned();
        kept.unwrap_or_else(|| {
            let text = show(tree, to, &p);
            texts.borrow_mut().insert(p, text.clone());
            text
        })
    };
    let exists = |p: &str| files.holds(&at(p));
    let base = show(tree, tip, LEDGER);
    Ok(judge(
        &Tree {
            read: &read,
            exists: &exists,
        },
        base.as_deref(),
    )
    .problems)
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.asked_at_filing
// The notes' and ledger's files `tip..merged` changes, each held back beside `dirs`, the feature directories the filing holds. It is
// asked where `refused` - this check's refusals of the commit with those directories held - came only of that hold, so that a note or a
// row whose pointer reaches a held directory waits with it, and the next filing files both.
pub(super) fn pointing(
    tree: &Path,
    tip: &str,
    merged: &str,
    dirs: &[super::held::Held],
    refused: &[String],
) -> Result<Vec<super::held::Held>, String> {
    let changed = super::must(
        tree,
        &[
            "diff",
            "--name-only",
            tip,
            merged,
            "--",
            NOTES,
            PARTS,
            LEDGER,
        ],
    )?;
    let into = dirs
        .iter()
        .map(|h| h.dir.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let why = format!(
        "a note or ledger row points into {into}, held back - filed with it; judged without it: {}",
        refused.join("; ")
    );
    Ok(changed
        .lines()
        .map(|dir| super::held::Held {
            dir: dir.to_owned(),
            why: why.clone(),
        })
        .collect())
}
