// A prefix that differs from a red run in nothing its failing crates rest on is red with no check run (`red/known.rs`); one that
// differs in a file of theirs, or whose red the output does not lay to a test of each crate, is run.

use super::order::stepped;
use super::*;

// `file` handed in with `text`.
fn hand(w: &World, file: &str, text: &str) -> String {
    w.hand_in(file);
    let side = w.root.with_file_name("hand");
    std::fs::write(side.join(file), text).unwrap();
    git(&side, &["add", "-A"]);
    let subject = format!("a hand-in of {file}");
    git(&side, &["commit", "-q", "--amend", "-m", &subject]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

// A chain of the crate `rust/a`, its `bad.rs` between two changes elsewhere, and the snapshot searched over runs that say `said` where
// `bad.rs` is there: the change ejected, and each prefix's length with the commit whose answer it took.
fn searched(tag: &str, said: &str) -> (World, String, Vec<(u64, Value)>) {
    let w = World::new(tag);
    hand(&w, "rust/a/Cargo.toml", "[package]\nname = \"a\"\n");
    let bad = w.hand_in("rust/a/src/bad.rs");
    w.hand_in("c.txt");
    w.hand_in("d.txt");
    stepped(&w, &["rust-test"], &|tree, target, attempt| {
        let red = tree.join("rust/a/src/bad.rs").is_file();
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        text.push_str(if red { said } else { "ok\n" });
        text.push_str(&format!("ran {target}\n"));
        std::fs::write(attempt, text).unwrap();
        2 * i32::from(red)
    });
    let out = of(&w, "eject")[0]["change"].as_str().unwrap().to_owned();
    assert_eq!(out, bad);
    let asked = prefix_runs(&w, "check-1")
        .iter()
        .map(|r| (r["k"].as_u64().unwrap(), r["same"].clone()))
        .collect();
    (w, out, asked)
}

const CASE: &str = "thread 'a::t' panicked at a/src/t.rs:3:5:\nit is bad\n\n";

// Asserts RED_BATCH_SEARCH.red_stands_where_crates_unmoved.
#[test]
fn a_prefix_whose_failing_crates_rest_on_nothing_that_moved_is_red_with_no_run() {
    let said = format!("rust-checks: test FAILED on rust/a\n{CASE}");
    let (w, _, asked) = searched("check-rests-known", &said);
    let s = of(&w, "run")[0]["snapshot"].clone();
    // the prefix of two lacks two changes elsewhere; the one before it lacks the crate's own file
    assert_eq!(asked[..2], [(2, s), (1, Value::Null)]);
    let taken = &prefix_runs(&w, "check-1")[0];
    assert_eq!(taken["red"], serde_json::json!(["rust-test"]));
    let read = std::fs::read_to_string(taken["attempt"].as_str().unwrap()).unwrap();
    assert!(read.contains("test FAILED on rust/a"), "{read}");
}

// Asserts RED_BATCH_SEARCH.red_stands_where_crates_unmoved.
#[test]
fn a_red_its_output_lays_to_no_test_of_the_crate_is_run() {
    let unbuilt = "rust-checks: test FAILED on rust/a\n".to_owned();
    // a second crate that failed with no test named may be the change's that the prefix lacks
    let two = format!("{unbuilt}rust-checks: test FAILED on rust/b\n{CASE}");
    for (tag, said) in [("check-rests-unbuilt", unbuilt), ("check-rests-two", two)] {
        let (_, _, asked) = searched(tag, &said);
        assert_eq!(asked[0], (2, Value::Null), "{tag}");
    }
}
