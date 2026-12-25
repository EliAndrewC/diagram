// A red repair's tests run on `staging`'s tip before its builder is started (`red/tip.rs`), over the tier's whole step: a repair mended
// since the snapshot was cut is answered moot with no builder, one still red is owed as ever, and one whose change its revert took out
// is never asked.

use std::cell::Cell;

use super::*;

// A step whose `rust-test` is red wherever the tree holds `crate_b/m.rs` and no `fix.txt`; `meanwhile` is run once, as the first crate
// is asked by name, which is after the snapshot is cut and before its repair is filed.
fn stepped(w: &World, meanwhile: &dyn Fn()) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let asked = Cell::new(false);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target != "rust-test" && !asked.replace(true) {
            meanwhile();
        }
        let mut m = ByFile::new(&["crate_b/m.rs"]);
        m.phase = Some(("crate_b", w.common.clone()));
        if tree.join("fix.txt").exists() {
            m.bad.clear();
        }
        m.run(tree, target, attempt)
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
    };
    step(&tier, &mut None).unwrap()
}

// A hand-in red in `crate_b`, whose revert cannot be made: main changes the same file on top of it.
fn unrevertable(tag: &str) -> (World, String) {
    let w = World::new(tag);
    commit(&w.root, "crate_b/lib.rs", "x\n");
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    let c = w.hand_in("crate_b/m.rs");
    git(&w.root, &["merge", "-q", "--ff-only", &c]);
    commit(&w.root, "crate_b/m.rs", "main\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    (w, c)
}

fn moots(w: &World) -> Vec<Value> {
    crate::log::pool(&w.common)
        .iter()
        .filter(|l| l["event"] == "moot")
        .cloned()
        .collect()
}

// The change stands on `staging` and a later hand-in mended its red: its repair is closed, its line owes nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_repair_mended_on_staging_since_the_snapshot_is_answered_moot_with_no_builder() {
    let (w, c) = unrevertable("check-tip-mended");
    stepped(&w, &|| {
        w.hand_in("fix.txt");
    });
    assert_eq!(of(&w, "eject")[0]["change"], c.as_str());
    let ran = of(&w, "recheck");
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["code"], 0);
    assert_eq!(ran[0]["staging"], w.tip(STAGING).as_str());
    assert_eq!(
        ran[0]["checks"][0]["target"],
        "rust-test CRATE=crate_b L7R_RUST_FRESH=1"
    );
    let moot = moots(&w);
    assert_eq!(moot.len(), 1, "{moot:?}");
    assert_eq!(moot[0]["repair_of"], ran[0]["repair"]);
    let owed = of(&w, "owed").pop().unwrap();
    assert_eq!(owed["info"], true, "{owed}");
    assert!(
        owed["line"]
            .as_str()
            .unwrap()
            .ends_with("answered moot, no builder started"),
        "{owed}"
    );
    assert!(l7r_queue::builder_queue::repairs::open(&w.common).is_empty());
    // the change is still on `staging`
    assert!(holds(&w, STAGING, "crate_b/m.rs"));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_repair_still_red_on_the_tip_is_owed_as_ever() {
    let (w, _) = unrevertable("check-tip-red");
    stepped(&w, &|| {});
    let ran = of(&w, "recheck");
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["code"], 2);
    assert!(moots(&w).is_empty());
    assert!(of(&w, "owed").pop().unwrap()["info"].is_null());
    assert_eq!(l7r_queue::builder_queue::repairs::open(&w.common).len(), 1);
}

// A change its revert took out passes on `staging` because it is gone: nothing is run, and its repair stands.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_change_its_revert_took_out_is_never_asked() {
    let w = World::new("check-tip-reverted");
    w.hand_in("crate_b/m.rs");
    assert!(stepped(&w, &|| {}));
    assert_eq!(of(&w, "eject")[0]["why"], "red");
    assert!(of(&w, "recheck").is_empty());
    assert!(moots(&w).is_empty());
    assert_eq!(l7r_queue::builder_queue::repairs::open(&w.common).len(), 1);
}
