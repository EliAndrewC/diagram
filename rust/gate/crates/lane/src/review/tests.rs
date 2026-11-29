//! The tier review of a batch (feature 464 T06), red first: a batch of three hand-ins, its bundle holding each Decisions list and
//! diff, the reviewer's reply with one finding of each of two classes recorded, the batch red until its fix-up answers them, then
//! green; through the lane's own command line.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

use super::{bundle_path, cli, decisions, text, Shown, DIFF_CAP};
use l7r_gate_reviews::reviews::tier_review::Change;

fn hand_in(dir: &Path, file: &str, message: &str) -> String {
    put(dir, file, &format!("{file}\n"));
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", message]);
    git(dir, &["rev-parse", "HEAD"])
}

fn run(args: &[&str], common: &Path, tree: &Path) -> l7r_gate_core::Reply {
    cli(args, common, tree, "2026-11-29T02:00:00Z")
}

#[test]
fn a_batch_of_three_hand_ins_is_bundled_with_their_lists_recorded_red_on_two_classified_findings_and_green_once_fixed(
) {
    let dir = repo("lane-review");
    let tree = dir.path();
    let common = tree.join(".git");
    let a = hand_in(tree, "rust/a.rs", "464: T01 a\n\nDecisions:\n- the snapshot frozen at idle: the task line\n- a knob: none named\n\nCo-Authored-By: x");
    let b = hand_in(tree, "rust/b.rs", "464: T02 b\n\nDecisions: none");
    let c = hand_in(tree, "rust/c.rs", "464: T03 c, no list");
    let pool = [(&a, "T01"), (&b, "T02"), (&c, "T03")]
        .iter()
        .fold(String::new(), |mut out, (sha, t)| {
            let _ = writeln!(out, "{}", json!({"event": "done", "handed_in": true, "detail": format!("464 {t}"), "commit": sha, "utc": "u"}));
            out
        });
    put(&common, l7r_shared::builder_queue::LOG, &pool);
    crate::log::append(
        &common,
        "u",
        "batch",
        &json!({"batch": "464-1", "changes": [a, b, c]}),
    )
    .unwrap();

    assert_eq!(run(&["state", "464-1"], &common, tree).code, 3);
    let said = run(&["bundle", "464-1"], &common, tree);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("3 change(s), 2 with a Decisions list"));
    assert!(said
        .stdout
        .contains("make tier-review DO=record BATCH=464-1"));
    let bundled = std::fs::read_to_string(bundle_path(&common, "464-1")).unwrap();
    assert!(bundled.contains(
        "Decisions:\n- the snapshot frozen at idle: the task line\n- a knob: none named\n\n"
    ));
    assert!(!bundled.contains("Co-Authored-By"), "{bundled}");
    assert!(bundled.contains("Decisions: none"), "{bundled}");
    assert!(bundled.contains("(no Decisions: list in the message)"));
    assert!(bundled.contains("Feature 464, tasks T02."), "{bundled}");
    assert!(bundled.contains("+rust/c.rs"), "{bundled}");
    assert!(bundled.contains("- `interface`: an interface others use changed"));

    let reply = tree.join("reply.txt");
    std::fs::write(&reply, format!("FINDING {} | edge | dependent: no | occurred: no | empty batch\nFINDING {} | redo | dependent: yes | occurred: no | x\nVERDICT: FINDINGS\n", &a[..7], &c[..8])).unwrap();
    let reply = reply.to_string_lossy().into_owned();
    let said = run(&["record", "464-1", &reply], &common, tree);
    assert!(said
        .stdout
        .contains("2 finding(s), f1, f2 - a red of the tier"));
    let red = run(&["state", "464-1"], &common, tree);
    assert_eq!(
        (red.code, red.stdout.as_str()),
        (
            1,
            "tier review: 464-1 red - review f1 edge; review f2 redo\n"
        )
    );
    let log = l7r_gate_reviews::reviews::tier_review::read(&common);
    assert_eq!(log[1]["tasks"], json!(["T03"]));
    assert_eq!(log[1]["commit"], json!(c));
    let fixed = run(&["fixed", "464-1", "abc"], &common, tree);
    assert_eq!(
        fixed.stdout,
        "tier review: 464-1's findings f1, f2 answered by abc\n"
    );
    assert_eq!(run(&["state", "464-1"], &common, tree).code, 0);
    assert_eq!(run(&["fixed", "464-1", "abc"], &common, tree).code, 1);

    // a clear reply over named commits; a bad reply refused; a reply file missing; a batch the log does not hold
    std::fs::write(tree.join("clear.txt"), "VERDICT: CLEAR\n").unwrap();
    let clear = tree.join("clear.txt").to_string_lossy().into_owned();
    assert!(run(&["record", "464-2", &clear, &b], &common, tree)
        .stdout
        .contains("464-2 CLEAR"));
    std::fs::write(
        tree.join("bad.txt"),
        "FINDING zz | edge\nVERDICT: FINDINGS\n",
    )
    .unwrap();
    let bad = tree.join("bad.txt").to_string_lossy().into_owned();
    assert!(run(&["record", "464-3", &bad, &b], &common, tree)
        .stderr
        .contains("not five fields"));
    assert_eq!(
        run(&["record", "464-3", "/nowhere/r", &b], &common, tree).code,
        1
    );
    assert!(run(&["bundle", "464-9"], &common, tree)
        .stderr
        .contains("no batch 464-9"));
    assert!(run(&["bundle", "464-9", "notacommit"], &common, tree)
        .stderr
        .contains("notacommit is no commit"));
    assert_eq!(run(&["bogus"], &common, tree).code, 2);
    // through the lane's command line, from the tree
    let via = crate::lane::cli(
        &["review".to_owned(), "state".to_owned(), "464-1".to_owned()],
        tree,
        Path::new("x"),
        &|_| None,
    );
    assert_eq!(via.stdout, "tier review: 464-1 green\n");
    // a bundle that cannot be written
    std::fs::remove_file(bundle_path(&common, "464-1")).unwrap();
    std::fs::create_dir_all(bundle_path(&common, "464-1")).unwrap();
    assert!(run(&["bundle", "464-1"], &common, tree)
        .stderr
        .contains("tier review: "));
}

#[test]
fn a_decisions_list_ends_at_its_items_and_a_long_diff_is_cut_at_a_char_boundary() {
    assert_eq!(
        decisions("s\n\nDecisions:\n\n- a: b\n  more of a\n* c\nnot an item\n- d"),
        Some("Decisions:\n- a: b\n  more of a\n* c".to_owned())
    );
    assert_eq!(
        decisions("s\n\nDecisions: none\n\n- after"),
        Some("Decisions: none".to_owned())
    );
    assert_eq!(
        decisions("s\n\nDecisions:\nprose"),
        Some("Decisions:".to_owned())
    );
    assert_eq!(decisions("no list"), None);
    let dir = repo("lane-review-cut");
    let tree = dir.path();
    let long = format!("{}\n", "é".repeat(DIFF_CAP));
    put(tree, "big.txt", &long);
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", "big"]);
    let shown = super::shown(&tree.join(".git"), tree, &["HEAD".to_owned()]).unwrap();
    assert!(shown[0]
        .diff
        .contains("[cut at 40000 bytes: the rest is `git show "));
    assert!(shown[0].change.tasks.is_empty());
    let t = text(
        "b",
        &[Shown {
            change: Change {
                commit: "abc".to_owned(),
                feature: String::new(),
                tasks: vec![],
            },
            subject: "s".to_owned(),
            decisions: None,
            diff: String::new(),
        }],
    );
    assert!(t.contains("## abc - s\n\nFeature -, tasks (no hand-in names it)."));
}
