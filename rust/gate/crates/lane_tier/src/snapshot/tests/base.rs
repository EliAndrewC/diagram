// A red that `develop` holds itself and no probe asks for (`red/bisect/base.rs`): a lint, a hook suite no change is placed for, a check
// that names no case, with no `[blocking]` hand-in that mends it. The bisection would end on the snapshot's first change: `develop` is run
// before that, no change is ejected, and `develop`'s one repair is filed.

use super::beyond::on_develop;
use super::cures::{broken, cure, panicked, said_step};
use super::waits::{ejected, hand, world};
use super::*;

// A check red with no output wherever the tree holds one of `files`.
fn silent<'a>(files: &'a [&str]) -> impl Fn(&dyn Fn(&str) -> bool) -> Option<String> + 'a {
    |has| files.iter().any(|f| has(f)).then(String::new)
}

// The `develop` repairs filed: the units of each.
fn repairs(w: &World) -> Vec<Value> {
    let all = crate::repairs::read(&w.common);
    let own = all.iter().filter(|r| r["why"] == "develop");
    own.map(|r| r["units"].clone()).collect()
}

// A red that names nothing, over three sound changes: the first is not ejected, and one repair is filed for the red check. The next
// snapshot joins it after one run of `develop`, with no prefix run.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_silent_red_of_develop_s_own_ejects_no_change_and_owes_one_repair() {
    let w = broken("base-silent");
    let start = w.tip(DEVELOP);
    for (task, f) in [("T02", "a.txt"), ("T03", "b.txt"), ("T04", "c.txt")] {
        hand(&w, task, &[(f, "1\n")], &[]);
    }
    let red = silent(&["broken.txt"]);
    said_step(&w, &["rust-test", "other"], &|has| red(has));
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-1"), [2]);
    assert_eq!(repairs(&w), [serde_json::json!(["rust-test", "other"])]);
    assert_eq!(w.tip(DEVELOP), start);
    hand(&w, "T05", &[("d.txt", "1\n")], &[]);
    said_step(&w, &["rust-test", "other"], &|has| red(has));
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(repairs(&w).len(), 1, "joined");
    assert_eq!(on_develop(&w, "check-2"), [2]);
    assert_eq!(prefix_runs(&w, "check-2").len(), 1, "no bisection");
    let owed = of(&w, "owed");
    let last = owed.last().unwrap();
    assert_eq!(last["info"], true, "{owed:?}");
    assert!(last["line"].as_str().unwrap().contains("open repair r1"));
}

// `develop`'s repair is open, and the red of the next snapshot is a change's: `develop` is asked once, before the search, and the change
// is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_change_s_own_red_is_ejected_though_a_repair_of_develop_s_stands_and_develop_is_asked_once() {
    let w = broken("base-stood");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    said_step(&w, &["rust-test"], &silent(&["broken.txt"]));
    assert_eq!(repairs(&w).len(), 1);
    let x = hand(&w, "T03", &[("bad.txt", "1\n")], &[]);
    git(&w.root, &["update-ref", DEVELOP, &format!("{x}^")]);
    said_step(&w, &["rust-test"], &silent(&["bad.txt"]));
    assert_eq!(on_develop(&w, "check-2"), [0]);
    assert_eq!(ejected(&w), [x]);
}

// Only the checks the snapshot is red in are run on `develop`, and a check red only where a change stands is the change's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn the_snapshot_s_red_checks_alone_are_run_on_develop() {
    let w = World::new("base-checks");
    let m = ByFile::new(&["bad.txt"]);
    let x = w.hand_in("bad.txt");
    step_by(&w, &m, &mut None);
    let runs = prefix_runs(&w, "check-1");
    let red = of(&w, "run")[0]["red"].clone();
    let ran: Vec<Value> = runs[0]["checks"].as_array().unwrap().clone();
    assert_eq!((runs.len(), &runs[0]["k"]), (1, &0.into()));
    assert_eq!(ran.len(), red.as_array().unwrap().len(), "{ran:?} {red:?}");
    assert_eq!(ejected(&w), [x]);
}

// A hook suite's red that no change is placed for: the repair names the suite, as the other `develop` repairs do.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_suite_s_red_of_develop_s_own_is_filed_by_its_name() {
    let w = broken("base-suite");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    hand(&w, "T03", &[("b.txt", "1\n")], &[]);
    let said = "HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n  FAIL  one\n";
    said_step(&w, &["hooks-changed"], &|has| {
        has("broken.txt").then(|| said.to_owned())
    });
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    let units = repairs(&w);
    assert_eq!(units.len(), 1);
    assert!(
        units[0][0].as_str().unwrap().contains("sync-with-main"),
        "{units:?}"
    );
}

// The chain opens with a spec-only filing, which takes `develop`'s green unrun: the change after it rests on that too.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn the_change_after_a_filing_that_took_develop_s_answer_is_not_ejected() {
    let w = broken("base-filing");
    hand(
        &w,
        "T02",
        &[("specs/open/features/77-x/note.md", "n\n")],
        &[],
    );
    hand(&w, "T03", &[("a.txt", "1\n")], &[]);
    hand(&w, "T04", &[("b.txt", "1\n")], &[]);
    said_step(&w, &["rust-test"], &silent(&["broken.txt"]));
    let runs = prefix_runs(&w, "check-1");
    assert!(
        runs.iter().any(|r| r["k"] == 1 && r["same"].is_string()),
        "{runs:?}"
    );
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(repairs(&w).len(), 1);
}

// A search that passed a prefix it ran knows `develop` is not red, and asks nothing of it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn develop_is_not_asked_where_a_prefix_before_the_change_was_run() {
    let w = world("base-passed");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    let x = hand(&w, "T03", &[("bad.txt", "1\n")], &[]);
    said_step(&w, &["rust-test"], &silent(&["bad.txt"]));
    assert!(on_develop(&w, "check-1").is_empty());
    assert_eq!(ejected(&w), [x]);
}

// The snapshot holds a cure of another red of `develop`'s: red with the cure and without it, neither the change's nor the cure's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_the_snapshot_s_cure_does_not_mend_is_develop_s_own() {
    let w = broken("base-cured");
    hand(&w, "T06", &[("broken2.txt", "b\n")], &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    cure(&w, &[], &[]);
    said_step(&w, &["rust-test"], &|has| {
        let first = has("broken.txt") && !has("uses.txt");
        (first || has("broken2.txt")).then(String::new)
    });
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-1"), [2, 2]);
    assert_eq!(repairs(&w).len(), 1);
}

// Red with the cure and not without it: the cure's own red, and the cure is the one ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_cure_red_itself_on_develop_is_ejected() {
    let w = world("base-cure-red");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    let c = cure(&w, &[], &[]);
    said_step(&w, &["rust-test"], &silent(&["uses.txt"]));
    assert_eq!(on_develop(&w, "check-1"), [2, 0]);
    assert_eq!(ejected(&w), [c]);
    assert!(repairs(&w).is_empty());
}

// A cure built on a change of the chain, `develop` holding a second red it does not mend, and what a tree says of each red.
fn rootless(tag: &str, says: &dyn Fn(&str) -> String) -> (World, String) {
    let w = broken(tag);
    hand(&w, "T06", &[("broken2.txt", "b\n")], &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    cure(&w, &[], &[&d]);
    said_step(&w, &["rust-test"], &|has| {
        let reds = [
            (has("uses.txt") && !has("mod.txt"), "t::absent"),
            (has("broken.txt") && !has("uses.txt"), "t::mended"),
            (has("broken2.txt"), "t::own"),
        ];
        let red = reds.iter().filter(|(red, _)| *red);
        let said: Vec<String> = red.map(|(_, name)| says(name)).collect();
        (!said.is_empty()).then(|| said.concat())
    });
    (w, d)
}

// `develop` is run without the cure, whose base it lacks, and names the case the snapshot still fails.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_named_red_a_cure_with_an_absent_base_does_not_mend_is_develop_s_own() {
    let (w, _) = rootless("base-absent", &panicked);
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    let runs = prefix_runs(&w, "check-1");
    let own: Vec<&Value> = runs.iter().filter(|r| r["k"] == 0).collect();
    assert_eq!(own.len(), 1, "{runs:?}");
    assert_eq!(own[0]["alone"], true);
    assert_eq!(repairs(&w).len(), 1);
}

// With no case named, `develop`'s red may be the one the cure mends: it is told of nothing, and the change is charged as before.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_silent_red_beside_a_cure_with_an_absent_base_is_not_taken_as_develop_s() {
    let (w, d) = rootless("base-absent-silent", &|_| String::new());
    assert_eq!(on_develop(&w, "check-1"), [2]);
    assert!(repairs(&w).is_empty());
    assert_eq!(ejected(&w).first(), Some(&d));
}

// A cure that does not apply on `develop`, since it edits a file a change of the chain made, was not run there: its red is told as where
// the cure's base is absent.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_cure_that_does_not_apply_on_develop_leaves_a_silent_red_to_the_change() {
    let w = broken("base-unapplied");
    let x = hand(&w, "T02", &[("made.txt", "1\n"), ("bad.txt", "b\n")], &[]);
    cure(&w, &[("made.txt", "2\n")], &[]);
    said_step(&w, &["rust-test"], &|has| {
        let mended = has("broken.txt") && !has("uses.txt");
        (mended || has("bad.txt")).then(String::new)
    });
    let runs = prefix_runs(&w, "check-1");
    let own = runs.iter().find(|r| r["k"] == 0).unwrap();
    assert_eq!(
        (&own["code"], &own["cured"]),
        (&2.into(), &serde_json::json!([]))
    );
    assert_eq!(ejected(&w).first(), Some(&x));
    assert!(repairs(&w).is_empty());
}
