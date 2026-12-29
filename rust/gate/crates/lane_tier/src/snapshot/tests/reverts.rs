// A snapshot of `staging` whose lane eject (`eject: revert <feature> <tasks> (<sha>) ...`) reverts a hand-in `develop` already
// holds is held red with one owed line naming the task and its files, `develop` unmoved and nothing ejected: promoted, it would
// take finished work off `develop`. The files put back on `staging` move it.

use super::*;

use crate::snapshot::REVERTS;

impl World {
    // A commit on `staging`'s tip writing `files` (a `None` text removes the file) under `msg`, `staging` moved to it.
    pub(super) fn on_staging(&self, files: &[(&str, Option<&str>)], msg: &str) -> String {
        let side = self.root.with_file_name("hand");
        if !side.is_dir() {
            let at = side.to_string_lossy();
            git(&self.root, &["worktree", "add", "-q", "--detach", &at]);
        }
        git(&side, &["checkout", "-q", "--detach", STAGING]);
        for (file, text) in files {
            let path = side.join(file);
            match text {
                Some(t) => {
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, t).unwrap();
                }
                None => std::fs::remove_file(path).unwrap(),
            }
        }
        git(&side, &["add", "-A"]);
        git(&side, &["commit", "-qm", msg]);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &sha]);
        sha
    }
}

fn green() -> Make {
    Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    }
}

// Asserts DEVELOP_KEEPS_TICKED_WORK.standing_revert_holds_snapshot.
#[test]
fn a_snapshot_whose_eject_reverts_a_hand_in_develop_holds_is_held_red_and_owed_once() {
    let w = World::new("check-reverts");
    let m = green();
    let mut seen = None;
    let code = "rust/fix.rs";
    let handed = w.on_staging(
        &[
            (code, Some("fn fixed() {}\n")),
            ("rust/old.rs", Some("a\n")),
        ],
        "477 T440",
    );
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    // the lane's eject: the hand-in's code reverted on staging, its record (specs/) kept
    let short = &handed[..10];
    let msg = format!(
        "eject: revert 477-lane-builder-followups T440 ({short}) of snapshot b32fbd18b4 - refusal"
    );
    let eject = w.on_staging(
        &[
            (code, None),
            ("rust/old.rs", Some("b\n")),
            ("specs/open/features/477-x/plan.md", Some("# plan\n")),
        ],
        &msg,
    );
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed, "develop moved over the revert");
    assert_eq!(w.tip(STAGING), eject, "something was ejected");
    let own = lines(&w.common);
    let run = own.iter().rfind(|l| l["event"] == "run").unwrap();
    assert_eq!(run["code"], 1);
    assert_eq!(run["red"], serde_json::json!([REVERTS]));
    let owed: Vec<&Value> = own.iter().filter(|l| l["event"] == "owed").collect();
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0]["why"], REVERTS);
    let said = owed[0]["line"].as_str().unwrap();
    let named = said.contains("477-lane-builder-followups T440");
    assert!(named, "{said}");
    assert!(said.contains("rust/fix.rs, rust/old.rs"), "{said}");
    assert!(!said.contains("specs/open/features/477-x"), "{said}");
    assert!(said.contains("git checkout develop -- "), "{said}");
    assert!(!own.iter().any(|l| l["event"] == "eject"));
    // not run again until staging moves
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(lines(&w.common).len(), own.len());
    // one file put back still leaves the other reverted
    w.on_staging(&[(code, Some("fn fixed() {}\n"))], "477 T481 half");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    let own = lines(&w.common);
    let said = own.iter().rfind(|l| l["event"] == "owed").unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(said.contains("(rust/old.rs)"), "{said}");
    // every file put back as develop has it: develop moves
    let mended = w.on_staging(&[("rust/old.rs", Some("a\n"))], "477 T481");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), mended);
}

// An eject of a hand-in `develop` never took (the usual eject, of a red snapshot's own change) holds nothing. A reverted file a
// later commit edits again is held while a line the hand-in added is missing, and moves once the hand-in's lines stand again beside
// the edit.
// Asserts DEVELOP_KEEPS_TICKED_WORK.standing_revert_holds_snapshot.
// Asserts DEVELOP_KEEPS_TICKED_WORK.edited_file_read_by_lines.
#[test]
fn an_eject_of_a_hand_in_develop_lacks_moves_and_an_edit_after_a_revert_is_held() {
    let w = World::new("check-reverts-not");
    let m = green();
    let mut seen = None;
    let msg = "eject: revert 477-x T9 (0123456789) of snapshot 0123456789 - red";
    let eject = w.on_staging(&[("rust/a.rs", Some("a\n"))], msg);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), eject);
    let handed = w.on_staging(&[("rust/b.rs", Some("b\n\n"))], "477 T10");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    let short = &handed[..10];
    let msg = format!("eject: revert 477-x T10 ({short}) of snapshot 0123456789 - red");
    w.on_staging(&[("rust/b.rs", Some("c\n"))], &msg);
    w.on_staging(&[("rust/b.rs", Some("d\n"))], "477 T11");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(
        w.tip(DEVELOP),
        handed,
        "develop moved over the edited revert"
    );
    let own = lines(&w.common);
    let said = own.iter().rfind(|l| l["event"] == "owed").unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        said.contains("477-x T10") && said.contains("(rust/b.rs)"),
        "{said}"
    );
    let mended = w.on_staging(&[("rust/b.rs", Some("b\nd\n"))], "477 T12");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), mended);
}

// A hand-in that only removed lines, its eject putting them back and a later commit editing the file: held while the removed run
// stands again with its neighbors, moved once it is gone.
// Asserts DEVELOP_KEEPS_TICKED_WORK.edited_file_read_by_lines.
#[test]
fn a_removal_put_back_by_an_eject_and_edited_since_is_held() {
    let w = World::new("check-reverts-removed");
    let m = green();
    let mut seen = None;
    w.on_staging(&[("rust/c.rs", Some("x\ny\nz\n"))], "477 T20");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let handed = w.on_staging(&[("rust/c.rs", Some("x\nz\n"))], "477 T21");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    let short = &handed[..10];
    let msg = format!("eject: revert 477-x T21 ({short}) of snapshot 0123456789 - red");
    w.on_staging(&[("rust/c.rs", Some("x\ny\nz\n"))], &msg);
    w.on_staging(&[("rust/c.rs", Some("x\ny\nz\nw\n"))], "477 T22");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(
        w.tip(DEVELOP),
        handed,
        "develop moved over the removal put back"
    );
    let mended = w.on_staging(&[("rust/c.rs", Some("x\nz\nw\n"))], "477 T23");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), mended);
}

// An eject that a later repair of the same task in the same snapshot cancels does not refuse, though the repair mended the
// hand-in's code and so a line it added has changed; the net change against `develop` of the eject's files is written to the
// attempt as information. A repair a later eject reverts cancels nothing.
// Asserts DEVELOP_KEEPS_TICKED_WORK.later_repair_cancels.
#[test]
fn an_eject_a_later_repair_of_its_task_cancels_does_not_refuse() {
    let w = World::new("check-reverts-repaired");
    let m = green();
    let mut seen = None;
    let code = "rust/run.rs";
    let handed = w.on_staging(&[(code, Some("fn run() {}\nfn wait() {}\n"))], "486 T12");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    let short = &handed[..10];
    let msg =
        format!("eject: revert 486-one-writer-one-home T12 ({short}) of snapshot {short} - red");
    w.on_staging(&[(code, None)], &msg);
    let repair = w.on_staging(
        &[(code, Some("fn run() {}\nfn wait_lock_free() {}\n"))],
        "486 T12 repair r526: lane-484's cover red mended",
    );
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), repair, "the repaired eject held develop");
    let own = lines(&w.common);
    assert!(!own.iter().any(|l| l["why"] == REVERTS), "{own:?}");
    let run = own.iter().rfind(|l| l["event"] == "run").unwrap();
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    let noted = attempt.contains("486-one-writer-one-home T12")
        && attempt.contains("+fn wait_lock_free() {}");
    assert!(noted, "{attempt}");
    // a repair a later eject reverts cancels nothing: the first eject stands, held
    let short = &repair[..10];
    let again =
        format!("eject: revert 486-one-writer-one-home T12 ({short}) of snapshot {short} - red");
    w.on_staging(&[(code, None)], &again);
    let r = w.on_staging(
        &[(code, Some("fn run() {}\n"))],
        "486 T12 repair r600: half",
    );
    let short = &r[..10];
    let gone =
        format!("eject: revert 486-one-writer-one-home T12 ({short}) of snapshot {short} - red");
    w.on_staging(&[(code, None)], &gone);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(
        w.tip(DEVELOP),
        repair,
        "an eject whose repair was ejected moved develop"
    );
    let own = lines(&w.common);
    assert_eq!(
        own.iter().rfind(|l| l["event"] == "owed").unwrap()["why"],
        REVERTS
    );
}

// The same reverts-develop state - the same ejects still reverting the same files, `develop` where it stood, their repair's lines
// unchanged - owes its line once, and a later snapshot of it is held red quietly, so the session is not woken at every snapshot
// while the repair is waited for. It is said again an hour on, or at once when its repair is filed, briefed or handed in.
// Asserts DEVELOP_KEEPS_TICKED_WORK.said_once_a_state.
#[test]
fn the_same_reverts_state_is_owed_once_then_hourly_or_when_its_repair_moves() {
    let w = World::new("check-reverts-quiet");
    let m = green();
    let mut seen = None;
    let code = "rust/fix.rs";
    let handed = w.on_staging(&[(code, Some("fn fixed() {}\n"))], "477 T620");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let short = &handed[..10];
    let msg = format!(
        "eject: revert 477-lane-builder-followups T620 ({short}) of snapshot b32fbd18b4 - refusal"
    );
    w.on_staging(&[(code, None)], &msg);
    let owed = |w: &World| {
        lines(&w.common)
            .iter()
            .filter(|l| l["event"] == "owed" && l["why"] == REVERTS)
            .count()
    };
    let runs = |w: &World| {
        lines(&w.common)
            .iter()
            .filter(|l| l["event"] == "run")
            .count()
    };
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(owed(&w), 1);
    // another hand-in moves staging: the snapshot runs, held red, and owes nothing new
    w.on_staging(&[("rust/other.rs", Some("x\n"))], "477 T700");
    let before = runs(&w);
    assert!(one_step(&w, &m, 0.0, 200.0, &mut seen));
    assert_eq!(runs(&w), before + 1, "the snapshot was not run");
    assert_eq!(w.tip(DEVELOP), handed);
    assert_eq!(owed(&w), 1, "the same state owed again");
    // its repair filed: said again
    let dir = w.common.join(karo_text::names::LANE_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let filed =
        r#"{"repair":"r576","feature":"477-lane-builder-followups","tasks":["T620"],"kind":"fix"}"#;
    let other =
        r#"{"repair":"r9","feature":"477-lane-builder-followups","tasks":["T1"],"kind":"fix"}"#;
    let repairs = dir.join(karo_queue::builder_queue::repairs::FILE);
    std::fs::write(&repairs, format!("{other}\n{filed}\n")).unwrap();
    w.on_staging(&[("rust/other.rs", Some("y\n"))], "477 T701");
    assert!(one_step(&w, &m, 0.0, 300.0, &mut seen));
    assert_eq!(owed(&w), 2, "the repair's filing was not said");
    // briefed: said again; another repair's brief is not its
    let pool = w.common.join(karo_text::names::POOL_LOG);
    let brief = |r: &str| format!("{{\"event\":\"brief\",\"repair\":\"{r}\"}}\n");
    std::fs::write(&pool, brief("r9")).unwrap();
    w.on_staging(&[("rust/other.rs", Some("z\n"))], "477 T702");
    assert!(one_step(&w, &m, 0.0, 400.0, &mut seen));
    assert_eq!(owed(&w), 2, "another repair's brief was said");
    std::fs::write(&pool, brief("r9") + &brief("r576")).unwrap();
    w.on_staging(&[("rust/other.rs", Some("w\n"))], "477 T703");
    assert!(one_step(&w, &m, 0.0, 500.0, &mut seen));
    assert_eq!(owed(&w), 3, "the repair's brief was not said");
    // an hour after it was last said, unchanged: said again
    w.on_staging(&[("rust/other.rs", Some("v\n"))], "477 T704");
    assert!(one_step(&w, &m, 0.0, 500.0 + 3599.0, &mut seen));
    assert_eq!(owed(&w), 3);
    w.on_staging(&[("rust/other.rs", Some("u\n"))], "477 T705");
    assert!(one_step(&w, &m, 0.0, 500.0 + 3600.0, &mut seen));
    assert_eq!(owed(&w), 4, "not said again after an hour");
}

// Would catch a line the hand-in added that opens with plus signs taken for the diff's header, and so its loss moved to `develop`.
// Asserts DEVELOP_KEEPS_TICKED_WORK.edited_file_read_by_lines.
#[test]
fn an_added_line_of_plus_signs_taken_out_by_an_eject_is_held() {
    let w = World::new("check-reverts-plus");
    let m = green();
    let mut seen = None;
    w.on_staging(&[("rust/c.rs", Some("x\n"))], "477 T20");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let handed = w.on_staging(&[("rust/c.rs", Some("x\n++ y\n"))], "477 T21");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
    let short = &handed[..10];
    let msg = format!("eject: revert 477-x T21 ({short}) of snapshot 0123456789 - red");
    w.on_staging(&[("rust/c.rs", Some("x\n"))], &msg);
    w.on_staging(&[("rust/c.rs", Some("x\nw\n"))], "477 T22");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), handed);
}
