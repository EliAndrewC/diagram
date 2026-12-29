// What a write of an index drops and keeps.

use std::path::Path;

use serde_json::{json, Value};

use super::unread;
use crate::process::tests::{claims, fixture_with};
use crate::scratch::put;

fn read(root: &Path, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(file)).unwrap()).unwrap()
}

// Would catch the rows of a document that the tree has moved dropped by a tool that names its old place, and kept for a plain file.
#[test]
fn a_file_gone_is_unread_only_where_the_tool_reads_it_by_name() {
    let root = karo_gate_core::checks::scratch("claims-saved-gone");
    assert!(unread(&root, "doc.md", "MARK", &["doc.md"]).unwrap());
    assert!(!unread(&root, "doc.md", "MARK", &[]).unwrap());
}

// The process index is written by the same rule. Would catch a citing file that this tool's walk passes over losing its rows.
#[test]
fn a_process_round_keeps_the_rows_of_a_citing_file_it_does_not_read() {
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
