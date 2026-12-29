// The two tables: which answers a dirty file mixes, and that the scan asks both.

use l7r_gate_core::build::{mixed, runs_in};
use serde_json::json;

use super::{scan, CLAIMS, CLAIMS_BESIDE, CLAIMS_ROOTS, RECORD, RECORD_BESIDE, RECORD_ROOTS};

// A record answer is not mixed by the claims crate's code or a Markdown document, and is by the bundle crate's. Of the gate's programs and
// the map project's packages, only those that record an answer or hand its verb on mix it.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.foreign_build_reasked.
#[test]
fn a_dirty_file_mixes_only_the_answers_its_code_can_run_in() {
    let claims = "rust/gate/crates/claims/src/claims/index.rs";
    let check = "rust/gate/crates/bundle/src/record/bundle/check.rs";
    for (path, record, in_claims) in [
        (claims, false, true),
        (
            "rust/gate/crates/claims/src/claims/commands/tests.rs",
            false,
            true,
        ),
        ("rust/gate/CLAUDE.md", false, false),
        ("rust/gate/crates/owed/NOTES.md", true, true),
        ("rust/gate/crates/claims/NOTES.md", false, true),
        ("rust/gate/crates/claims/CLAUDE.md", false, false),
        ("rust/gate/crates/owed/CLAUDE.md", false, false),
        ("docs/guards.md", false, false),
        (check, true, false),
        ("rust/gate/crates/owed/src/record/owed/tests.rs", true, true),
        (
            "rust/gate/crates/record/src/record/apply_edits.rs",
            true,
            false,
        ),
        (
            "rust/gate/crates/record/src/record/html5_entities.tsv",
            true,
            true,
        ),
        ("rust/gate/crates/round_marks/src/lib.rs", true, false),
        ("rust/gate/crates/tree/src/delta.rs", false, true),
        ("rust/gate/crates/corex/src/lib.rs", false, false),
        ("rust/gate/src/lib.rs", true, true),
        ("rust/guard/shared/base/src/difflib.rs", true, true),
        ("rust/guard/src/main.rs", false, false),
        ("rust/gate/programs/rest/src/lib.rs", true, true),
        ("rust/gate/programs/common/src/lib.rs", true, true),
        ("rust/gate/programs/land/src/lib.rs", false, false),
        ("rust/gate/programs/land/Cargo.toml", true, true),
        ("rust/maps/record/src/attempts.rs", true, true),
        ("rust/maps/bundles/src/lib.rs", true, false),
        ("rust/maps/commands/src/lib.rs", true, false),
        ("rust/maps/landing/src/lib.rs", false, true),
        ("rust/maps/guards/src/lib.rs", false, false),
        ("rust/maps/guards/Cargo.toml", true, true),
        ("rust/gate/crates/claims/Cargo.toml", true, true),
        ("rust/guard/Cargo.toml", true, true),
        ("rust/gate/Cargo.toml", true, true),
        ("rust/Cargo.lock", true, true),
        (".cargo/config.toml", true, true),
        ("rust/gate/x.rs", true, true),
    ] {
        assert_eq!((path, runs_in(path, RECORD)), (path, record));
        assert_eq!((path, runs_in(path, CLAIMS)), (path, in_claims));
    }
    let build =
        json!({"commit": "c1", "dirty": {claims: "b1", "rust/gate/CLAUDE.md": "b2", check: "b3"}});
    let mut other = |_: &str, _: &str, _: &str| false;
    assert_eq!(
        mixed(Some(&build), RECORD, &mut other),
        vec![check.to_owned()]
    );
    assert_eq!(
        mixed(Some(&build), CLAIMS, &mut other),
        vec![claims.to_owned()]
    );
}

// Would catch a table the scan leaves out: over an empty tree each table's every entry but its roots and those beside is reached by
// nothing. The real tree is asked by `make static` (`check tree-scans`).
#[test]
fn the_scan_holds_both_tables_to_the_tree() {
    let dir = l7r_gate_core::checks::scratch("build-closure-scan");
    let said = scan(dir.path());
    let unreached = |table: &[&str], roots: &[&str], beside: &[&str]| {
        let named = |e: &&&str| !roots.contains(*e) && !beside.contains(*e);
        table.iter().filter(named).count()
    };
    let record = unreached(RECORD, RECORD_ROOTS, RECORD_BESIDE);
    assert!(record > 0 && said[0].contains("is in the table and no Cargo.toml of"));
    assert_eq!(
        said.len(),
        record + unreached(CLAIMS, CLAIMS_ROOTS, CLAIMS_BESIDE)
    );
}
