// A FEATURE'S DIRECTORY IN THE FOLDER OF ITS STATE: `specs/open/features/` while the state rule (`features::state`) reads it open, and
// `specs/closed/features/` once it reads it closed. Whoever records a close or a reopening calls [`settle`] on what it changed - the tick,
// the hand-in, the filing onto `staging`, an eject - so the move goes in with the record of it and is no step of anyone's (498 FR-012). A
// feature is found by its number (`lookup.rs`), so no reference to it is edited; the md-size baseline and the coverage ledger
// ([`COVERAGE`]) alone name files by path, and their rows go along.
//
// What no change of a feature's own files brings to a move - a state that turns with a record elsewhere, a changed state rule, a file moved
// by hand - [`astray`] finds over the whole tree, and its [`astray::settle`] moves (498 T30).
//
// A feature in the flat layout has no folder to change, and stays where it is until the one move of 498 T13. A task's own file is moved by
// its tick, its withdrawal and its eject (`task_view::close`).
// PROCESS: FEATURE_NAMED_BY_NUMBER.folder_follows_state

use std::collections::BTreeSet;
use std::path::Path;

use super::lookup::{self, At, Folder, Missed};
use super::{archive, spec_dir};

pub mod astray;

// The ledger of the reviewer notes, whose rows name a feature's files by their path.
const COVERAGE: &str = "docs/process/coverage.jsonl";

// Each feature that a path of `changed`, from the root, is in, moved under `root` to the folder of its state where it stands in the
// other, the move staged; a line for each one moved.
//
// # Errors
// A feature whose state cannot be read, one that stands in both folders, or git that cannot move it.
pub fn settle<'p>(
    root: &Path,
    changed: impl IntoIterator<Item = &'p str>,
) -> Result<Vec<String>, String> {
    let names: BTreeSet<&str> = changed
        .into_iter()
        .filter_map(|p| spec_dir::feature_of(p).map(|(name, _)| name))
        .collect();
    let mut said = Vec::new();
    for name in names {
        let found = match lookup::feature(At::Tree(root), name) {
            Ok(found) => found,
            Err(Missed::Nowhere(_)) => continue, // the change took it away
            Err(why) => return Err(why.to_string()),
        };
        let Some(stands) = found.folder else {
            continue;
        };
        let state = folder_of(&super::state(&root.join(&found.path))?);
        if state != stands {
            let to = lookup::features_in(state);
            moved(root, &found.path, &to, &found.name)?;
            said.push(format!(
                "{} is {}, so moved to {to}/",
                found.name,
                state.name()
            ));
        }
    }
    Ok(said)
}

// The folder of a feature whose state is `state`.
fn folder_of(state: &str) -> Folder {
    if state == "closed" {
        Folder::Closed
    } else {
        Folder::Open
    }
}

// The feature directory or the task's file `from`, named `name`, moved into the folder `to`, both from `root`.
fn moved(root: &Path, from: &str, to: &str, name: &str) -> Result<(), String> {
    let new = format!("{to}/{name}");
    std::fs::create_dir_all(root.join(to)).map_err(|e| format!("{to}: {e}"))?;
    let done = archive::io(root, archive::git(root, &["mv", from, &new]))?;
    if done.status.success() {
        archive::size_row::moved(root, from, &new)?;
        return covered(root, from, &new);
    }
    let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
    Err(format!("git mv {from} {new}: {why}"))
}

// The coverage ledger's paths under the directory `from` given under `to`, both from `root`, and the ledger staged; a tree with none, or
// with no such path, is left as it stands.
fn covered(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let at = root.join(COVERAGE);
    let text = std::fs::read_to_string(&at).unwrap_or_default();
    let now = text.replace(&format!("{from}/"), &format!("{to}/"));
    if now == text {
        return Ok(());
    }
    archive::io(&at, std::fs::write(&at, now))?;
    archive::io(root, archive::git(root, &["add", "--", COVERAGE])).map(drop)
}

// [`settle`] of what the tree at `root` changed and has not committed: the plain tick's, which no commit of a tool's follows.
//
// # Errors
// As [`settle`], or git that cannot be run.
pub fn settle_uncommitted(root: &Path) -> Result<Vec<String>, String> {
    let args = ["diff", "--name-only", "--no-renames", "HEAD", "--", "specs"];
    let done = archive::io(root, archive::git(root, &args))?;
    let names = String::from_utf8_lossy(&done.stdout).into_owned();
    settle(root, names.lines())
}

#[cfg(test)]
mod tests;
