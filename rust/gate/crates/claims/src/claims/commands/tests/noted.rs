//! A claims note kept in the feature its claims round names (477 T36): `make claims-checked F=449` ran with `make claim` pointing
//! the tree at 479 kept impl-drift's note on 449's claims in `specs/479-process-idents/noted.jsonl`.

use super::{claims, fixture, owed_units, put, reply};

#[test]
fn a_note_is_kept_in_the_feature_named_never_the_active_one() {
    let root = fixture("claims-cmd-noted");
    owed_units(&root);
    for d in ["specs/449-rust", "specs/479-idents"] {
        put(&root, &format!("{d}/tasks.md"), "- [ ] T01 x\n");
    }
    put(
        &root,
        ".specify/feature.json",
        "{\"feature_directory\": \"specs/479-idents\"}",
    );
    let out = root.join("b");
    let o = out.to_string_lossy().into_owned();
    let units = "rust/phases/src/owed.rs::TABLE#table";
    assert_eq!(
        claims(&root, &["bundle", "--units", units, "--out", &o]).code,
        0
    );
    let r = reply(&root, "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n\nNOTED, NOT FILED\n- rust/phases/src/owed.rs | TABLE | the claim's words and the page's differ; the map is the same\n");
    let got = claims(
        &root,
        &["record", "--bundle", &o, "--reply", &r, "--feature", "449"],
    );
    assert!(
        got.stdout.contains("kept in specs/449-rust/noted.jsonl"),
        "{}{}",
        got.stdout,
        got.stderr
    );
    assert!(root.join("specs/449-rust/noted.jsonl").is_file());
    assert!(!root.join("specs/479-idents/noted.jsonl").exists());
    // a feature no directory holds is refused before anything is recorded
    let got = claims(
        &root,
        &["record", "--bundle", &o, "--reply", &r, "--feature", "998"],
    );
    assert_eq!(got.code, 2, "{}", got.stdout);
    assert!(
        got.stderr.contains("F=998 names no feature"),
        "{}",
        got.stderr
    );
    // none named: the active feature's, as before
    put(&root, "rust/phases/src/owed.rs", "//! Research:\n//!     plumbing - NONE\n\n/// Research: table - research/questions/0001-gap.html: 13 ft\npub const TABLE: u32 = 13;\n");
    let r = reply(&root, "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n\nNOTED, NOT FILED\n- rust/phases/src/owed.rs | TABLE | another note\n");
    let got = claims(&root, &["record", "--bundle", &o, "--reply", &r]);
    assert!(
        got.stdout.contains("kept in specs/479-idents/noted.jsonl"),
        "{}{}",
        got.stdout,
        got.stderr
    );
}
