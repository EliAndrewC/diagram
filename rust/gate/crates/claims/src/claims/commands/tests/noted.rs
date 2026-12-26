// A claims note is kept in the feature its claims round names, never in the one the tree points at: `make claim` can have moved
// the tree to another feature between the bundle and the record.

use super::{claims, fixture, owed_units, put, reply};

#[test]
fn a_note_is_kept_in_the_feature_named_never_the_active_one() {
    let root = fixture("claims-cmd-noted");
    owed_units(&root);
    for d in [
        "specs/open/features/449-rust",
        "specs/open/features/479-idents",
    ] {
        put(&root, &format!("{d}/tasks.md"), "- [ ] T01 x\n");
    }
    put(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/479-idents\"}",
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
        got.stdout
            .contains("kept in specs/open/features/449-rust/noted.jsonl"),
        "{}{}",
        got.stdout,
        got.stderr
    );
    assert!(root
        .join("specs/open/features/449-rust/noted.jsonl")
        .is_file());
    assert!(!root
        .join("specs/open/features/479-idents/noted.jsonl")
        .exists());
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
    // none named, at the record or the bundle: refused, nothing kept, never the active feature
    put(&root, "rust/phases/src/owed.rs", "// Research:\n//     plumbing - NONE\n\n// Research: table - research/questions/0001-gap.html: 13 ft\npub const TABLE: u32 = 13;\n");
    let r = reply(&root, "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n\nNOTED, NOT FILED\n- rust/phases/src/owed.rs | TABLE | another note\n");
    let got = claims(&root, &["record", "--bundle", &o, "--reply", &r]);
    assert_eq!(got.code, 2, "{}{}", got.stdout, got.stderr);
    assert!(got.stderr.contains("no feature named"), "{}", got.stderr);
    assert!(!root
        .join("specs/open/features/479-idents/noted.jsonl")
        .exists());
}

// The bundle records the feature its round is for: `make claims-bundle F=` names it in the MANIFEST, and `make claims-checked`
// reads it there, so a round needs no F= at the record and a `make claim` between the two moves nothing. With none named, the
// MANIFEST names none - never the tree's active feature - and a reply listing notes is refused.
#[test]
fn the_bundle_names_its_feature_and_the_record_reads_it() {
    let root = fixture("claims-cmd-noted-manifest");
    owed_units(&root);
    for d in [
        "specs/open/features/449-rust",
        "specs/open/features/479-idents",
    ] {
        put(&root, &format!("{d}/tasks.md"), "- [ ] T01 x\n");
    }
    let active = |d: &str| {
        put(
            &root,
            ".tooling/feature.json",
            &format!("{{\"feature_directory\": \"specs/open/features/{d}\"}}"),
        );
    };
    active("479-idents");
    let units = "rust/phases/src/owed.rs::TABLE#table";
    let note = "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n\nNOTED, NOT FILED\n- rust/phases/src/owed.rs | TABLE | ";
    // F= at the bundle: its MANIFEST names 449, and the record keeps the note there with no F= of its own
    let named = root.join("named");
    let n = named.to_string_lossy().into_owned();
    let got = claims(
        &root,
        &["bundle", "--units", units, "--out", &n, "--feature", "449"],
    );
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let manifest = std::fs::read_to_string(named.join("MANIFEST.md")).unwrap();
    assert!(
        manifest.contains("\nfeature: 449-rust (named F=)\n"),
        "{manifest}"
    );
    let r = reply(&root, &format!("{note}the first note\n"));
    let got = claims(&root, &["record", "--bundle", &n, "--reply", &r]);
    assert!(
        got.stdout
            .contains("kept in specs/open/features/449-rust/noted.jsonl"),
        "{}{}",
        got.stdout,
        got.stderr
    );
    assert!(!root
        .join("specs/open/features/479-idents/noted.jsonl")
        .exists());
    // F= at the record still wins over the MANIFEST's
    let r = reply(&root, &format!("{note}the second note\n"));
    let got = claims(
        &root,
        &["record", "--bundle", &n, "--reply", &r, "--feature", "479"],
    );
    assert!(
        got.stdout
            .contains("kept in specs/open/features/479-idents/noted.jsonl"),
        "{}{}",
        got.stdout,
        got.stderr
    );
    // none named: the MANIFEST names no feature, never the active one, and a note is refused at the record
    let bare = root.join("bare");
    let b = bare.to_string_lossy().into_owned();
    assert_eq!(
        claims(
            &root,
            &[
                "bundle",
                "--units",
                units,
                "--out",
                &b,
                "--reason",
                "checked again"
            ]
        )
        .code,
        0
    );
    let manifest = std::fs::read_to_string(bare.join("MANIFEST.md")).unwrap();
    assert!(!manifest.contains("\nfeature: "), "{manifest}");
    let r = reply(&root, &format!("{note}the third note\n"));
    let got = claims(&root, &["record", "--bundle", &b, "--reply", &r]);
    assert_eq!(got.code, 2, "{}{}", got.stdout, got.stderr);
    assert!(got.stderr.contains("no feature named"), "{}", got.stderr);
    let kept =
        std::fs::read_to_string(root.join("specs/open/features/479-idents/noted.jsonl")).unwrap();
    assert!(!kept.contains("the third note"), "{kept}");
}

// An F= at the bundle that names no feature is refused, no bundle written.
#[test]
fn a_bundle_naming_no_feature_is_refused() {
    let root = fixture("claims-cmd-noted-gone");
    owed_units(&root);
    put(
        &root,
        "specs/open/features/449-rust/tasks.md",
        "- [ ] T01 x\n",
    );
    let units = "rust/phases/src/owed.rs::TABLE#table";
    let gone = root.join("gone");
    let g = gone.to_string_lossy().into_owned();
    let got = claims(
        &root,
        &[
            "bundle",
            "--units",
            units,
            "--out",
            &g,
            "--feature",
            "998",
            "--reason",
            "checked again",
        ],
    );
    assert_eq!(got.code, 2, "{}", got.stdout);
    assert!(
        got.stderr.contains("F=998 names no feature"),
        "{}",
        got.stderr
    );
    assert!(!gone.exists());
}

// Neither the record's F= nor the bundle's MANIFEST names a feature (a bundle made with no F=, though the tree has an active
// feature): a reply listing a note is refused before anything is recorded, the fix named; one listing none is recorded.
#[test]
fn a_record_no_feature_names_is_refused() {
    let root = fixture("claims-cmd-noted-none");
    owed_units(&root);
    put(
        &root,
        "specs/open/features/479-idents/tasks.md",
        "- [ ] T01 x\n",
    );
    put(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/479-idents\"}",
    );
    let out = root.join("b");
    let o = out.to_string_lossy().into_owned();
    let units = "rust/phases/src/owed.rs::TABLE#table";
    assert_eq!(
        claims(&root, &["bundle", "--units", units, "--out", &o]).code,
        0
    );
    let r = reply(&root, "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n\nNOTED, NOT FILED\n- rust/phases/src/owed.rs | TABLE | a note\n");
    let before = std::fs::read_to_string(root.join("docs/generated/claims-index.json")).ok();
    let got = claims(&root, &["record", "--bundle", &o, "--reply", &r]);
    assert_eq!(got.code, 2, "{}", got.stdout);
    assert!(got.stderr.contains("no feature named"), "{}", got.stderr);
    assert!(
        got.stderr
            .contains("F=<the feature whose claims the round checks>"),
        "{}",
        got.stderr
    );
    assert!(!root
        .join("specs/open/features/479-idents/noted.jsonl")
        .exists());
    assert_eq!(
        std::fs::read_to_string(root.join("docs/generated/claims-index.json")).ok(),
        before
    );
    // a reply keeping no note needs no feature: it is recorded
    let r = reply(
        &root,
        "VERDICT rust/phases/src/owed.rs::TABLE#table IN-STEP - fine [§1]\n",
    );
    let got = claims(&root, &["record", "--bundle", &o, "--reply", &r]);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(!root
        .join("specs/open/features/479-idents/noted.jsonl")
        .exists());
}
