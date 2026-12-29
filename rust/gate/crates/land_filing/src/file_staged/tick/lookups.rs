// The lookups a filed tick makes standalone, and what that move wrote for the tick's one commit.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.lookup_let_go

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_task_add::task_add::lookups::Letting;
use karo_gate_task_tick::tick::leaving::{Leaving, Lookups};

use super::must;

// The move of a feature's last lookups, noting what it wrote for the tick's commit: the standalone tasks, the task map, a ruling copied. They
// stand outside the feature's directory, among files the session may have edited.
pub(super) struct Moving<'a> {
    letting: Letting<'a>,
    // from the root
    wrote: RefCell<Vec<String>>,
}

impl<'a> Moving<'a> {
    pub(super) fn new(letting: Letting<'a>) -> Self {
        Self {
            letting,
            wrote: RefCell::default(),
        }
    }

    // What the moves asked for so far wrote.
    pub(super) fn wrote(&self) -> Vec<String> {
        self.wrote.borrow().clone()
    }
}

impl Lookups for Moving<'_> {
    fn leaving(&self, dir: &Path, task: &str) -> Result<Leaving, String> {
        self.letting.leaving(dir, task)
    }

    fn let_go(&self, dir: &Path, task: &str) -> Result<String, String> {
        let before = uncommitted(self.letting.tree)?;
        let said = self.letting.let_go(dir, task)?;
        let after = uncommitted(self.letting.tree)?.into_iter();
        let new = after.filter(|(path, bytes)| before.get(path) != Some(bytes));
        self.wrote.borrow_mut().extend(new.map(|(path, _)| path));
        Ok(said)
    }
}

// Each path under `specs/` of the tree at `root` that differs from its HEAD, a new file's too, with its bytes; none for one taken away.
fn uncommitted(root: &Path) -> Result<BTreeMap<String, Option<Vec<u8>>>, String> {
    let changed = [
        "diff",
        "HEAD",
        "--no-renames",
        "--name-only",
        "-z",
        "--",
        "specs",
    ];
    let new = [
        "ls-files",
        "--others",
        "--exclude-standard",
        "-z",
        "--",
        "specs",
    ];
    let named = must(root, &changed)? + "\0" + &must(root, &new)?;
    let paths = named.split('\0').map(str::trim).filter(|p| !p.is_empty());
    Ok(paths
        .map(|p| (p.to_owned(), std::fs::read(root.join(p)).ok()))
        .collect())
}
