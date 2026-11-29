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
#[expect(
    clippy::too_many_lines,
    reason = "one batch through the tier review's whole life, bundled, recorded red and green once fixed"
)]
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
    // THE FIX-UP CHECK (464 T28): the commit alone answers nothing - its check is bundled and owed (exit 3)
    let fx = hand_in(
        tree,
        "rust/fx.rs",
        "464: the fix-up\n\nDecisions:\n- f1 reviewed: the line's words\n",
    );
    let owed = run(&["fixed", "464-1", &fx], &common, tree);
    assert_eq!(owed.code, 3, "{}", owed.stderr);
    assert!(owed.stdout.contains("owed its check"), "{}", owed.stdout);
    assert!(
        owed.stdout.contains(&format!(
            "make tier-review DO=fixed BATCH=464-1 COMMIT={fx} REPLY="
        )),
        "{}",
        owed.stdout
    );
    let check = std::fs::read_to_string(super::check_path(&common, "464-1")).unwrap();
    assert!(check.contains("- f1 (on "), "{check}");
    let listed = check.contains("Decisions:\n- f1 reviewed: the line's words");
    assert!(listed, "{check}");
    assert!(check.contains("+rust/fx.rs"), "{check}");
    // a check bundle that cannot be written: its error names the file; then put back
    let at = super::check_path(&common, "464-1");
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir_all(&at).unwrap();
    let unwritable = super::write_check(&common, tree, "464-1", &fx).unwrap_err();
    assert!(unwritable.starts_with("tier review: "), "{unwritable}");
    std::fs::remove_dir(&at).unwrap();
    std::fs::write(&at, &check).unwrap();
    assert_eq!(run(&["state", "464-1"], &common, tree).code, 1);
    // its reply: f2 left open - still red
    std::fs::write(
        tree.join("check.txt"),
        "ANSWERED f1 | reviewed\nOPEN f2 | not redone\nVERDICT: FINDINGS\n",
    )
    .unwrap();
    let check = tree.join("check.txt").to_string_lossy().into_owned();
    let said = run(&["fixed", "464-1", &fx, &check], &common, tree);
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("answered: f1; still open: f2; filed on the fix-up: none - red"),
        "{}",
        said.stdout
    );
    assert_eq!(
        run(&["state", "464-1"], &common, tree).stdout,
        "tier review: 464-1 red - review f2 redo\n"
    );
    std::fs::write(
        tree.join("check2.txt"),
        "ANSWERED f2 | redone\nVERDICT: CLEAR\n",
    )
    .unwrap();
    let check2 = tree.join("check2.txt").to_string_lossy().into_owned();
    let said = run(&["fixed", "464-1", "abc", &check2], &common, tree);
    assert_eq!(
        said.stdout,
        "tier review: 464-1's fix-up abc checked - answered: f2 - the review green\n"
    );
    assert_eq!(run(&["state", "464-1"], &common, tree).code, 0);
    assert_eq!(
        run(&["fixed", "464-1", "abc", &check2], &common, tree).code,
        1
    );
    assert!(run(&["fixed", "464-1", "abc"], &common, tree)
        .stderr
        .contains("no finding open"));
    assert_eq!(
        run(&["fixed", "464-1", "abc", "/nowhere/r"], &common, tree).code,
        1
    );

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
    // the environment `state` never reads: asked here once, so no line of the test goes unreached
    let no_env = |_: &str| None::<String>;
    assert_eq!(no_env("L7R_X"), None);
    let via = crate::lane::cli(
        &["review".to_owned(), "state".to_owned(), "464-1".to_owned()],
        tree,
        Path::new("x"),
        &no_env,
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
            repair_of: None,
        }],
    );
    assert!(t.contains("## abc - s\n\nFeature -, tasks (no hand-in names it)."));
}
