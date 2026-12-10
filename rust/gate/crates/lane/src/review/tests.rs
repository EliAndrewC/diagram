//! The tier review of a batch (feature 464 T06), red first: a batch of three hand-ins, its bundle holding each Decisions list and
//! diff, the reviewer's reply with one finding of each of two classes recorded, the batch red until its fix-up answers them, then
//! green; through the lane's own command line.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

use super::{bundle_path, cli, decisions, text, Shown, DIFF_CAP};
use l7r_gate_reviews::reviews::tier_review::{self, Change};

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
    let coordinator = crate::layout_world::coordinator_of(tree);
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
    assert!(said
        .stdout
        .contains("3 change(s), 2 with a Decisions list, 0 carried by reference"));
    assert!(said
        .stdout
        .contains("make tier-review DO=record BATCH=464-1"));
    let cycle = format!("`tier-cycle` agent (run_in_background), its prompt `MODE review: TREE={} BATCH=464-1 BUNDLE={}`", coordinator.display(), bundle_path(&common, "464-1").display());
    assert!(said.stdout.contains(&cycle), "{}", said.stdout);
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
    let carried = "An `edge` finding is carried as a task tied to its commit and holds nothing (468 T165); the other classes hold the batch for its one fix-up.\n\n`dependent`";
    assert!(bundled.contains(carried), "{bundled}");

    let reply = tree.join("reply.txt");
    std::fs::write(&reply, format!("FINDING {} | scope | dependent: no | occurred: no | empty batch\nFINDING {} | redo | dependent: yes | occurred: no | x\nVERDICT: FINDINGS\n", &a[..7], &c[..8])).unwrap();
    let reply = reply.to_string_lossy().into_owned();
    let said = run(&["record", "464-1", &reply], &common, tree);
    assert!(said
        .stdout
        .contains("2 finding(s), f1, f2 - f1, f2 a red of the tier"));
    let red = run(&["state", "464-1"], &common, tree);
    assert_eq!(
        (red.code, red.stdout.as_str()),
        (
            1,
            "tier review: 464-1 red - review f1 scope; review f2 redo\n"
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
    let cycle = format!("`tier-cycle` agent (run_in_background), its prompt `MODE check: TREE={} BATCH=464-1 COMMIT={fx} BUNDLE=", coordinator.display());
    assert!(owed.stdout.contains(&cycle), "{}", owed.stdout);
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
        "ANSWERED f1 | reviewed\nOPEN f2 | stops: yes | not redone\nVERDICT: FINDINGS\nSTOPS: yes\n",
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
        "ANSWERED f2 | redone\nVERDICT: CLEAR\nSTOPS: no\n",
    )
    .unwrap();
    let check2 = tree.join("check2.txt").to_string_lossy().into_owned();
    // a short name is recorded under the commit's full one (464 T57); a name that is no commit refused
    let said = run(&["fixed", "464-1", &fx[..10], &check2], &common, tree);
    assert_eq!(
        said.stdout,
        format!("tier review: 464-1's fix-up {fx} checked - answered: f2 - the review green\n")
    );
    let log = l7r_gate_reviews::reviews::tier_review::read(&common);
    assert_eq!(log.last().unwrap()["commit"], json!(fx));
    let none = run(&["fixed", "464-1", "nocommit", &check2], &common, tree);
    assert!(
        none.stderr.contains("nocommit names no commit"),
        "{}",
        none.stderr
    );
    assert_eq!(run(&["state", "464-1"], &common, tree).code, 0);
    assert_eq!(
        run(&["fixed", "464-1", &fx, &check2], &common, tree).code,
        1
    );
    assert!(run(&["fixed", "464-1", "abc"], &common, tree)
        .stderr
        .contains("no finding open"));
    assert_eq!(
        run(&["fixed", "464-1", &fx, "/nowhere/r"], &common, tree).code,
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
            earlier: None,
            cites: std::collections::BTreeSet::new(),
        }],
        "",
    );
    assert!(t.contains("## abc - s\n\nFeature -, tasks (no hand-in names it)."));
}

/// Lane-16's shape (464 T50): 26 changes reviewed before - lane-13's 14 (its one finding answered by a fix-up), then lane-14 and
/// lane-15 over all 26 (three findings each, never answered) - and 3 new. The 23 answered are carried as a line each naming the
/// review that passed them; the 3 with findings open are bundled whole with the latest review's findings listed; the 3 new whole.
#[test]
fn a_batch_after_an_ended_one_carries_its_reviewed_changes_by_reference_and_bundles_those_with_findings_open(
) {
    use l7r_gate_reviews::reviews::tier_review;
    let dir = repo("lane-review-carry");
    let tree = dir.path();
    let common = tree.join(".git");
    crate::layout_world::coordinator_of(tree);
    let all: Vec<String> = (0..29)
        .map(|n| {
            hand_in(
                tree,
                &format!("rust/c{n}.rs"),
                &format!("464: T{n} change {n}\n\nDecisions: none"),
            )
        })
        .collect();
    let line = |v: serde_json::Value| format!("{v}\n");
    let mut log = String::new();
    log.push_str(&line(json!({"event": "finding", "id": "f5", "batch": "lane-13", "commit": all[0], "class": "edge", "text": "the way back"})));
    log.push_str(&line(
        json!({"event": "reviewed", "batch": "lane-13", "changes": all[..14], "findings": ["f5"]}),
    ));
    log.push_str(&line(
        json!({"event": "fixed", "batch": "lane-13", "ids": ["f5"], "commit": "fx13"}),
    ));
    let mut n = 6;
    for b in ["lane-14", "lane-15"] {
        for at in [22, 23, 24] {
            log.push_str(&line(json!({"event": "finding", "id": format!("f{n}"), "batch": b, "commit": all[at], "class": "edge", "text": format!("open in {b} on c{at}")})));
            n += 1;
        }
        log.push_str(&line(
            json!({"event": "reviewed", "batch": b, "changes": all[..26], "findings": []}),
        ));
    }
    put(
        &common,
        &format!("{}/{}", l7r_shared::lane_wake::DIR, tier_review::FILE),
        &log,
    );
    crate::log::append(
        &common,
        "u",
        "batch",
        &json!({"batch": "lane-16", "changes": all}),
    )
    .unwrap();

    let said = run(&["bundle", "lane-16"], &common, tree);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let counted = "29 change(s), 29 with a Decisions list, 23 carried by reference";
    assert!(said.stdout.contains(counted), "{}", said.stdout);
    let bundled = std::fs::read_to_string(bundle_path(&common, "lane-16")).unwrap();
    let whole = bundled.matches("```diff").count();
    let carried = bundled.matches(": reviewed in batch ").count();
    assert_eq!((whole, carried), (6, 23), "{bundled}");
    let ref_of = |n: usize| {
        format!("- {} - 464: T{n} change {n} (feature -, tasks (no hand-in names it)): reviewed in batch lane-15", &all[n][..10])
    };
    let (first, fourteenth) = (ref_of(0), ref_of(14));
    assert!(bundled.contains(&first), "{bundled}");
    assert!(bundled.contains(&fourteenth), "{bundled}");
    let listed = "still open there:\n\n- f9: open in lane-15 on c22\n";
    assert!(bundled.contains(listed), "{bundled}");
    assert!(!bundled.contains("open in lane-14"), "{bundled}");
    assert!(bundled.contains("+rust/c28.rs"), "{bundled}");
    assert!(!bundled.contains("+rust/c0.rs"), "{bundled}");
}

/// Lane-23 to lane-24's shape (464 T73): a re-formed batch carries each change onto a new base as a NEW commit, so no earlier
/// `reviewed` line names it; its patch-id (`git patch-id --stable`) is the earlier review's. Of lane-23's four: two answered are
/// carried by reference, one with its finding open is shown whole with it listed, one changed on the way (another patch) is shown
/// whole as new; the fix-up, checked under its short name and carried as a new commit, is carried by reference too.
#[test]
fn a_change_carried_onto_a_new_base_as_a_new_commit_is_found_by_its_patch_id() {
    let dir = repo("lane-review-patch-id");
    let tree = dir.path();
    let common = tree.join(".git");
    crate::layout_world::coordinator_of(tree);
    let old: Vec<String> = (0..4)
        .map(|n| {
            hand_in(
                tree,
                &format!("rust/c{n}.rs"),
                &format!("464: T{n} change {n}\n\nDecisions: none"),
            )
        })
        .collect();
    let fixup = hand_in(
        tree,
        "rust/fx.rs",
        "464 batch lane-23 fix-up r46\n\nDecisions: none",
    );
    // the new base: the batch re-formed on a commit the old one lacked, each change cherry-picked onto it
    git(tree, &["checkout", "-q", "-b", "re-formed", "main~5"]);
    hand_in(tree, "rust/base.rs", "the new base");
    let mut new = Vec::new();
    for (n, c) in old.iter().enumerate() {
        if n == 3 {
            // changed on the way: another patch, so no earlier review is its
            put(tree, "rust/c3.rs", "rust/c3.rs\nmore\n");
            git(tree, &["add", "-A"]);
            git(
                tree,
                &[
                    "commit",
                    "-qm",
                    "464: T3 change 3, redone\n\nDecisions: none",
                ],
            );
            new.push(git(tree, &["rev-parse", "HEAD"]));
            continue;
        }
        git(tree, &["cherry-pick", c]);
        new.push(git(tree, &["rev-parse", "HEAD"]));
    }
    git(tree, &["cherry-pick", &fixup]);
    new.push(git(tree, &["rev-parse", "HEAD"]));
    assert!(old.iter().all(|c| !new.contains(c)));
    let line = |v: serde_json::Value| format!("{v}\n");
    let mut log = String::new();
    log.push_str(&line(json!({"event": "finding", "id": "f35", "batch": "lane-23", "commit": old[0], "class": "edge", "text": "answered"})));
    log.push_str(&line(json!({"event": "finding", "id": "f39", "batch": "lane-23", "commit": old[2], "class": "scope", "text": "still open on c2"})));
    log.push_str(&line(json!({"event": "reviewed", "batch": "lane-23", "changes": old, "findings": ["f35", "f39"]})));
    log.push_str(&line(json!({"event": "fixed", "batch": "lane-23", "ids": ["f35"], "open": ["f39"], "findings": [], "commit": &fixup[..10], "checked": true})));
    put(
        &common,
        &format!("{}/{}", l7r_shared::lane_wake::DIR, tier_review::FILE),
        &log,
    );
    crate::log::append(
        &common,
        "u",
        "batch",
        &json!({"batch": "lane-24", "changes": new}),
    )
    .unwrap();

    let said = run(&["bundle", "lane-24"], &common, tree);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let counted = "5 change(s), 5 with a Decisions list, 3 carried by reference";
    assert!(said.stdout.contains(counted), "{}", said.stdout);
    let b = std::fs::read_to_string(bundle_path(&common, "lane-24")).unwrap();
    for n in [0, 1, 4] {
        let carried = format!("- {}", &new[n][..10]);
        assert!(b.contains(&carried), "{n}: {b}");
    }
    let passed = ": reviewed in batch lane-23, its findings on it answered";
    assert!(b.contains(passed), "{b}");
    let listed = "still open there:\n\n- f39: still open on c2\n";
    assert!(b.contains(listed), "{b}");
    let (open, redone) = (b.contains("+rust/c2.rs"), b.contains("+more"));
    assert!(open && redone, "{b}");
    let (c0, fx) = (b.contains("+rust/c0.rs"), b.contains("+rust/fx.rs"));
    assert!(!c0 && !fx, "{b}");
}

/// A FIX-UP'S OWN FINDINGS THAT STOP NOTHING (464 T64, the round arbiter's ask:lane-24-fixup): a check whose own findings are all
/// `stops: no` records the batch green (exit 0) and files each as a task under the feature the answered findings share; one the
/// filing refuses is named with its `make task-add` and exit 1, the batch still green; a `stops: yes` one keeps it red.
#[test]
fn a_fix_up_check_whose_own_findings_all_stop_nothing_is_green_and_files_each_as_a_task() {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-carry");
    let common = dir.path();
    let change = |c: &str, f: &str| Change {
        commit: c.to_owned(),
        feature: f.to_owned(),
        tasks: vec!["T1".to_owned()],
    };
    let reply = |name: &str, text: &str| {
        let p = common.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };
    let review = "FINDING aaa | edge | dependent: no | occurred: no | x\nVERDICT: FINDINGS\n";
    let changes = [change("aaa111", "461"), change("bbb222", "462")];
    tier_review::record(common, "t", "b1", &changes, review).unwrap();
    let asked = RefCell::new(Vec::new());
    let by = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, t: &str, p: &[String]| {
        asked.borrow_mut().push((f.to_owned(), t.to_owned()));
        by.borrow_mut().push(p.to_vec());
        if t.contains("refused") {
            Err(crate::review::Refused::from("task-add: refused"))
        } else {
            Ok(crate::review::Filed::bare("T9"))
        }
    };
    let check = reply(
        "c1",
        "ANSWERED f1 | done\nFINDING fff | edge | dependent: no | occurred: yes | stops: no | an over-refusal; escape X_OK\n\
         FINDING fff | scope | dependent: no | occurred: no | stops: no | a \"stale\" box, refused\nVERDICT: FINDINGS\nSTOPS: no\n",
    );
    let (said, code) = super::fixed((common, common), "u", "b1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("answered: f1 - the review green"), "{said}");
    assert!(said.contains("  carried: f2 filed as 461 T9\n"), "{said}");
    let by_hand = "  carried: f3 NOT filed (task-add: refused) - file it by hand: make task-add F=461 TITLE=\"";
    let named = said.contains(by_hand) && said.contains("a 'stale' box");
    assert!(named, "{said}");
    let asked = asked.into_inner();
    assert_eq!(asked[0].0, "461");
    let t = &asked[0].1;
    let own = t.contains("fix-up fff999's own finding f2 (edge, stops: no");
    assert!(own, "{t}");
    // 477 T344: a fix-up's own findings name the tasks of the findings it answered (f1, on 461 T1) as their FOLLOW parents
    assert_eq!(by.into_inner()[0], ["461 T1"]);
    assert_eq!(run(&["state", "b1"], common, common).code, 0);
    // one that stops: red, nothing filed; findings answered across two features file under HOME
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-stops");
    let common = dir.path();
    let two = "FINDING aaa | edge | dependent: no | occurred: no | x\nFINDING bbb | edge | dependent: no | occurred: no | y\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "b1", &changes, two).unwrap();
    let log = tier_review::read(common);
    assert_eq!(
        super::home(&log, "b1", &["f1".to_owned(), "f2".to_owned()]),
        super::HOME
    );
    let stops = reply(
        "c2",
        "ANSWERED f1 | a\nANSWERED f2 | b\nFINDING fff | edge | dependent: no | occurred: no | stops: yes | a guard lets it through\nVERDICT: FINDINGS\nSTOPS: yes\n",
    );
    let (said, code) = super::fixed(
        (common, common),
        "u",
        "b1",
        "fff999",
        &stops,
        &super::file_task,
    )
    .unwrap();
    assert_eq!(code, 1);
    assert!(said.contains("filed on the fix-up: f3 - red"), "{said}");
}

/// 477 T06 (lane-240's f305): a fix-up's own finding on a batch whose answered findings span 468 and 470 - both filed into 477 -
/// is filed into 477, never HOME's closed 464 (lane-163's f219/f220, 464 T179/T180); a mix with any other feature still falls to
/// HOME (477's spec, Out of scope).
#[test]
fn a_fix_up_s_own_finding_on_a_468_and_470_batch_is_filed_into_477() {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-follow-ups-home");
    let common = dir.path();
    let change = |c: &str, f: &str| Change {
        commit: c.to_owned(),
        feature: f.to_owned(),
        tasks: vec!["T1".to_owned()],
    };
    let mixed = [("f1", "468"), ("f2", "470"), ("f3", "461")]
        .map(|(id, f)| json!({"event": "finding", "batch": "b0", "id": id, "feature": f}));
    let home = |ids: &[&str]| {
        super::home(
            &mixed,
            "b0",
            &ids.iter().map(|&i| i.to_owned()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(home(&["f1", "f2"]), "477");
    assert_eq!(home(&["f1", "f2", "f3"]), super::HOME);
    let changes = [change("aaa111", "468"), change("bbb222", "470")];
    let review = "FINDING aaa | edge | dependent: no | occurred: no | x\nFINDING bbb | edge | dependent: no | occurred: no | y\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "b1", &changes, review).unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, _: &str, _: &[String]| {
        asked.borrow_mut().push(f.to_owned());
        Ok(crate::review::Filed::bare("T9"))
    };
    let check = common.join("c1");
    let text = "ANSWERED f1 | a\nANSWERED f2 | b\n\
                FINDING fff | edge | dependent: no | occurred: no | stops: no | a guard lets it through\nVERDICT: FINDINGS\nSTOPS: no\n";
    std::fs::write(&check, text).unwrap();
    let (said, code) = super::fixed((common, common), "u", "b1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("  carried: f3 filed as 477 T9\n"), "{said}");
    assert_eq!(asked.into_inner(), ["477"]);
}

/// 464 T126 (lane-26's f48): a RED fix-up check's `stops: no` findings - its own, and one it left open stopping nothing (464 T124) -
/// are still carried: its `fixed` line names them, which answers them, so they are filed as tasks there too, never answered and
/// lost beside the `stops: yes` one that keeps the batch red, which is filed as nothing.
#[test]
fn a_red_fix_up_checks_carried_finding_is_filed_beside_the_one_that_stops() {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-red-carry");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "461".to_owned(),
        tasks: vec!["T1".to_owned()],
    }];
    let review = "FINDING aaa | edge | dependent: no | occurred: no | x\nFINDING aaa | scope | dependent: no | occurred: no | y\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "b1", &changes, review).unwrap();
    let check = common.join("c1");
    std::fs::write(
        &check,
        "ANSWERED f1 | done\nOPEN f2 | stops: no | the box is not restated\n\
         FINDING fff | edge | dependent: no | occurred: no | stops: yes | a guard lets it through\n\
         FINDING fff | scope | dependent: no | occurred: no | stops: no | a stale box\nVERDICT: FINDINGS\nSTOPS: yes\n",
    )
    .unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, t: &str, _: &[String]| {
        asked.borrow_mut().push((f.to_owned(), t.to_owned()));
        Ok(crate::review::Filed::bare("T9"))
    };
    let (said, code) = super::fixed((common, common), "u", "b1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("filed on the fix-up: f3, f4 - red"), "{said}");
    assert!(said.contains("  carried: f4 filed as 461 T9\n"), "{said}");
    assert!(said.contains("  carried: f2 filed as 461 T9\n"), "{said}");
    let asked = asked.into_inner();
    assert_eq!(asked.len(), 2, "{asked:?}");
    let own = asked[0].1.contains("own finding f4 (scope, stops: no");
    let left = asked[1]
        .1
        .contains("finding f2 (scope, left open by the fix-up");
    assert!(own && left, "{asked:?}");
    let log = tier_review::read(common);
    let fixed = log.iter().find(|l| l["event"] == "fixed").unwrap();
    assert_eq!(fixed["carried"], json!(["f4", "f2"]));
}

/// The filing's own code (464 T64): the id read from `task-add`'s reply, and a tree with no feature's tasks.md refused in its words.
#[test]
fn a_carried_finding_is_filed_by_task_adds_own_code_and_its_id_read_from_the_reply() {
    assert_eq!(
        super::filed_id(
            "x\ntask-add: T12 filed in specs/464-x/tasks.md, its section in specs/464-x/plan.md\n"
        ),
        Some("T12".to_owned())
    );
    assert_eq!(super::filed_id("task-add: refused\n"), None);
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-file");
    let why = super::file_task(dir.path(), "9999", "a title", &[])
        .unwrap_err()
        .why;
    assert!(why.contains("task-add: "), "{why}");
    // a reply naming its id is a filing, with the text it wrote (lane-283's r342: that arm reached by no test)
    let said = l7r_gate_core::Reply {
        stdout: "task-add: T7 filed in specs/464-x/tasks.md\n".to_owned(),
        stderr: String::new(),
        code: 0,
    };
    let wrote = l7r_gate_task::task_add::wrote::Wrote {
        inserted: vec![(
            std::path::PathBuf::from("tasks.md"),
            "- [ ] T7 x\n".to_owned(),
        )],
        moved: Vec::new(),
    };
    let filed = super::filing_of(&said, wrote.clone()).unwrap();
    assert_eq!((filed.id.as_str(), filed.wrote), ("T7", wrote));
}

/// 464 T93 (lane-28's review f49): the event log's mark of a review dispatch, read from the very prompts `review_dispatch` and
/// `check_dispatch` give, is the bundle's path alone - its `BUNDLE=` key left off - so `lane_wake::owed::logged` finds the dispatch.
#[test]
fn the_mark_of_each_dispatch_prompt_is_its_bundle_path_without_the_bundle_key() {
    let dir = l7r_gate_core::ci::fixtures::scratch("review-mark");
    let common = &dir.path().join(".git");
    std::fs::create_dir_all(common).unwrap();
    crate::layout_world::coordinator_of(dir.path());
    let review = bundle_path(common, "lane-28");
    let check = super::check_path(common, "lane-28");
    for (said, file) in [
        (super::review_dispatch(common, &review, "lane-28"), &review),
        (
            super::check_dispatch(common, &check, "lane-28", "abc123"),
            &check,
        ),
    ] {
        let prompt = said
            .split_once("its prompt `")
            .and_then(|(_, rest)| rest.split_once('`'))
            .map(|(p, _)| p)
            .unwrap_or_default();
        assert!(prompt.contains("BUNDLE="), "{said}");
        let path = file.display().to_string();
        let mark = l7r_shared::guards::event_log_hooks::review_bundle(prompt);
        assert_eq!(mark.as_deref(), Some(path.as_str()));
        assert!(path.ends_with(
            &l7r_shared::guards::event_log_hooks::review_bundle(prompt).unwrap_or_default()
        ));
    }
}

/// AN OPEN FINDING THAT STOPS NOTHING (464 T124; lane-34's f56, a scope finding on a stale task line the fix-up left open): the
/// check's `OPEN <id> | stops: no` line carries it - the batch green, exit 0, and the finding filed as a task under its own
/// change's feature, its class and words in the title.
#[test]
fn a_fix_up_check_leaving_open_a_finding_that_stops_nothing_is_green_and_files_it_under_its_feature(
) {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-open-carry");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "461".to_owned(),
        tasks: vec!["T228".to_owned()],
    }];
    let review = "FINDING aaa | scope | dependent: no | occurred: no | T228's box still claims part (3)\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-34", &changes, review).unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, t: &str, _: &[String]| {
        asked.borrow_mut().push((f.to_owned(), t.to_owned()));
        Ok(crate::review::Filed::bare("T240"))
    };
    let check = common.join("c1");
    std::fs::write(
        &check,
        "OPEN f1 | stops: no | the box is not restated\nVERDICT: FINDINGS\nSTOPS: no\n",
    )
    .unwrap();
    let (said, code) =
        super::fixed((common, common), "u", "lane-34", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("answered: none - the review green"), "{said}");
    assert!(said.contains("  carried: f1 filed as 461 T240\n"), "{said}");
    let asked = asked.into_inner();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "461");
    let t = &asked[0].1;
    let named = t.contains("finding f1 (scope, left open by the fix-up fff999, stops: no")
        && t.contains("T228's box still claims part (3)")
        && t.contains("the box is not restated");
    assert!(named, "{t}");
    assert_eq!(run(&["state", "lane-34"], common, common).code, 0);
}

/// 464 T124: an open finding on a commit no change of the batch names has no feature of its own: filed under [`super::HOME`].
#[test]
fn an_open_finding_of_no_change_s_commit_is_filed_under_the_home_feature() {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-open-home");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: String::new(),
        tasks: vec!["T228".to_owned()],
    }];
    let review = "FINDING aaa | scope | dependent: no | occurred: no | a line\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-34", &changes, review).unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, _: &str, _: &[String]| {
        asked.borrow_mut().push(f.to_owned());
        Ok(crate::review::Filed::bare("T240"))
    };
    let check = common.join("c1");
    std::fs::write(
        &check,
        "OPEN f1 | stops: no | left\nVERDICT: FINDINGS\nSTOPS: no\n",
    )
    .unwrap();
    let (_, code) =
        super::fixed((common, common), "u", "lane-34", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0);
    assert_eq!(asked.into_inner(), [super::HOME.to_owned()]);
}

/// 463 T049: in the develop branch layout each dispatch's `TREE=` is the coordinator's tree (the registry's entry), where
/// `make tier-review` runs - never the main checkout that holds the git common directory (the old shape's clone answer removed by
/// 476 T34).
#[test]
fn each_dispatch_names_the_coordinator_s_tree() {
    let dir = l7r_gate_core::ci::fixtures::scratch("review-layout");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let file = bundle_path(&common, "lane-9");
    let coordinator = crate::layout_world::coordinator_of(dir.path());
    let checkout = format!("TREE={} ", dir.path().display());
    assert!(!super::review_dispatch(&common, &file, "lane-9").contains(&checkout));
    let clone = format!("TREE={} ", coordinator.display());
    assert!(super::review_dispatch(&common, &file, "lane-9").contains(&clone));
    assert!(super::check_dispatch(&common, &file, "lane-9", "abc").contains(&clone));
}

/// `make tier-review DO=reply` is the general `make wait-reply FORM=verdict` (468 T35, folding T26's own reading onto T33's): an
/// interim stop is owed with the command again, the final `VERDICT:` reply is saved whole - its directory made, as the general
/// wait makes it - and the saved line points on to the record.
#[test]
fn the_reply_is_the_general_wait_in_the_verdict_form_and_points_on_to_the_record() {
    let said = |id: &str, text: &str| {
        json!({"type": "assistant", "message": {"id": id, "content": [{"type": "text", "text": text}]}})
            .to_string()
    };
    let dir = repo("lane-reply-cli");
    let tree = dir.path();
    let out = tree.join("agent.output");
    let reply = tree.join("reviews/lane-71-fixup.reply.md");
    let (o, r) = (out.to_str().unwrap(), reply.to_str().unwrap());
    let verdict = "OPEN f110 | stops: no | left alone on purpose\n\nVERDICT: FINDINGS\nSTOPS: no";
    std::fs::write(
        &out,
        said(
            "m1",
            "I'll wait for the background task's completion notification.",
        ),
    )
    .unwrap();
    let wait = l7r_gate_reviews::reviews::wait_reply::await_reply(
        &out,
        &reply,
        l7r_gate_reviews::reviews::wait_reply::Form::Verdict,
        std::time::Duration::ZERO,
        std::time::Duration::ZERO,
    )
    .unwrap();
    assert_eq!(wait.1, 3, "{}", wait.0);
    std::fs::write(
        &out,
        [said("m1", "I'll wait."), said("m2", verdict)].join("\n"),
    )
    .unwrap();
    let r = run(&["reply", o, r], &tree.join(".git"), tree);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{verdict}\n")
    );
    assert!(r.stdout.contains("saved to"), "{}", r.stdout);
    assert!(
        r.stdout.contains("make tier-review DO=record"),
        "{}",
        r.stdout
    );
    let r = run(
        &["reply", o, "/proc/no/such/r.md"],
        &tree.join(".git"),
        tree,
    );
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    assert!(r.stderr.contains("cannot write"), "{}", r.stderr);
}

/// The agent file says the rule this command serves (468 T26): the tier-cycle waits in its turn, never ends it on the reviewer.
#[test]
fn the_tier_cycle_agent_file_waits_for_its_reviewer_in_its_own_turn() {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/agents/tier-cycle.md");
    let text = std::fs::read_to_string(&file).unwrap();
    for rule in [
        "make tier-review DO=reply OUTPUT=",
        "Never end your turn while the reviewer runs",
        "468 T26",
        "make file-staged COMMITTED=1",
        "COMMIT=\"the ledger row of",
    ] {
        assert!(text.contains(rule), "{} lost {rule:?}", file.display());
    }
    let promised = text.contains("in the FOREGROUND - never `run_in_background`");
    assert!(!promised, "a foreground dispatch promised");
}

/// A FINDING DEFERRED TO A FILED TASK OUTLIVES ITS FIX-UP'S VOID (468 T106; lane-125, 2026-12-03 07:32Z): the fix-up check left
/// f180 - the before/after hook-cost figure, measurable only once 468 T106 runs on main - `OPEN ... | stops: no`, and it was filed
/// as a task; a cut then voided the fix-up, its `fixed` line answering nothing, so f180 read red again and ejected T106, the
/// change the GM most wanted landed. The filing is recorded as the finding's answer (`deferred`, the task's id) and a void leaves
/// it standing; the finding the voided fix-up answered in its code (f179) is red again, its fix gone with the commit.
#[test]
fn a_finding_the_fix_up_deferred_to_a_filed_task_stays_answered_when_the_fix_up_is_voided() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-deferred-void");
    let common = dir.path();
    let changes = [Change {
        commit: "93b9c6eb54".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review = "FINDING 93b9c6eb54 | prose | dependent: no | occurred: no | docs/guards.md still says hourly\n\
                  FINDING 93b9c6eb54 | scope | dependent: no | occurred: yes | no after figure\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-125", &changes, review).unwrap();
    let file = |_: &Path, _: &str, _: &str, _: &[String]| Ok(crate::review::Filed::bare("T116"));
    let check = common.join("c1");
    let reply = "ANSWERED f1 | the row restated\nOPEN f2 | stops: no | the after figure needs T106 live\nVERDICT: FINDINGS\nSTOPS: no\n";
    std::fs::write(&check, reply).unwrap();
    let (said, code) = super::fixed(
        (common, common),
        "u",
        "lane-125",
        "48c4a2da2d",
        &check,
        &file,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("  carried: f2 filed as 477 T116\n"), "{said}");
    let log = tier_review::read(common);
    let deferred: Vec<_> = log.iter().filter(|l| l["event"] == "deferred").collect();
    assert_eq!(deferred.len(), 1, "{log:?}");
    assert_eq!(
        (&deferred[0]["id"], &deferred[0]["task"]),
        (&json!("f2"), &json!("477 T116"))
    );
    tier_review::void(common, "v", "lane-125", "48c4a2da2d").unwrap();
    let units = tier_review::state(&tier_review::read(common), "lane-125").units();
    assert_eq!(units, ["review f1 prose"]);
}

/// 468 T106: a deferral the log cannot take is said with the filing, exit 1 - the task filed, its answer unrecorded.
#[test]
fn a_deferral_the_log_cannot_take_is_said() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-deferred-unwritable");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review = "FINDING aaa | scope | dependent: no | occurred: no | a line\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-1", &changes, review).unwrap();
    let log = tier_review::path(common);
    let file = |_: &Path, _: &str, _: &str, _: &[String]| {
        std::fs::remove_file(&log).unwrap();
        std::fs::create_dir(&log).unwrap();
        Ok(crate::review::Filed::bare("T9"))
    };
    let check = common.join("c1");
    std::fs::write(
        &check,
        "OPEN f1 | stops: no | left\nVERDICT: FINDINGS\nSTOPS: no\n",
    )
    .unwrap();
    let (said, code) =
        super::fixed((common, common), "u", "lane-1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    let both = "  carried: f1 filed as 477 T9\n  deferred: f1 NOT recorded - tier review: ";
    assert!(said.contains(both), "{said}");
}

/// 468 T152 (the GM 2026-12-04: a defect counts "only if defect means a real defect and not a lint error we're trivially fixing
/// which shouldn't even be its own task"), replaying lane-125: its fix-up 48c4a2da2d's own prose finding f183 (filed as 468 T113, a
/// doc line put above the wrong function) and a prose finding the fix-up left open (lane-123's f172, filed as 468 T101) are FOLDED -
/// no task filed, a `folded` line each, answered - while a scope finding beside them is filed exactly as before.
#[test]
fn a_fix_up_check_s_trivial_findings_are_folded_into_the_next_fix_up_and_a_real_one_still_filed() {
    use std::cell::RefCell;
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-fold-carry");
    let common = dir.path();
    let changes = [Change {
        commit: "93b9c6eb54".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review = "FINDING 93b9c6eb54 | edge | dependent: no | occurred: no | x\n\
                  FINDING 93b9c6eb54 | prose | dependent: no | occurred: no | GUARD_EDIT_OK sits unbackticked in a doc comment\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-125", &changes, review).unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, t: &str, _: &[String]| {
        asked.borrow_mut().push((f.to_owned(), t.to_owned()));
        Ok(crate::review::Filed::bare("T200"))
    };
    let check = common.join("c1");
    std::fs::write(
        &check,
        "ANSWERED f1 | done\nOPEN f2 | stops: no | left: a doc line\n\
         FINDING 48c4a2da2d | prose | dependent: no | occurred: no | stops: no | `env_of` sits between `within`'s doc comment and `fn within`\n\
         FINDING 48c4a2da2d | scope | dependent: no | occurred: no | stops: no | a behavior fix no finding names\nVERDICT: FINDINGS\nSTOPS: no\n",
    )
    .unwrap();
    let (said, code) = super::fixed(
        (common, common),
        "u",
        "lane-125",
        "48c4a2da2d",
        &check,
        &file,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    let f3 = "  folded: f3 (trivial: `prose`) into the next fix-up's list to mend - no task (468 T152)\n";
    assert!(said.contains(f3), "{said}");
    assert!(said.contains("  folded: f2 (trivial: "), "{said}");
    assert!(said.contains("  carried: f4 filed as 477 T200\n"), "{said}");
    let asked = asked.into_inner();
    assert_eq!(asked.len(), 1, "{asked:?}");
    let scope = asked[0].1.contains("own finding f4 (scope, stops: no");
    assert!(scope, "{asked:?}");
    let log = tier_review::read(common);
    let folded: Vec<&str> = log
        .iter()
        .filter(|l| l["event"] == "folded")
        .filter_map(|l| l["id"].as_str())
        .collect();
    assert_eq!(folded, ["f3", "f2"]);
    assert_eq!(run(&["state", "lane-125"], common, common).code, 0);
}

/// A fold the log cannot take (468 T152) is said, exit 1: the log made a directory by the filing of the scope finding before it.
#[test]
fn a_fold_the_log_cannot_take_is_said() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-fold-unwritable");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review =
        "FINDING aaa | prose | dependent: no | occurred: no | a doc line\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-1", &changes, review).unwrap();
    let log = tier_review::path(common);
    let file = |_: &Path, _: &str, _: &str, _: &[String]| {
        std::fs::remove_file(&log).unwrap();
        std::fs::create_dir(&log).unwrap();
        Err(crate::review::Refused::from("refused"))
    };
    let check = common.join("c1");
    std::fs::write(
        &check,
        "OPEN f1 | stops: no | left\nFINDING fff | scope | dependent: no | occurred: no | stops: no | a scope point\nVERDICT: FINDINGS\nSTOPS: no\n",
    )
    .unwrap();
    let (said, code) =
        super::fixed((common, common), "u", "lane-1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    let said_so = said.contains("  folded: f1 NOT recorded - tier review: ");
    assert!(said_so, "{said}");
    // 468 T180: the uncarry that follows it cannot be written either, and is said too
    let uncarried = said.contains("  uncarried: f1 NOT recorded - tier review: ");
    assert!(uncarried, "{said}");
}

mod criteria;
mod record_carry;
