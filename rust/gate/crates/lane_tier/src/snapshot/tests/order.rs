// The order of a promotion's checks, and the run that a quick one ends: what takes seconds is asked before anything compiles, in an order
// nobody lists; a quick check's failure is told and asked of `develop` before the first compile; and no check left so is taken for passed.

use serde_json::json;

use super::super::order;
use super::*;
use crate::tier::line;

// The tier's targets as the real Makefile has them, and a few more. `later` compiles through a script that a script names.
const MAKEFILE: &str = "\
check-tier:
\t@:
builder-steps:
\t@top=\"$$(pwd)\"; \"$$top/scripts/gates/karo-gate.sh\" check builder-steps \"$$top\"
noted:
\t@\"$$(pwd)/scripts/noted.sh\" --all
rust-changed:
\t\"$$(pwd)/scripts/gates/karo-gate.sh\" rust test --own develop
later:
\t@sh scripts/later.sh
lost:
\t@sh scripts/no-such.sh
";

// A world whose base holds the Makefile, its scripts and `more`.
fn world_with(tag: &str, more: &[(&str, &str)]) -> World {
    let w = World::new(tag);
    let base = [
        ("Makefile", MAKEFILE),
        ("scripts/noted.sh", "# no cargo here\necho noted\n"),
        ("scripts/later.sh", "sh scripts/build.sh\n"),
        (
            "scripts/build.sh",
            "sh scripts/later.sh\ncargo build --release\n",
        ),
    ];
    for (file, text) in base.iter().chain(more) {
        commit(&w.root, file, text);
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

pub(super) fn world(tag: &str) -> World {
    world_with(tag, &[])
}

fn named(checks: &[&str]) -> Vec<String> {
    checks.iter().map(|c| (*c).to_owned()).collect()
}

pub(super) fn tier<'a>(
    w: &'a World,
    checks: &'a [String],
    tree: &'a dyn Fn(&str) -> Result<PathBuf, String>,
    make: &'a dyn Fn(&Path, &str, &Path) -> i32,
) -> Tier<'a> {
    Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks,
        tree,
        make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    }
}

// One step of the tier over `checks`, `make` its stand-in.
pub(super) fn stepped(
    w: &World,
    checks: &[&str],
    make: &dyn Fn(&Path, &str, &Path) -> i32,
) -> bool {
    let checks = named(checks);
    let t = |c: &str| brought(&w.common, c);
    step(&tier(w, &checks, &t, make), &mut None).unwrap()
}

// The order of `checks` on the world's checkout: the quick ones and the slow.
fn ordered(w: &World, checks: &[&str]) -> (Vec<String>, Vec<String>) {
    let checks = named(checks);
    let t = |c: &str| brought(&w.common, c);
    let make =
        |tree: &Path, target: &str, attempt: &Path| super::super::make(tree, target, attempt);
    let o = order::of(&tier(w, &checks, &t, &make), &w.root, &checks);
    (o.quick, o.slow)
}

// A run in the tier's log that asked `target` and took `minutes`.
fn ran(w: &World, target: &str, minutes: f64) {
    let said =
        json!({"id": "check-0", "checks": [{"target": target, "code": 0, "minutes": minutes}]});
    line(&w.common, "run", &said).unwrap();
}

// Catches a check that compiles put among the quick ones: by its own command, through a script's script, or because nothing could be read.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_check_is_quick_by_what_its_command_calls_and_slow_where_that_cannot_be_read() {
    let w = world("check-order-kind");
    // however short its runs were, one that can compile is no quick one
    ran(&w, "rust-changed", 0.0);
    let (quick, slow) = ordered(
        &w,
        &[
            "rust-changed",
            "later",
            "lost",
            "no-such-target",
            "builder-steps",
            "noted",
        ],
    );
    assert_eq!(quick, ["builder-steps", "noted"]);
    assert_eq!(slow, ["later", "lost", "no-such-target", "rust-changed"]);
}

// Catches an order taken from the list, from one run or from runs long past, and a new check put last.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn checks_run_by_the_median_of_their_last_twenty_runs_and_a_new_one_first() {
    let w = world("check-order-median");
    // no run yet: as the setting names them
    let all = ["noted", "builder-steps"];
    assert_eq!(ordered(&w, &all).0, all);
    // of 31 runs the 11 oldest, long ones, are out of the reading, and one slow run since does not move the median
    for _ in 0..11 {
        ran(&w, "builder-steps", 900.0);
    }
    for n in 0..20 {
        ran(&w, "builder-steps", if n == 7 { 50.0 } else { 0.01 });
        ran(&w, "noted", 0.5);
    }
    assert_eq!(ordered(&w, &all).0, ["builder-steps", "noted"]);
    // a run that named the check with more words is a run of that check, and one never run goes first of its kind
    ran(&w, "rust-changed RUST_OWN=abc", 3.0);
    let (_, slow) = ordered(&w, &["rust-changed", "later"]);
    assert_eq!(slow, ["later", "rust-changed"]);
}

// `builder-steps` as the tree has it: `common.md` over its row by the size `long.txt` holds, and a step with no row where
// `unlisted.txt` stands.
fn steps(tree: &Path, attempt: &Path) -> i32 {
    let mut found = String::new();
    if let Ok(size) = std::fs::read_to_string(tree.join("long.txt")) {
        found.push_str("check-builder-steps: \"read: common.md\" is ");
        found.push_str(size.trim());
        found.push_str(" bytes, and its row says 14810\n");
    }
    if tree.join("unlisted.txt").exists() {
        found.push_str("check-builder-steps: \"make a-new-step\" has no row\n");
    }
    let text = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, text + &found).unwrap();
    i32::from(!found.is_empty()) * 2
}

const CHECKS: [&str; 2] = ["rust-changed", "builder-steps"];

// CHECK-3925 REPLAYED: `builder-steps` red for a file that `develop` has too long as well, by 57 bytes less. The failure and `develop`'s
// answer are in the log before the first compile, and the run goes on to it, on the batch's own tree. Catches the word that comes after
// the compiling, and a run ended for a fault that no change of the batch brought.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_quick_red_develop_has_too_is_told_before_the_first_compile_and_the_run_goes_on() {
    let w = world_with("check-order-3925", &[("long.txt", "15862\n")]);
    let s = w.hand_in_files(&[("long.txt", "15919\n")]);
    let told = RefCell::new(Vec::new());
    stepped(&w, &CHECKS, &|tree, target, attempt| {
        if target == "builder-steps" {
            return steps(tree, attempt);
        }
        // the tree the first compile starts in, and what the log holds then
        if told.borrow().is_empty() {
            let size = std::fs::read_to_string(tree.join("long.txt")).unwrap();
            told.borrow_mut().push(size);
            told.borrow_mut().extend(events(&w));
        }
        0
    });
    assert_eq!(
        told.into_inner(),
        ["15919\n", "snapshot", "failed", "asked-develop"]
    );
    let failed = of(&w, "failed").remove(0);
    assert_eq!(failed["check"], "builder-steps");
    assert_eq!(failed["code"], 2);
    assert_eq!(failed["minutes"], 0.0);
    let asked = of(&w, "asked-develop").remove(0);
    assert_eq!(asked["same"], true, "{asked}");
    let run = of(&w, "run").remove(0);
    assert_eq!(run["snapshot"], s.as_str());
    assert_eq!(run["red"], json!(["builder-steps"]));
    assert!(run["ended"].is_null(), "{run}");
    assert_eq!(run["checks"][0]["target"], "builder-steps");
    assert_eq!(run["checks"][1]["target"], "rust-changed");
    // no change of the batch is ejected for develop's own fault: the batch is promoted, and develop's repair filed for the check
    assert!(of(&w, "eject").is_empty());
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(of(&w, "moved")[0]["reported"], json!(["builder-steps"]));
    let owed = of(&w, "owed").remove(0);
    let said = owed["line"].as_str().unwrap();
    assert!(said.contains("check-1-asked.log"), "{said}");
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(repairs[0]["units"], json!(["builder-steps"]));
}

// A quick red of the batch's own ends the run with nothing compiled. The search finds its change by the quick check, compiling only
// prefixes that pass it; that change alone is ejected and the rest reach `develop`. Catches a compile run for a batch that cannot be
// promoted, and good changes held or lost with the bad one.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_quick_red_is_searched_and_ejected_and_the_rest_promoted() {
    let w = world("check-order-own");
    w.hand_in("f0.txt");
    let bad = w.hand_in("unlisted.txt");
    w.hand_in("f2.txt");
    w.hand_in("f3.txt");
    // whether each tree compiled held the unlisted step
    let compiled = RefCell::new(Vec::new());
    stepped(&w, &CHECKS, &|tree, target, attempt| {
        if target == "builder-steps" {
            return steps(tree, attempt);
        }
        let held = tree.join("unlisted.txt").exists();
        compiled.borrow_mut().push(held);
        0
    });
    assert_eq!(of(&w, "asked-develop")[0]["same"], false);
    let run = of(&w, "run").remove(0);
    assert_eq!(run["ended"], json!(["builder-steps"]));
    assert_eq!(run["unrun"], json!(["rust-changed"]));
    assert_eq!(run["checks"].as_array().unwrap().len(), 1);
    let ejected = of(&w, "eject");
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], bad.as_str());
    let compiled = compiled.into_inner();
    assert!(compiled.contains(&false) && !compiled.contains(&true));
    // the ejection's own snapshot, run in the same step
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    for (file, there) in [
        ("f0.txt", true),
        ("unlisted.txt", false),
        ("f2.txt", true),
        ("f3.txt", true),
    ] {
        assert_eq!(holds(&w, DEVELOP, file), there, "{file}");
    }
}

// A prefix red in a check that the snapshot's run ended before is no answer for the snapshot's red: the change that does not compile is not
// charged with the unlisted step, `develop` is not moved to it, and the next snapshot shows it. Catches the wrong change ejected for
// `builder-steps`, and a check never asked taken for passed.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_prefix_red_only_in_a_check_the_snapshot_never_asked_is_passed_over() {
    let w = world("check-order-unrun");
    let broken = w.hand_in("broken.txt");
    w.hand_in("f1.txt");
    let unlisted = w.hand_in("unlisted.txt");
    stepped(&w, &CHECKS, &|tree, target, attempt| {
        if target == "builder-steps" {
            return steps(tree, attempt);
        }
        i32::from(tree.join("broken.txt").exists())
    });
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|l| l["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(unlisted), json!(broken)]);
    let prefixes = prefix_runs(&w, "check-1");
    assert!(prefixes.iter().any(|r| r["another"] == true));
    for tip in develop_tips(&w) {
        assert!(!holds(&w, &tip, "broken.txt"), "{tip}");
    }
}

// Two quick checks fail and `develop` has the fault of one: both are told, and the run ends for the other alone.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn the_run_ends_for_the_quick_red_that_is_the_batch_s_own() {
    let w = world("check-order-two");
    w.hand_in("a.md");
    let checks = ["rust-changed", "builder-steps", "noted"];
    stepped(&w, &checks, &|tree, target, attempt| {
        let text = std::fs::read_to_string(attempt).unwrap_or_default();
        std::fs::write(attempt, format!("{text}{target}: a finding\n")).unwrap();
        let own = target == "builder-steps" && tree.join("a.md").exists();
        i32::from(own || target == "noted")
    });
    let told: Vec<Value> = of(&w, "failed")
        .iter()
        .map(|l| l["check"].clone())
        .collect();
    assert_eq!(told[..2], [json!("builder-steps"), json!("noted")]);
    let run = of(&w, "run").remove(0);
    assert_eq!(run["ended"], json!(["builder-steps"]));
    assert_eq!(run["red"], json!(["builder-steps", "noted"]));
}

// A check whose red is only reported ends nothing, is asked of nobody and is named under `reported`, a quick one too.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_reported_check_s_red_ends_no_run() {
    let lint = format!("{MAKEFILE}lint-changed:\n\t@echo l\n");
    let w = world_with("check-order-reported", &[("Makefile", &lint)]);
    let s = w.hand_in("a.md");
    stepped(&w, &["rust-changed", "lint-changed"], &|_, target, _| {
        i32::from(target == "lint-changed")
    });
    let run = of(&w, "run").remove(0);
    assert_eq!(run["reported"], json!(["lint-changed"]));
    assert_eq!(run["checks"][0]["target"], "lint-changed");
    assert!(of(&w, "failed").is_empty() && of(&w, "asked-develop").is_empty());
    assert_eq!(w.tip(DEVELOP), s);
}

// A run cut short after a quick check's failure was told, the tree not brought back: it left no `run` line, so the next step takes the
// same changes up again whole. Catches a failure told and then dropped, and a change lost with a run that ended partway.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_run_cut_short_after_its_failure_was_told_is_taken_up_again_whole() {
    let w = world_with("check-order-cut", &[("long.txt", "15862\n")]);
    let s = [w.hand_in("a.md"), w.hand_in("b.md")];
    let checks = named(&CHECKS);
    let asked = std::cell::Cell::new(0);
    let t = |c: &str| {
        asked.set(asked.get() + 1);
        // staging's tip, the snapshot, develop - and the way back fails
        if asked.get() == 4 {
            return Err("cut".to_owned());
        }
        brought(&w.common, c)
    };
    let red = |tree: &Path, target: &str, attempt: &Path| match target {
        "builder-steps" => steps(tree, attempt),
        _ => 0,
    };
    let cut = step(&tier(&w, &checks, &t, &red), &mut None);
    assert_eq!(cut, Err("cut".to_owned()));
    assert_eq!(events(&w), ["snapshot", "failed", "asked-develop"]);
    stepped(&w, &CHECKS, &|_, _, _| 0);
    let run = of(&w, "run").remove(0);
    assert_eq!(run["snapshot"], s[1].as_str());
    assert_eq!(run["checks"].as_array().unwrap().len(), 2);
    assert_eq!(w.tip(DEVELOP), s[1]);
    for file in ["a.md", "b.md"] {
        assert!(holds(&w, DEVELOP, file), "{file}");
    }
}

// A batch whose `builder-steps` is red from its second change to its sixth, which mends it, and whose fourth change turns `crate_a` red in the
// Phase step `step` with the output `said`, run by `rust-changed` whole or by the crate's own tests. The change ejected first, that fourth
// change, and the prefixes' lines.
fn red_under_a_quick_red(
    tag: &str,
    step: &'static str,
    said: &'static str,
) -> (Value, String, Vec<Value>) {
    let w = world_with(tag, &[("rust/crate_a/Cargo.toml", "[package]\n")]);
    w.hand_in("f0.txt");
    w.hand_in("unlisted.txt");
    w.hand_in("f2.txt");
    let bad = w.hand_in("bad.txt");
    w.hand_in("f4.txt");
    super::part::removed(&w, "unlisted.txt");
    w.hand_in("f6.txt");
    stepped(&w, &CHECKS, &|tree, target, attempt| {
        if target == "builder-steps" {
            return steps(tree, attempt);
        }
        let red = [("rust/crate_a", step, said)];
        let held = usize::from(tree.join("bad.txt").exists());
        super::part::crates_red(&w, tree, (target, attempt), &red[..held])
    });
    let ejected = of(&w, "eject").remove(0)["change"].clone();
    (ejected, bad, prefix_runs(&w, "check-1"))
}

// The targets a run's line names after its quick check, and whether that check was red.
fn slow_of(run: &Value) -> (bool, Vec<&str>) {
    let checks = run["checks"].as_array().unwrap();
    let slow = checks[1..].iter().filter_map(|c| c["target"].as_str());
    (checks[0]["code"] != 0, slow.collect())
}

// CHECK-4457: every prefix the search asked was red in `builder-steps`, a red the snapshot had mended, so none could move `develop`. Each is
// asked the snapshot's red crate alone, and the search charges the change it would have charged. Catches the whole of `rust-changed` run on
// them, 10 to 15 minutes each, and a red of the crate's own run not read as the snapshot's.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_prefix_a_quick_check_turned_red_is_asked_the_red_crates_alone() {
    let said = "thread 'a' panicked at crate_a/lib.rs:1:1:\n";
    let (ejected, bad, runs) = red_under_a_quick_red("check-order-4457", "test", said);
    assert_eq!(ejected, bad.as_str());
    let crate_a = "rust-test CRATE=rust/crate_a KARO_RUST_FRESH=1";
    let under: Vec<&Value> = runs.iter().filter(|r| slow_of(r).0).collect();
    assert!(under.len() > 1, "{runs:?}");
    for run in under {
        assert_eq!(slow_of(run).1, [crate_a], "{run}");
        let red = run["k"].as_u64().unwrap() >= 4;
        let units = [json!(["builder-steps"]), json!(CHECKS_RED)];
        assert_eq!(run["red"], units[usize::from(red)], "{run}");
        assert_eq!(run["another"], !red, "{run}");
    }
}

const CHECKS_RED: [&str; 2] = ["builder-steps", "rust-changed"];

// Such a prefix is asked the red check whole where no run of a crate's tests answers the snapshot's red, as one of its lint. Catches the red
// taken for gone there, and the change before it charged.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_prefix_a_quick_check_turned_red_is_asked_the_whole_check_where_no_crate_answers() {
    let (ejected, bad, runs) = red_under_a_quick_red("check-order-4457-whole", "lint", "");
    assert_eq!(ejected, bad.as_str());
    let under = runs.iter().map(slow_of).filter(|(red, _)| *red);
    let under: Vec<Vec<&str>> = under.map(|(_, slow)| slow).collect();
    assert!(!under.is_empty());
    assert!(under.iter().all(|s| *s == ["rust-changed"]), "{under:?}");
}
