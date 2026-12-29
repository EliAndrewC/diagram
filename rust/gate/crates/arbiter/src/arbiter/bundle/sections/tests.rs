// The arbiter bundle's sections, each on a scratch repository.

// A root carrying an empty environment, so that a test never reads the session's exports.
fn own(root: &std::path::Path) -> l7r_text::env::Rooted {
    l7r_text::env::Rooted::with(root.to_path_buf(), &[])
}

use l7r_gate_core::ci::fixtures::task_files;
use serde_json::{json, Value};

use super::*;
use crate::record::bundle::tests::{held as scratch, state};
use l7r_gate_core::ci::fixtures::{commit_all, git, put};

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
    // the one test here that computes the owed list, so that the arbiter's own reading of it is tested once: about 35 `git` calls and
    // 0.1 s on the fixture, which is why the cases below give the list instead
    let root = scratch("arbiter-capped-real");
    crate::record::testkit::edit_everything(&root);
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
    crate::record::testkit::edit_everything(&root);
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
    put(&root, crate::record::testkit::NOTES, "<ol></ol>\n");
    git(&root, &["add", "-A"]);
    let when = "@100000 +0000";
    l7r_gate_core::ci::fixtures::git_at(&root, when, &["commit", "-qm", "dated in 1970"]);
    let files = vec![crate::record::testkit::NOTES.to_owned()];
    let lines =
        capped_round_cause(&root, &out, ("quote-check", "q:0094"), &files, 1.0, &[]).unwrap();
    assert!(lines[2].contains(" dated in 1970"), "{lines:?}");
    assert_eq!(since_arg(1), "--since=@1 +0000");
}

#[test]
fn the_cascade_and_the_oscillation() {
    let root = scratch("arbiter-flow");
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let d = root.join("specs/open/features/500-f");
    let events = [
        json!({"ev": "PreToolUse", "tool": "Edit", "cat": "edit", "path": "/x/notes/a.html", "t": "2026-10-11T10:00:01Z", "old": "A", "new": "B"}),
        json!({"ev": "PreToolUse", "tool": "Edit", "cat": "edit", "path": "/x/notes/a.html", "t": "2026-10-11T10:00:02Z", "old": "B", "new": "A"}),
        json!({"ev": "PreToolUse", "tool": "Agent", "agent": "quote-check", "t": "2026-10-11T10:00:03Z"}),
        json!({"ev": "PreToolUse", "tool": "Edit", "old": ""}),
        json!({"ev": "PostToolUse"}),
    ];
    let log: String = events
        .iter()
        .map(|e| e.to_string() + "\n")
        .collect::<String>()
        + "not json\n\n";
    let path = l7r_text::layout::log_path_in(&root, "500-f", own(&root).reader());
    put(
        &root,
        &path.strip_prefix(&root).unwrap().to_string_lossy(),
        &log,
    );
    let all = flow_sections(&own(&root), &out, Some(&d), &[]).unwrap();
    assert!(
        all[0].contains("the last 3 edits and dispatches on the feature")
            && all[1].contains("- /x/notes/a.html at 10:00:02: an edit put back")
    );
    let mine = flow_sections(&own(&root), &out, Some(&d), &["notes/a.html".to_owned()]).unwrap();
    assert!(mine[0].contains("the last 2 edits on the unit's files,"));
    let none = flow_sections(
        &own(&root),
        &out,
        None,
        &["research/questions/0094-trade.html".to_owned()],
    )
    .unwrap();
    assert!(
        none[0].contains("(from the git log - the event log held no edit on them)")
            && none[1].contains("- none on the unit's files (from the git log")
    );
    assert!(std::fs::read_to_string(out.join("cascade.txt"))
        .unwrap()
        .contains(" commit "));
    assert!(flow_sections(&own(&root), &root.join("research/STYLE.md"), None, &[]).is_err());
}

#[test]
fn the_round_counters() {
    let root = scratch("arbiter-counters");
    assert!(round_counter(&root, "quote-check|q:0094").is_empty());
    state(
        &root,
        &json!({"rounds": {"quote-check|q:0094": 3, "record-format|q:0094": 2}, "rebased": {"quote-check|q:0094": {"n": 1}}}),
    );
    assert!(round_counter(&root, "quote-check|q:0094")[0].contains("3 round(s) counted; a new change rebased the count at round 1 (`rust/guard/shared/check_rounds/src/checks/rounds.rs`, the cap ROUND_CAP = 2"));
    assert!(!round_counter(&root, "record-format|q:0094")[0].contains("rebased"));
    put(&root, ".git/checks-open.json", "not json");
    assert!(round_counter(&root, "quote-check|q:0094").is_empty());
    state(&root, &json!({}));
    put(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/500-f\"}",
    );
    put(
        &root,
        ".git/review-rounds.json",
        &json!({"specs/open/features/500-f": {"u": ["u@0", "u@99999999999", "bare"]}}).to_string(),
    );
    assert!(
        round_counter(&root, "u")[0].contains("epoch: never (nothing landed)")
            && round_counter(&root, "u")[0].contains("Rounds counted after it: 3 of the 3 kept")
    );
    task_files(&root.join("specs/open/features/500-f"), "x");
    let at = commit_all(&root, "landed");
    git(&root, &["update-ref", "refs/remotes/origin/main", &at]);
    let counted = &round_counter(&root, "u")[0];
    assert!(
        counted.contains("Rounds counted after it: 1 of the 3 kept - u@99999999999")
            && counted.contains("Z (the feature's tasks.md")
    );
    // a pointer kept from before the feature's directory moved: its landing is looked for where the feature stands now
    let old = json!({"specs/500-f": {"u": ["u@0", "u@99999999999"]}}).to_string();
    put(&root, ".git/review-rounds.json", &old);
    let pointer = json!({"feature_directory": "specs/500-f"}).to_string();
    put(&root, ".tooling/feature.json", &pointer);
    assert!(round_counter(&root, "u")[0].contains("1 of the 2 kept - u@99999999999"));
    // a standalone task's rounds are set back by a finished one's file, the home having no tasks.md
    let home = "specs/open/standalone-tasks";
    let pointer = json!({ "feature_directory": home }).to_string();
    put(&root, ".tooling/feature.json", &pointer);
    let kept = json!({home: {"u": ["u@0", "u@99999999999"]}}).to_string();
    put(&root, ".git/review-rounds.json", &kept);
    put(&root, "specs/closed/standalone-tasks/S1.md", "x");
    let at = commit_all(&root, "S1 finished");
    git(&root, &["update-ref", "refs/remotes/origin/main", &at]);
    let counted = &round_counter(&root, "u")[0];
    assert!(counted.contains("1 of the 2 kept - u@99999999999"));
    put(&root, ".tooling/feature.json", "{}");
    assert!(round_counter(&root, "none")[0].contains("0 of the 0 kept - none"));
}

#[test]
fn the_red_gates() {
    let root = scratch("arbiter-red");
    assert!(red_gate_runs(&root)[0].contains("- (no red make done in the run log)"));
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&root, ".git/l7r-records/run-log/a/1.json", &json!({"target": "done", "result": "failed: 2 tests", "commit": head, "utc": "t1", "failed_tests": 2, "failed_names": ["t::a"]}).to_string());
    put(
        &root,
        ".git/l7r-records/run-log/a/2.json",
        &json!({"target": "done", "result": "failed", "commit": head, "utc": "t2"}).to_string(),
    );
    put(
        &root,
        ".git/l7r-records/run-log/a/3.json",
        &json!({"target": "done", "result": "failed: tree moved"}).to_string(),
    );
    put(
        &root,
        ".git/l7r-records/run-log/a/4.json",
        &json!({"target": "done", "result": "failed", "commit": "deadbeef"}).to_string(),
    );
    put(
        &root,
        ".git/l7r-records/run-log/a/5.json",
        &json!({"target": "done", "result": "failed", "utc": "t5"}).to_string(),
    );
    put(&root, ".git/l7r-records/run-log/a/6.json", "bad");
    put(
        &root,
        ".git/l7r-records/run-log/a/7.json",
        &json!({"target": "quick", "result": "failed"}).to_string(),
    );
    let text = &red_gate_runs(&root)[0];
    assert!(
        text.contains("- t1 at ")
            && text.contains("  - t::a")
            && text.contains("the same commit")
            && text.contains("a run without a commit")
    );
    put(&root, "x.txt", "x");
    let next = commit_all(&root, "next");
    assert_eq!(
        between(&root, &json!({"commit": head}), &json!({"commit": next}))[0],
        format!("  between {head} and {next}:")
    );
    assert!(between(
        &root,
        &json!({"commit": "aaaaaaa"}),
        &json!({"commit": "bbbbbbb"})
    )[0]
    .contains("no diff from"));
    // past the lines a diff is shown whole in, over files short enough for the git in memory to draw each one's `--stat`
    for n in 0..40 {
        put(&root, &format!("big{n}.txt"), &"line\n".repeat(40));
    }
    let big = commit_all(&root, "big");
    assert!(
        between(&root, &json!({"commit": next}), &json!({"commit": big}))[0]
            .contains("its stat alone")
    );
    assert!(own_line(Path::new("/proc")).is_none());
}

#[test]
fn evidence_pool_and_claims() {
    let root = scratch("arbiter-evidence");
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    put(&root, "e/route-a.txt", "the route");
    put(&root, "e2/route-a.txt", "the pool held");
    let (a, b) = (
        root.join("e/route-a.txt").to_string_lossy().into_owned(),
        root.join("e2/route-a.txt").to_string_lossy().into_owned(),
    );
    let lines = evidence_section(&out, &[a.clone(), b.clone(), "/no/such".to_owned()]).unwrap();
    assert!(
        lines[0].contains("- `evidence/route-a.txt` (from")
            && lines[0].contains("- `evidence/route-a-2.txt`")
            && lines[0].contains("- MISSING: `/no/such`")
    );
    assert!(evidence_section(&out, &[]).unwrap().is_empty());
    std::fs::write(out.join("evidence2"), "x").unwrap();
    assert!(evidence_section(&out.join("evidence2"), &[a.clone()]).is_err());
    assert!(pool_unstated("which word?", &[]).is_empty());
    assert_eq!(
        pool_unstated("does the route regress the maps?", &[a.clone(), a.clone()]),
        vec![
            "the question names a route or a regression and states no pool result",
            &format!("{a}: a route's evidence states no pool result")
        ]
    );
    assert!(pool_unstated("does the route regress the maps?", &[b]).is_empty());
    // a question that names the map data's folder is one of the maps
    let why = "does the route change map-data/knobs.json?";
    assert!(!pool_unstated(why, std::slice::from_ref(&a)).is_empty());
    // the claims the section reads are a Rust file's
    put(&root, "rust/phases/src/lib.rs", "impl Mod {\n    // Research: cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft\n    pub const ROUND_CAP: u32 = 12;\n}\n\n// Research: o - GUESS: about 3 households\npub fn other() {}\n\n// Research: t - CONVENTION: nothing named\npub struct Third;\n");
    put(
        &root,
        "docs/generated/claims-index.json",
        "{\"rust/phases/src/lib.rs::Mod.ROUND_CAP#cap\": {\"verdict\": \"IN-STEP\"}}\n",
    );
    assert!(claims_section(&root, &["nothing named here".to_owned()])
        .unwrap()
        .is_empty());
    let got = claims_section(
        &root,
        &["Is `ROUND_CAP` 12 ft, or 3 households, or 99 px?".to_owned()],
    )
    .unwrap();
    assert!(got[0].contains("- `rust/phases/src/lib.rs::Mod.ROUND_CAP#cap` - a research page: `cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft` (last verdict IN-STEP)") && got[0].contains("- `3 households`: `rust/phases/src/lib.rs::other#o` - GUESS: `o - GUESS: about 3 households` (last verdict none)") && got[0].contains("- `99 px`: no claim states it"), "{got:?}");
    assert!(claims_section(&root, &["`Nothing`".to_owned()])
        .unwrap()
        .is_empty());
}

#[test]
fn the_sections_rare_paths() {
    // the owed list given, not computed: the owed crate tests that computation
    super::GIVEN.with(|g| *g.borrow_mut() = Some(Ok(Vec::new())));
    let root = scratch("arbiter-sections-rare");
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let lines = capped_round_cause(&root, &out, ("intro-check", "q:0095"), &[], 0.0, &[]).unwrap();
    assert!(lines[1].contains("- (nothing listed as owed)"));
    assert_eq!(
        std::fs::read_to_string(out.join("owes-round.diff")).unwrap(),
        "(no change since the last round)\n"
    );
    assert_eq!(
        reversals(
            &[
                json!({"ev": "PreToolUse", "tool": "Edit", "old": "A", "new": "B"}),
                json!({"ev": "PreToolUse", "tool": "Edit", "old": "B", "new": "A"})
            ]
            .iter()
            .filter_map(Value::as_object)
            .collect::<Vec<_>>()
        ),
        vec![("None".to_owned(), "None".to_owned())]
    );
    let plain = crate::checks::scratch("arbiter-sections-plain");
    assert!(round_counter(&plain, "u").is_empty());
    put(&root, "e.txt", "x");
    let e = root.join("e.txt").to_string_lossy().into_owned();
    evidence_section(&out, std::slice::from_ref(&e)).unwrap();
    assert!(evidence_section(&out, &[e]).unwrap()[0].contains("e-2.txt"));
    put(&root, "rust/phases/src/lib.rs", "impl Mod {\n    // Research: cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft\n    pub const ROUND_CAP: u32 = 12;\n}\n");
    let got = claims_section(&root, &["the ROUND_CAP of it".to_owned()]).unwrap();
    assert!(got[0].contains("ROUND_CAP"), "{got:?}");
}

// The pair guard counts a unit's rounds in the clone's `review-rounds.json`, in its common git directory. A linked worktree's `.git`
// is a file, so looked for under it the counter is never read and the bundle carries no round count.
#[test]
fn a_linked_worktree_reads_the_clones_round_counter() {
    let root = scratch("arbiter-counters-linked");
    let wt = root.join("linked");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &wt.to_string_lossy()],
    );
    put(
        &wt,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/500-f\"}",
    );
    put(
        &root,
        ".git/review-rounds.json",
        &json!({"specs/open/features/500-f": {"u": ["u@1"]}}).to_string(),
    );
    assert!(round_counter(&wt, "u")[0].contains("1 of the 1 kept"));
}
