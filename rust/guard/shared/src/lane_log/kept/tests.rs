// GUARD_EDIT_OK: 477 T371 - the kept lines' tests
use std::path::{Path, PathBuf};

use super::{lines_kept, SCANNED};
use crate::tempdir::TempDir;

const TOKENS: [&str; 1] = ["\"batch\""];

fn kept(log: &Path, common: &Path) -> Vec<String> {
    lines_kept(log, common, &TOKENS)
        .iter()
        .map(|v| v["batch"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn scanned() -> u64 {
    SCANNED.replace(0)
}

fn setup(t: &TempDir) -> (PathBuf, PathBuf) {
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    (common.join("lane.jsonl"), common)
}

fn index_files(common: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(common.join(super::CACHE))
        .map(|d| d.map(|e| e.unwrap().path()).collect())
        .unwrap_or_default()
}

/// 477 T371: a second reading scans only the bytes appended since the first, and serves the kept lines with the new ones, in order.
#[test]
fn a_reading_scans_only_what_was_appended() {
    let t = TempDir::new("kept-append");
    let (log, common) = setup(&t);
    let first = "{\"batch\":\"a\"}\n{\"event\":\"knob\"}\n{\"batch\":\"b\"}\n";
    std::fs::write(&log, first).unwrap();
    scanned();
    assert_eq!(kept(&log, &common), ["a", "b"]);
    assert_eq!(scanned(), first.len() as u64);
    let more = "{\"event\":\"knob\"}\n{\"batch\":\"c\"}\n";
    std::fs::write(&log, format!("{first}{more}")).unwrap();
    assert_eq!(kept(&log, &common), ["a", "b", "c"]);
    assert_eq!(scanned(), more.len() as u64);
    assert_eq!(kept(&log, &common), ["a", "b", "c"]);
    assert_eq!(scanned(), 0, "nothing appended, nothing scanned");
    assert_eq!(index_files(&common).len(), 1);
}

/// 477 T371: a last line with no `\n` yet is read but not kept: once it ends it is read whole, once.
#[test]
fn an_unended_last_line_is_read_and_kept_once_it_ends() {
    let t = TempDir::new("kept-unended");
    let (log, common) = setup(&t);
    std::fs::write(&log, "{\"batch\":\"a\"}\n{\"batch\":\"b\"}").unwrap();
    assert_eq!(kept(&log, &common), ["a", "b"]);
    std::fs::write(
        &log,
        "{\"batch\":\"a\"}\n{\"batch\":\"b\"}\n{\"batch\":\"c\"}\n",
    )
    .unwrap();
    assert_eq!(kept(&log, &common), ["a", "b", "c"]);
}

/// 477 T371: a log rewritten - shorter, its last kept bytes changed, or another file in its place - is scanned from its start.
#[test]
fn a_rewritten_log_is_read_afresh() {
    let t = TempDir::new("kept-rewrite");
    let (log, common) = setup(&t);
    std::fs::write(&log, "{\"batch\":\"a\"}\n{\"batch\":\"b\"}\n").unwrap();
    assert_eq!(kept(&log, &common), ["a", "b"]);
    std::fs::write(&log, "{\"batch\":\"c\"}\n").unwrap();
    assert_eq!(kept(&log, &common), ["c"], "shorter");
    std::fs::write(&log, "{\"batch\":\"d\"}\n").unwrap();
    assert_eq!(kept(&log, &common), ["d"], "its kept bytes changed");
    let other = log.with_extension("new");
    std::fs::write(&other, "{\"batch\":\"e\"}\n").unwrap();
    std::fs::rename(&other, &log).unwrap();
    assert_eq!(kept(&log, &common), ["e"], "another file");
}

/// 477 T371: a torn or foreign index is read as none and written again; a missing log reads as no lines; another token set keeps
/// an index of its own.
#[test]
fn a_torn_index_or_another_token_set_is_read_afresh() {
    let t = TempDir::new("kept-torn");
    let (log, common) = setup(&t);
    assert!(kept(&log, &common).is_empty(), "no log");
    std::fs::write(&log, "{\"batch\":\"a\"}\n{\"event\":\"knob\"}\n").unwrap();
    assert_eq!(kept(&log, &common), ["a"]);
    let index = index_files(&common).remove(0);
    let whole = std::fs::read_to_string(&index).unwrap();
    for torn in [
        String::new(),
        whole.replace("end\n", ""),
        whole.replacen(' ', " x", 1),
        whole.replace("\nend", "\n1\nend"),
        format!("other{whole}"),
    ] {
        std::fs::write(&index, torn).unwrap();
        scanned();
        assert_eq!(kept(&log, &common), ["a"]);
        assert!(scanned() > 0, "read afresh");
        assert_eq!(std::fs::read_to_string(&index).unwrap(), whole);
    }
    let knobs = lines_kept(&log, &common, &["\"knob\""]);
    assert_eq!(knobs.len(), 1);
    assert_eq!(index_files(&common).len(), 2);
}
