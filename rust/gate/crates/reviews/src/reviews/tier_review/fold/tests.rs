//! A folded finding (468 T152): answered in its batch as a deferral is, handed to the next fix-up once, to a restart of that fix-up
//! again, to no other batch's after.

use serde_json::json;

use super::super::{read, record, state, Change, State};
use super::{fold, hand, handed, pending, Folded};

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

#[test]
fn a_fold_handed_to_a_voided_fix_up_is_handed_out_again_and_the_fix_up_check_is_told_the_folds_handed_to_it(
) {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-fold-voided");
    let common = dir.path();
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T1".to_owned()],
    }];
    let review = "FINDING aaa | prose | dependent: no | occurred: no | a doc line misplaced\nVERDICT: FINDINGS\n";
    record(common, "t", "lane-125", &changes, review).unwrap();
    fold(common, "u", "lane-125", "f1").unwrap();
    let one = pending(&read(common), "lane-126");
    hand(common, "v", "lane-126", &one).unwrap();
    // review f221 of lane-164: the check of lane-126's fix-up is told the fold, under its own heading
    let log = read(common);
    assert_eq!(handed(&log, "lane-126"), one);
    assert!(handed(&log, "lane-127").is_empty());
    let folds = handed(&log, "lane-126");
    let text = super::super::check_text("lane-126", "fff999", &[], &folds, "");
    let heading = text.contains("## The folds handed to this fix-up");
    let outside = text.contains("OUTSIDE the batch's own files too");
    let line = text.contains("- folded f1 of lane-125 (prose): a doc line misplaced");
    assert!(heading && outside && line, "{text}");
    assert!(!super::super::check_text("lane-126", "fff999", &[], &[], "").contains("folds handed"));
    assert!(pending(&log, "lane-127").is_empty());
    // a void of another batch's fix-up leaves the hand standing
    super::super::append(
        common,
        &[json!({"utc": "w", "event": "voided", "batch": "lane-130", "commit": "ccc"})],
    )
    .unwrap();
    assert!(pending(&read(common), "lane-127").is_empty());
    super::super::append(
        common,
        &[json!({"utc": "w", "event": "voided", "batch": "lane-126", "commit": "fff999"})],
    )
    .unwrap();
    assert_eq!(pending(&read(common), "lane-127"), one);
}
