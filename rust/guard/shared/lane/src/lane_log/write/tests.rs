// The lane's two writers (feature 461 T131, moved from the lane crate, whose own suites still read them through its re-exports).

use serde_json::json;

use super::{amend, append, edited, file, file_with, path, repairs, repairs_path, Entry};
use l7r_base::tempdir::TempDir;

#[test]
fn a_take_main_line_is_written_and_an_unknown_event_or_an_unwritable_directory_refused() {
    let dir = TempDir::new("lane-write-log");
    let common = dir.path();
    assert_eq!(
        append(
            common,
            "2026-11-28T20:00:00Z",
            "take-main",
            &json!({"main": "m", "to": "t"})
        ),
        Ok(())
    );
    assert_eq!(
        crate::lane_log::lines_of(&path(common)),
        [json!({"utc": "2026-11-28T20:00:00Z", "event": "take-main", "main": "m", "to": "t"})]
    );
    let no = append(common, "now", "took-main", &json!({})).unwrap_err();
    assert!(no.contains("no event took-main (data-model.md's are start, "));
    // a file where the common directory should be: nothing can be written under it
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let no = append(&blocked, "now", "start", &json!({})).unwrap_err();
    assert!(no.starts_with("lane: "), "{no}");
}

#[test]
fn a_repair_entry_takes_the_next_id_and_the_same_batch_and_changes_are_filed_once() {
    let dir = TempDir::new("lane-write-repairs");
    let common = dir.path();
    let entry = |batch: &str, ejected: &[&str]| Entry {
        feature: "461-landing-lane".to_owned(),
        tasks: vec!["T131".to_owned()],
        kind: "integrate".to_owned(),
        ejected: ejected.iter().map(|s| (*s).to_owned()).collect(),
        batch: batch.to_owned(),
        why: "main".to_owned(),
        units: vec!["rust/lib.rs".to_owned()],
        attempt: "the merge's words".to_owned(),
    };
    assert_eq!(
        file(common, "t1", &entry("b1", &["x", "y"])),
        Ok("r1".to_owned())
    );
    assert_eq!(
        file(common, "t2", &entry("b1", &["y", "x"])),
        Ok("r1".to_owned())
    );
    assert_eq!(file(common, "t3", &entry("b2", &[])), Ok("r2".to_owned()));
    let all = repairs(common);
    assert_eq!(all.len(), 2);
    assert_eq!(
        all[1],
        json!({"utc": "t3", "repair": "r2", "feature": "461-landing-lane", "tasks": ["T131"], "kind": "integrate",
            "ejected": [], "batch": "b2", "why": "main", "units": ["rust/lib.rs"], "attempt": "the merge's words"})
    );
    assert!(repairs_path(common).ends_with("l7r-lane/repairs.jsonl"));
}

// 464 T51: an unmerged snapshot's entry carries its two ends after the entry's own keys, filed once as any other.
#[test]
fn a_repair_entry_filed_with_keys_carries_them() {
    let dir = TempDir::new("lane-write-repairs-keys");
    let common = dir.path();
    let entry = Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "main-d-m".to_owned(),
        why: "main".to_owned(),
        units: vec!["a.txt".to_owned()],
        attempt: "git merge".to_owned(),
    };
    let ends = [("snapshot", "d"), ("main", "m")];
    assert_eq!(file_with(common, "t1", &entry, &ends), Ok("r1".to_owned()));
    assert_eq!(file_with(common, "t2", &entry, &ends), Ok("r1".to_owned()));
    let all = repairs(common);
    assert_eq!(all.len(), 1);
    assert_eq!(
        (&all[0]["snapshot"], &all[0]["main"]),
        (&json!("d"), &json!("m"))
    );
}

// 468 T20, T30: a fix-up's entry amended in place with the units it lacks, once each; every other line kept; an unknown id or no
// file amends nothing.
#[test]
fn a_repair_entry_is_amended_in_place_with_the_units_it_lacks() {
    let dir = TempDir::new("lane-write-repairs-amend");
    let common = dir.path();
    let units = |u: &[&str]| u.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(amend(common, "r1", &units(&["a"])), Ok(Vec::new()));
    let entry = |batch: &str| Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T20".to_owned()],
        kind: "fixup".to_owned(),
        ejected: Vec::new(),
        batch: batch.to_owned(),
        why: "fixup".to_owned(),
        units: vec!["lib lint".to_owned()],
        attempt: "a".to_owned(),
    };
    assert_eq!(file(common, "t1", &entry("b1")), Ok("r1".to_owned()));
    assert_eq!(file(common, "t2", &entry("b2")), Ok("r2".to_owned()));
    let torn = "{\"repair\": \"r9\"";
    let text = std::fs::read_to_string(repairs_path(common)).unwrap();
    std::fs::write(repairs_path(common), format!("{text}{torn}\n")).unwrap();
    assert_eq!(
        amend(
            common,
            "r2",
            &units(&[
                "lib lint",
                "lib/a.rs cover-run",
                "review f1 edge",
                "lib/a.rs cover-run"
            ])
        ),
        Ok(units(&["lib/a.rs cover-run", "review f1 edge"]))
    );
    assert_eq!(
        amend(common, "r2", &units(&["review f1 edge"])),
        Ok(Vec::new())
    );
    assert_eq!(amend(common, "r7", &units(&["x"])), Ok(Vec::new()));
    let all = repairs(common);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["units"], json!(["lib lint"]));
    assert_eq!(
        all[1]["units"],
        json!(["lib lint", "lib/a.rs cover-run", "review f1 edge"])
    );
    assert_eq!(all[1]["repair"], "r2");
    let after = std::fs::read_to_string(repairs_path(common)).unwrap();
    assert!(after.ends_with(&format!("{torn}\n")), "{after}");
    assert!(!repairs_path(common).with_extension("jsonl.amend").exists());
}

// lane-72's review f116: [`amend`] and [`file`] wait for the repairs' lock another writer holds (the taking of main's [`file`]), so
// an entry appended between `amend`'s read and its rename is never lost; a lock held past the wait, or one that cannot be made, is
// refused naming the lock file.
#[test]
fn a_repairs_writer_waits_for_the_lock_another_writer_holds() {
    let dir = TempDir::new("lane-write-repairs-lock");
    let common = dir.path().to_path_buf();
    let entry = |batch: &str| Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T30".to_owned()],
        kind: "fixup".to_owned(),
        ejected: Vec::new(),
        batch: batch.to_owned(),
        why: "fixup".to_owned(),
        units: vec!["lib lint".to_owned()],
        attempt: "a".to_owned(),
    };
    assert_eq!(file(&common, "t1", &entry("b1")), Ok("r1".to_owned()));
    let at = common.join(l7r_base::names::LANE_DIR).join("repairs.lock");
    let held = l7r_base::tool::flock_within(&at, 5.0).unwrap().unwrap();
    let c = common.clone();
    let amender = std::thread::spawn(move || amend(&c, "r1", &["review f116 edge".to_owned()]));
    let c = common.clone();
    let filer = std::thread::spawn(move || file(&c, "t2", &entry("b2")));
    std::thread::sleep(std::time::Duration::from_millis(400));
    // both still wait: the file is as the first entry left it
    assert_eq!(repairs(&common).len(), 1);
    assert_eq!(repairs(&common)[0]["units"], json!(["lib lint"]));
    assert!(l7r_base::tool::flock(&held, "-u"));
    assert_eq!(
        amender.join().unwrap(),
        Ok(vec!["review f116 edge".to_owned()])
    );
    assert_eq!(filer.join().unwrap(), Ok("r2".to_owned()));
    let all = repairs(&common);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["units"], json!(["lib lint", "review f116 edge"]));
    // free, the work runs under it; held past the wait: refused, naming the lock
    let nothing = || Ok::<(), String>(());
    assert_eq!(super::locked(&common, 5.0, nothing), Ok(()));
    let held = l7r_base::tool::flock_within(&at, 5.0).unwrap().unwrap();
    let no = super::locked(&common, 0.05, nothing).unwrap_err();
    let held_said = no.contains("repairs.lock: held past 0.05 s");
    assert!(held_said, "{no}");
    assert!(l7r_base::tool::flock(&held, "-u"));
    // a file where the common directory should be: the lock cannot be made
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let no = amend(&blocked, "r1", &[]).unwrap_err();
    assert!(no.contains("repairs.lock: "), "{no}");
}

// lane-72's fix-up r112: a repairs file that cannot be read (a directory in its place), and an amended copy that cannot be
// written beside it (a directory where the copy goes), are each an error naming the repairs' file.
#[test]
fn an_amend_that_cannot_read_or_write_the_repairs_file_is_an_error_naming_it() {
    let dir = TempDir::new("lane-write-repairs-amend-errors");
    let common = dir.path();
    std::fs::create_dir_all(repairs_path(common)).unwrap();
    let no = amend(common, "r1", &["x".to_owned()]).unwrap_err();
    assert!(no.contains("repairs.jsonl"), "{no}");
    std::fs::remove_dir(repairs_path(common)).unwrap();
    let entry = Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T30".to_owned()],
        kind: "fixup".to_owned(),
        ejected: Vec::new(),
        batch: "b1".to_owned(),
        why: "fixup".to_owned(),
        units: Vec::new(),
        attempt: "a".to_owned(),
    };
    assert_eq!(file(common, "t1", &entry), Ok("r1".to_owned()));
    std::fs::create_dir_all(repairs_path(common).with_extension("jsonl.amend")).unwrap();
    let no = amend(common, "r1", &["x".to_owned()]).unwrap_err();
    assert!(no.contains("repairs.jsonl"), "{no}");
}

// 489 T05: the repairs' file rewritten whole under its lock - an absent file and an edit that changes nothing write nothing; a
// change is renamed into place; a file that cannot be read, or a rename that cannot be made, is said with the file's path.
#[test]
fn the_repairs_file_is_edited_whole_under_its_lock() {
    let dir = TempDir::new("lane-write-repairs-edited");
    let common = dir.path();
    assert_eq!(edited(common, &mut str::to_owned), Ok(()));
    assert!(!repairs_path(common).exists());
    std::fs::create_dir_all(repairs_path(common).parent().unwrap()).unwrap();
    std::fs::write(repairs_path(common), "{\"repair\": \"r1\"}\n").unwrap();
    assert_eq!(edited(common, &mut str::to_owned), Ok(()));
    assert_eq!(edited(common, &mut |t: &str| t.replace("r1", "r2")), Ok(()));
    assert_eq!(repairs(common), [json!({"repair": "r2"})]);
    // the rename's fresh file is a directory: the write fails, the file kept
    std::fs::create_dir_all(repairs_path(common).with_extension("jsonl.edit")).unwrap();
    let no = edited(common, &mut |t: &str| t.replace("r2", "r3")).unwrap_err();
    let said = no.ends_with("repairs.jsonl: Is a directory (os error 21)");
    assert!(said, "{no}");
    assert_eq!(repairs(common), [json!({"repair": "r2"})]);
    // the file itself a directory: it cannot be read
    let other = TempDir::new("lane-write-repairs-edited-dir");
    std::fs::create_dir_all(repairs_path(other.path())).unwrap();
    let no = edited(other.path(), &mut str::to_owned).unwrap_err();
    assert!(no.contains("repairs.jsonl"), "{no}");
}
