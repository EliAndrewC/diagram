// What a write of either claims index drops and keeps, each through a command.

use std::path::Path;

use serde_json::{json, Value};

use crate::claims::tests::{claims, commit_as_origin, fixture, fixture_with, write_recorded};
use crate::claims::units::all_rust_units;
use crate::record::testkit::put;

const INDEX: &str = "docs/generated/claims-index.json";
const LIB: &str = "rust/phases/src/lib.rs";
// Two rows of a document this tool does not read, as a tool older than the document's move does not.
const FOREIGN: [&str; 2] = ["map-data/new.md::Walls#a", "map-data/new.md::Walls#b"];

fn read(root: &Path, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(file)).unwrap()).unwrap()
}

// The document of [`FOREIGN`], split, its claims in its part alone.
fn foreign(root: &Path) {
    put(root, "map-data/new.md", "# New\n\n## Parts\n\n- one\n");
    put(
        root,
        "map-data/new/part-1.md",
        "# New - part 1\n\nPart 1.\n\n## Walls\n<!-- Research: a - NONE -->\n",
    );
}

fn accept(root: &Path) -> crate::Reply {
    let key = format!("{LIB}::GAP#gap");
    let got = claims(root, &["accept", "--keys", &key, "--trigger", "t"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    got
}

// Would catch a document's judged rows dropped in silence by a tool that does not know the document (503 T65, 2026-12-26: 346
// rows), and the opposite fault, the row of a deleted file or of a file whose claims were taken out kept for ever.
#[test]
fn a_file_this_tool_cannot_read_keeps_its_rows_and_is_named() {
    // Asserts RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted.
    let root = fixture("claims-saved-foreign");
    let rows = json!({FOREIGN[0]: {}, FOREIGN[1]: {}, "map-data/plain.md::X#c": {}, "map-data/gone.md::X#d": {}});
    write_recorded(&root, &rows.to_string(), "{}");
    foreign(&root);
    put(&root, "map-data/plain.md", "# Plain\n\n## X\n\nNone.\n");
    let got = accept(&root);
    assert!(
        got.stderr
            .starts_with("claims: 2 row(s) of map-data/new.md kept as they stood"),
        "{}",
        got.stderr
    );
    assert_eq!(got.stderr.lines().count(), 1, "{}", got.stderr);
    let ix = read(&root, INDEX);
    assert!(FOREIGN.iter().all(|k| ix[k].is_object()));
    assert!(ix["map-data/plain.md::X#c"].is_null() && ix["map-data/gone.md::X#d"].is_null());
}

// Would catch the rows of a procedure document dropped by a tool that still names its old place, before a rekey has carried them.
#[test]
fn a_procedure_document_gone_from_its_place_keeps_its_rows() {
    // Asserts RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted.
    let root = fixture("claims-saved-moved-doc");
    write_recorded(&root, "{}", "{}");
    let doc = "map-data/buildings/drawing.md";
    std::fs::rename(root.join(doc), root.join("map-data/walls.md")).unwrap();
    let got = accept(&root);
    assert!(
        got.stderr.contains(&format!("row(s) of {doc} kept")),
        "{}",
        got.stderr
    );
    assert!(read(&root, INDEX)[format!("{doc}::Walls#wall height")].is_object());
}

// Would catch a claim moved to another file losing its verdict to a check recorded before the rekey, and a hand-in's rekey (S1520)
// dropping the rows of a document this tool does not read.
#[test]
fn a_moved_claim_keeps_its_row_until_the_rekey_carries_it() {
    // Asserts RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted.
    let root = fixture("claims-saved-moved");
    foreign(&root);
    let rows = json!({FOREIGN[0]: {}, FOREIGN[1]: {}});
    write_recorded(&root, &rows.to_string(), "{}");
    let src = std::fs::read_to_string(root.join(LIB)).unwrap();
    let start = src.find("pub fn helper").unwrap();
    put(&root, LIB, &[&src[..start], &src[start + 32..]].concat());
    put(
        &root,
        "rust/phases/src/moved.rs",
        "// Research:\n//     plumbing - NONE\n\npub fn helper() -> u32 {\n    1\n}\n",
    );
    accept(&root);
    assert!(read(&root, INDEX)[format!("{LIB}::helper#plumbing")].is_object());
    let got = claims(&root, &["rekey"]);
    assert!(
        got.stdout.starts_with("claims-rekey: 1 claim row(s)"),
        "{}",
        got.stdout
    );
    let ix = read(&root, INDEX);
    assert!(ix["rust/phases/src/moved.rs::helper#plumbing"].is_object());
    assert!(ix[format!("{LIB}::helper#plumbing")].is_null());
    assert!(FOREIGN.iter().all(|k| ix[k].is_object()));
}

// `claims owed` writes the index too, where it clears a claim whose unit only gained a counter. Would catch that write dropping the
// rows of a document this tool does not read.
#[test]
fn a_counter_clear_keeps_the_rows_it_cannot_read() {
    // Asserts RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted.
    let root = fixture("claims-saved-counter");
    foreign(&root);
    commit_as_origin(&root, "a document");
    let mut rows = serde_json::Map::new();
    for (u, _) in all_rust_units(&root, "", true).unwrap() {
        for c in &u.claims {
            rows.insert(u.key(c), json!({"code": u.code(c), "verdict": "IN-STEP"}));
        }
    }
    rows.extend(FOREIGN.map(|k| (k.to_owned(), json!({}))));
    put(&root, INDEX, &Value::Object(rows).to_string());
    let lib = std::fs::read_to_string(root.join(LIB)).unwrap();
    let last = "    x + GAP + y\n";
    let tally = "    tally(counts, \"test@reach\", y as u64);\n";
    let counted = lib.replace(last, &format!("{tally}{last}"));
    put(&root, LIB, &counted);
    let got = claims(&root, &["owed"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let ix = read(&root, INDEX);
    assert_eq!(
        ix[format!("{LIB}::reach#reach")]["cleared"],
        "counter-only (feature 446)"
    );
    assert!(FOREIGN.iter().all(|k| ix[k].is_object()));
}

// The process index is written by the same rule. Would catch a citing file that this tool's walk passes over losing its rows.
#[test]
fn a_process_round_keeps_the_rows_of_a_citing_file_it_does_not_read() {
    // Asserts RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted.
    let mark = concat!("PROC", "ESS:");
    let root = fixture_with("claims-saved-process", &|root: &Path| {
        let cited = format!("// {mark} SLOW_RULE\npub const WAIT: u32 = 4;\n");
        put(root, "rust/gate/src/rule.rs", &cited);
        put(root, "docs/process/SLOW_RULE/decision.md", "# Slow\n");
        put(root, "elsewhere/new.txt", &cited);
        let rows =
            json!({"elsewhere/new.txt::a#SLOW_RULE": {}, "elsewhere/gone.txt::a#SLOW_RULE": {}});
        put(root, "docs/process/claims-index.json", &rows.to_string());
    });
    let out = root.join("b").to_string_lossy().into_owned();
    let kind = ["--kind", "process"];
    let got = claims(
        &root,
        &[&["bundle", "--owed", "--out", &out][..], &kind].concat(),
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    put(
        &root,
        "reply.txt",
        "VERDICT rust/gate/src/rule.rs::WAIT#SLOW_RULE IN-STEP - four\n",
    );
    let reply = root.join("reply.txt").to_string_lossy().into_owned();
    let args = ["record", "--bundle", &out, "--reply", &reply];
    let got = claims(&root, &[&args[..], &kind].concat());
    assert!(
        got.stderr.contains("1 row(s) of elsewhere/new.txt kept"),
        "{}",
        got.stderr
    );
    let ix = read(&root, "docs/process/claims-index.json");
    assert!(ix["elsewhere/new.txt::a#SLOW_RULE"].is_object());
    assert!(ix["elsewhere/gone.txt::a#SLOW_RULE"].is_null());
    assert_eq!(
        ix["rust/gate/src/rule.rs::WAIT#SLOW_RULE"]["verdict"],
        "IN-STEP"
    );
}
