// One failing test placed on two changes (`red/contested.rs`), as `check-3716` of 2026-12-23 was: its own file is one change's, and a
// path its message names another's. The one it turns red at is ejected, and the other is not.

use super::*;

const TEST: &str = "rust/crate_b/src/t.rs";
const NAMED: &str = "rust/other/x.rs";

// One step over a chain whose snapshot is red wherever the tree holds `culprit`, the red naming [`TEST`] and [`NAMED`].
fn stepped(w: &World, culprit: &str) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| tree(&w.common, c);
    let m = |tree: &Path, target: &str, attempt: &Path| {
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        let red = target.starts_with("rust-test") && tree.join(culprit).exists();
        if red {
            text.push_str("---- t::one stdout ----\n\nthread 't::one' panicked at crate_b/src/t.rs:9:5:\nleft: [\"rust/other/x.rs\"]\n\ntest result: FAILED. 0 passed; 1 failed\n");
            let at =
                l7r_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            let dir = w.common.join("l7r-events");
            std::fs::create_dir_all(&dir).unwrap();
            let phase = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                "clone": tree.to_string_lossy(), "crates": ["rust/crate_b"]});
            if target == "rust-test" {
                std::fs::write(dir.join("_unassigned.jsonl"), format!("{phase}\n")).unwrap();
            }
        }
        std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
        i32::from(red) * 2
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

fn world(tag: &str) -> World {
    let w = World::new(tag);
    commit(&w.root, "rust/crate_b/lib.rs", "x\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

#[test]
fn the_change_the_test_turns_red_at_is_ejected_and_the_one_before_it_is_not() {
    let w = world("check-contested-later");
    let innocent = w.hand_in(TEST);
    let culprit = w.hand_in(NAMED);
    assert!(stepped(&w, NAMED));
    let out = of(&w, "eject");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["change"], culprit.as_str());
    let asked = of(&w, "contested");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["change"], innocent.as_str());
    assert_eq!(
        (&asked[0]["red"], &asked[0]["k"]),
        (&false.into(), &1.into())
    );
}

#[test]
fn the_earlier_change_is_ejected_where_the_test_is_red_at_it() {
    let w = world("check-contested-earlier");
    let culprit = w.hand_in(TEST);
    w.hand_in(NAMED);
    assert!(stepped(&w, TEST));
    let out = of(&w, "eject");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0]["change"], culprit.as_str());
    assert_eq!(of(&w, "contested")[0]["red"], true);
}
