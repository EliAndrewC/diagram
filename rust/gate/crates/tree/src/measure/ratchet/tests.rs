// A target that gets slower fails, each regime by its own rule.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    best_round, ceiling_for, cli, decide, derive_ceiling, find, round_even, round_of, slowdown,
    spin, verdict, workers_of, Asked, Ratchet,
};

fn constant(_: usize) -> f64 {
    1.0
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn real(target: &str) -> Ratchet {
    find(&repository(), target).unwrap()
}

fn runs(seconds: i64) -> Asked<'static> {
    Asked {
        seconds: Some(seconds),
        ..Asked::default()
    }
}

// Asserts TARGET_TIME_RATCHETED.ceiling_derived.
#[test]
fn the_derivation_reproduces_the_gm_s_own_numbers() {
    assert_eq!(derive_ceiling(11), 15);
    assert_eq!(derive_ceiling(35), 45);
    assert_eq!(derive_ceiling(100), 130);
}

// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
#[test]
fn quick_is_judged_on_the_run_itself_at_the_gm_s_fifteen_seconds() {
    let r = real("quick");
    assert!(verdict("quick", Some(&r), runs(14), 1.0).0);
    let (ok, msg) = verdict("quick", Some(&r), runs(15), 1.0);
    assert!(!ok && msg.contains("15s ceiling"));
}

// Asserts TARGET_TIME_RATCHETED.quick_net_of_load.
#[test]
fn quick_is_judged_net_of_the_host_s_measured_slowdown() {
    let r = real("quick");
    let (ok, msg) = verdict("quick", Some(&r), runs(18), 1.5);
    assert!(ok && msg.contains("18s raw, 12s net") && msg.contains("15s ceiling"));
    let (ok, msg) = verdict("quick", Some(&r), runs(30), 1.5);
    assert!(!ok && msg.contains("20s (30s raw, net of the host's 1.50x slowdown)"));
    assert!(!verdict("quick", Some(&r), runs(15), 1.0).0);
    let (ok, msg) = verdict("quick", Some(&r), runs(12), 1.0);
    assert!(ok && msg.contains("slowdown not measured"));
    let pinned = r.calibration_s.unwrap();
    assert!(r.calibration_reason.contains("measured 2026-"));
    assert!((slowdown(&r, 6, 2, &|_| pinned * 2.0) - 2.0).abs() < 1e-9);
    assert!((slowdown(&r, 6, 5, &|_| pinned / 2.0) - 1.0).abs() < f64::EPSILON);
    assert!((slowdown(&real("done"), 6, 5, &constant) - 1.0).abs() < f64::EPSILON);
    assert!(spin(1000) >= 0.0 && round_of(2, 1000) >= 0.0);
    assert!((best_round(1, 3, &constant) - 1.0).abs() < f64::EPSILON);
    assert_eq!(
        (
            round_even(2.5),
            round_even(3.5),
            round_even(2.4),
            round_even(2.6)
        ),
        (2, 4, 2, 3)
    );
}

// A pinned baseline that moved up would otherwise raise the bar the GM fixed: 16 s from a baseline of 12 s.
// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
// Asserts TARGET_TIME_RATCHETED.ceiling_derived.
#[test]
fn quick_keeps_its_stated_ceiling_whatever_its_baseline() {
    for baseline in [5, 11, 12, 40] {
        let moved = Ratchet {
            baseline,
            ..real("quick")
        };
        assert_eq!(ceiling_for(&moved), (15, "run".to_owned()));
        assert!(verdict("quick", Some(&moved), runs(14), 1.0).0);
        assert!(!verdict("quick", Some(&moved), runs(15), 1.0).0);
    }
}

// Asserts TARGET_TIME_RATCHETED.done_on_the_median.
#[test]
fn done_uses_the_median_until_its_baseline_reaches_thirty_five() {
    let done = real("done");
    let (ceiling, mode) = ceiling_for(&done);
    assert_eq!(mode, "median");
    let asked = |seconds, median| Asked {
        seconds: Some(seconds),
        median: Some(median),
        ..Asked::default()
    };
    assert!(verdict("done", Some(&done), asked(ceiling * 2, ceiling - 1), 1.0).0);
    let (ok, msg) = verdict("done", Some(&done), asked(10, ceiling), 1.0);
    assert!(
        !ok && msg.contains(&format!("{ceiling}s ceiling"))
            && msg.contains("median of recent green runs")
    );
    let pinned = |baseline| Ratchet {
        baseline,
        hard_ceiling: Some(45),
        hard_at_or_below: Some(35),
        compare: "median".to_owned(),
        armed: true,
        ..Ratchet::default()
    };
    assert_eq!(ceiling_for(&pinned(35)), (45, "run".to_owned()));
    assert_eq!(ceiling_for(&pinned(25)).0, 45);
}

// Asserts TARGET_TIME_RATCHETED.baseline_pinned.
// Asserts TARGET_TIME_RATCHETED.target_is_a_row.
#[test]
fn every_pinned_baseline_carries_its_own_written_reason_and_the_aws_row_is_off() {
    let data: Value = serde_json::from_str(
        &std::fs::read_to_string(repository().join("rust/gate/crates/tree/ratchets.json")).unwrap(),
    )
    .unwrap();
    for name in data.as_object().unwrap().keys() {
        let r = real(name);
        assert!(r.reason.split_whitespace().count() >= 5);
    }
    let full = real("test-full");
    assert!(!full.armed && verdict("test-full", Some(&full), runs(99_999), 1.0).0);
    assert!(verdict("no-such-target", None, runs(9999), 1.0).0);
    assert!(verdict("done", Some(&real("done")), Asked::default(), 1.0).0);
    assert!(find(&repository(), "no-such-target").is_none());
    assert!(find(Path::new("/nonexistent"), "done").is_none());
}

// Asserts TARGET_TIME_RATCHETED.slower_fails.
#[test]
fn a_failure_says_what_to_do() {
    let (_, msg) = verdict("quick", Some(&real("quick")), runs(99), 1.0);
    for expected in [
        "make audit",
        "make test-times CRATE=",
        "pinned baseline",
        "written reason",
    ] {
        assert!(msg.contains(expected));
    }
}

// The median a full run is asked with holds its own time, so its first green runs would be judged by themselves.
// Asserts TARGET_TIME_RATCHETED.few_runs_on_the_run.
#[test]
fn under_five_runs_a_reference_run_is_judged_by_itself_and_a_full_one_is_not_judged() {
    let r = real("done");
    let bar = ceiling_for(&r).0;
    let judged = |seconds, median, scope, runs| {
        let asked = Asked {
            seconds: Some(seconds),
            median: Some(median),
            scope: Some(scope),
            runs: Some(runs),
        };
        verdict("done", Some(&r), asked, 1.0)
    };
    let (ok, msg) = judged(bar, bar - 1, "reference", 4);
    assert!(
        !ok && msg.contains("this run") && msg.contains(&format!("baseline of {}s", r.baseline))
    );
    assert!(judged(bar - 1, bar, "reference", 4).0);
    assert_eq!(judged(bar, bar, "full", 4), (true, String::new()));
    for scope in ["reference", "full"] {
        assert!(!judged(bar - 1, bar, scope, 5).0);
        assert!(judged(bar, bar - 1, scope, 5).0);
    }
}

fn tree(table: &Value) -> karo_os::tempdir::TempDir {
    let root = crate::checks::scratch("ratchet-cli");
    std::fs::create_dir_all(root.join("rust/gate/crates/tree")).unwrap();
    std::fs::write(
        root.join("rust/gate/crates/tree/ratchets.json"),
        table.to_string(),
    )
    .unwrap();
    root
}

fn ask(root: &Path, words: &[&str], run: &dyn Fn(usize) -> f64) -> crate::Reply {
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    decide(&owned, root, 6, run)
}

// Asserts TARGET_TIME_RATCHETED.quick_net_of_load.
#[test]
fn the_command_line_judges_says_and_measures_only_at_the_ceiling() {
    let root = tree(
        &json!({"quick": {"baseline": 11, "reason": "r", "hard_ceiling": 15, "compare": "run", "calibration_s": 1.0}, "done": {"baseline": 100, "compare": "median"}}),
    );
    let calls = std::cell::Cell::new(0);
    let at_two = |_: usize| {
        calls.set(calls.get() + 1);
        2.0
    };
    assert!(ask(&root, &["quick", "12"], &at_two)
        .stdout
        .contains("slowdown not measured"));
    assert_eq!(ask(&root, &["quick", "99"], &at_two).code, 1);
    assert_eq!(ask(&root, &["quick", "20"], &at_two).code, 0);
    assert_eq!(ask(&root, &["done", "5", "1", "", "9"], &at_two).stdout, "");
    assert_eq!(ask(&root, &["done", "x", "200"], &at_two).code, 1);
    let scoped = |scope| ask(&root, &["done", "200", "200", scope, "1"], &at_two).code;
    assert_eq!((scoped("reference"), scoped("full")), (1, 0));
    assert_eq!(ask(&root, &[], &at_two).code, 0);
    assert_eq!(ask(&root, &["--calibrate"], &at_two).stdout, "2.000\n");
    assert_eq!(ask(&root, &["--calibrate", "1"], &at_two).stdout, "2.000\n");
    assert_eq!(cli(&["nosuch".to_owned()], &root).code, 0);
    assert!(cli(&["--calibrate".to_owned()], &root)
        .stdout
        .ends_with('\n'));
    assert_eq!(
        (
            workers_of(Some("3".to_owned())),
            workers_of(None),
            workers_of(Some("x".to_owned()))
        ),
        (3, 6, 6)
    );
}

// Would catch a time judged that is a compile's and not the target's.
// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
#[test]
fn a_quick_run_that_built_a_tool_is_not_judged() {
    let row = json!({"baseline": 11, "hard_ceiling": 15, "hard_at_or_below": 11});
    let root = tree(&json!({ "quick": row }));
    let dir = root.join("target");
    let of = |since: &str| {
        let words = ["quick", "99", "--built", dir.to_str().unwrap(), since];
        ask(&root, &words, &constant)
    };
    assert_eq!(of("0").code, 1); // no folder, so nothing was built
    std::fs::create_dir_all(dir.join("cheap")).unwrap();
    std::fs::write(dir.join("cheap/karo-gate.looked"), "").unwrap();
    assert_eq!(of("0").code, 1); // a launcher's note is no program
    std::fs::write(dir.join("cheap/karo-gate"), "").unwrap();
    let built = of("0");
    assert!(built.code == 0 && built.stdout.contains("this run built a tool"));
    assert_eq!(of("99999999999").code, 1); // built before the run began
    assert_eq!(of("x").code, 1);
    assert_eq!(ask(&root, &["quick", "99", "--built"], &constant).code, 1);
}

// Would catch what stopped both targets being judged from 2026-11-10 to 2026-12-26: a recipe rewritten without its call, and a run marked
// incremental whatever it did.
// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
// Asserts TARGET_TIME_RATCHETED.full_runs_only.
#[test]
fn the_recipes_ask_the_check_of_quick_and_of_a_full_done() {
    let gate = std::fs::read_to_string(repository().join("scripts/make/gate.mk")).unwrap();
    let recipe = |target: &str| {
        let from = gate.find(&format!("\n{target}:")).unwrap() + 1;
        let lines = gate[from..].lines().skip(1);
        lines
            .take_while(|l| l.starts_with('\t'))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (quick, done) = (recipe("quick"), recipe("done"));
    assert!(quick.contains(" measure ratchet quick ") && quick.contains(" --built "));
    assert!(done.contains(" measure ratchet $(DONE_NAME) "));
    assert!(done.contains("mode=$(if $(FULL),full,incremental);"));
}

// Would catch a run refused for the host's load: 170 s raw was 36 s net of a slowdown of 4.75, with nothing slower in it.
// Asserts TARGET_TIME_RATCHETED.quick_net_of_load.
#[test]
fn a_run_over_its_ceiling_on_a_host_slowed_past_what_the_loop_was_checked_at_is_not_judged() {
    let r = real("quick");
    let (ok, msg) = verdict("quick", Some(&r), runs(170), 4.75);
    assert!(ok && msg.contains("170s raw, not judged: the host is slowed 4.75x"));
    assert!(!verdict("quick", Some(&r), runs(170), 2.24).0);
    let (ok, msg) = verdict("quick", Some(&r), runs(40), 4.0);
    assert!(ok && msg.contains("10s net"));
    let row =
        json!({"baseline": 11, "hard_ceiling": 15, "hard_at_or_below": 11, "calibration_s": 0.1});
    let said = ask(
        &tree(&json!({ "quick": row })),
        &["quick", "170"],
        &constant,
    );
    assert!(said.code == 0 && said.stdout.contains("slowed 10.00x"));
}
