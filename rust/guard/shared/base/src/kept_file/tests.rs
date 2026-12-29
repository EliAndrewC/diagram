use std::path::{Path, PathBuf};

use super::text_kept;
use crate::kept_file::SCANNED;
use karo_os::tempdir::TempDir;

const TOKENS: [&str; 1] = ["\"batch\""];

fn kept(log: &Path, common: &Path) -> Vec<String> {
    text_kept(log, common, &TOKENS)
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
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
    std::fs::read_dir(common.join(crate::kept_file::CACHE))
        .map(|d| d.map(|e| e.unwrap().path()).collect())
        .unwrap_or_default()
}

// A second reading scans only the bytes appended since the first, and serves the kept lines with the new ones, in order.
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

// A last line with no `\n` yet is read but not kept: once it ends it is read whole, once.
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

// A log rewritten - shorter, its last kept bytes changed, or another file in its place - is scanned from its start.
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

// A torn or foreign index is read as none and written again; a missing log reads as no lines; another token set keeps an index of
// its own.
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
    let knobs = text_kept(&log, &common, &["\"knob\""]);
    assert_eq!(knobs.lines().count(), 1);
    assert_eq!(index_files(&common).len(), 2);
}

// The `batch` of each line `folded` folds, kept as its state.
fn folded_batches(log: &Path, common: &Path) -> Vec<String> {
    crate::kept_file::folded(
        log,
        common,
        "batches-1",
        &TOKENS,
        |s: &mut Vec<String>, v| {
            s.push(v["batch"].as_str().unwrap_or_default().to_owned());
        },
    )
}

fn fold_files(common: &Path) -> Vec<PathBuf> {
    index_files(common)
        .into_iter()
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("fold-")
        })
        .collect()
}

// A fold folds only the lines appended since the last reading into its kept state, folds an unended last line into the state it
// returns but keeps it only once it ends, and reads a missing log as the default state.
#[test]
fn a_fold_folds_only_what_was_appended() {
    let t = TempDir::new("kept-fold-append");
    let (log, common) = setup(&t);
    assert!(folded_batches(&log, &common).is_empty(), "no log");
    // a line holding the token that is no object (an array, a torn line) folds nothing
    let first = "{\"batch\":\"a\"}\n{\"event\":\"knob\"}\n[1]\n[\"batch\"]\n{\"batch\":\n{\"batch\":\"b\"}\n";
    std::fs::write(&log, first).unwrap();
    scanned();
    assert_eq!(folded_batches(&log, &common), ["a", "b"]);
    assert_eq!(scanned(), first.len() as u64);
    std::fs::write(&log, format!("{first}{{\"batch\":\"c\"}}")).unwrap();
    assert_eq!(folded_batches(&log, &common), ["a", "b", "c"]);
    let again = folded_batches(&log, &common);
    assert_eq!(again, ["a", "b", "c"], "the unended line folded once");
    std::fs::write(&log, format!("{first}{{\"batch\":\"c\"}}\n")).unwrap();
    assert_eq!(folded_batches(&log, &common), ["a", "b", "c"]);
    scanned();
    assert_eq!(folded_batches(&log, &common), ["a", "b", "c"]);
    assert_eq!(scanned(), 0, "nothing appended, nothing scanned");
    assert_eq!(fold_files(&common).len(), 1);
}

// A rewritten log (shorter, or its last folded bytes changed) and a torn or foreign kept state are folded afresh.
#[test]
fn a_rewrite_or_a_torn_state_is_folded_afresh() {
    let t = TempDir::new("kept-fold-rewrite");
    let (log, common) = setup(&t);
    std::fs::write(&log, "{\"batch\":\"a\"}\n{\"batch\":\"b\"}\n").unwrap();
    assert_eq!(folded_batches(&log, &common), ["a", "b"]);
    std::fs::write(&log, "{\"batch\":\"x\"}\n").unwrap();
    assert_eq!(folded_batches(&log, &common), ["x"], "shorter");
    std::fs::write(&log, "{\"batch\":\"y\"}\n{\"batch\":\"z\"}\n").unwrap();
    let changed = folded_batches(&log, &common);
    assert_eq!(changed, ["y", "z"], "its folded bytes changed");
    let state = fold_files(&common).remove(0);
    for torn in ["", "{\"dev\":1}", "not json"] {
        std::fs::write(&state, torn).unwrap();
        assert_eq!(folded_batches(&log, &common), ["y", "z"]);
    }
}

// A list left out of the kept lines is read once, when its line is scanned, and never again from the file: only the bytes around it are
// kept. A line with no such list, or a torn one, is kept whole; the reading that leaves nothing out keeps an index of its own.
#[test]
fn a_kept_line_leaves_out_the_list_named_and_no_more() {
    use super::text_kept_without;
    let t = TempDir::new("kept-without");
    let (log, common) = setup(&t);
    let lines = "{\"batch\":\"a\",\"on\":[\"x\",\"y\"],\"n\":1}\n{\"batch\":\"b\",\"on\": [\"z\"]}\n{\"batch\":\"c\",\"on\":3}\n{\"on\":[\"no token\"]}\n";
    let whole = format!("{lines}{{\"batch\":\"d\",\"on\":[\"torn");
    std::fs::write(&log, &whole).unwrap();
    let without = || text_kept_without(&log, &common, &TOKENS, Some("on"));
    let want = "{\"batch\":\"a\",\"on\":[],\"n\":1}\n{\"batch\":\"b\",\"on\": []}\n{\"batch\":\"c\",\"on\":3}\n{\"batch\":\"d\",\"on\":[\"torn";
    assert_eq!(without(), want);
    assert_eq!(without(), want, "from the kept spans");
    assert!(text_kept(&log, &common, &TOKENS).contains("[\"x\",\"y\"]"));
    assert_eq!(index_files(&common).len(), 2);
    // the list's bytes are not read again: blanked in place, they change nothing
    std::fs::write(&log, whole.replace("\"x\",\"y\"", "       ")).unwrap();
    assert_eq!(without(), want);
}
