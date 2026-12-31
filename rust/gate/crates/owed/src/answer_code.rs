// The code that can run in a recorded answer, one table a kind of answer: `karo_gate_core::build` judges by it whether an uncommitted file of
// the build that answered could have touched the answer. The tools' crates stand in no table: this project takes them from the running build,
// which is built from a commit alone, and an uncommitted file is one of this tree. A new path dependency of a table's roots is added to that
// table, or the scan `build-closure` of the map project's `check tree-scans` is red.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.foreign_build_reasked

use std::path::Path;

use karo_gate_core::build::closure::gaps;

// A RECORD answer (`record-checked`, `apply-edits`, the modal triage; its bundle `check-bundle`'s or `modal-bundle`'s): the
// `owed` crate records and triages, the `bundle` crate builds the bundle, and their path dependencies are what they call.
// The gate starts `rust/maps/commands` for `record`, and `rust/maps/bundles` answers the units of a round the arbiter accepted
// (`accept-round`); the `record` crate dispatches each of its verbs, and holds `apply_edits`. The `record` crate's other
// dependencies (such as archive, downloads and pages) serve other verbs and are left out.
pub const RECORD: &[&str] = &[
    "rust/gate/crates/bundle",
    "rust/gate/crates/owed",
    "rust/gate/crates/pool",
    "rust/gate/crates/record",
    "rust/gate/crates/registry",
    "rust/gate/crates/research",
    "rust/maps/bundles",
    "rust/maps/commands",
    "rust/maps/record",
];
// The crates [`RECORD`] is the path-dependency closure of; what it holds beside that closure is [`RECORD_BESIDE`].
pub const RECORD_ROOTS: &[&str] = &["rust/gate/crates/bundle", "rust/gate/crates/owed"];
// [`RECORD`]'s entries no `Cargo.toml` of its roots names: those that hand the verb on, or ask for the answer themselves.
pub const RECORD_BESIDE: &[&str] = &[
    "rust/gate/crates/record",
    "rust/maps/bundles",
    "rust/maps/commands",
];

// A CLAIMS answer (a triage clear; its bundle is the claims crate's own): the `claims` crate and its path dependencies,
// and `rust/maps/landing` (its `claims`), which hands the verb on.
pub const CLAIMS: &[&str] = &[
    "rust/gate/crates/claims",
    "rust/gate/crates/owed",
    "rust/gate/crates/registry",
    "rust/gate/crates/research",
    "rust/maps/landing",
    "rust/maps/record",
];
// The crate [`CLAIMS`] is the path-dependency closure of.
pub const CLAIMS_ROOTS: &[&str] = &["rust/gate/crates/claims"];
// [`CLAIMS`]'s entries no `Cargo.toml` of its root names: the one that hands the verb on.
pub const CLAIMS_BESIDE: &[&str] = &["rust/maps/landing"];

// Both tables held to the tree at `root`, each line of `gaps` with where its table is.
#[must_use]
pub fn scan(root: &Path) -> Vec<String> {
    let record = gaps(root, RECORD, RECORD_ROOTS, RECORD_BESIDE);
    let claims = gaps(root, CLAIMS, CLAIMS_ROOTS, CLAIMS_BESIDE);
    let placed = |line| format!("rust/gate/crates/owed/src/answer_code.rs: {line}");
    record.into_iter().chain(claims).map(placed).collect()
}

#[cfg(test)]
mod tests;
