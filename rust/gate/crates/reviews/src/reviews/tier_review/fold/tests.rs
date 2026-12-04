//! A folded finding (468 T152): answered in its batch as a deferral is, handed to the next fix-up once, to a restart of that fix-up
//! again, to no other batch's after.

use serde_json::json;

use super::super::{read, record, state, Change, State};
use super::{fold, hand, pending, Folded};

#[test]
fn a_fold_answers_its_finding_is_pending_until_handed_and_then_only_to_the_batch_it_was_handed_to()
{
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-fold");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T1".to_owned()],
    }];
    let review = "FINDING aaa | prose | dependent: no | occurred: no | a doc line misplaced\nVERDICT: FINDINGS\n";
    record(common, "t", "lane-125", &changes, review).unwrap();
    assert!(matches!(state(&read(common), "lane-125"), State::Red(_)));
    assert!(pending(&read(common), "lane-126").is_empty());
    fold(common, "u", "lane-125", "f1").unwrap();
    fold(common, "u", "lane-125", "f1").unwrap();
    // a fold of an id no finding line holds is handed to no one
    fold(common, "u", "lane-125", "f9").unwrap();
    let log = read(common);
    assert_eq!(log.iter().filter(|l| l["event"] == "folded").count(), 2);
    assert_eq!(state(&log, "lane-125"), State::Green);
    let one = Folded {
        batch: "lane-125".to_owned(),
        id: "f1".to_owned(),
        class: "prose".to_owned(),
        text: "a doc line misplaced".to_owned(),
    };
    assert_eq!(pending(&log, "lane-126"), [one.clone()]);
    hand(common, "v", "lane-126", &[one.clone()]).unwrap();
    hand(common, "v", "lane-126", &[one.clone()]).unwrap();
    hand(common, "v", "lane-126", &[]).unwrap();
    let log = read(common);
    let handed = log
        .iter()
        .filter(|l| l["event"] == "folded-to")
        .collect::<Vec<_>>();
    assert_eq!(handed.len(), 1);
    assert_eq!(handed[0]["to"], json!("lane-126"));
    assert_eq!(pending(&log, "lane-126"), [one]);
    assert!(pending(&log, "lane-127").is_empty());
}

#[test]
fn a_log_that_cannot_be_written_is_said() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-fold-ro");
    let common = dir.path().join("a-file");
    std::fs::write(&common, "").unwrap();
    assert!(fold(&common, "u", "b", "f1").is_err());
    let f = Folded {
        batch: "b".to_owned(),
        id: "f1".to_owned(),
        class: String::new(),
        text: String::new(),
    };
    assert!(hand(&common, "u", "c", &[f]).is_err());
}
