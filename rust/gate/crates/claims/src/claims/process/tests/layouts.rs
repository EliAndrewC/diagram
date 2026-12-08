//! A new-layout ident's process claims (feature 483 T01; spec US3 scenario 4, SC-006; plan D3): fingerprinted on its CLAUDE.md's and
//! why.md's blocks in that order, folded as decision.md's are; the judging bundle copying both under `idents/<IDENT>/`; the triage
//! bundle naming both and showing a why.md block's change.

use std::path::Path;

use super::{has, run, P, RESEARCH_INDEX};
use crate::claims::tests::fixture_with;
use crate::claims::units::{section_blocks, sha};
use crate::record::testkit::put;

const CARD: &str =
    "# NEW_RULE - builders wait four minutes\n\nThe rule: builders wait four minutes.\n";
const WHY: &str = "Load this file when: changing, disputing or re-measuring the rule.\n\nThe wait was measured.\n";
const KEY: &str = "rust/gate/src/new.rs::WAIT#NEW_RULE";

fn world(tag: &str) -> l7r_shared::tempdir::TempDir {
    fixture_with(tag, &|root: &Path| {
        put(
            root,
            "rust/gate/src/new.rs",
            &format!("//! The rule.\n\n// {P} NEW_RULE\npub const WAIT: u32 = 4;\n"),
        );
        put(root, "docs/process/NEW_RULE/CLAUDE.md", CARD);
        put(root, "docs/process/NEW_RULE/why.md", WHY);
        put(
            root,
            "docs/process/NEW_RULE/ident.json",
            "{\"label\": \"MEASURED\"}\n",
        );
        put(root, "docs/generated/claims-index.json", RESEARCH_INDEX);
    })
}

fn record(root: &Path, out: &Path, reply: &str) {
    put(root, "reply.txt", reply);
    let (code, said) = run(
        root,
        &[
            "record",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &root.join("reply.txt").to_string_lossy(),
        ],
    );
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_new_layout_ident_is_fingerprinted_and_bundled_on_its_card_and_its_why() {
    let root = world("process-new-layout");
    let out = root.join("b1");
    let (code, said) = run(
        &root,
        &["bundle", "--owed", "--out", &out.to_string_lossy()],
    );
    assert_eq!(code, 0, "{said}");
    for (name, text) in [("CLAUDE.md", CARD), ("why.md", WHY)] {
        assert_eq!(
            std::fs::read_to_string(out.join("idents/NEW_RULE").join(name)).unwrap(),
            text
        );
    }
    assert!(!out.join("idents/NEW_RULE/decision.md").exists());
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    assert!(!manifest.contains("No `decision.md`"), "{manifest}");
    record(
        &root,
        &out,
        &format!("VERDICT {KEY} IN-STEP - four minutes\n"),
    );
    let index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(super::super::INDEX)).unwrap())
            .unwrap();
    let want: Vec<String> = section_blocks(CARD)
        .into_iter()
        .chain(section_blocks(WHY))
        .map(|b| sha(&b))
        .collect();
    assert!(want.len() >= 2, "{want:?}");
    assert_eq!(
        index[KEY]["pages"]["NEW_RULE"]["blocks"],
        serde_json::json!(want)
    );
    assert!(run(&root, &["owed"]).1.contains("no process claim is owed"));

    put(
        &root,
        "docs/process/NEW_RULE/why.md",
        &WHY.replace("measured", "guessed"),
    );
    let said = run(&root, &["owed"]).1;
    has(&said, &format!("triage           {KEY}"));
    let tri = root.join("t1");
    let (code, said) = run(&root, &["triage", "--out", &tri.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    let manifest = std::fs::read_to_string(tri.join("MANIFEST.md")).unwrap();
    has(
        &manifest,
        "## NEW_RULE (`docs/process/NEW_RULE/CLAUDE.md`, `docs/process/NEW_RULE/why.md`)",
    );
    has(&manifest, "### Removed blocks\n\n- The wait was measured.");
    has(
        &manifest,
        "### New or changed blocks\n\n- The wait was guessed.",
    );
    assert!(!manifest.contains("- The rule: builders"), "{manifest}");
}

#[test]
fn an_old_layout_ident_is_read_as_before_and_a_mix_is_read_as_old() {
    let root = world("process-mixed-layout");
    put(
        &root,
        "docs/process/NEW_RULE/decision.md",
        "# Decided\n\nFour minutes.\n",
    );
    let out = root.join("b1");
    let (code, said) = run(
        &root,
        &["bundle", "--owed", "--out", &out.to_string_lossy()],
    );
    assert_eq!(code, 0, "{said}");
    assert!(out.join("idents/NEW_RULE/decision.md").is_file());
    assert!(!out.join("idents/NEW_RULE/CLAUDE.md").exists());
    assert!(!out.join("idents/NEW_RULE/why.md").exists());
}
