// The hand-ins waiting to be promoted, listed however long ago they were made.

use karo_gate_core::ci::fixtures::{commit, git, held};

use super::*;

// Three hand-ins made hours before the read-back began: T1's on `develop`, T2 and T3's bundle on `staging` alone, S7's on neither.
// Only the bundle waits to be promoted. One made after the moment asked is not listed.
#[test]
fn a_hand_in_older_than_the_read_back_is_listed_until_develop_holds_it() {
    let d = crate::checks::scratch("task-progress-waiting");
    let root = d.join("root");
    std::fs::create_dir_all(&root).unwrap();
    held(&root, &["-b", "develop"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let made = |file: &str| {
        commit(&root, file, "x\n");
        karo_gate_core::plan::git_line(&root, &["rev-parse", "HEAD"])
    };
    let one = made("a");
    git(&root, &["checkout", "-q", "-b", "staging"]);
    let (two, late) = (made("b"), made("c"));
    let done = |t: &str, detail: &str, commit: &str| json!({"utc": t, "event": "done", "tree": "/c/b1", "detail": detail, "commit": commit});
    put(
        &d,
        "root/.git/builder-pool.log",
        &[
            done("2026-11-26T12:00:00Z", "451 T1", &one),
            done("2026-11-26T13:00:00Z", "451 T2,T3", &two),
            done("2026-11-26T13:30:00Z", "standalone S7", &"0".repeat(40)),
            done("2026-11-26T20:40:00Z", "451 T4", &late),
        ],
    );
    crate::layout_world::coordinator_of(&root);
    let now = ts(&at("30:00")).unwrap();
    let mut v = view(&root, &d.join("home"), now, None).unwrap();
    let want = "451 T2,T3: handed in 13:00:00, 450.0 min ago; on `staging`, not yet on `develop`";
    assert_eq!(v.staged, [want]);
    // a task its carry already lists is not listed twice
    let carried = "451 T3: carried 20:05:00, 25.0 min ago; no `make land` has named it";
    v.staged = vec![carried.to_owned()];
    let bundle = (0.0, String::new(), two, "451 T2,T3".to_owned());
    promotable(&root, &[bundle], now, &mut v);
    assert_eq!(v.staged, [carried]);
}
