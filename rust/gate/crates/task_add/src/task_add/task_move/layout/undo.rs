// THE WAY BACK, `make specs-move UNDO=1`: each feature's directory to `specs/` again, where every tool looked before the move, with nothing
// done since the move lost. It undoes the folders alone. A task stays the file it became, in its feature's `tasks/` or as a standalone
// task: tasks filed since are files of the same form, those worked since have changed theirs, and the tools read both beside the old
// layout, as they did before the move. So it works whatever was done meanwhile, until the reading of the old layout is taken out (498
// T14). References are numbers, which the lookup follows in either layout. It is left staged, as the move is, and put onto both branches
// the same way.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::lookup::{self, At, Which};
use l7r_records::features::task_view;

use super::{at, empties_out, git, open_ids};
use crate::{reply, Reply};

// Every open task of the tree at `root`, `498 T12` or `S5`.
fn open_tasks(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    for home in lookup::features(At::Tree(root), Which::Open)? {
        let ids = open_ids(&root.join(&home.path)).into_iter();
        out.extend(ids.map(|id| format!("{} {id}", home.name)));
    }
    let home = root.join(lookup::home(At::Tree(root), lookup::Kind::Standalone)?);
    let alone = task_view::of_dir(&home);
    let alone = alone.iter().filter(|f| f.open).map(task_view::own_id);
    out.extend(alone.map(str::to_owned));
    Ok(out)
}

// The undoing of the tree at `root`, left staged: how many features went back, and the open tasks.
fn undone(root: &Path) -> Result<(usize, usize), String> {
    if !git(root, &["status", "--porcelain"])?.is_empty() {
        return Err("refused, nothing written - the tree holds changes that are not committed: commit them or take them out".to_owned());
    }
    empties_out(root)?;
    let homes = lookup::features(At::Tree(root), Which::All)?;
    let moved: Vec<_> = homes.iter().filter(|h| h.folder.is_some()).collect();
    if moved.is_empty() {
        return Err("refused, nothing written - no feature stands in specs/open/ or specs/closed/: there is no move to undo".to_owned());
    }
    let before = open_tasks(root)?;
    for home in &moved {
        let to = root.join("specs").join(&home.name);
        if to.exists() {
            return Err(format!(
                "stopped: {} stands beside {}. `git reset --hard` puts the tree back; make them one, then run it again",
                to.display(),
                home.path
            ));
        }
        at(&to, std::fs::rename(root.join(&home.path), &to))?;
    }
    // a folder left empty goes, one that holds the standalone tasks stays
    for folder in ["open/features", "open", "closed/features", "closed"] {
        std::fs::remove_dir(root.join("specs").join(folder)).ok();
    }
    git(root, &["add", "-A", "--", "specs"])?;
    let after = open_tasks(root)?;
    let lost: Vec<&str> = before.difference(&after).map(String::as_str).collect();
    if !lost.is_empty() {
        return Err(format!(
            "stopped: open before and not after: {}. `git reset --hard` puts the tree back",
            lost.join(", ")
        ));
    }
    Ok((moved.len(), after.len()))
}

// `make specs-move UNDO=1` in the tree at `root`.
pub(super) fn cli(root: &Path) -> Reply {
    match undone(root) {
        Ok((features, tasks)) => reply(
            format!("specs-move: undone: {features} features are in specs/ again and {tasks} open tasks stand, each a file of its own as the move or its filing made it; staged and not committed: commit it, then make specs-move PUT=1\n"),
            String::new(),
            0,
        ),
        Err(why) => reply(String::new(), format!("specs-move: undo {why}\n"), 2),
    }
}
