//! A `SCHED_OK`'s pass (470 T158): recorded beside what stands, standing only in the state it was kept in, ended by name or whole,
//! a damaged file keeping nothing, and never written into the pool's hold.
// GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK's pass's tests

use super::*;
use crate::tempdir::TempDir;

fn picks(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|(n, s)| ((*n).to_owned(), (*s).to_owned()))
        .collect()
}

#[test]
fn a_pass_stands_in_its_state_alone_and_ends_by_name_or_whole() {
    let dir = TempDir::new("sched-pass");
    let common = dir.join("c");
    std::fs::create_dir_all(&common).unwrap();
    assert!(read(&common).is_empty());
    record(
        &common,
        &picks(&[("468 T5", "cmd A"), ("r2", "cmd B")]),
        "468 T5 and r2 wait",
        "u1",
    )
    .unwrap();
    record(
        &common,
        &picks(&[("468 T5", "cmd C")]),
        "468 T5 waits again",
        "u2",
    )
    .unwrap();
    let kept = read(&common);
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].name, "r2");
    assert_eq!(kept[1].line, "468 T5 waits again");
    assert!(standing(&kept, "468 T5", "cmd A").is_none());
    let p = standing(&kept, "468 T5", "cmd C").unwrap();
    assert_eq!(p.utc, "u2");
    assert_eq!(
        p.said(),
        "set aside by a SCHED_OK at u2 until the pick changes (SCHED_OK: 468 T5 waits again; make pool-hold CLEAR=1 TASKS=\"468 T5\" ends it)"
    );
    assert!(!common.join(crate::pool_hold::FILE).exists());
    assert!(clear(&common, &["999 T1".to_owned()]).is_empty());
    assert_eq!(clear(&common, &["r2".to_owned()]), ["r2"]);
    assert_eq!(clear(&common, &[]), ["468 T5"]);
    assert!(!path(&common).exists());
    // nothing to remove: no error
    record(&common, &[], "nothing", "u3").unwrap();
}

#[test]
fn a_damaged_file_keeps_nothing_and_an_unwritable_one_says_its_path() {
    let dir = TempDir::new("sched-pass-damaged");
    let common = dir.join("c");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::write(path(&common), "{not json").unwrap();
    assert!(read(&common).is_empty());
    std::fs::write(
        path(&common),
        r#"{"passes": [{"name": "468 T5"}, {"state": "s"}]}"#,
    )
    .unwrap();
    assert!(read(&common).is_empty());
    // the record's path a directory: neither written nor removed
    std::fs::remove_file(path(&common)).unwrap();
    std::fs::create_dir_all(path(&common).join("x")).unwrap();
    assert!(record(&common, &picks(&[("468 T5", "s")]), "l", "u")
        .unwrap_err()
        .contains(FILE));
    assert!(write(&common, &[]).unwrap_err().contains(FILE));
}
