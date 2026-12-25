// A repository with a switch record, for the sampler's tests of a setting.
//
// NOT `l7r_lane_facts`' OWN HELPER: it stands behind that library's `test-env`, which turns on the base's. Named by this one crate of the
// gate, it reached every crate of a joined build, and each crate's own ask then compiled the base and all above it again: 28 minutes
// of one batch on 2026-12-25.
//
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set

use std::path::{Path, PathBuf};

use l7r_base::tempdir::Held;
use serde_json::Value;

// The checkout, its git common directory in it, and the coordinator's tree, the record's home.
pub(in crate::measure::sampler) struct Repo {
    _checkout: Held<PathBuf>,
    coordinator: PathBuf,
}

impl Repo {
    pub(in crate::measure::sampler) fn path(&self) -> &Path {
        &self.coordinator
    }
}

// A repository whose record is `record`, and the git common directory every reader is given.
pub(in crate::measure::sampler) fn recorded(name: &str, record: &Value) -> (Repo, PathBuf) {
    let checkout = l7r_base::testkit::new_layout(name, true);
    let common = checkout.join(".git");
    let coordinator = checkout.join(".worktrees/coordinator");
    write(&coordinator, &record.to_string());
    let repo = Repo {
        _checkout: checkout,
        coordinator,
    };
    (repo, common)
}

// The record of the tree `clone` written as `body`.
pub(in crate::measure::sampler) fn write(clone: &Path, body: &str) {
    let file = clone.join(l7r_lane_facts::switches::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, body).unwrap();
}
