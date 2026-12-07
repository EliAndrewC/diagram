//! RED FIRST (477 T108; the round arbiter's ruling ask:r329-unbriefable): r329, the lane's integrate repair of 2026-12-07, names
//! no feature, and its ejected change was the `main` repair r326's hand-in. `make builder-next` printed `make builder-brief T=r326
//! F= KIND=fix REPAIR=r329`, refused by its usage line (F= required), and `T=r326 F=477` was refused as not the entry's brief: no
//! route briefed it. A lane repair is briefed by `REPAIR=` alone, its task, feature and kind the entry's.

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, pool_of, run, words, world};

/// r329's entry, its eject line and its change's done line, as the lane and the pool logged them.
const R329: &str = r#"{"utc":"2026-12-07T14:05:26Z","repair":"r329","feature":"","tasks":[],"kind":"integrate","ejected":["5b145f35a14ddbf4bf7ee90d95a6830fdc89565c"],"batch":"lane-267","why":"with","units":["rust/gate/crates/rustc/src/rustc/kept/stood.rs (added or deleted by one side)"],"attempt":"reverted with c95a7d6971 (repair r328) and carried back onto refs/heads/staging 4875283ab0, it stops - it rests on that change's lines"}"#;
const EJECT: &str = r#"{"utc":"2026-12-07T14:05:26Z","event":"eject","batch":"lane-267","change":"5b145f35a14ddbf4bf7ee90d95a6830fdc89565c","repair":"r329","why":"with","with":"r328"}"#;
const DONE: &str = r#"{"utc":"2026-12-07T14:02:11Z","event":"done","tree":"/diagram/.worktrees/b4","detail":"main r326","commit":"5b145f35a14ddbf4bf7ee90d95a6830fdc89565c","repair_of":"r326","base":"staged"}"#;

#[test]
fn a_feature_less_repair_is_briefed_by_repair_alone() {
    let (dir, root) = world("brief-featureless");
    let common = common_of(&root);
    put(&common, "l7r-lane/repairs.jsonl", &format!("{R329}\n"));
    put(&common, "l7r-lane/lane.jsonl", &format!("{EJECT}\n"));
    put(&common, "builder-pool.log", &format!("{DONE}\n"));
    let e = env(&dir);
    // outside any repository there is no lane to read the entry from
    let nowhere = dir.join("nowhere");
    std::fs::create_dir_all(&nowhere).unwrap();
    let lost = run(
        &words(&["", "", "", "", "", "", "", "", "", "r329"]),
        &nowhere,
        &e,
        "",
    );
    assert_eq!(lost.code, 2, "{}", lost.stdout);
    assert!(lost.stderr.starts_with("builder-brief: "));
    // an id no open entry holds is refused as one
    let none = run(
        &words(&["", "", "", "", "", "", "", "", "", "r9"]),
        &root,
        &e,
        "",
    );
    assert_eq!(none.code, 2, "{}", none.stdout);
    assert!(none.stderr.contains("REPAIR=r9 is no open repair entry"));
    let r = run(
        &words(&["", "", "", "", "", "", "", "", "", "r329"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("KIND=fix"), "{}", r.stdout);
    assert!(r.stdout.contains("`make builder-done T=r329 F=main MSG="));
    assert_eq!(pool_of(&root)[0].holder(), "main r329");
    drop(dir);
}
