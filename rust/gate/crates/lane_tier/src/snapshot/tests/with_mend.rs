// A change at fault whose mend came onto `staging` after the snapshot is tried with it before it is ejected, and a red quick check is
// asked on `staging`'s tip as a crate's tests are (`red/tip.rs`).

use std::cell::Cell;

use super::order::{stepped, world};
use super::*;

const BAD: &str = "bad\n";
const STEPS: [&str; 1] = ["builder-steps"];
const RUST: [&str; 1] = ["rust-changed"];

// A commit on `staging` that writes `text` to `file`.
fn put(w: &World, file: &str, text: &str) -> String {
    w.on_staging(&[(file, Some(text))], "a later change")
}

// Whether `file` of `tree` is red.
fn bad(tree: &Path, file: &str) -> bool {
    std::fs::read_to_string(tree.join(file)).is_ok_and(|t| t == BAD)
}

// One step over the check `check`, red wherever one of `files` is, a crate's file in the run that asks its crate alone; `events` has each
// red name its crates in the event log; `meanwhile` is told each whole run's number as it starts.
fn red_in(
    w: &World,
    check: [&str; 1],
    files: &[&str],
    events: bool,
    meanwhile: &dyn Fn(usize),
) -> usize {
    let n = Cell::new(0);
    stepped(w, &check, &|tree, target, attempt| {
        let alone = target
            .strip_prefix("rust-test CRATE=")
            .and_then(|t| t.split(' ').next());
        if alone.is_none() {
            n.set(n.get() + 1);
            meanwhile(n.get());
        }
        let red: Vec<&str> = files
            .iter()
            .filter(|f| alone.is_none_or(|c| f.starts_with(c)) && bad(tree, f))
            .map(|f| f.rsplit_once('/').map_or(*f, |(c, _)| c))
            .collect();
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        for c in &red {
            text.push_str(&format!("rust-checks: test FAILED on {c}\n"));
            // the failing case, by which a prefix's red is told from the snapshot's
            if let Some(c) = c.strip_prefix("rust/") {
                text.push_str(&format!(
                    "thread '{c}::t' panicked at {c}/t.rs:3:5:\nit is bad\n\n"
                ));
            }
        }
        std::fs::write(attempt, text).unwrap();
        if events && alone.is_none() && !red.is_empty() {
            let at =
                karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            // a line a crate, as a run whose crates fail apart
            let lines: String = red
                .iter()
                .map(|c| {
                    let line = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                        "clone": tree.to_string_lossy(), "crates": [c]});
                    format!("{line}\n")
                })
                .collect();
            let log = w.common.join("karo-events/_unassigned.jsonl");
            std::fs::create_dir_all(log.parent().unwrap()).unwrap();
            let before = std::fs::read_to_string(&log).unwrap_or_default();
            std::fs::write(&log, before + &lines).unwrap();
        }
        2 * i32::from(!red.is_empty())
    });
    n.get()
}

fn targets(recheck: &Value) -> Vec<&str> {
    let ran = recheck["checks"].as_array().unwrap();
    ran.iter().map(|c| c["target"].as_str().unwrap()).collect()
}

// CHECK-3953 REPLAYED: `builder-steps` red, its mend handed in during the first prefix, naming nothing. The next prefix is never run and
// nothing is ejected. Catches a quick check's red searched on to its charge, the mend taken out with the change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_quick_check_mended_on_staging_ends_the_search() {
    let w = world("check-with-mend-quick");
    put(&w, "first.txt", "one\n");
    put(&w, "told.md", BAD);
    put(&w, "third.txt", "three\n");
    put(&w, "fourth.txt", "four\n");
    red_in(&w, STEPS, &["told.md"], false, &|n| {
        // the snapshot, `develop` asked, the first prefix
        if n == 3 {
            put(&w, "told.md", "mended\n");
        }
    });
    assert!(of(&w, "eject").is_empty());
    let ran = of(&w, "recheck");
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(
        (&ran[0]["code"], targets(&ran[0])),
        (&0.into(), vec!["builder-steps"])
    );
    let owed = of(&w, "owed");
    let first = owed[0]["line"].as_str().unwrap();
    assert!(first.ends_with("ends the wait sooner"), "{first}");
    red_in(&w, STEPS, &["told.md"], false, &|_| {});
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// Two reds of two changes, the first change's mend on `staging`: the whole red is not mended there, but the change's own is, so it is not
// ejected; the other is searched for in the same red. Catches a mend asked only for the whole snapshot's red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection.
#[test]
fn a_change_goes_on_with_its_mend_where_another_red_stands() {
    let w = world("check-with-mend-two");
    let files = ["rust/crate_b/m.rs", "rust/crate_c/n.rs"];
    for c in ["b", "c"] {
        put(&w, &format!("rust/crate_{c}/Cargo.toml"), "[package]\n");
    }
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    put(&w, "rust/crate_b/l.rs", "l\n");
    let first = put(&w, files[0], BAD);
    put(&w, "rust/crate_c/k.rs", "k\n");
    let other = put(&w, files[1], BAD);
    red_in(&w, RUST, &files, true, &|n| {
        if n == 1 {
            put(&w, files[0], "mended\n");
        }
    });
    let green = of(&w, "recheck")
        .into_iter()
        .find(|l| l["code"] == 0)
        .unwrap();
    assert_eq!(
        targets(&green),
        ["rust-test CRATE=rust/crate_b KARO_RUST_FRESH=1"]
    );
    let said = of(&w, "owed");
    let on = said.iter().filter_map(|l| l["line"].as_str());
    let on = on.filter(|l| l.contains("which goes on with it"));
    assert_eq!(on.count(), 1, "{said:?}");
    let out: Vec<Value> = of(&w, "eject");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["change"], other.as_str());
    red_in(&w, RUST, &files, true, &|_| {});
    assert_eq!(of(&w, "eject").len(), 1);
    assert!(holds(&w, STAGING, files[0]) && !first.is_empty());
}

// A red no short run answers (a lint): the line promises no more than is asked, and a commit that touches the change's file is tried with
// it by the whole check, once: green, both go on; red, the change is ejected. One that touches another file is not tried.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection.
#[test]
fn a_red_no_short_run_answers_is_tried_whole_where_a_commit_touches_the_change() {
    for (n, file, text, code) in [
        (0, "lint.rs", "mended\n", Some(0)),
        (1, "lint.rs", BAD, Some(2)),
        (2, "other.rs", "mended\n", None),
    ] {
        let w = world(&format!("check-with-mend-lint-{n}"));
        put(&w, "first.txt", "one\n");
        let change = put(&w, "lint.rs", BAD);
        // a second line, so that the same words are a change of the file
        let red = |tree: &Path| {
            std::fs::read_to_string(tree.join("lint.rs")).is_ok_and(|t| t.starts_with(BAD))
        };
        let once = Cell::new(false);
        stepped(&w, &RUST, &|tree, _, attempt| {
            std::fs::write(attempt, "a lint\n").unwrap();
            if !once.replace(true) {
                put(&w, file, &format!("{text}again\n"));
            }
            2 * i32::from(red(tree))
        });
        let ran = of(&w, "recheck");
        assert_eq!(ran.first().map(|l| l["code"].as_i64().unwrap()), code);
        assert!(
            ran.len() < 2 && ran.iter().all(|l| targets(l) == RUST),
            "{ran:?}"
        );
        let said = of(&w, "owed")[0]["line"].to_string();
        assert!(said.contains("no short run answers this red"), "{said}");
        let out = of(&w, "eject");
        if code == Some(0) {
            assert!(out.is_empty(), "{out:?}");
        } else {
            assert_eq!(out[0]["change"], change.as_str());
        }
    }
}

// Two changes the record places, one mended on `staging`: that one stays and the other is ejected at once.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection.
#[test]
fn a_placed_change_goes_on_with_its_mend_and_the_other_is_ejected() {
    let w = world("check-with-mend-placed");
    let files = ["crate_b/m.rs", "crate_c/n.rs"];
    put(&w, files[0], BAD);
    let other = put(&w, files[1], BAD);
    red_in(&w, RUST, &files, true, &|n| {
        if n == 1 {
            put(&w, files[0], "mended\n");
        }
    });
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    let out = of(&w, "eject");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["change"], other.as_str());
    assert!(holds(&w, STAGING, files[0]));
}

// A commit of the change's own file that mends nothing was tried for the whole red already, by the same runs at the same tip: it is not
// run twice.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection.
#[test]
fn a_mend_tried_at_this_tip_is_not_run_again() {
    let w = world("check-with-mend-once");
    put(&w, "first.txt", "one\n");
    let change = put(&w, "told.md", BAD);
    let red = |tree: &Path| {
        std::fs::read_to_string(tree.join("told.md")).is_ok_and(|t| t.starts_with(BAD))
    };
    let once = Cell::new(false);
    stepped(&w, &STEPS, &|tree, _, attempt| {
        std::fs::write(attempt, "").unwrap();
        if !once.replace(true) {
            put(&w, "told.md", &format!("{BAD}again\n"));
        }
        2 * i32::from(red(tree))
    });
    assert_eq!(of(&w, "recheck").len(), 1);
    assert_eq!(of(&w, "eject")[0]["change"], change.as_str());
}

// A quick check's red left on `staging`, its revert not made: its repair is asked by the check itself, now and again as `staging` moves,
// whatever file mends it, and is answered moot. Catches a repair of a crate and a quick check closed on the crate's tests alone.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_quick_check_s_repair_is_asked_by_the_check_itself() {
    let w = world("check-with-mend-repair");
    put(&w, "told.md", BAD);
    // main's own later words over the change's: no revert applies
    let tip = w.tip(STAGING);
    git(&w.root, &["merge", "-q", "--ff-only", &tip]);
    commit(&w.root, "told.md", "bad\nmain\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    let run = || {
        stepped(&w, &STEPS, &|tree, _, attempt| {
            std::fs::write(attempt, "").unwrap();
            2 * i32::from(tree.join("told.md").exists() && !tree.join("row.json").exists())
        })
    };
    run();
    assert_eq!(karo_queue::builder_queue::repairs::open(&w.common).len(), 1);
    assert_eq!(of(&w, "recheck")[0]["whole"][0], "builder-steps");
    put(&w, "row.json", "{}\n");
    run();
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}
