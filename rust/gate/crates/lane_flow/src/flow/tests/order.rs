// PROMOTION'S QUICK CHECKS FIRST, THROUGH THE FLOW: T01's hand-in is on `staging` with one that fails a check of seconds. The failure is told
// and `develop` asked before anything compiles, no compile runs over the bad hand-in, it alone is ejected, and T01's work reaches `develop`
// in the same step.

use std::cell::RefCell;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, STAGING, WORK};

pub(super) const MAKEFILE: &str =
    "check-tier:\n\t@:\nquick:\n\t@echo quick\ncompile:\n\t@cargo test\n";

// `files` committed onto `staging` in the lane's tree: the commit.
pub(super) fn staged(w: &World, files: &[(&str, &str)], subject: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for (file, text) in files {
        put(&lane, file, text);
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", subject]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    w.tip(STAGING)
}

// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_hand_in_that_fails_a_check_of_seconds_is_out_before_anything_compiles() {
    let w = World::new("flow-order");
    let makefile = staged(&w, &[("Makefile", MAKEFILE)], "900: the checks");
    git(&w.root, &["update-ref", DEVELOP, &makefile]);
    handed(&w.hand_in());
    let bad = staged(&w, &[("notes/bad.txt", "x\n")], "901: a step with no row");
    let ran = RefCell::new(Vec::new());
    let checks = ["compile", "quick"].map(str::to_owned);
    w.promote_checks(&checks, &|tree: &Path, target: &str| {
        let holds = tree.join("notes/bad.txt").exists();
        ran.borrow_mut().push((target.to_owned(), holds));
        let red = target == "quick" && holds;
        (i32::from(red), "quick: a finding\n".repeat(red.into()))
    });
    let ran = ran.into_inner();
    // the snapshot, then develop, asked the quick check alone
    assert_eq!(
        ran[..2],
        [("quick".to_owned(), true), ("quick".to_owned(), false)]
    );
    assert!(!ran.contains(&("compile".to_owned(), true)), "{ran:?}");
    assert!(ran.contains(&("compile".to_owned(), false)), "{ran:?}");
    let log = crate::log::read(&w.common).to_vec();
    let ejected: Vec<_> = log.iter().filter(|l| l["event"] == "eject").collect();
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], bad.as_str());
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{WORK}")]);
}

// A PREFIX THAT FAILS A CHECK OF SECONDS IS ASKED THE RED CRATE ALONE (check-4457, 2026-12-28): a step with no row, which a later change mends,
// lies under T01's hand-in and a change that breaks the crate `other` from outside it. The search finds that change by `other`'s own runs, and
// never runs the whole of the compiling check on a tree that lacks the row.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_prefix_that_fails_a_check_of_seconds_is_asked_the_red_crate_alone() {
    let w = World::new("flow-order-prefix");
    let first = [("Makefile", MAKEFILE), ("other/a.txt", "a\n")];
    let base = staged(&w, &first, "900: the checks and a crate");
    git(&w.root, &["update-ref", DEVELOP, &base]);
    staged(
        &w,
        &[("notes/step.txt", "no row\n")],
        "901: a step with no row",
    );
    handed(&w.hand_in());
    let bad = staged(&w, &[("x/broken.txt", "x\n")], "902: breaks other");
    staged(&w, &[("notes/step.txt", "a row\n")], "903: its row");
    let ran = RefCell::new(Vec::new());
    let checks = ["compile", "quick"].map(str::to_owned);
    w.promote_checks(&checks, &|tree: &Path, target: &str| {
        let step = std::fs::read_to_string(tree.join("notes/step.txt")).unwrap_or_default();
        let lacks = step == "no row\n";
        ran.borrow_mut().push((target.to_owned(), lacks));
        if target == "quick" {
            return (i32::from(lacks), String::new());
        }
        let red = tree.join("x/broken.txt").exists();
        if red && target == "compile" {
            super::own_red::phases(&w, tree, &["other"]);
        }
        (2 * i32::from(red), String::new())
    });
    let ran = ran.into_inner();
    let lacking = ran.iter().filter(|(t, lacks)| *lacks && t != "quick");
    let mut asked: Vec<&str> = lacking.map(|(t, _)| t.as_str()).collect();
    asked.dedup();
    assert_eq!(
        asked,
        ["rust-test CRATE=other KARO_RUST_FRESH=1"],
        "{ran:?}"
    );
    let log = crate::log::read(&w.common).to_vec();
    let ejected: Vec<_> = log.iter().filter(|l| l["event"] == "eject").collect();
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], bad.as_str());
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{WORK}")]);
}
