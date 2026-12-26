// A port of claims end to end, through the commands on a scratch repository: the map is declared, `claims rekey` carries each row onto its
// port, owed a full check, the claims round checks it and the push passes. The gate reads no `.py` unit at the merge base, so the push
// does not refuse a claim on a deleted `.py` unit that nothing accounts for: `claims rekey` alone carries or drops the rows. Each test
// writes its index as a check would have recorded it and makes one or two command calls, which keeps it quick.

use serde_json::{json, Map, Value};

use super::PORTS;
use crate::claims::index::rows_of;
use crate::claims::tests::{claims, fixture_with};
use crate::claims::units::{all_rust_units, doc_units, from_json, Pair, PROCEDURES};
use crate::record::testkit::put;

// The page a research claim points to, built from parts so that this file holds no pointer of its own.
fn span_line() -> String {
    let page = ["research", "questions", "0001-gap.html"].join("/");
    format!("span - {page}: 12 ft")
}

const HELPER: &str = "helper - NONE: plumbing";
const SPAN: &str = "l7r/diagram/m.py::SPAN#span";
const NEW_SPAN: &str = "rust/building_maps/src/lib.rs::SPAN#span";
const NEW_HELPER: &str = "rust/building_maps/src/lib.rs::helper#helper";

fn index(root: &std::path::Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/generated/claims-index.json")).unwrap(),
    )
    .unwrap()
}

// Every claim of the tree recorded IN-STEP, written here without a command: those of the Rust and the procedures and, where `python` is
// set, the rows of the deleted Python's `SPAN` and `helper` as they stood (`core-<qualname>`).
fn recorded(root: &std::path::Path, python: bool) -> Map<String, Value> {
    let mut pairs: Vec<Pair> = all_rust_units(root, "", true).unwrap();
    for &(doc, tops) in PROCEDURES {
        if let Ok(text) = std::fs::read_to_string(root.join(doc)) {
            pairs.extend(
                doc_units(&text, doc, tops)
                    .into_iter()
                    .map(|u| (u, Vec::new())),
            );
        }
    }
    let span = span_line();
    if python {
        for (q, line) in [("SPAN", span.as_str()), ("helper", HELPER)] {
            pairs.push(from_json(
                &json!({"path": "l7r/diagram/m.py", "qualname": q, "kind": "function",
                "claims": [line], "core": format!("core-{q}")}),
            ));
        }
    }
    let cur = rows_of(pairs, &root.join("research/questions")).unwrap();
    cur.iter()
        .map(|r| {
            let row = json!({"code": r.code, "research": r.research, "claim": r.claim.normalized(), "verdict": "IN-STEP"});
            (r.key.clone(), row)
        })
        .collect()
}

// A tree whose Python units `SPAN` and `helper` were checked at its merge base (`at_base` alters the base's rows) and are now ported to
// `rust/building_maps` and deleted.
fn cut(
    tag: &str,
    at_base: &dyn Fn(&std::path::Path, &mut Map<String, Value>),
) -> l7r_os::tempdir::TempDir {
    let span = span_line();
    let root = fixture_with(tag, &|root| {
        let mut rows = recorded(root, true);
        at_base(root, &mut rows);
        put(
            root,
            "docs/generated/claims-index.json",
            &Value::Object(rows).to_string(),
        );
        put(
            root,
            "docs/settings/claims-deferred.json",
            "{\"why\": \"w\", \"units\": [\"l7r/diagram/m.py::helper\"]}\n",
        );
    });
    put(&root, "rust/building_maps/src/lib.rs", &format!("// Research: {span}\npub const SPAN: f64 = 12.0;\n// Research: {HELPER}\npub fn helper() {{}}\n"));
    root
}

fn map(root: &std::path::Path) {
    put(
        root,
        PORTS,
        &json!({"why": "w", "ports": {
            "l7r/diagram/m.py::SPAN": {"to": "rust/building_maps/src/lib.rs::SPAN", "by": "449 T999"},
            "l7r/diagram/m.py::helper": {"to": "rust/building_maps/src/lib.rs::helper", "by": "449 T999"},
        }})
        .to_string(),
    );
}

// The index as `rekey` leaves it: each Python row under its port's key, its code still the Python's, its old key recorded.
fn carried(root: &std::path::Path) {
    let mut rows = index(root).as_object().unwrap().clone();
    for (old, new) in [
        (SPAN, NEW_SPAN),
        ("l7r/diagram/m.py::helper#helper", NEW_HELPER),
    ] {
        let mut row = rows.shift_remove(old).unwrap();
        row["ported"] = json!(old);
        rows.insert(new.to_owned(), row);
    }
    put(
        root,
        "docs/generated/claims-index.json",
        &Value::Object(rows).to_string(),
    );
}

// What the push's claims gate says of the tree: (its refusals, the introduced findings, the pre-existing ones).
fn push(root: &std::path::Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    let pairs = crate::claims::scope::all_units(root, true).unwrap();
    let at = crate::claims::carry::Reading {
        cur: rows_of(pairs, &root.join("research/questions")).unwrap(),
        index: index(root).as_object().unwrap().clone(),
    };
    let (refuse, intro, pre, _) = crate::claims::carry::classified(root, &at).unwrap();
    (refuse, intro, pre)
}

#[test]
fn an_unmapped_deletion_is_no_longer_refused_at_the_push() {
    // the merge base's `.py` units are not read, so nothing tells the push that the unit stood there
    let root = cut("claims-ports-unmapped", &|_, _| {});
    assert!(!push(&root).0.iter().any(|l| l.starts_with("unported")));
}

#[test]
fn the_map_carries_each_row_onto_its_port() {
    let root = cut("claims-ports-carry", &|_, _| {});
    map(&root);
    let got = claims(&root, &["rekey"]);
    assert_eq!(got.code, 0);
    assert!(got
        .stdout
        .contains("claims-rekey: 2 claim row(s) carried to their port"));
    let ix = index(&root);
    assert_eq!(ix[NEW_SPAN]["ported"], SPAN);
    assert!(ix.get(SPAN).is_none());
    assert_eq!(
        std::fs::read_to_string(root.join("docs/settings/claims-deferred.json")).unwrap(),
        "{\n \"why\": \"w\",\n \"units\": [\n  \"rust/building_maps/src/lib.rs::helper\"\n ]\n}\n"
    );
}

#[test]
fn a_carried_row_is_owed_a_full_check() {
    let root = cut("claims-ports-owed", &|_, _| {});
    map(&root);
    carried(&root);
    let got = claims(&root, &["owed"]);
    assert!(got.stdout.contains(&format!(
        "ported           {NEW_SPAN}\nported           {NEW_HELPER}\n"
    )));
}

#[test]
fn a_carried_row_owes_no_triage_a_triage_could_clear() {
    let root = cut("claims-ports-triage", &|_, _| {});
    map(&root);
    carried(&root);
    assert_eq!(
        claims(&root, &["triage"]).stdout,
        "claims-triage: no claim is owed a triage\n"
    );
}

#[test]
fn a_row_without_its_text_is_left_with_its_fix() {
    // its row holds no text, and the merge base's `.py` units, which are not read, cannot give it
    let root = cut("claims-ports-nobase", &|_, rows| {
        rows[SPAN].as_object_mut().unwrap().remove("claim");
    });
    map(&root);
    // and a tree with no deferred list carries none
    std::fs::remove_file(root.join("docs/settings/claims-deferred.json")).unwrap();
    let got = claims(&root, &["rekey"]);
    assert_eq!(got.code, 1);
    assert!(got.stdout.contains("unported: l7r/diagram/m.py::SPAN#span - its claim's text is in neither its index row nor the merge base"));
}

#[test]
fn a_carried_finding_reads_as_pre_existing_and_its_claim_owes_a_check() {
    let root = cut("claims-ports-gate", &|_, rows| {
        rows[SPAN]["verdict"] = json!("DRIFTED");
    });
    map(&root);
    carried(&root);
    let (refuse, _, pre) = push(&root);
    assert!(!refuse.iter().any(|l| l.starts_with("unported")));
    assert!(refuse.contains(&format!("owed (ported): {NEW_SPAN}")));
    assert!(pre
        .iter()
        .any(|l| l.starts_with("DRIFTED") && l.contains(NEW_SPAN)));
}

#[test]
fn a_port_checked_by_its_round_lands() {
    let root = cut("claims-ports-checked", &|_, _| {});
    map(&root);
    // the index as the round leaves it: every claim recorded at its code now, the ported rows keeping their old key
    let mut rows = recorded(&root, false);
    rows[NEW_SPAN]["ported"] = json!(SPAN);
    put(
        &root,
        "docs/generated/claims-index.json",
        &Value::Object(rows).to_string(),
    );
    assert_eq!(push(&root), (Vec::new(), Vec::new(), Vec::new()));
}

#[test]
fn a_second_rekey_finds_nothing_left_to_carry() {
    let root = cut("claims-ports-again", &|_, _| {});
    map(&root);
    carried(&root);
    // the deferred list as it was left
    put(
        &root,
        "docs/settings/claims-deferred.json",
        "{\"why\": \"w\", \"units\": [\"rust/building_maps/src/lib.rs::helper\"]}\n",
    );
    let again = claims(&root, &["rekey"]);
    assert_eq!(
        again.stdout,
        "claims-rekey: 0 claim row(s) carried to the file their unit moved to\n"
    );
}

// The map with both deleted units retired and no port, each naming its own claim's row as the finding against it.
fn retire(root: &std::path::Path) {
    let page = ["research", "questions", "0001-gap.html"].join("/");
    let entry = |finding: &str| json!({"by": "449 T999", "page": page, "why": "the page overrules its rule", "finding": finding});
    put(
        root,
        PORTS,
        &json!({"why": "w", "retired": {"l7r/diagram/m.py::SPAN": entry(SPAN), "l7r/diagram/m.py::helper": entry("l7r/diagram/m.py::helper#helper")}})
            .to_string(),
    );
}

#[test]
fn a_retired_claim_found_drifted_is_dropped_by_rekey_and_lands() {
    let root = cut("claims-ports-retired", &|_, rows| {
        for k in [SPAN, "l7r/diagram/m.py::helper#helper"] {
            rows[k]["verdict"] = json!("DRIFTED");
        }
    });
    retire(&root);
    let got = claims(&root, &["rekey"]);
    assert_eq!(got.code, 0, "{}", got.stdout);
    assert!(got.stdout.contains("claims-rekey: 2 claim row(s) of a retired unit dropped (docs/settings/claims-ports.json's `retired`), its rule overruled by research/questions/0001-gap.html"), "{}", got.stdout);
    let ix = index(&root);
    assert!(ix.get(SPAN).is_none() && ix.get("l7r/diagram/m.py::helper#helper").is_none());
    assert_eq!(
        std::fs::read_to_string(root.join("docs/settings/claims-deferred.json")).unwrap(),
        "{\n \"why\": \"w\",\n \"units\": []\n}\n"
    );
    assert!(!push(&root).0.iter().any(|l| l.starts_with("unported")));
}

#[test]
fn a_retired_claim_found_in_step_is_no_longer_refused_at_the_push() {
    // the refusal needs the merge base's `.py` unit, which is not read; `unported`'s own tests hold its rule
    let root = cut("claims-ports-retired-instep", &|_, _| {});
    retire(&root);
    assert_eq!(claims(&root, &["rekey"]).code, 0);
    assert!(!push(&root).0.iter().any(|l| l.starts_with("unported")));
}

// The map with the deleted `m.py` named as rebuilt by the task `449 T999`, whose block names it on its `old-code:` line, as the module
// `rust/building_maps/src/lib.rs`, from its derivation.
fn rebuild(root: &std::path::Path) {
    let derivation = "specs/open/features/449-x/derivations/T999-m.md";
    put(root, derivation, "# the derivation\n");
    l7r_gate_core::ci::fixtures::task_files(&root.join("specs/open/features/449-x"), format!("# Tasks\n\n- [ ] T999 phase: m - rebuilt\n      derivation: {derivation}\n      old-code: l7r/diagram/*.py\n"));
    put(
        root,
        PORTS,
        &json!({"why": "w", "rebuilt": {"l7r/diagram/m.py": {"by": "449 T999", "as": "rust/building_maps/src/lib.rs", "derivation": derivation}}})
            .to_string(),
    );
}

#[test]
fn a_rebuilt_files_claims_go_once_its_module_is_checked_and_rekey_drops_them() {
    let root = cut("claims-ports-rebuilt", &|_, _| {});
    rebuild(&root);
    // the round has checked the rebuilt module, and the old rows still stand
    let mut rows = index(&root).as_object().unwrap().clone();
    rows.extend(recorded(&root, false));
    put(
        &root,
        "docs/generated/claims-index.json",
        &Value::Object(rows).to_string(),
    );
    // a refusal of the rows not yet dropped would need the merge base's `.py` units, which are not read
    assert!(push(&root).0.is_empty());
    let got = claims(&root, &["rekey"]);
    assert_eq!(got.code, 0, "{}", got.stdout);
    assert!(got.stdout.contains("claims-rekey: 2 claim row(s) of a rebuilt file dropped (docs/settings/claims-ports.json's `rebuilt`), its job rebuilt from specs/open/features/449-x/derivations/T999-m.md"), "{}", got.stdout);
    assert!(index(&root).get(SPAN).is_none());
    assert_eq!(
        std::fs::read_to_string(root.join("docs/settings/claims-deferred.json")).unwrap(),
        "{\n \"why\": \"w\",\n \"units\": []\n}\n"
    );
    assert_eq!(push(&root), (Vec::new(), Vec::new(), Vec::new()));
}
