//! 464 T150, RED FIRST: a lint red the base already carries charges no change. 464 T153 made lint-changed's own red REPORTED
//! (`reported.rs`), but a snapshot red on a TEST still placed every red Phase line of the attempt, its lint lines among them, and
//! bisected with lint-changed red on every prefix: r65 (464 T104, check-235, 2026-11-30 05:12Z) was ejected on rust/guard's lint
//! debt. Here change A touches `crate_a`, whose lint is red on the base already; change B breaks `crate_b`'s test. Only B is ejected,
//! both where the record places the reds and where the tier bisects.

use super::*;

/// The base holds `crate_a`'s lint debt and both crates.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    for f in ["crate_a/debt.rs", "crate_b/lib.rs"] {
        commit(&w.root, f, "x\n");
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

/// A red Phase line of `step` over `crate_dir`, appended to the clone's event log.
fn phase(w: &World, tree: &Path, step_name: &str, crate_dir: &str) {
    let at = l7r_shared::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let dir = w.common.join("l7r-events");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("_unassigned.jsonl");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let line = serde_json::json!({"ev": "Phase", "step": step_name, "code": 1, "t0": at, "t1": at,
        "clone": tree.to_string_lossy(), "crates": [crate_dir]});
    std::fs::write(file, format!("{text}{line}\n")).unwrap();
}

/// lint-changed red wherever the tree changes `crate_a` (its base debt), rust-changed red wherever it holds `crate_b/broken.rs`;
/// with `record`, each red writes its Phase line.
fn make(w: &World, record: bool, tree: &Path, target: &str, attempt: &Path) -> i32 {
    let text = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
    let (step_name, crate_dir, red) = match target {
        "lint-changed" => ("lint", "crate_a", tree.join("crate_a/t1.rs").exists()),
        "rust-changed" => ("test", "crate_b", tree.join("crate_b/broken.rs").exists()),
        _ => return 0,
    };
    if red && record {
        phase(w, tree, step_name, crate_dir);
    }
    i32::from(red) * 2
}

fn stepped(w: &World, record: bool) {
    let checks: Vec<String> = ["rust-changed", "lint-changed"].map(str::to_owned).to_vec();
    let clock = || 100.0;
    let t = |c: &str| tree(&w.common, c);
    let m = |tree: &Path, target: &str, attempt: &Path| make(w, record, tree, target, attempt);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &m,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
    };
    step(&tier, &mut None).unwrap();
}

fn only_b_is_ejected(tag: &str, record: bool) {
    let w = world(tag);
    let a = w.hand_in("crate_a/t1.rs");
    let b = w.hand_in("crate_b/broken.rs");
    stepped(&w, record);
    let ejected: Vec<String> = of(&w, "eject")
        .iter()
        .map(|l| l["change"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(ejected, [b], "the base's lint debt charged change A ({a})");
    assert!(
        holds(&w, &w.tip(DEVELOP), "crate_a/t1.rs"),
        "change A did not reach develop"
    );
    assert!(!holds(&w, &w.tip(DEVELOP), "crate_b/broken.rs"));
    // no unit the tier owes or placed is a lint
    let units: Vec<Value> = crate::repairs::read(&w.common)
        .iter()
        .flat_map(|r| r["units"].as_array().cloned().unwrap_or_default())
        .collect();
    assert!(
        units
            .iter()
            .all(|u| !u.as_str().unwrap_or_default().ends_with(" lint")),
        "{units:?}"
    );
}

#[test]
fn a_base_s_lint_debt_placed_by_the_record_charges_no_change() {
    only_b_is_ejected("check-base-lint-record", true);
}

#[test]
fn a_base_s_lint_debt_charges_no_prefix_of_a_bisection() {
    only_b_is_ejected("check-base-lint-bisect", false);
}
