//! The task index's own tests (477 T356): a feature's spec read only where its generation moved, the answers those of a reading
//! of every spec.

use std::path::Path;

use super::reads;
use crate::builder_queue::unqueued::features;
use crate::tempdir::TempDir;

const OPEN: &str = "**Status**: Open\n## Review history\n- round 1: FAITHFUL.\n";

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let ran = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

/// A clone at `hand-in-base` `staged` whose `staging` holds an open feature, a done one and a draft, each with a tasks.md.
fn clone(tmp: &TempDir) -> std::path::PathBuf {
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    for (f, spec) in [
        ("1-open", OPEN),
        ("2-done", "**Status**: Done 2026-12-01\n"),
        ("3-draft", "**Status**: Draft\n"),
    ] {
        put(&clone.join("specs").join(f).join("spec.md"), spec);
        put(
            &clone.join("specs").join(f).join("tasks.md"),
            "- [ ] T1 one\n",
        );
    }
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["branch", "staging"]);
    clone
}

/// How many specs `features` read for `clone`, and its answer.
fn read(clone: &Path) -> (usize, Vec<String>) {
    let before = reads();
    let out = features(clone);
    (reads() - before, out)
}

/// 477 T356 (the GM's index, 477#1): the second reading reads no spec of a feature whose generation held - closed features
/// skipped - and answers as the first did. Red on the old code: every spec read again (3 of 3).
#[test]
fn a_second_reading_reads_no_spec_whose_feature_held_its_generation() {
    let tmp = TempDir::new("task-index-held");
    let clone = clone(&tmp);
    assert_eq!(read(&clone), (3, vec!["1-open".to_owned()]));
    assert_eq!(read(&clone), (0, vec!["1-open".to_owned()]));
}

/// A feature whose directory moved on `staging`, or new there, is read again and answers afresh; one the clone holds and `staging`
/// lacks reads as an empty spec (not ready), read nowhere; the rest still from the index.
#[test]
fn a_moved_or_new_feature_is_read_again_and_the_rest_kept() {
    let tmp = TempDir::new("task-index-moved");
    let clone = clone(&tmp);
    let _ = read(&clone);
    put(&clone.join("specs/2-done/spec.md"), OPEN);
    put(&clone.join("specs/4-new/spec.md"), OPEN);
    put(&clone.join("specs/4-new/tasks.md"), "- [ ] T1 one\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "two"]);
    git(&clone, &["branch", "-f", "staging"]);
    put(&clone.join("specs/5-local/spec.md"), OPEN);
    put(&clone.join("specs/5-local/tasks.md"), "- [ ] T1 one\n");
    let all = ["1-open", "2-done", "4-new"].map(str::to_owned).to_vec();
    assert_eq!(read(&clone), (2, all.clone()));
    assert_eq!(read(&clone), (0, all));
}

/// Not `staged`: every spec read from the clone's own files, as before, and no index kept; a torn index reads as none and is
/// written again whole.
#[test]
fn unstaged_reads_every_spec_and_a_torn_index_is_read_afresh() {
    let tmp = TempDir::new("task-index-unstaged");
    let clone = clone(&tmp);
    let index = clone.join(".git").join(super::FILE);
    put(&clone.join("docs/settings/switches.json"), "{}\n");
    assert_eq!(read(&clone), (3, vec!["1-open".to_owned()]));
    assert_eq!(read(&clone), (3, vec!["1-open".to_owned()]));
    assert!(!index.exists());
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    put(&index, "{torn");
    assert_eq!(read(&clone), (3, vec!["1-open".to_owned()]));
    assert_eq!(read(&clone), (0, vec!["1-open".to_owned()]));
}

#[test]
fn no_feature_directory_has_no_facts() {
    assert!(super::spec_facts(&[]).is_empty());
}
