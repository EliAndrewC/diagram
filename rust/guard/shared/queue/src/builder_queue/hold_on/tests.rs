use std::path::Path;

use l7r_lane::pool_hold::Held;

use super::{stands, unmet};

fn put(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

const ASKED: &str =
    "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"Shall T1 go on?\"}\n";

#[test]
fn a_condition_holds_until_its_question_is_answered_its_batch_landed_or_its_feature_closed() {
    let dir = l7r_os::tempdir::TempDir::new("hold-on");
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
    put(
        &clone.join("specs/open/features/449-a/tasks.md"),
        "- [ ] T1 x\n",
    );
    assert_eq!(on("GM:449#0").as_deref(), Some("the GM (question 449#0)"));
    assert_eq!(on("GM:449#3"), None);
    assert_eq!(on("F449").as_deref(), Some("feature 449"));
    assert_eq!(on("F999"), None);
    assert_eq!(on("session").as_deref(), Some("session"));
    // what a filing is held under
    assert_eq!((on("run"), on("pause"), on("filings")), (None, None, None));
    l7r_lane::pool_hold::pause(&common, "the GM stopped it", "t").unwrap();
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
    l7r_records::gm_questions::close(&common, "449#0", "answered", &[], "t").unwrap();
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

#[test]
fn a_lane_condition_names_its_batch_until_that_batch_lands() {
    let dir = l7r_os::tempdir::TempDir::new("hold-on");
    let clone: &Path = &dir;
    let common = clone.join(".git");
    let log = l7r_lane::lane_log::write::path(&common);
    let open = "{\"event\": \"batch\", \"batch\": \"lane-9\", \"changes\": []}\n";
    put(&log, open);
    let on = unmet(clone, &common, "lane:lane-9").unwrap();
    assert!(on.starts_with("the lane (batch lane-9 "), "{on}");
    let landed = "{\"event\": \"landed\", \"batch\": \"lane-9\", \"landed\": []}\n";
    put(&log, &format!("{open}{landed}"));
    assert_eq!(unmet(clone, &common, "lane:lane-9"), None);
}
