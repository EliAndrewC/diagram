// What owes a capped round, on a scratch record.

use karo_gate_core::ci::fixtures::{commit_all, git, put};
use karo_gate_core::record::bundle::tests::held as scratch;
use serde_json::json;

use super::*;

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9);
}

#[test]
fn what_owes_a_round() {
    assert_eq!(
        owe_evidence("quote-check:0094#k", "@@ -0,0 +1 @@\n+ the k note"),
        "a changed line in `owes-round.diff` names it"
    );
    // a changed line that opens as a header does
    for diff in [
        "@@ -0,0 +1 @@\n+++ the k note",
        "@@ -1 +0,0 @@\n--- the k note",
    ] {
        assert_eq!(
            owe_evidence("quote-check:0094#k", diff),
            "a changed line in `owes-round.diff` names it"
        );
    }
    assert_eq!(
        owe_evidence("quote-check:0094#unfootnoted", ""),
        "a changed line in `owes-round.diff` names it"
    );
    assert_eq!(
        owe_evidence(
            "record-format:0094",
            "diff --git a/research/questions/0094-x.html b/x\n"
        ),
        "`owes-round.diff` changes a file of 0094"
    );
    let diff = "diff --git a/map-data/interactive/assets/modals/sheet/well.md b/x\n--- a\n+++ b/map-data/interactive/assets/modals/sheet/well.md\n@@ -1 +1,3 @@\n-Entry: x\n+++ a list\n+Entry: y\n+ continued\ndiff --git a/research/questions/0094-p.html b/research/questions/0094-p.html\n+++ b/research/questions/0094-p.html\n@@ -0,0 +1 @@\n+x";
    assert_eq!(
        owe_evidence("modal-depiction:sheet/well", diff),
        "`owes-round.diff` changes its Entry, a continuation, the page 0094-p.html line(s)"
    );
    assert!(owe_evidence("modal-depiction:sheet/nope", "").starts_with("NO changed line"));
    assert!(owe_evidence("intro-check:0095", "").starts_with("NO changed line"));
    assert_close(
        key_since(
            &[json!({"t": 5.0, "notes": ["k"]}), json!({"t": 7.0})],
            &[
                Unit {
                    slug: "q:0094#k".to_owned(),
                    occasion: String::new(),
                    fingerprint: String::new(),
                    reading: String::new(),
                    links: None,
                },
                Unit {
                    slug: "q:0094".to_owned(),
                    occasion: String::new(),
                    fingerprint: String::new(),
                    reading: String::new(),
                    links: None,
                },
            ],
            9.0,
        ),
        7.0,
    );
    assert_close(key_since(&[], &[], 0.0), 0.0);
    assert_close(
        key_since(
            &[json!({"t": 5.0, "notes": ["z"]})],
            &[Unit {
                slug: "q:0094#k".to_owned(),
                occasion: String::new(),
                fingerprint: String::new(),
                reading: String::new(),
                links: None,
            }],
            9.0,
        ),
        9.0,
    );
}

#[test]
fn the_capped_round_cause_reads_the_record_s_owed_list() {
    // the one test here that computes the owed list: about 35 `git` calls and 0.1 s on the fixture, which is why the cases below give the
    // list instead
    let root = scratch("arbiter-capped-real");
    karo_gate_core::record::testkit::edit_everything(&root);
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let files = vec!["research/questions/0094-trade.notes.html".to_owned()];
    let lines =
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 1.0, &[]).unwrap();
    assert!(lines[1].contains("- `quote-check:0094#k`: "));
}

#[test]
fn the_capped_round_cause() {
    let give =
        |owed: Result<Vec<Unit>, String>| super::GIVEN.with(|g| *g.borrow_mut() = Some(owed));
    give(Ok(Vec::new()));
    let root = scratch("arbiter-capped");
    karo_gate_core::record::testkit::edit_everything(&root);
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let files = vec!["research/questions/0094-trade.notes.html".to_owned()];
    assert!(
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 0.0, &[]).unwrap()[2]
            .contains("- none; the working tree only")
    );
    assert!(std::fs::read_to_string(out.join("owes-round.diff"))
        .unwrap()
        .contains("e.org/b"));
    // staged, the edit is the working tree's still (the ruling ask:501-T32-third-plan-round)
    git(&root, &["add", "-A"]);
    capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 0.0, &[]).unwrap();
    let staged = std::fs::read_to_string(out.join("owes-round.diff")).unwrap();
    assert!(staged.contains("e.org/b"), "{staged}");
    let lines = capped_round_cause(
        &root,
        &out,
        ("modal-research", "modal:sheet/well"),
        &[],
        0.0,
        &[],
    )
    .unwrap();
    assert!(lines[1].contains("- (nothing listed as owed)") || lines[1].contains("modal-"));
    give(Err("the classes would not parse".to_owned()));
    let lines =
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 1.0, &[]).unwrap();
    assert!(lines[1].contains("the record's owed list could not be read"));
    give(Ok(Vec::new()));
    git(&root, &["add", "-A"]);
    commit_all(&root, "now committed");
    let lines =
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 1.0, &[]).unwrap();
    assert!(lines[2].contains(" now committed"));
    assert!(capped_round_cause(
        &root,
        &root.join("research/STYLE.md"),
        ("quote-check", "q:0094"),
        &files,
        1.0,
        &[]
    )
    .is_err());
}

#[test]
fn a_small_since_is_read_as_a_timestamp_not_a_day_of_the_month() {
    // `--since=@1` with no zone is no timestamp to git's date parser, which reads the `1` as the first of this month at this time of
    // day: on a month's first day the window would open at about now and a commit a second old would fall out of it. So a commit dated
    // in January 1970 must be inside a window that opens at second 1.
    super::GIVEN.with(|g| *g.borrow_mut() = Some(Ok(Vec::new())));
    let root = scratch("arbiter-since-small");
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    put(&root, karo_gate_core::record::testkit::NOTES, "<ol></ol>\n");
    git(&root, &["add", "-A"]);
    let when = "@100000 +0000";
    karo_gate_core::ci::fixtures::git_at(&root, when, &["commit", "-qm", "dated in 1970"]);
    let files = vec![karo_gate_core::record::testkit::NOTES.to_owned()];
    let lines =
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 1.0, &[]).unwrap();
    assert!(lines[2].contains(" dated in 1970"), "{lines:?}");
    assert_eq!(since_arg(1), "--since=@1 +0000");
}

#[test]
fn a_round_with_nothing_owed_and_no_change() {
    super::GIVEN.with(|g| *g.borrow_mut() = Some(Ok(Vec::new())));
    let root = scratch("cause-rare");
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    // asked as the program is: the last round's time opens the window
    let on = json!({"check": "intro-check", "subject": "q:0095", "files": [], "out": out.to_string_lossy(), "rounds": [{"t": 1.0}]});
    let lines = section(&root, &on).unwrap();
    assert!(lines[1].contains("- (nothing listed as owed)"));
    assert_eq!(
        std::fs::read_to_string(out.join("owes-round.diff")).unwrap(),
        "(no change since the last round)\n"
    );
    let bare = json!({"check": "intro-check", "subject": "q:0095", "out": out.to_string_lossy()});
    assert_eq!(section(&root, &bare).unwrap().len(), 3);
}
