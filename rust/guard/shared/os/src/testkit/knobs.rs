// A repository of the develop branch layout with a switch record and a list of knobs, for the tests of every reader of a knob.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::tempdir::Held;

// Where the readers in `l7r_lane_facts`, which stands above this crate, look for the record (`switches::FILE`) and the list
// (`knobs::list::LIST`): its own tests read what is written here.
const FILE: &str = "docs/settings/switches.json";
const LIST: &str = "docs/settings/knobs.json";

// A repository of the develop branch layout: the checkout holding the git common directory, its trees under `.worktrees/`, the
// registry naming the coordinator's tree ([`super::new_layout`]), whose `docs/settings/switches.json` is the record
// every reader reads.
pub struct Repo {
    pub checkout: Held<PathBuf>,
    pub common: PathBuf,
    coordinator: PathBuf,
}

impl Repo {
    // The record's home, the coordinator's tree: where a knob is read, set and shown.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.coordinator
    }
}

// A repository of the new layout with no record.
#[must_use]
pub fn repo(name: &str) -> Repo {
    let checkout = super::new_layout(name, true);
    let common = checkout.join(".git");
    let coordinator = checkout.join(".worktrees/coordinator");
    Repo {
        checkout,
        common,
        coordinator,
    }
}

// A repository of the new layout whose record is `record`; the git common directory every reader is given.
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
#[must_use]
pub fn recorded(name: &str, record: &Value) -> (Repo, PathBuf) {
    let t = repo(name);
    write(t.path(), &record.to_string());
    let common = t.common.clone();
    (t, common)
}

// The record of the tree `clone` written as `body`.
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
pub fn write(clone: &Path, body: &str) {
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    std::fs::write(clone.join(FILE), body).unwrap();
}

// The list of the repository `t` written as `body`.
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
pub fn listed(t: &Repo, body: &str) {
    std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
    std::fs::write(t.path().join(LIST), body).unwrap();
}
