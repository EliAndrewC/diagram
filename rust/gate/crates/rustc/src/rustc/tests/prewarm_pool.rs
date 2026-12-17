// A PRE-WARM ON THE TOKEN POOL (477 T700, `slot/pool.rs`): a pre-warm builds only on a compiler token free at once, beside its spare
// slot, and joins the pool on it - with every token held it builds nothing, never a compile past the pool's count (its plan review).

use super::pool::pool_at;
use super::prewarm::{builds, knobs, moved_tree, since};
use super::world_with;
use crate::checks::scratch;
use crate::rustc::prewarm::run;
use crate::rustc::slot::Slots;

// A fake cargo noting, at each test build, whether it was joined to a jobserver.
const JOINED: &str = r#"[ "$1" = test ] && echo "${CARGO_MAKEFLAGS:+pool}${CARGO_BUILD_JOBS:-}" >> "$(dirname "$0")/joined"
exit 0"#;

#[test]
fn a_pre_warm_builds_only_on_a_token_free_at_once_and_joins_the_pool_on_it() {
    let (root, from) = moved_tree("b");
    let mut world = world_with(&root, JOINED);
    let dir = scratch("prewarm-pool");
    world.slots = Slots {
        pool: Some(pool_at(&dir, 1, 0)),
        ..Slots::at(dir.to_path_buf(), 2)
    };
    // the one token held: nothing built before its ceiling
    let held = pool_at(&dir, 1, 0).take_free();
    assert!(held.is_some());
    let none = run(&world, &since(&from), &knobs(300));
    assert_eq!(none.code, 0);
    assert!(builds(&world).is_empty(), "{:?}", builds(&world));
    // let go: the crate built, joined to the pool
    drop(held);
    let done = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(done.code, 0, "{}", done.stdout);
    assert_eq!(builds(&world).len(), 1);
    let joined = std::fs::read_to_string(world.target.join("joined")).unwrap();
    assert_eq!(joined, "pool\n");
}
