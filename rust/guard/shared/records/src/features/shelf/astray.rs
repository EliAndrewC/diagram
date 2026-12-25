// WHAT STANDS IN THE WRONG FOLDER FOR ITS STATE, over the whole tree: a feature under `specs/open/` that the state rule reads closed or
// the other way round, and a task's file among the open ones whose header says it is finished, or among the finished ones with nothing
// that says so.
//
// It is asked of every feature and not of what a change touched, because a state can turn with no change to the feature's files: the one
// box left is the GM's and the close check, which reads records elsewhere, turns; or the state rule itself changes. The push's
// `open-features --check` asks it (`rust/gate/crates/cohort/src/open_features.rs`), which has read every state already. Reading them all
// takes over a minute, so the hand-in and the filing settle what they changed ([`super::settle`]) and not everything.
//
// A task's folder alone is its state to the tools, so its header is the second word it is held to: a tick writes `verify: DONE. ...`, a
// withdrawal `withdrawn: ...`, and an eject takes both away. An open task may have a `verify` of its own, what is to be run.
// PROCESS: FEATURE_NAMED_BY_NUMBER.wrong_folder_refused

use std::collections::BTreeMap;
use std::path::Path;

use super::super::lookup::{self, At, Folder, Which};
use super::super::task_file::{self, Listed, TaskFile};
use super::super::task_view::{BUILT_INSIDE, VERIFY, WITHDRAWN};
use super::super::{features, Feature};
use super::{folder_of, moved};

// How the `verify` a tick writes opens.
const TICKED: &str = "DONE.";

// One feature or task in the wrong folder: where it stands from the root, why that is wrong, and the folder it belongs in, none where it
// stands in both and only a reader can say which copy is right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stray {
    pub at: String,
    pub why: String,
    pub to: Option<String>,
}

// What [`settle`] did: a line for each one moved, and those in both folders, left.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Settled {
    pub moved: Vec<String>,
    pub left: Vec<Stray>,
}

// Every stray under `root`: the tasks, then the features, whose states `listed` has ([`features`]' answer for the same tree).
//
// # Errors
// The spec root unreadable.
pub fn all(root: &Path, listed: &[Feature]) -> Result<Vec<Stray>, String> {
    let mut found = of_tasks(root)?;
    found.extend(of_features(root, listed)?);
    Ok(found)
}

// Each stray moved to the folder of its state, the move staged. The tasks go first, since a feature's state is read from its tasks.
//
// # Errors
// A feature whose state cannot be read, or git that cannot move one.
pub fn settle(root: &Path) -> Result<Settled, String> {
    let mut done = Settled::default();
    put(root, of_tasks(root)?, &mut done)?;
    let listed = features(&root.join(lookup::SPECS))?;
    put(root, of_features(root, &listed)?, &mut done)?;
    Ok(done)
}

fn put(root: &Path, strays: Vec<Stray>, done: &mut Settled) -> Result<(), String> {
    for stray in strays {
        let Some(to) = &stray.to else {
            done.left.push(stray);
            continue;
        };
        let name = stray.at.rsplit('/').next().unwrap_or_default();
        moved(root, &stray.at, to, name)?;
        done.moved
            .push(format!("{} moved to {to}/ ({})", stray.at, stray.why));
    }
    Ok(())
}

// The features of the new layout in the wrong folder; one in the flat layout has none.
fn of_features(root: &Path, listed: &[Feature]) -> Result<Vec<Stray>, String> {
    let stand = lookup::features(At::Tree(root), Which::All)?;
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for f in &stand {
        *places.entry(&f.name).or_default() += 1;
    }
    let mut found = Vec::new();
    // both lists are the lookup's, in its order
    for (f, read) in stand.iter().zip(listed) {
        let Some(folder) = f.folder else {
            continue;
        };
        let state = folder_of(&read.state);
        if places[f.name.as_str()] > 1 {
            found.push(twice(&f.path));
        } else if state != folder {
            let why = if read.why.is_empty() {
                read.state.clone()
            } else {
                format!("{}: {}", read.state, read.why)
            };
            found.push(Stray {
                at: f.path.clone(),
                why,
                to: Some(lookup::features_in(state)),
            });
        }
    }
    Ok(found)
}

fn twice(at: &str) -> Stray {
    Stray {
        at: at.to_owned(),
        why: "in both folders".to_owned(),
        to: None,
    }
}

// The task files in the wrong folder, the standalone ones and each feature's, in either layout of `specs/`.
fn of_tasks(root: &Path) -> Result<Vec<Stray>, String> {
    let at = At::Tree(root);
    let [open, closed] = [Folder::Open, Folder::Closed].map(|f| format!("/{}/", f.name()));
    let mut found = strays(&task_file::listed(at, None)?, |dir, is_open| {
        if is_open {
            dir.replacen(&open, &closed, 1)
        } else {
            dir.replacen(&closed, &open, 1)
        }
    });
    // a feature's stand in its `tasks/` and `tasks/closed/`
    let within = closed.trim_end_matches('/');
    for home in lookup::features(at, Which::All)? {
        let files = task_file::listed(at, Some(&home))?;
        found.extend(strays(&files, |dir, is_open| {
            if is_open {
                format!("{dir}{within}")
            } else {
                dir.trim_end_matches(within).to_owned()
            }
        }));
    }
    Ok(found)
}

// The strays among one home's task files, `across` giving the other folder of the one named, `true` where that is the open one. A file
// that cannot be read as a task says its own fault wherever it is listed.
fn strays(files: &[Listed], across: impl Fn(&str, bool) -> String) -> Vec<Stray> {
    let mut found = Vec::new();
    for file in files {
        let Ok(task) = &file.task else {
            continue;
        };
        if files.iter().filter(|f| f.id() == file.id()).count() > 1 {
            found.push(twice(&file.path));
        } else if let Some(why) = wrong(task, file.open) {
            let dir = file.path.rsplit_once('/').map_or("", |(dir, _)| dir);
            found.push(Stray {
                at: file.path.clone(),
                why: why.to_owned(),
                to: Some(across(dir, file.open)),
            });
        }
    }
    found
}

// Why `task` does not belong where it stands, among the open tasks or not; none where it does.
fn wrong(task: &TaskFile, open: bool) -> Option<&'static str> {
    let field = |key: &str| {
        let found = task.others.iter().find(|(k, _)| k == key);
        found.map(|(_, value)| value.as_str())
    };
    let withdrawn = field(WITHDRAWN).is_some();
    if open {
        let ticked = field(VERIFY).is_some_and(|v| v.starts_with(TICKED));
        return (withdrawn || ticked).then_some("finished, as its header says");
    }
    let finished = withdrawn || field(VERIFY).is_some() || field(BUILT_INSIDE).is_some();
    (!finished).then_some("open: its header has no `verify` or `withdrawn`")
}

#[cfg(test)]
mod tests;
