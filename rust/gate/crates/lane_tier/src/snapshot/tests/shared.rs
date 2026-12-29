// A batch whose every failure `develop` has too is promoted (`red/shared.rs`), and `develop`'s open repair holds back no batch after it.
// One failure that is the batch's alone, or that cannot be told, leaves the red as any other.

use serde_json::json;

use super::order::{stepped, world};
use super::*;

const CRATE: &str = "rust/crate_b";

// What one tree's run of the crate's tests comes to: its failed tests, each with what it said, or a crate that does not build.
type Said = Result<Vec<(&'static str, &'static str)>, ()>;

// The output of a red run as `rust-test` prints it.
fn printed(said: &Said) -> String {
    let (step, body) = match said {
        Err(()) => ("build", "error[E0425]\n".to_owned()),
        Ok(tests) => {
            let blocks = tests.iter().map(|(name, said)| {
                format!("---- {name} stdout ----\n\nthread '{name}' panicked at crate_b/src/{name}.rs:1:1:\n{said}\n\n")
            });
            let names: String = tests.iter().map(|(n, _)| format!("    {n}\n")).collect();
            let blocks: String = blocks.collect();
            let n = tests.len();
            let end = format!("test result: FAILED. 1 passed; {n} failed; 0 ignored\n");
            (
                "test",
                format!("failures:\n\n{blocks}\nfailures:\n{names}\n{end}"),
            )
        }
    };
    format!("rust-checks: {step} FAILED on {CRATE}\n{body}rust-checks: 1 crate(s) failed {step} - fix it\n")
}

// The red Phase line of the crate, written now for a run in `tree`.
fn red_line(w: &World, step: &str, tree: &Path) {
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let dir = w.common.join("karo-events");
    std::fs::create_dir_all(&dir).unwrap();
    let line = json!({"ev": "Phase", "step": step, "code": 1, "t0": at, "t1": at,
        "clone": tree.to_string_lossy(), "crates": [CRATE]});
    std::fs::write(dir.join("_unassigned.jsonl"), format!("{line}\n")).unwrap();
}

// A tree's failed tests by the files it holds.
type Told<'a> = &'a dyn Fn(&dyn Fn(&str) -> bool) -> Said;

// A check run: the crate's tests come to what `said` gives by the files the tree holds. One of another kind passes, but `later`, which is red.
fn made(w: &World, (tree, target, attempt): (&Path, &str, &Path), said: Told) -> i32 {
    if !target.starts_with("rust-") {
        return i32::from(target == "later") * 2;
    }
    let said = said(&|f: &str| tree.join(CRATE).join(f).exists());
    red_line(w, if said.is_ok() { "test" } else { "build" }, tree);
    let text = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, text + &printed(&said)).unwrap();
    2
}

// One step over `checks`, each run by [`made`].
fn tested(w: &World, checks: &[&str], said: Told) {
    stepped(w, checks, &|tree, target, attempt| {
        made(w, (tree, target, attempt), said)
    });
}

// A world whose `develop` holds the crate.
fn with_crate(tag: &str) -> World {
    let w = world(tag);
    commit(
        &w.root,
        &format!("{CRATE}/Cargo.toml"),
        "[package]\nname = \"crate_b\"\n",
    );
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

fn hand_in(w: &World, file: &str) -> String {
    w.hand_in(&format!("{CRATE}/{file}"))
}

fn develop_repairs(w: &World) -> usize {
    let all = crate::repairs::read(&w.common);
    all.iter().filter(|r| r["why"] == "develop").count()
}

// CHECK-4000 REPLAYED: the batch's failed tests all fail on `develop`, saying the same. It is promoted with one repair of `develop` filed,
// and so is the batch after it, that repair still open. Catches good work held for a fault it did not bring, a search for it, and a
// second repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_batch_red_only_where_develop_is_goes_on_and_so_does_the_next() {
    let w = with_crate("check-shared-4000");
    let said = |_: &dyn Fn(&str) -> bool| Ok(vec![("one", "left: 3"), ("two", "docs/a.md: 15919")]);
    for (n, file) in ["t1.rs", "t2.rs"].iter().enumerate() {
        let s = hand_in(&w, file);
        tested(&w, &["rust-changed"], &said);
        assert_eq!(w.tip(DEVELOP), s, "{:?}", of(&w, "owed"));
        assert_eq!(of(&w, "moved")[n]["reported"], json!(["rust-changed"]));
        assert_eq!(develop_repairs(&w), 1);
    }
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "run").iter().all(|l| l["prefix"].is_null()));
    // the repair stands open, and by the queue's own rule `main` waits for it
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].why, "develop");
}

// Stopped between `develop`'s repair filed and `develop` moved: the next step cuts the same snapshot, joins that repair and promotes both
// changes. Catches a stop that loses the batch or files a second repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_promotion_stopped_after_its_repair_is_filed_is_made_by_the_next_step() {
    let w = with_crate("check-shared-stopped");
    hand_in(&w, "t1.rs");
    let s = hand_in(&w, "t2.rs");
    let said = |_: &dyn Fn(&str) -> bool| Ok(vec![("one", "left: 3")]);
    let checks = vec!["rust-changed".to_owned()];
    let stops = |c: &str| {
        if c == s && develop_repairs(&w) == 1 {
            return Err("stopped".to_owned());
        }
        brought(&w.common, c)
    };
    let make = |tree: &Path, target: &str, attempt: &Path| made(&w, (tree, target, attempt), &said);
    let ended = step(&super::order::tier(&w, &checks, &stops, &make), &mut None);
    assert_eq!(ended, Err("stopped".to_owned()));
    assert_ne!(w.tip(DEVELOP), s);
    assert_eq!(develop_repairs(&w), 1);
    tested(&w, &["rust-changed"], &said);
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(develop_repairs(&w), 1);
}

// A batch promoted with `develop`'s red that meets a filing it conflicts with is kept as a passed one is, and not run again. Catches a batch
// dropped there because its run was red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_batch_so_promoted_that_conflicts_with_a_filing_is_kept() {
    const NOTE: &str = "specs/open/features/451-x/note.md";
    let w = with_crate("check-shared-kept");
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, DEVELOP],
    );
    commit(&side, NOTE, "filed\n");
    let filed = git(&side, &["rev-parse", "HEAD"]);
    hand_in(&w, "t1.rs");
    w.hand_in(NOTE);
    // the filing reaches `develop` while the batch is run
    let said = |_: &dyn Fn(&str) -> bool| {
        git(&w.root, &["update-ref", DEVELOP, &filed]);
        Ok(vec![("one", "left: 3")])
    };
    tested(&w, &["rust-changed"], &said);
    let kept = of(&w, "kept");
    assert_eq!(kept[0]["reported"], json!(["rust-changed"]), "{kept:?}");
    tested(&w, &["rust-changed"], &said);
    assert_eq!(of(&w, "snapshot").len(), 1);
    assert_eq!(w.tip(DEVELOP), filed);
}

// Held for its review, such a batch moves `develop` once the review is clear, its failures on the `moved` line; and a finding puts out the
// change it names. Catches the review's changes read from the line that owes `develop`'s repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_batch_so_promoted_waits_for_its_review() {
    let said = |_: &dyn Fn(&str) -> bool| Ok(vec![("one", "left: 3")]);
    for clear in [true, false] {
        let w = with_crate(&format!("check-shared-review-{clear}"));
        super::review::staged_to_develop(&w);
        let d = w.tip(DEVELOP);
        let s = hand_in(&w, "t1.rs");
        tested(&w, &["rust-changed"], &said);
        assert_eq!(w.tip(DEVELOP), d);
        let finding = format!(
            "FINDING {} | redo | dependent: no | occurred: yes | wrong\nVERDICT: FINDINGS\n",
            &s[..10]
        );
        let reply = if clear { "VERDICT: CLEAR\n" } else { &finding };
        super::review::record(&w, "check-1", reply);
        tested(&w, &["rust-changed"], &said);
        if clear {
            assert_eq!(w.tip(DEVELOP), s);
            assert_eq!(of(&w, "moved")[0]["reported"], json!(["rust-changed"]));
        } else {
            assert_eq!(of(&w, "eject")[0]["change"], s.as_str());
        }
    }
}

// A failed test of the batch's own beside `develop`'s: its change alone is put out, and the rest is promoted at once with `develop`'s.
// Catches the batch's own fault carried onto `develop`, and the rest held for `develop`'s repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_failure_of_the_batch_s_own_is_put_out_and_the_rest_goes_on() {
    let w = with_crate("check-shared-own");
    hand_in(&w, "t1.rs");
    let bad = hand_in(&w, "src/own.rs");
    hand_in(&w, "t2.rs");
    let said = |has: &dyn Fn(&str) -> bool| {
        let mut tests = vec![("one", "left: 3")];
        tests.extend(has("src/own.rs").then_some(("own", "left: 4")));
        Ok(tests)
    };
    for _ in 0..3 {
        tested(&w, &["rust-changed"], &said);
    }
    let ejected = of(&w, "eject");
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], bad.as_str());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "{:?}", of(&w, "owed"));
    let d = w.tip(DEVELOP);
    assert!(holds(&w, &d, "rust/crate_b/t2.rs") && !holds(&w, &d, "rust/crate_b/src/own.rs"));
    assert_eq!(develop_repairs(&w), 1);
}

// The batch's own failed test in a file `develop` is red in too: no unit tells the two apart, so no change is put out, and the snapshots
// wait for `develop`'s repair. Catches the same red run again at each hand-in, for nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_failure_of_its_own_in_a_file_develop_is_red_in_waits_for_the_repair() {
    let w = with_crate("check-shared-file");
    let d = w.tip(DEVELOP);
    hand_in(&w, "t1.rs");
    let said = |has: &dyn Fn(&str) -> bool| {
        let mut tests = vec![("one", "left: 3")];
        tests.extend(
            has("t1.rs").then_some(("two", "thread 'x' panicked at crate_b/src/one.rs:9:9:")),
        );
        Ok(tests)
    };
    tested(&w, &["rust-changed"], &said);
    let snapshots = of(&w, "snapshot").len();
    tested(&w, &["rust-changed"], &said);
    assert_eq!(of(&w, "snapshot").len(), snapshots);
    assert_eq!(w.tip(DEVELOP), d);
    assert_eq!(of(&w, "owed")[0]["same"], false);
}

// What is not the same on both sides, or cannot be told, promotes nothing. Catches a list the batch added a file to, a build that hides
// what else fails, on either side, and a check that is no run of the crates' tests, each taken for `develop`'s.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_failure_that_differs_or_cannot_be_told_promotes_nothing() {
    let one = ("list", "too long: docs/a.md");
    let more = ("list", "too long: docs/a.md docs/b.md");
    let cases: [(&str, &[&str], Said, Said); 4] = [
        ("list", &["rust-changed"], Ok(vec![more]), Ok(vec![one])),
        ("built", &["rust-changed"], Err(()), Err(())),
        ("theirs", &["rust-changed"], Ok(vec![one]), Err(())),
        (
            "two",
            &["rust-changed", "later"],
            Ok(vec![one]),
            Ok(vec![one]),
        ),
    ];
    for (tag, checks, batch, develop) in cases {
        let w = with_crate(&format!("check-shared-{tag}"));
        let d = w.tip(DEVELOP);
        hand_in(&w, "t1.rs");
        tested(&w, checks, &|has| {
            if has("t1.rs") {
                batch.clone()
            } else {
                develop.clone()
            }
        });
        assert_eq!(w.tip(DEVELOP), d, "{tag}");
        assert!(of(&w, "moved").is_empty(), "{tag}");
    }
}

// A repair of `develop` whose red a later batch no longer has alike holds the snapshots again, as one never alike does. Catches a word
// once said in the log read for good.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_repair_whose_red_differs_holds_the_snapshots() {
    let w = with_crate("check-shared-holds");
    hand_in(&w, "t1.rs");
    let said = |has: &dyn Fn(&str) -> bool| {
        let longer = has("t2.rs");
        Ok(vec![(
            "list",
            if longer {
                "docs/a.md docs/b.md"
            } else {
                "docs/a.md"
            },
        )])
    };
    tested(&w, &["rust-changed"], &said);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    hand_in(&w, "t2.rs");
    tested(&w, &["rust-changed"], &said);
    assert_eq!(of(&w, "snapshot").len(), 2);
    hand_in(&w, "t3.rs");
    tested(&w, &["rust-changed"], &said);
    let snapshots = of(&w, "snapshot").len();
    tested(&w, &["rust-changed"], &said);
    assert_eq!(of(&w, "snapshot").len(), snapshots);
    assert_eq!(develop_repairs(&w), 1);
}
