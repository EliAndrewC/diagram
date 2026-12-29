// The tier review's bundle leaves out a change whose every task runs a procedure replacing the plan review, naming it at the end; a
// change with an ordinary task beside such a one, and a procedure that replaces nothing, are reviewed whole.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::told::repo;
use serde_json::json;

use super::super::{bundle_path, cli};

// A procedure file of `karo_records::procedure`'s shape, `replaces` its opening check's word.
fn procedure_file(replaces: &str) -> String {
    format!("# x\n\n## Opening check\n\nreplaces: {replaces}\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n  - Pitfall: twice.\n\n## Close-out\n\n- The record: `make procedure-close F=<feature> T=<task>`.\n")
}

fn hand_in(dir: &Path, file: &str, message: &str) -> String {
    put(dir, file, &format!("{file}\n"));
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", message]);
    git(dir, &["rev-parse", "HEAD"])
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_change_whose_every_task_runs_a_procedure_replacing_the_plan_review_is_left_out_of_the_bundle()
{
    let dir = repo("lane-review-procedure");
    let tree = dir.path();
    let common = tree.join(".git");
    put(
        tree,
        "docs/process/procedures/conv.md",
        &procedure_file("plan review"),
    );
    put(
        tree,
        "docs/process/procedures/keep.md",
        &procedure_file("nothing"),
    );
    karo_gate_core::ci::fixtures::tasks(
        tree,
        "specs/open/features/464-x",
        &[
            "T01 the bath",
            "T02 [procedure: conv] the wells",
            "T03 [procedure: keep] the gate",
        ],
    );
    karo_gate_core::ci::fixtures::tasks_done(
        tree,
        "specs/open/features/464-x",
        &["T04 [procedure: conv] the wall"],
    );
    let conv = hand_in(tree, "docs/process/A/a.md", "464: T02 converted");
    let mixed = hand_in(tree, "rust/b.rs", "464: T01 and T04\n\nDecisions: none");
    let keep = hand_in(tree, "rust/c.rs", "464: T03\n\nDecisions: none");
    let closed = hand_in(
        tree,
        "docs/process/B/b.md",
        "464: T04 converted, closed out or not",
    );
    let pool = [(&conv, "T02"), (&mixed, "T01,T04"), (&keep, "T03"), (&closed, "T04")]
        .iter()
        .fold(String::new(), |mut out, (sha, t)| {
            let _ = writeln!(out, "{}", json!({"event": "done", "handed_in": true, "detail": format!("464 {t}"), "commit": sha, "utc": "u"}));
            out
        });
    put(&common, karo_text::names::POOL_LOG, &pool);
    crate::log::append(
        &common,
        "u",
        "batch",
        &json!({"batch": "464-1", "changes": [conv, mixed, keep, closed]}),
    )
    .unwrap();
    let said = cli(&["bundle", "464-1"], &common, tree, "2026-12-20T00:00:00Z");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let counted = said.stdout.contains("2 change(s), 2 with a Decisions list");
    assert!(counted, "{}", said.stdout);
    let bundled = std::fs::read_to_string(bundle_path(&common, "464-1")).unwrap();
    let two = bundled.contains("no builder of these 2 change(s)");
    assert!(two, "{bundled}");
    let whole = bundled.contains("+rust/b.rs") && bundled.contains("+rust/c.rs");
    assert!(whole, "{bundled}");
    assert!(!bundled.contains("+docs/process/A/a.md"), "{bundled}");
    assert!(!bundled.contains("+docs/process/B/b.md"), "{bundled}");
    let (_, left) = bundled.split_once("## Changes left out\n").unwrap();
    assert!(left.contains("File no finding on them."), "{left}");
    let named = format!(
        "- {} - 464: T02 converted (feature 464, tasks T02)",
        &conv[..10]
    );
    assert!(left.contains(&named), "{left}");
    let t04 = left.contains(&format!("- {} - 464: T04", &closed[..10]));
    assert!(t04, "{left}");
    let reviewed = !left.contains(&mixed[..10]) && !left.contains(&keep[..10]);
    assert!(reviewed, "{left}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_batch_with_no_procedure_change_ends_its_bundle_with_no_left_out_section() {
    assert_eq!(super::text(&[]), "");
}
