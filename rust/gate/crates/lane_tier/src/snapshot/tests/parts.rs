// A red of several crates whose search ends on the red of some of them (check-4217, 2026-12-27: `programs/rest` was forgotten, and check-4218
// ran whole to it again): each other crate is placed, passed on the tip or held under its open task before another snapshot is cut (`red.rs`'s
// step 4b).

use std::cell::Cell;

use super::part::{removed, repairs, stepped, stepped_by, RedCrate};
use super::*;

const B: &str = "notes/b.txt";
const C: &str = "notes/c.txt";
const MEND_B: &str = "rust/crate_b/mend.rs";
const MEND_C: &str = "rust/crate_c/mend.rs";
const TASK: &str = "specs/open/standalone-tasks/S9.md";
// The manifest of each crate: its tests declare that they read the notes, else a red is taken to stand where the notes alone moved
// (`red/known.rs`).
const READS_NOTES: &str = "[package]\n[package.metadata.karo]\nreads = [\"notes/\"]\n";

// `crate_b` and `crate_c`, each red wherever the tree holds its bad file and not its mend.
fn reds(tree: &Path) -> Vec<RedCrate> {
    let has = |f: &str| tree.join(f).exists();
    let mut out = Vec::new();
    if has(B) && !has(MEND_B) {
        let said = "rust-checks: test FAILED on rust/crate_b\nthread 'b' panicked at crate_b/lib.rs:1:1:\n";
        out.push(("rust/crate_b", "test", said));
    }
    if has(C) && !has(MEND_C) {
        let said = "rust-checks: test FAILED on rust/crate_c\nthread 'c' panicked at crate_c/lib.rs:1:1:\n";
        out.push(("rust/crate_c", "test", said));
    }
    out
}

// Both crates on `develop`; then on `staging` a change of neither, `crate_b`'s bad one, another of neither, `crate_c`'s, and one more. The bad
// changes hold no file of the crates, so that the record places neither.
fn world(tag: &str) -> (World, [String; 2]) {
    let w = World::new(tag);
    for f in ["rust/crate_b/Cargo.toml", "rust/crate_c/Cargo.toml"] {
        commit(&w.root, f, READS_NOTES);
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("one.txt");
    let b = w.hand_in(B);
    w.hand_in("three.txt");
    let c = w.hand_in(C);
    w.hand_in("five.txt");
    (w, [b, c])
}

// The changes put out, oldest first.
fn put_out(w: &World) -> Vec<Value> {
    of(w, "eject").iter().map(|l| l["change"].clone()).collect()
}

// The targets of each `recheck` line, with its exit and what it was for.
fn asked(w: &World) -> Vec<(String, i64, Value)> {
    let row = |l: Value| {
        let ran = l["checks"].as_array().unwrap();
        let ran: Vec<&str> = ran.iter().map(|c| c["target"].as_str().unwrap()).collect();
        (
            ran.join("; "),
            l["code"].as_i64().unwrap(),
            l["task"].clone(),
        )
    };
    of(w, "recheck").into_iter().map(row).collect()
}

fn alone(krate: &str) -> String {
    format!("rust-test CRATE=rust/{krate} KARO_RUST_FRESH=1")
}

// A change puts out what its prefix is red in; the other crate's change is found by that crate's runs, before another snapshot is cut.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_crate_the_first_search_does_not_reach_is_searched_for_in_the_same_red() {
    let (w, bad) = world("check-parts-two");
    let cut = Cell::new(0);
    let whole = |target: &str| cut.set(cut.get() + usize::from(target == "rust-test"));
    assert!(stepped(&w, &reds, &whole));
    assert_eq!(put_out(&w), bad.each_ref().map(|c| Value::from(c.as_str())));
    assert_eq!(
        asked(&w)[0],
        (alone("crate_c"), 2, Value::Null),
        "asked on the tip first"
    );
    // the snapshot, and the one without the two changes, which is green
    let cuts = of(&w, "run");
    let whole = cuts.iter().filter(|l| l["prefix"].is_null());
    assert_eq!(whole.map(|l| &l["code"]).collect::<Vec<_>>(), [2, 0]);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    // the later search keeps its own attempt files beside the first one's
    let files = prefix_runs(&w, "check-1");
    let mut files: Vec<&str> = files.iter().filter_map(|l| l["attempt"].as_str()).collect();
    let all = files.len();
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), all, "{files:?}");
}

// CHECK-4217 REPLAYED: the first crate's mend is on `staging`, so its change goes on with it, and the other crate is asked all the same.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again, RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection.
#[test]
fn a_mend_found_for_one_crate_s_red_does_not_end_the_other_s() {
    let (w, bad) = world("check-parts-mended");
    let once = Cell::new(false);
    let mend = |_: &str| {
        if !once.replace(true) {
            w.hand_in(MEND_B);
            // the change's own file too, by which the commit is taken for its mend
            w.on_staging(&[(B, Some("again\n"))], "a later change");
        }
    };
    assert!(stepped(&w, &reds, &mend));
    assert_eq!(put_out(&w), [bad[1].as_str()]);
    let narrow = of(&w, "recheck");
    let narrow = narrow.iter().find(|l| l["narrowed"] == true).unwrap();
    assert_eq!(
        (&narrow["code"], &narrow["part"]),
        (&0.into(), &false.into())
    );
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// The other crate is red only with the change that was put out: it passes on the tip, and nothing more is searched or ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_crate_that_passes_on_the_tip_once_the_first_change_is_out_is_not_searched_for() {
    let (w, bad) = world("check-parts-passes");
    let with = |tree: &Path| {
        let mut out = reds(tree);
        out.retain(|r| r.0 != "rust/crate_c" || tree.join(B).exists());
        out
    };
    assert!(stepped(&w, &with, &|_| {}));
    assert_eq!(put_out(&w), [bad[0].as_str()]);
    assert_eq!(asked(&w), [(alone("crate_c"), 0, Value::Null)]);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// The task `S9` filed on `staging` for `crate_c`'s red.
fn file_task(w: &World) {
    let text = "---\nid: S9\ntitle: a test of rust/crate_c/lib.rs is red on staging\ntype: Lane\ntouches: rust/crate_c\nblocking: yes\nbugfix: yes\n---\n";
    w.on_staging(&[(TASK, Some(text))], "S9 filed");
}

// S2073'S PLACE: an open blocking fix names the other crate. It is no change's red to be put out: the snapshots wait for it, its tests asked
// again as `staging` moves in more than specs, and go on once they pass.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_crate_an_open_blocking_fix_is_filed_for_holds_the_snapshots_until_it_passes() {
    let (w, bad) = world("check-parts-filed");
    let once = Cell::new(false);
    let file = |_: &str| {
        if !once.replace(true) {
            file_task(&w);
        }
    };
    stepped(&w, &reds, &file);
    assert_eq!(put_out(&w), [bad[0].as_str()]);
    let red = (alone("crate_c"), 2, Value::from("S9"));
    assert_eq!(asked(&w), std::slice::from_ref(&red));
    let said = of(&w, "owed");
    let said = said.iter().find(|l| l["task"] == "S9").unwrap();
    let words = said["line"].as_str().unwrap();
    assert!(
        words.contains("task S9 is its repair: no snapshot is run while it stands"),
        "{words}"
    );
    assert_eq!((&said["info"], &said["task"]), (&true.into(), &"S9".into()));

    w.hand_in("specs/more.md");
    assert!(!stepped(&w, &reds, &|_| {}));
    assert_eq!(asked(&w).len(), 1, "specs alone ask nothing");
    let holds = || {
        let mut said = of(&w, "owed");
        said.retain(|l| l["holds"] == "S9");
        said
    };
    assert_eq!((holds().len(), &holds()[0]["id"]), (1, &"check-1".into()));
    w.hand_in("six.txt");
    assert!(!stepped(&w, &reds, &|_| {}));
    assert_eq!(asked(&w), [red.clone(), red]);
    assert_eq!(holds().len(), 1, "said once");
    assert_eq!(of(&w, "snapshot").len(), 1);

    w.hand_in(MEND_C);
    assert!(stepped(&w, &reds, &|_| {}));
    let said = of(&w, "owed");
    let ended = "that task S9 is filed for is mended on staging";
    assert!(said
        .iter()
        .any(|l| l["line"].as_str().unwrap().contains(ended)));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// The task closed with its red still there: it holds nothing more, and the next snapshot's search finds the change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_closed_task_holds_no_snapshot() {
    let (w, bad) = world("check-parts-closed");
    let once = Cell::new(false);
    let file = |_: &str| {
        if !once.replace(true) {
            file_task(&w);
        }
    };
    stepped(&w, &reds, &file);
    assert!(!stepped(&w, &reds, &|_| {}));
    removed(&w, TASK);
    assert!(stepped(&w, &reds, &|_| {}));
    assert_eq!(put_out(&w), bad.each_ref().map(|c| Value::from(c.as_str())));
}

// The filed crate passes on the tip already: it is said, and nothing is held.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_filed_crate_that_passes_on_the_tip_holds_nothing() {
    let (w, bad) = world("check-parts-filed-green");
    let once = Cell::new(false);
    let file = |_: &str| {
        if !once.replace(true) {
            file_task(&w);
            w.hand_in(MEND_C);
        }
    };
    assert!(stepped(&w, &reds, &file));
    assert_eq!(put_out(&w), [bad[0].as_str()]);
    let last = asked(&w).pop().unwrap();
    assert_eq!(last, (alone("crate_c"), 0, Value::from("S9")));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// A hand-in whose subject names one crate's unit answers that crate alone.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_hand_in_that_names_one_unit_leaves_the_other_searched_for() {
    let (w, bad) = world("check-parts-named");
    let once = Cell::new(false);
    let mend = |_: &str| {
        if !once.replace(true) {
            super::waits::hand(&w, "T02 rust/crate_b test", &[(MEND_B, "x\n")], &[]);
        }
    };
    assert!(stepped(&w, &reds, &mend));
    assert_eq!(put_out(&w), [bad[1].as_str()]);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// Two suites red that no change's files place, one on `develop` too: `develop`'s has its repair, and the other's change is found in the same red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_suite_red_beside_develop_s_own_found_on_the_way_is_searched_for() {
    const SUITES: [(&str, &str); 2] = [("one.sh", "docs/one.txt"), ("two.sh", "docs/two.txt")];
    let w = World::new("check-parts-suites");
    commit(&w.root, SUITES[0].1, "x\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("three.txt");
    let bad = w.hand_in(SUITES[1].1);
    w.hand_in("four.txt");
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        let mut code = 0;
        for (suite, stale) in SUITES {
            let asked = !target.contains("HOOKS_NAMED") || target.contains(suite);
            if asked && tree.join(stale).exists() {
                text.push_str(&format!(
                    "HOOK TESTS FAILED: {suite} (whole log kept: /x)\n  FAIL  the list of {suite}\n"
                ));
                code = 2;
            }
        }
        std::fs::write(attempt, text).unwrap();
        code
    };
    assert!(stepped_by(&w, &["hooks-changed"], &make));
    assert_eq!(
        repairs(&w)[0],
        ("develop".into(), serde_json::json!(["hooks one.sh"]))
    );
    assert_eq!(put_out(&w), [bad.as_str()]);
}

// A crate's red placed on a change by its file, and another crate's that stood before the change it is placed on: the one is put out, and the
// other searched for in the same red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again, RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_spared_its_change_is_searched_for_beside_another_change_s_ejection() {
    let (w, first) = placed("check-parts-spared");
    assert!(stepped(&w, &reds, &|_| {}));
    let spared = of(&w, "spared");
    assert_eq!(spared.len(), 1, "{spared:?}");
    assert_eq!(
        put_out(&w),
        first.each_ref().map(|c| Value::from(c.as_str()))
    );
    let whole = of(&w, "run");
    let whole = whole.iter().filter(|l| l["prefix"].is_null());
    assert_eq!(whole.count(), 2);
}

// `crate_b` turned red by a change of its own file, and `crate_c` by a change of none, before a change of `crate_c`'s test file that the record
// places it on; the two at fault, as they are put out.
fn placed(tag: &str) -> (World, [String; 2]) {
    let w = World::new(tag);
    for f in [
        "rust/crate_b/Cargo.toml",
        "rust/crate_c/Cargo.toml",
        "rust/crate_c/lib.rs",
    ] {
        commit(&w.root, f, READS_NOTES);
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("one.txt");
    let c = w.hand_in(C);
    let b = w.on_staging(
        &[(B, Some("x\n")), ("rust/crate_b/lib.rs", Some("x\n"))],
        "b",
    );
    w.on_staging(
        &[("rust/crate_c/lib.rs", Some("edited\n"))],
        "a change of its test",
    );
    w.hand_in("five.txt");
    (w, [b, c])
}

// A hand-in names one crate's unit as the prefix before a placed change is asked: the crate it does not name is searched for all the same.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_hand_in_that_names_one_placed_unit_leaves_the_other_searched_for() {
    let (w, bad) = placed("check-parts-placed-named");
    let once = Cell::new(false);
    let mend = |_: &str| {
        if !once.replace(true) {
            super::waits::hand(&w, "T02 rust/crate_c/lib.rs test", &[(MEND_C, "x\n")], &[]);
        }
    };
    assert!(stepped(&w, &reds, &mend));
    assert_eq!(put_out(&w), [bad[0].as_str()]);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}
