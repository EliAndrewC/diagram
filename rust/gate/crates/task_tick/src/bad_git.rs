// 463 T096 in the tick's own callers: a git that FAILED is no answer (the base's `tests.rs` holds the helpers' half).

use l7r_gate_core::ci::fixtures::{git, scratch};

#[test]
fn a_git_that_fails_is_said_by_the_phase_state_and_the_tick() {
    let dir = scratch("tick-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    // the phase state's path is no answer, and a tick is refused naming it
    let state = crate::phase_sources::state_path(&dir).unwrap_err();
    assert!(state.contains("bad config"), "{state}");
    let tick = crate::tick::refusal::on_main(&dir).unwrap_or_default();
    let refused = tick.starts_with("tick: refused") && tick.contains("bad config");
    assert!(refused, "{tick}");
}
