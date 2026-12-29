// The freeze asked by the verb itself: a `make apply-edits` inside a script's file is a call no guard reads, and it ends here.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::record::testkit::{held as record, PAGE};
use karo_text::env::Rooted;
use serde_json::{json, Value};

use super::super::tests::{edit, page, ONCE};

// The check state of `root`: one check on question `n` in `state`, sent now, and the edits the page's round proposed.
fn checks(root: &Path, n: &str, state: &str, edits: &Value) {
    let mut held = json!({"dispatches": {"a": {"check": "quote-check", "subjects": [format!("q:{n}")], "state": state, "t": karo_os::iso::now()}}});
    held["edits"] = json!({format!("q:{n}"): edits});
    put(root, ".git/checks-open.json", &held.to_string());
}

// `reply` applied with `extra` arguments and `freeze_ok` as the environment's `FREEZE_OK`: its exit code and what it said.
fn apply(root: &Path, reply: &str, extra: &[&str], freeze_ok: &str) -> (i32, String) {
    put(root, "reply.md", reply);
    let top = root.to_string_lossy().into_owned();
    let args: Vec<String> = ["reply.md", "--root", &top]
        .iter()
        .chain(extra)
        .map(|s| (*s).to_owned())
        .collect();
    let said = super::super::cli_in(&args, &Rooted::with(root, &[("FREEZE_OK", freeze_ok)]));
    (said.code, said.stdout + &said.stderr)
}

// Catches the verb writing a page whose checks still run, when no guard read the call; and a freeze that holds what writes nothing (a dry
// run) or a page no check is on.
// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn a_page_whose_checks_run_is_not_written() {
    let root = record("apply-edits-frozen");
    let was = page(&root);
    let reply = edit(PAGE, ONCE, Some("<p>Near.</p>"));
    checks(&root, "0094", "running", &json!([]));
    for bare in ["", "because", "<reason: 2+ words, 8+ characters>"] {
        let (code, said) = apply(&root, &reply, &[], bare);
        assert_eq!(code, 2, "{said}");
        assert!(said.starts_with("apply-edits: refused, nothing applied - q:0094 is frozen while its checks run (quote-check)"), "{said}");
        assert!(said.contains("FREEZE_OK="), "{said}");
        assert_eq!(page(&root), was);
    }
    let (_, dry) = apply(&root, &reply, &["--dry-run"], "");
    assert!(dry.contains("1. applied to"), "{dry}");
    checks(&root, "0105", "running", &json!([]));
    let (_, other) = apply(&root, &reply, &[], "");
    assert!(other.contains("1. applied to"), "{other}");
    assert!(page(&root).contains("<p>Near.</p>"));
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn a_reason_passes_the_freeze() {
    let root = record("apply-edits-freeze-ok");
    checks(&root, "0094", "running", &json!([]));
    let reply = edit(PAGE, ONCE, Some("<p>Near.</p>"));
    let (_, said) = apply(&root, &reply, &[], "no check reads this");
    assert!(said.contains("1. applied to"), "{said}");
    assert!(page(&root).contains("<p>Near.</p>"));
}

// Catches an older round's block going in once the round has returned, the round's own refused, and a `--skip` counted without the
// GLOSSARY blocks before it.
// Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn a_returned_round_admits_its_own_blocks_alone() {
    let root = record("apply-edits-round-alone");
    let was = page(&root);
    let own = edit(PAGE, ONCE, Some("<p>Near.</p>"));
    let both = format!(
        "GLOSSARY koku | - | a measure of rice\n{}{own}",
        edit(PAGE, "More here.", Some("Less here."))
    );
    checks(
        &root,
        "0094",
        "returned",
        &json!([[PAGE, ONCE, "<p>Near.</p>"]]),
    );
    for skip in ["1", "3"] {
        let (code, said) = apply(&root, &both, &["--skip", skip], "");
        assert_eq!(code, 2, "{said}");
        let other = said.contains("not one its round's checks returned");
        assert!(other, "{said}");
        assert_eq!(page(&root), was);
    }
    let (_, said) = apply(&root, &both, &["--skip", "1,2"], "");
    assert!(said.contains("3. applied to"), "{said}");
    assert!(page(&root).contains("<p>Near.</p>"));
}
