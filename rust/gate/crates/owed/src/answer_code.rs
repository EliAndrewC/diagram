// The code that can run in a recorded answer, one table a kind of answer: `l7r_gate_core::build` judges by it whether an uncommitted file of
// the build that answered could have touched the answer. A new path dependency of a table's roots is added to that table, or the scan
// `build-closure` of the map project's `check tree-scans` is red.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.foreign_build_reasked

use std::path::Path;

use l7r_gate_core::build::closure::gaps;

// A RECORD answer (`record-checked`, `apply-edits`, the modal triage; its bundle `check-bundle`'s or `modal-bundle`'s): the
// `owed` crate records and triages, the `bundle` crate builds the bundle, and their path dependencies are what they call.
// `rust/gate/src` hands the verb to `rust/gate/programs/rest`, which starts `rust/maps/commands` for `record`, a program by
// `rust/gate/programs/common`, and `rust/maps/bundles` answers the units of a round the arbiter accepted (`accept-round`); the `record` crate dispatches each of its verbs, and holds `apply_edits` and the entity table `rust/guard/shared`
// includes. The `record` crate's other dependencies (such as archive, downloads and pages) serve other verbs and are left out.
pub const RECORD: &[&str] = &[
    "rust/gate/crates/bundle",
    "rust/gate/crates/core",
    "rust/gate/crates/owed",
    "rust/gate/crates/pool",
    "rust/gate/crates/record",
    "rust/gate/crates/registry",
    "rust/gate/crates/research",
    "rust/gate/crates/round_marks",
    "rust/gate/programs/common",
    "rust/gate/programs/rest",
    "rust/gate/src",
    "rust/guard/shared/base",
    "rust/guard/shared/check_rounds",
    "rust/guard/shared/event_log",
    "rust/guard/shared/git_seam",
    "rust/guard/shared/hooks",
    "rust/guard/shared/lane_facts",
    "rust/guard/shared/os",
    "rust/guard/shared/project",
    "rust/guard/shared/records",
    "rust/guard/shared/text",
    "rust/guard/shared/tree_walk",
    "rust/maps/bundles",
    "rust/maps/commands",
    "rust/maps/record",
];
// The crates [`RECORD`] is the path-dependency closure of; what it holds beside that closure is [`RECORD_BESIDE`].
pub const RECORD_ROOTS: &[&str] = &["rust/gate/crates/bundle", "rust/gate/crates/owed"];
// [`RECORD`]'s entries no `Cargo.toml` of its roots names: those that hand the verb on, or ask for the answer themselves.
pub const RECORD_BESIDE: &[&str] = &[
    "rust/gate/crates/record",
    "rust/gate/programs/common",
    "rust/gate/programs/rest",
    "rust/gate/src",
    "rust/maps/bundles",
    "rust/maps/commands",
];

// A CLAIMS answer (a triage clear; its bundle is the claims crate's own): the `claims` crate and its path dependencies,
// `rust/gate/src` and the programs `rest`, `common` and `rust/maps/landing` (its `claims`), which hand the verb on, and the one file of the `record` crate that `rust/guard/shared` includes.
pub const CLAIMS: &[&str] = &[
    "rust/gate/crates/claims",
    "rust/gate/crates/comments",
    "rust/gate/crates/core",
    "rust/gate/crates/owed",
    "rust/gate/crates/plan",
    "rust/gate/crates/process_claims",
    "rust/gate/crates/record/src/record/html5_entities.tsv",
    "rust/gate/crates/registry",
    "rust/gate/crates/research",
    "rust/gate/crates/reviews",
    "rust/gate/crates/tree",
    "rust/gate/programs/common",
    "rust/gate/programs/rest",
    "rust/gate/src",
    "rust/guard/shared/base",
    "rust/guard/shared/check_rounds",
    "rust/guard/shared/git_seam",
    "rust/guard/shared/hooks",
    "rust/guard/shared/lane",
    "rust/guard/shared/lane_facts",
    "rust/guard/shared/os",
    "rust/guard/shared/project",
    "rust/guard/shared/records",
    "rust/guard/shared/text",
    "rust/guard/shared/tree_walk",
    "rust/maps/landing",
    "rust/maps/record",
];
// The crate [`CLAIMS`] is the path-dependency closure of.
pub const CLAIMS_ROOTS: &[&str] = &["rust/gate/crates/claims"];
// [`CLAIMS`]'s entries no `Cargo.toml` of its root names: those that hand the verb on, and the file included from outside
// the closure.
pub const CLAIMS_BESIDE: &[&str] = &[
    "rust/gate/crates/record/src/record/html5_entities.tsv",
    "rust/gate/programs/common",
    "rust/gate/programs/rest",
    "rust/gate/src",
    "rust/maps/landing",
];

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
