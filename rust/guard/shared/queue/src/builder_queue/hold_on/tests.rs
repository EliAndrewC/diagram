use std::path::Path;

use karo_lane::pool_hold::Held;

use super::{stands, unmet};

fn put(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

const ASKED: &str =
    "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"Shall T1 go on?\"}\n";

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_condition_holds_until_its_question_is_answered_its_batch_landed_or_its_feature_closed() {
    let dir = karo_os::tempdir::TempDir::new("hold-on");
    let clone: &Path = &dir;
    let common = clone.join(".git");
    let on = |w: &str| unmet(clone, &common, w);
    std::fs::create_dir_all(&common).unwrap();
    let ask = clone.join("specs/open/features/449-a/gm-review.jsonl");
    put(&ask, ASKED);
    put(
        &clone.join("specs/open/features/449-a/spec.md"),
        "**Status**: Open\n",
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/449-a"), "- [ ] T1 x\n");
    assert_eq!(on("GM:449#0").as_deref(), Some("the GM (question 449#0)"));
    assert_eq!(on("GM:449#3"), None);
    assert_eq!(on("F449").as_deref(), Some("feature 449"));
    assert_eq!(on("F999"), None);
    assert_eq!(on("session").as_deref(), Some("session"));
    assert_eq!(on("price").as_deref(), Some("a new price"));
    // what a filing is held under
    assert_eq!((on("run"), on("pause"), on("filings")), (None, None, None));
    karo_lane::pool_hold::pause(&common, "the GM stopped it", "t").unwrap();
    assert_eq!(on("pause").as_deref(), Some("pause"));
    // no batch of the lane's log has that name
    assert_eq!(on("lane:lane-9"), None);
    assert_eq!(on("no condition"), None);
    let mut h = Held {
        name: "468 T1".to_owned(),
        reason: String::new(),
        utc: String::new(),
        until: None,
        on: vec!["GM:449#0".to_owned(), "F449".to_owned()],
        covers: None,
    };
    assert!(stands(clone, &common, &h));
    // answered: the feature still holds it; closed too: nothing does
    karo_records::gm_questions::close(&common, "449#0", "answered", &[], "t").unwrap();
    assert!(on("GM:449#0").is_none() && stands(clone, &common, &h));
    std::fs::create_dir_all(clone.join("specs/closed/features")).unwrap();
    std::fs::rename(
        clone.join("specs/open/features/449-a"),
        clone.join("specs/closed/features/449-a"),
    )
    .unwrap();
    assert!(!stands(clone, &common, &h));
    // with no condition it stands until it is lifted
    h.on.clear();
    assert!(stands(clone, &common, &h));
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_condition_names_its_batch_until_that_batch_lands() {
    let dir = karo_os::tempdir::TempDir::new("hold-on");
    let clone: &Path = &dir;
    let common = clone.join(".git");
    let log = karo_lane::lane_log::write::path(&common);
    let open = "{\"event\": \"batch\", \"batch\": \"lane-9\", \"changes\": []}\n";
    put(&log, open);
    let on = unmet(clone, &common, "lane:lane-9").unwrap();
    assert!(on.starts_with("the lane (batch lane-9 "), "{on}");
    let landed = "{\"event\": \"landed\", \"batch\": \"lane-9\", \"landed\": []}\n";
    put(&log, &format!("{open}{landed}"));
    assert_eq!(unmet(clone, &common, "lane:lane-9"), None);
}

// Would catch: a task that waits for the shared tools to be built with a commit offered before they are, or never.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_tools_condition_holds_until_the_shared_tools_are_built_with_its_commit() {
    use crate::testkit::git;
    let dir = karo_os::tempdir::TempDir::new("hold-on");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&clone).unwrap();
    karo_text::env::set("KARO_TOOLS_DIR", dir.join("tools"));
    git(&clone, &["init", "-q"]);
    let commit = |n: &str| {
        put(&clone.join("a"), n);
        git(&clone, &["add", "-A"]);
        git(&clone, &["commit", "-q", "-m", n]);
        git(&clone, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    let (old, new) = (commit("one"), commit("two"));
    let on = |sha: &str| unmet(&clone, &common, &format!("tools:{sha}"));
    let built = dir.join("tools/good/commit");
    put(&built, &old);
    let want = format!("the shared tools (built without {new} yet)");
    assert_eq!(on(&new), Some(want));
    assert_eq!(on(&old), None);
    // no such commit: it names nothing
    assert_eq!(on("0123456789"), None);
    put(&built, &new);
    assert_eq!(on(&new), None);
}
