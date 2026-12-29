// A repository of the develop branch layout with a switch record and a list of knobs, for the tests of every reader of a knob.

use std::path::{Path, PathBuf};

use karo_text::settings_file::SWITCHES;
use serde_json::{Map, Value};

use crate::tempdir::Held;

// Where the readers in `karo_lane_facts`, which stands above this crate, look for the list (`knobs::list::LIST`): its own tests read
// what is written here.
const LIST: &str = ".settings/knobs.json";

// A repository of the develop branch layout: the checkout holding the git common directory, its trees under `.worktrees/`, the
// registry naming the coordinator's tree ([`super::new_layout`]), whose `.settings/switches.toml` is the record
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

// A settings file's text, TOML, of the entries a test gives as JSON; a `body` that is no JSON object stands as it is, a broken file.
#[must_use]
pub fn toml(body: &str) -> String {
    let Ok(all) = serde_json::from_str::<Map<String, Value>>(body) else {
        return body.to_owned();
    };
    let lines = |of: &Map<String, Value>| -> String {
        let plain = of.iter().filter(|(_, v)| !v.is_object());
        plain.map(|(k, v)| format!("{k} = {v}\n")).collect()
    };
    let tables = all.iter().filter_map(|(k, v)| Some((k, v.as_object()?)));
    let tables = tables.map(|(k, of)| format!("[{k}]\n{}", lines(of)));
    lines(&all) + &tables.collect::<String>()
}

// The record of the tree `clone` written as `body`, its entries as JSON ([`toml`]).
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
pub fn write(clone: &Path, body: &str) {
    std::fs::create_dir_all(clone.join(".settings")).unwrap();
    std::fs::write(clone.join(SWITCHES), toml(body)).unwrap();
}

// The list of the repository `t` written as `body`.
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
pub fn listed(t: &Repo, body: &str) {
    std::fs::create_dir_all(t.path().join(".settings")).unwrap();
    std::fs::write(t.path().join(LIST), body).unwrap();
}

// A repository of the new layout with a runner's tree `<tree>` whose build folder is on an external drive that a folder plays, for the
// tests of what a runner does when the drive goes.
pub struct Outside {
    pub repo: Repo,
    pub tree: PathBuf,
    // the build caches' root, for `KARO_BUILDER_CACHE`, and the tree's own folder in it
    pub caches: PathBuf,
    pub cache: PathBuf,
    // the drive's marker file: removed, the drive is away
    pub marker: PathBuf,
}

// [`Outside`] named `name`, its folder's link not yet made.
//
// # Panics
//
// Where the repository cannot be written: a test's setup.
#[must_use]
pub fn outside(name: &str, tree: &str) -> Outside {
    let repo = repo(name);
    // by its real path, as a tree's `.git` file is read
    let top = repo.checkout.canonicalize().unwrap();
    let (at, caches) = (
        top.join(".worktrees").join(tree),
        top.join("l7r-cargo-target"),
    );
    let own = repo.common.join("worktrees").join(tree);
    let ext = top.join("ext");
    for d in [&at, &own, &ext, &caches.join(tree)] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(at.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let held = [("coordinator", repo.path()), (tree, &at)];
    let trees = held.map(
        |(who, t)| serde_json::json!({"tree": t, "feature": "", "tasks": [who], "since": "t"}),
    );
    let pool = serde_json::json!({ "trees": trees });
    std::fs::write(repo.common.join("builder-pool.json"), pool.to_string()).unwrap();
    let rows = serde_json::json!({
        "builds-outside": {"takes": "trees", "default": tree},
        "builds-outside-at": {"takes": "folder", "default": ext},
    });
    std::fs::create_dir_all(repo.path().join(".settings")).unwrap();
    std::fs::write(repo.path().join(LIST), rows.to_string()).unwrap();
    let marker = ext.join(".karo-drive-present");
    std::fs::write(&marker, "").unwrap();
    Outside {
        cache: caches.join(tree),
        tree: at,
        caches,
        marker,
        repo,
    }
}
