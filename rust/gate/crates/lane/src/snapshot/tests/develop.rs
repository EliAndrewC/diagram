//! A RED THAT IS DEVELOP'S OWN (feature 464 T103, `red.rs`'s step 4): a crate's test red on `develop` alone too ejects each change
//! it is placed on `why` `develop` under ONE repair - the first ejection files it, a later one for the same red attaches to it - and
//! pins no task; a crate's red that `develop` alone does not show is the change's own, as before.

use super::*;

const PROBE: &str = "rust-test CRATE=crate_b";

/// A world whose base holds `files` (`crate_b`'s own among them), every branch there.
fn world(tag: &str, files: &[&str]) -> World {
    let w = World::new(tag);
    for f in files {
        commit(&w.root, f, "x\n");
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

/// A make whose `rust-test` and the probe of `crate_b` are red wherever the tree holds `crate_b/broken.rs`, the snapshot's run writing
/// `crate_b`'s red `test` Phase line as the record places it.
fn make(
    w: &World,
    (step, crates): (&str, &[&str]),
    tree: &Path,
    target: &str,
    attempt: &Path,
) -> i32 {
    let text = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
    let red = tree.join("crate_b/broken.rs").exists();
    if target == "rust-test" && red {
        let at = l7r_shared::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
        let dir = w.common.join("l7r-events");
        std::fs::create_dir_all(&dir).unwrap();
        let line = serde_json::json!({"ev": "Phase", "step": step, "code": 1, "t0": at, "t1": at,
            "clone": tree.to_string_lossy(), "crates": crates});
        std::fs::write(dir.join("_unassigned.jsonl"), format!("{line}\n")).unwrap();
    }
    i32::from((target == "rust-test" || target == PROBE) && red) * 2
}

fn stepped(w: &World) -> bool {
    stepped_as(w, "test")
}

/// One step, the snapshot's red Phase line of `step`.
fn stepped_as(w: &World, step_name: &str) -> bool {
    stepped_over(w, step_name, &["crate_b"])
}

/// One step, the snapshot's red Phase line of `step` over `crates`.
fn stepped_over(w: &World, step_name: &str, crates: &[&str]) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| tree(&w.common, c);
    let m = |tree: &Path, target: &str, attempt: &Path| {
        make(w, (step_name, crates), tree, target, attempt)
    };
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
    step(&tier, &mut None).unwrap()
}

#[test]
fn a_red_develop_shows_alone_ejects_each_change_under_one_repair_and_pins_no_task() {
    let w = world(
        "check-develop-red",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    let d = w.tip(DEVELOP);
    let one = w.hand_in("crate_b/t1.rs");
    assert!(stepped(&w));
    let two = w.hand_in("crate_b/t2.rs");
    assert!(stepped(&w));
    // one repair, develop's red, filed by the first ejection
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(repairs[0]["units"], serde_json::json!(["crate_b test"]));
    // each change ejected under it, why develop - no pin
    let ejects = of(&w, "eject");
    let got: Vec<(&str, &str, &str)> = ejects
        .iter()
        .map(|l| {
            (
                l["change"].as_str().unwrap(),
                l["repair"].as_str().unwrap(),
                l["why"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (one.as_str(), "r1", "develop"),
            (two.as_str(), "r1", "develop")
        ]
    );
    assert!(!holds(&w, &w.tip(STAGING), "crate_b/t2.rs"));
    // crate_b probed red on develop alone, once a snapshot
    let probes = of(&w, "probe");
    assert_eq!(probes.len(), 2, "{probes:?}");
    assert!(probes
        .iter()
        .all(|p| p["code"] == 2 && p["crate"] == "crate_b" && p["develop"] == d.as_str()));
    assert!(probes[0]["attempt"]
        .as_str()
        .unwrap()
        .ends_with("check-1-develop.log"));
    // the queue offers ONE repair naming both changes
    let open = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].changes, [one, two]);
    // the owed lines say so: filed, then attached
    let owed: Vec<String> = of(&w, "owed")
        .iter()
        .filter(|l| !l["change"].is_null())
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(owed.len(), 2, "{owed:?}");
    assert!(
        owed[0].contains("develop's own red") && owed[0].contains("ONE repair r1, filed"),
        "{}",
        owed[0]
    );
    assert!(owed[1].contains("ONE repair r1, attached"), "{}", owed[1]);
}

#[test]
fn a_red_develop_does_not_show_alone_is_the_change_s_own() {
    let w = world("check-develop-green", &["crate_b/lib.rs"]);
    let bad = w.hand_in("crate_b/broken.rs");
    assert!(stepped(&w));
    let ejects = of(&w, "eject");
    assert_eq!(ejects[0]["change"], bad.as_str());
    assert_eq!(ejects[0]["why"], "red");
    assert_eq!(of(&w, "probe")[0]["code"], 0);
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "red");
}

#[test]
fn a_crate_develop_does_not_hold_is_probed_green_without_a_run() {
    let w = world("check-develop-new", &[]);
    let bad = w.hand_in("crate_b/broken.rs");
    assert!(stepped(&w));
    assert_eq!(of(&w, "eject")[0]["change"], bad.as_str());
    assert_eq!(of(&w, "eject")[0]["why"], "red");
    assert_eq!(of(&w, "probe")[0]["code"], 0);
}

/// A red `build` (464 T166, lane-45's f81: a `lint` red stood here, which 464 T150 drops before attribution as a reported step, so
/// the probe's refusal of a red that is no test went untested).
#[test]
fn a_red_that_is_no_crate_s_test_is_not_probed() {
    let w = world(
        "check-develop-build",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    let one = w.hand_in("crate_b/t1.rs");
    assert!(stepped_as(&w, "build"));
    assert_eq!(of(&w, "eject")[0]["change"], one.as_str());
    assert_eq!(of(&w, "eject")[0]["why"], "red");
    assert!(of(&w, "probe").is_empty());
}

/// A red `test` line over two crates: each probed on develop alone, in one tree brought once.
#[test]
fn a_red_over_two_crates_probes_each_in_one_tree() {
    let w = world(
        "check-develop-two",
        &["crate_a/lib.rs", "crate_b/lib.rs", "crate_b/broken.rs"],
    );
    w.hand_in("crate_b/t1.rs");
    assert!(stepped_over(&w, "test", &["crate_b", "crate_a"]));
    let crates: Vec<Value> = of(&w, "probe").iter().map(|p| p["crate"].clone()).collect();
    assert_eq!(crates, ["crate_b", "crate_a"]);
}
