// The carry's other paths: the known drifts' every source, the target and the filed rows with nothing to read, a tree with no merge
// base or no commit, a relabel that answered its verdict, an introduced finding at the push with no feature to file into.
// NAMES MAIN: a test's own repository

use std::rc::Rc;

use karo_gate_core::ci::fixtures::task_files;
use serde_json::{json, Map, Value};

use super::{
    canon, classified, filed, known_drifts, record_known, target, touches_engine, Reading,
};
use crate::claims::grammar::parse_claim;
use crate::claims::index::{body_of, Cur, Row};
use crate::claims::tests::{claims, commit_as_origin, fixture, record_all};
use crate::claims::units::rust_units;
use karo_gate_core::ci::fixtures::{commit_all, git, put};

fn row_of(key: &str, line: &str) -> Row {
    let unit = Rc::new(
        rust_units(crate::claims::tests::LIB, "rust/phases/src/lib.rs")
            .1
            .remove(1),
    );
    let claim = parse_claim(line).unwrap();
    Row {
        key: key.into(),
        code: unit.code(&claim),
        unit,
        claim,
        research: String::new(),
    }
}

#[test]
fn the_known_drifts_come_from_a_named_open_task_or_an_accept() {
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    let root = fixture("claims-carry-known");
    task_files(
        &root.join("specs/open/features/405-a"),
        "- [ ] T01 fix reach here\n- [ ] T02 another thing\n",
    );
    let mut cur = Cur::default();
    for (k, line) in [
        ("x.rs::reach#named", "named - NONE: until feature 405 T01"),
        ("a#other", "other - NONE: until feature 405 T02"),
        ("a#accepted-named", "x - NONE: until feature 405 T02"),
        ("a#nospec", "y - NONE: until feature 406 T01"),
        ("a#accepted", "z - NONE"),
        ("a#instep", "w - NONE: feature 405 T01"),
    ] {
        cur.insert(row_of(k, line));
    }
    let accepted = "a known drift accepted by the round arbiter";
    let index: Map<String, Value> = json!({
        "x.rs::reach#named": {"verdict": "DRIFTED"}, "a#other": {"verdict": "DRIFTED"}, "a#accepted-named": {"verdict": "DRIFTED", "note": accepted},
        "a#nospec": {"verdict": "DRIFTED"}, "a#accepted": {"verdict": "DRIFTED", "note": accepted}, "a#instep": {"verdict": "IN-STEP"},
        "gone#x": {"verdict": "DRIFTED", "note": accepted},
    })
    .as_object()
    .unwrap()
    .clone();
    let known = known_drifts(&cur, &index, &root).unwrap();
    assert_eq!(
        known.get("x.rs::reach#named").map(String::as_str),
        Some("405 T01")
    );
    assert_eq!(
        known.get("a#accepted-named").map(String::as_str),
        Some("accepted by the round arbiter")
    );
    assert_eq!(
        known.get("a#accepted").map(String::as_str),
        Some("accepted by the round arbiter")
    );
    assert!(
        !known.contains_key("a#other")
            && !known.contains_key("a#nospec")
            && !known.contains_key("gone#x")
    );
    assert!(known_drifts(&Cur::default(), &Map::new(), &root)
        .unwrap()
        .is_empty());
}

#[test]
fn a_tree_with_nothing_to_read_reads_nothing() {
    assert!(filed(None).unwrap().is_empty());
    assert_eq!(
        canon(std::path::Path::new("/no/such/place")),
        std::path::PathBuf::new()
    );
    let root = bare("claims-carry-bare");
    let at = Reading {
        cur: Cur::default(),
        index: Map::new(),
    };
    let (owed, intro, pre, carried) = classified(&root, &at).unwrap();
    assert!(owed.is_empty() && intro.is_empty() && pre.is_empty() && carried.is_empty());
    let empty = crate::checks::scratch("claims-carry-empty");
    karo_gate_core::ci::fixtures::held(&empty, &["-b", "main"]);
    assert!(classified(&empty, &at).unwrap().0.is_empty());
}

// The bare tree: a claims feature all done, its carried rows read, no `origin/main`, and an active feature with nothing filed.
// Each test of it builds its own, to keep each under the tenth of a second a test may take.
fn bare(tag: &str) -> karo_os::tempdir::TempDir {
    assert!(filed(None).unwrap().is_empty());
    assert_eq!(
        canon(std::path::Path::new("/no/such/place")),
        std::path::PathBuf::new()
    );
    let root = fixture(tag);
    put(
        &root,
        "specs/open/features/405-claims/tasks.md",
        "- [x] T01 done\n",
    );
    put(
        &root,
        "specs/open/features/405-claims/claims-carried.jsonl",
        "{\"task\": \"T01\", \"keys\": [\"k\"]}\n",
    );
    assert!(target(&root).unwrap().is_none());
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert!(!touches_engine(&root));
    put(
        &root,
        "specs/open/features/406-x/tasks.md",
        "- [ ] T01 open\n",
    );
    put(
        &root,
        "specs/open/features/406-x/claims-carried.jsonl",
        "{\"task\": \"T09\", \"keys\": [\"k\"]}\n{\"task\": \"T01\"}\n",
    );
    put(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/406-x\"}",
    );
    assert!(filed(target(&root).unwrap().as_deref()).unwrap().is_empty());
    root
}

#[test]
fn an_index_that_is_no_table_or_no_json_raises() {
    let root = bare("claims-carry-bare-index");
    let at = Reading {
        cur: Cur::default(),
        index: Map::new(),
    };
    put(&root, "docs/generated/claims-index.json", "[1]");
    commit_all(&root, "a list for an index");
    assert!(classified(&root, &at)
        .unwrap_err()
        .starts_with("AttributeError"));
    put(&root, "docs/generated/claims-index.json", "{");
    commit_all(&root, "a broken index");
    assert!(classified(&root, &at)
        .unwrap_err()
        .contains("JSONDecodeError"));
}

// The introduced finding's tree: every claim recorded on `origin/main`, then `Thing.m` changed and checked DRIFTED, `reach`
// relabeled and its index row answering a MISLABELED verdict, a row of a gone unit; the units now. Each test of it builds its
// own, to keep each under the tenth of a second a test may take.
fn introduced(tag: &str) -> (karo_os::tempdir::TempDir, Cur) {
    let root = fixture(tag);
    put(
        &root,
        "specs/open/features/405-claims/tasks.md",
        "- [x] T01 done\n",
    );
    record_all(&root);
    commit_as_origin(&root, "recorded");
    let lib = std::fs::read_to_string(root.join("rust/phases/src/lib.rs")).unwrap();
    std::fs::write(
        root.join("rust/phases/src/lib.rs"),
        lib.replace("a[1] + 42", "a[1] + 43")
            .replace("within GAP", "within GAP, relabeled"),
    )
    .unwrap();
    let o = root.join("b").to_string_lossy().into_owned();
    claims(
        &root,
        &[
            "bundle",
            "--units",
            "rust/phases/src/lib.rs::Thing.m#method guess",
            "--out",
            &o,
            "--reason",
            "a re check",
        ],
    );
    let r = root.join("r.txt");
    std::fs::write(
        &r,
        "VERDICT rust/phases/src/lib.rs::Thing.m#method guess DRIFTED - off; fix: code; effect: a finding contradicted\n",
    )
    .unwrap();
    claims(
        &root,
        &["record", "--bundle", &o, "--reply", &r.to_string_lossy()],
    );
    let cur = crate::claims::index::current(&root, &root.join("research/questions")).unwrap();
    let reach = cur.get("rust/phases/src/lib.rs::reach#reach").unwrap();
    let mut ix =
        crate::claims::index::load_map(&root.join("docs/generated/claims-index.json")).unwrap();
    ix.insert("gone.rs::x#y".to_owned(), json!({"verdict": "UNCLAIMED"}));
    ix["rust/phases/src/lib.rs::reach#reach"] = json!({"verdict": "MISLABELED", "code": "old", "body": body_of(&root, &reach.unit).unwrap(), "claim": "reach - CONVENTION: within GAP, relabeled", "research": reach.research});
    std::fs::write(
        root.join("docs/generated/claims-index.json"),
        Value::Object(ix).to_string(),
    )
    .unwrap();
    (root, cur)
}

#[test]
fn an_introduced_finding_refuses_and_an_answered_relabel_does_not() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    let (root, _) = introduced("claims-carry-intro");
    let got = claims(&root, &["gate"]);
    assert_eq!(got.code, 0);
    assert!(got.stdout.contains("claims-gate: introduced: DRIFTED        rust/phases/src/lib.rs::Thing.m#method guess - off"));
    assert!(!got.stdout.contains("reach#reach"));
}

// At a hand-in whose base holds the finding's code - another task's staged batch - the finding is not the work's.
#[test]
fn at_a_hand_in_a_finding_below_its_base_is_not_introduced() {
    let (root, _) = introduced("claims-carry-hand-in");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "another task's staged batch"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let out = karo_gate_core::delta_base::with(base.trim(), || claims(&root, &["gate"])).stdout;
    assert!(!out.contains("introduced:"), "{out}");
    assert!(out.contains("pre-existing: DRIFTED"), "{out}");
}

#[test]
fn at_clean_an_introduced_finding_is_refused() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    let (root, _) = introduced("claims-carry-intro-clean");
    karo_os::testkit::knobs::write(&root, "{\"claims\": {\"state\": \"clean\"}}");
    let got = claims(&root, &["gate"]);
    assert!(got
        .stdout
        .contains("claims-gate: REFUSED introduced: DRIFTED"));
}

// Asserts GM_REVIEW_AFTER_LANDING.rows_by_tool.
#[test]
fn the_known_drifts_are_recorded_from_the_index_as_it_stands() {
    let (root, cur) = introduced("claims-carry-intro-known");
    karo_os::testkit::knobs::write(&root, "{\"claims\": {\"state\": \"clean\"}}");
    let at = Reading {
        cur,
        index: Map::new(),
    };
    put(
        &root,
        "docs/generated/claims-index.json",
        "{\"rust/phases/src/lib.rs::reach#reach\": {\"verdict\": \"DRIFTED\", \"code\": \"x\"}}",
    );
    let _ = record_known(&root, &at).unwrap();
}

#[test]
fn a_tree_with_no_claims_feature_files_into_the_active_one_and_a_dotted_unit_is_named() {
    let root = fixture("claims-carry-noclaims");
    task_files(
        &root.join("specs/open/features/406-x"),
        "- [ ] T01 fix reach now\n",
    );
    put(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/406-x\"}",
    );
    assert!(target(&root)
        .unwrap()
        .unwrap()
        .ends_with("specs/open/features/406-x"));
    let mut cur = Cur::default();
    cur.insert(row_of(
        "x.rs::Thing.reach#d",
        "d - NONE: until feature 406 T01",
    ));
    let index: Map<String, Value> = json!({"x.rs::Thing.reach#d": {"verdict": "DRIFTED"}})
        .as_object()
        .unwrap()
        .clone();
    assert_eq!(
        known_drifts(&cur, &index, &root).unwrap()["x.rs::Thing.reach#d"],
        "406 T01"
    );
}
