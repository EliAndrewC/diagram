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

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_core::spec_dir::rel_at;
use l7r_gate_process_checks::checks::process_coverage::{
    judge, Tree, LEDGER, NOTES, PARTS, RULINGS,
};
use l7r_records::features::lookup::in_numbered;

use l7r_gate_checks::checks::introduced;
use l7r_gate_land_carry::carry::{is_notes_part, notes_hold_themselves};

use super::super::unfinished::git;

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

// The refusals `tip..to` brings by changing the ledger's rulings, or a file the notes or the ledger points at, neither of those two
// changed: the check reads the quoted words there. What it refuses at `tip` already is left out.
fn pointed_at(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let args = ["diff", "--no-renames", "--name-only", "-z", tip, to];
    let names = super::must_raw(tree, &args)?;
    let paths = names.split('\0').filter(|p| !p.is_empty());
    let paths: Vec<String> = paths.map(str::to_owned).collect();
    let ruled = paths.iter().any(|p| p == RULINGS);
    if !ruled && !super::whole::named(tree, to, &paths, &[NOTES, PARTS, LEDGER])? {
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

// The refusals of `to`, judged whatever `tip..to` changes: a commit with the notes held back holds the tip's own notes and ledger, and a
// file the filing removes can leave those pointing at nothing.
pub fn judged(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let listed = super::must_raw(tree, &["ls-tree", "-r", "-z", "--name-only", to])?;
    let files: BTreeSet<&str> = listed.split('\0').filter(|p| !p.is_empty()).collect();
    // a feature's file by its number, `F498/request.md`, where the commit has the feature
    let at = |p: &str| match in_numbered(p) {
        Some((number, file)) => format!("{}/{file}", rel_at(tree, to, number)),
        None => p.to_owned(),
    };
    let read = |p: &str| show(tree, to, &at(p));
    let exists = |p: &str| {
        let p = at(p);
        let p = p.as_str();
        files.contains(p)
            || files
                .iter()
                .any(|f| f.strip_prefix(p).is_some_and(|r| r.starts_with('/')))
    };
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
