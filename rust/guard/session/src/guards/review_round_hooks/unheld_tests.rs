// A changed file the snapshot does not hold is named to the later round's reviewer, whom the diff cannot show it.

use std::path::{Path, PathBuf};

use super::tests::{passed, plain, rewritten, spec, world};
use super::SNAP_MAX_BYTES;

const ROUND: &str = "MODE 3 round 2 of specs/open/features/301-x";
const NAMED: &str = "=== Changed files the diff cannot show ===";
const NOTHING: &str = "Nothing in the feature directory changed";

fn feature(d: &Path) -> PathBuf {
    d.join("specs/open/features/301-x")
}

// The prompt the next round of the fixture's feature is rewritten to.
fn sent(prompt: &str, d: &Path) -> String {
    let out = passed(spec(prompt, d, &plain(d)));
    rewritten(&out)["prompt"].as_str().unwrap().to_owned()
}

fn over_the_size() -> String {
    "x".repeat(usize::try_from(SNAP_MAX_BYTES).unwrap() + 1)
}

// Asserts LATER_ROUND_READS_DIFF.unheld_named.
#[test]
fn a_changed_file_of_another_kind_or_size_is_named_by_its_path() {
    let d = world("unheld");
    let dir = feature(&d);
    std::fs::create_dir_all(dir.join("runs")).unwrap();
    for (name, text) in [
        ("runs/rows.jsonl", "{}\n"),
        ("gone.sh", "true\n"),
        ("same.toml", "a = 1\n"),
        ("Makefile", "all:\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    std::fs::write(dir.join("big.json"), over_the_size()).unwrap();
    spec(ROUND, &d, &plain(&d));

    std::fs::write(dir.join("runs/rows.jsonl"), "{\"a\": 1}\n").unwrap();
    std::fs::remove_file(dir.join("gone.sh")).unwrap();
    std::fs::write(dir.join("new.tsv"), "a\tb\n").unwrap();
    std::fs::write(dir.join("Makefile"), "all: x\n").unwrap();
    std::fs::write(dir.join("big.json"), over_the_size() + "y").unwrap();
    let out = passed(spec(ROUND, &d, &plain(&d)));
    assert!(out.detail.contains("round 2, 5 unheld named"));
    let prompt = rewritten(&out)["prompt"].as_str().unwrap().to_owned();
    let listed = "\n- Makefile (changed)\n- big.json (changed)\n- gone.sh (removed)\n- new.tsv (new)\n- runs/rows.jsonl (changed)\n";
    assert!(prompt.contains(NAMED) && prompt.contains(listed));
    assert!(!prompt.contains("same.toml") && !prompt.contains(NOTHING));

    // The next round is told only of what changed since this one.
    let next = sent(ROUND, &d);
    assert!(next.contains(NOTHING) && !next.contains(NAMED));
}

// Asserts LATER_ROUND_READS_DIFF.unheld_named.
#[test]
fn a_file_that_crosses_the_size_is_told_once() {
    let d = world("unheld-cross");
    let dir = feature(&d);
    std::fs::write(dir.join("grows.txt"), "small\n").unwrap();
    std::fs::write(dir.join("shrinks.txt"), over_the_size()).unwrap();
    spec(ROUND, &d, &plain(&d));
    std::fs::write(dir.join("grows.txt"), over_the_size()).unwrap();
    std::fs::write(dir.join("shrinks.txt"), "small now\n").unwrap();
    let prompt = sent(ROUND, &d);
    // Held before, the one that grew has its old text in the diff; the other had none kept, so its diff would call it all new.
    assert!(prompt.contains("--- a/grows.txt") && !prompt.contains("- grows.txt ("));
    assert!(prompt.contains("\n- shrinks.txt (changed)\n") && !prompt.contains("a/shrinks.txt"));
}

// Asserts LATER_ROUND_READS_DIFF.unheld_named.
#[test]
fn a_snapshot_with_no_record_of_the_files_it_left_out_says_so() {
    let d = world("unheld-old");
    let dir = feature(&d);
    std::fs::write(dir.join("rows.jsonl"), "{}\n").unwrap();
    spec(ROUND, &d, &plain(&d));
    let _ = std::fs::remove_file(d.join(".git/review-round/301-x/unheld.json"));
    let prompt = sent(ROUND, &d);
    assert!(prompt.contains("\n- rows.jsonl (not known whether it changed)\n"));
    assert!(!prompt.contains(NOTHING));
}

// Asserts LATER_ROUND_READS_DIFF.unheld_named.
#[test]
fn a_frozen_request_s_files_are_not_named() {
    let d = world("unheld-frozen");
    let dir = feature(&d);
    std::fs::create_dir_all(dir.join("request")).unwrap();
    std::fs::write(dir.join("request/map.png"), "one").unwrap();
    spec(ROUND, &d, &plain(&d));
    std::fs::write(dir.join("request/map.png"), "two").unwrap();
    let prompt = sent(&format!("{ROUND} REQUEST_AT=abc1234"), &d);
    assert!(prompt.contains(NOTHING) && !prompt.contains("map.png"));
}
