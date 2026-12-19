// The reply after the fix-up's commit on a bare directory (491 T07, plan D4): what is owed again, what is refused, and the batch
// read again after. The two commits made one are the kept end-to-end test's (`run::tests::stream::e2e`).

use l7r_base::tempdir::TempDir;

use super::super::tests::{entry, lane, of};
use super::*;

const REF: &str = "refs/l7r/batch/lane-9";

// Batch lane-9 awaiting its fix-up, the review its own line's, which is recorded red in f1 where `red`.
fn batch(l: &Lane, red: bool) -> Batch {
    if red {
        let finding = json!({"event": "finding", "batch": "lane-9", "id": "f1", "class": "scope", "commit": "1111111111", "text": "t"});
        let reviewed = json!({"event": "reviewed", "batch": "lane-9"});
        let at = l7r_gate_reviews::reviews::tier_review::path(l.common);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, format!("{finding}\n{reviewed}\n")).unwrap();
    }
    let owed = json!({"event": "owed", "batch": "lane-9", crate::lines::FIELD: "b.md"});
    Batch {
        id: "lane-9".to_owned(),
        changes: Vec::new(),
        lines: vec![owed],
        state: BatchState::Fixing,
    }
}

// The `fixup` line of repair `r` owed beside the review.
fn early(r: &str) -> Value {
    json!({"utc": "t", "event": KIND, "batch": "lane-9", "n": 1, "repair": r, "base": "b0", "ref": REF, "early": true})
}

#[test]
fn a_red_reply_after_the_commit_owes_the_same_repair_again_on_it_with_one_wake_and_once() {
    let t = TempDir::new("lane-late-again");
    let l = lane(t.path());
    let r = entry(t.path(), &["lib lint"]);
    let b = batch(&l, true);
    assert_eq!(arrived_at(&l, &b, &early(&r), "c0ffee0123456789"), Ok(true));
    let again = of(t.path(), KIND).pop().unwrap();
    assert_eq!(
        again,
        json!({"utc": again["utc"], "event": KIND, "batch": "lane-9", "n": 1, "repair": r, "base": "c0ffee0123456789", AGAIN: "b0", "ref": REF, "early": true})
    );
    let wakes = of(t.path(), "owed");
    assert_eq!(wakes.len(), 1);
    assert_eq!(wakes[0]["appended"], json!(["review f1 scope"]));
    let said = wakes[0]["line"].as_str().unwrap();
    assert!(said.contains(&format!("its tier review's reply recorded red after its fix-up's commit arrived (c0ffee0123), owed again on top of that commit at {REF}")), "{said}");
    let units = super::super::units_of(&super::super::entry_of(&l, &r));
    assert_eq!(units, ["lib lint", "review f1 scope"]);
    // the repair now holds the reply's every unit: nothing more owed
    assert_eq!(
        arrived_at(&l, &b, &early(&r), "c0ffee0123456789"),
        Ok(false)
    );
}

#[test]
fn a_commit_arrived_is_left_to_the_step_where_the_reply_is_clear_or_its_fix_up_was_not_owed_beside_it(
) {
    let t = TempDir::new("lane-late-left");
    let l = lane(t.path());
    let r = entry(t.path(), &["lib lint"]);
    let clear = batch(&l, false);
    assert_eq!(arrived_at(&l, &clear, &early(&r), "c1"), Ok(false));
    let b = batch(&l, true);
    let mut at_end = early(&r);
    at_end[EARLY] = json!(null);
    assert_eq!(arrived_at(&l, &b, &at_end, "c1"), Ok(false));
    // no commit at the ref, or the batch awaiting none
    let asked = Batch {
        lines: vec![early(&r)],
        ..b.clone()
    };
    assert_eq!(settle(&l, &asked), Ok(false));
    let gating = Batch {
        state: BatchState::Gating(1),
        ..asked
    };
    assert_eq!(settle(&l, &gating), Ok(false));
    assert!(of(t.path(), KIND).is_empty() && of(t.path(), "owed").is_empty());
}

#[test]
fn a_second_commit_that_cannot_be_made_one_with_the_first_is_refused_and_the_batch_stays_open() {
    let t = TempDir::new("lane-late-refused");
    let l = lane(t.path());
    let line = again(&early("r1"), "c1c1c1c1c1c1");
    let said = arrived_at(&l, &batch(&l, false), &line, "d2d2d2d2d2d2").unwrap_err();
    assert!(said.starts_with(&format!("lane: batch lane-9: its fix-up's two commits (d2d2d2d2d2 on c1c1c1c1c1) could not be made one on the batch as carried (b0) at {REF} - the batch stays open, nothing taken")), "{said}");
    assert!(of(t.path(), KIND).is_empty());
    // made one, the line is the first's again, its base the batch as carried
    let done = settled(&line, "d2");
    assert_eq!(done["base"], "b0");
    assert_eq!(done["squashed"], json!(["c1c1c1c1c1c1", "d2"]));
    assert!(done.get(AGAIN).is_none());
}

// lane-77's tier review finding f125: a log that reads as nothing (a byte no UTF-8 holds) gives no batch, so the caller stops.
#[test]
fn a_batch_settle_wrote_of_is_read_again_and_is_none_where_the_log_reads_as_nothing() {
    let t = TempDir::new("lane-late-after");
    let l = lane(t.path());
    let was = batch(&l, false);
    assert_eq!(after(&l, &was, false).as_ref(), Some(&was));
    l.append("batch", &json!({"batch": "lane-9", "changes": ["c1"]}))
        .unwrap();
    assert_eq!(after(&l, &was, true).unwrap().changes, ["c1"]);
    let file = log::path(t.path());
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\xff\n");
    std::fs::write(&file, bytes).unwrap();
    assert_eq!(after(&l, &was, true), None);
}
