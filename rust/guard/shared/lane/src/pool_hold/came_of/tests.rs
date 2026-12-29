// What came of a feature, by the record and the standing designation.

use std::collections::BTreeSet;

use karo_os::tempdir::TempDir;

use super::super::designated::{change, Designated};
use super::{of_features, read, record, FILE};

// Would catch: a follow-up of a follow-up left out, what a designation alone knows left out, or a ring of parents walked for ever.
// Asserts WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn what_came_of_a_feature_is_followed_through_its_follow_ups() {
    let dir = TempDir::new("came-of");
    let of = |p: &str| vec![p.to_owned()];
    record(&dir, "standalone S1", &of("532 T04")).unwrap();
    record(&dir, "standalone S2", &of("standalone S1")).unwrap();
    record(&dir, "standalone S1", &of("standalone S2")).unwrap();
    record(&dir, "standalone S9", &of("530 T01")).unwrap();
    record(&dir, "532 T05", &of("532 T04")).unwrap();
    record(&dir, "standalone S8", &[]).unwrap();
    let d = Designated {
        parents: [("standalone S3".to_owned(), of("532 T01"))].into(),
        utc: "2026-12-29T00:00:00Z".to_owned(),
        ..Designated::default()
    };
    change(&dir, |was| *was = Some(d)).unwrap();
    let got = of_features(&read(&dir), &BTreeSet::from(["532".to_owned()]));
    let named: Vec<&str> = got.iter().map(String::as_str).collect();
    assert_eq!(named, ["standalone S1", "standalone S2", "standalone S3"]);
}

// Asserts WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn a_record_that_cannot_be_written_says_its_path() {
    let dir = TempDir::new("came-of-shut");
    std::fs::create_dir(dir.join(FILE)).unwrap();
    let why = record(&dir, "standalone S1", &["532 T04".to_owned()]).unwrap_err();
    assert!(why.contains(FILE), "{why}");
}
