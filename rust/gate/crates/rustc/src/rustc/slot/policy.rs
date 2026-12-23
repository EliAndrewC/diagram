// THE POLICY (494 T22; the GM 2026-12-19: "just using the compiler limits, with the ability to designate priority (short) compiles"):
// how a build waits, one word for the whole machine - the file [`FILE`] beside the slot files, read by each run at its
// start, or `L7R_BUILD_POLICY` in a run's own environment over it. `build-slot.sh`'s `_build_slot_policy` reads the same.
//
// - `tokens`, the default: NO PLACES. A build waits for its first compiler token alone; the wide places stand at 16, past every
//   first token the pool gives, so none is waited for. And IDLE TOKENS ARE LENT (`pool.rs`): a build grows by the critical path's and
//   the lane's tokens while nobody entitled to them waits, and gives each back once it has no crate ready for it.
//   A NINTH TOKEN (497 T96, `pool.rs`' `QUICK`) is a short build's first where every other it may start on is held.
//   TWO ARE KEPT BACK (511 T14, `pool.rs`): the critical path's are lent to no ordinary build.
// - `one`: `tokens` with only the first of those kept back, and `all`: with both lent. The back-outs:
//   `echo one > ~/.cache/l7r-build-slots/policy`, or `all`.
// - `eight`: `tokens` without the ninth. Its back-out: `echo eight > ~/.cache/l7r-build-slots/policy`.
// - `places`: as before it - four wide places, nothing lent. The back-out, and the other candidate kept:
//   `echo places > ~/.cache/l7r-build-slots/policy`. Every build started after it follows.
//
// WHY (`docs/records/measurements/2026-12-20/494-t22-slots-or-tokens/results.md`): a build holds its first token to its end, so the four
// common tokens are four wide builds at once whatever the places, and places retired alone changed nothing in a replay of 9 h. Half the
// pool stood idle for the lane and the critical path meanwhile. Lent, the long builds' time from asked to done fell by 58 to 76%.

use std::path::Path;

// The machine's word, beside the slot files.
pub(in crate::rustc) const FILE: &str = "policy";
// A run's own word, over the machine's.
pub(in crate::rustc) const KNOB: &str = "L7R_BUILD_POLICY";
// The word that brings the places back.
const PLACES: &str = "places";
// The word that takes the ninth token away (497 T96).
const EIGHT: &str = "eight";
// The words that keep back one of the critical path's tokens, and none (511 T14).
const ONE: &str = "one";
const ALL: &str = "all";
// PROCESS: GUESS
// How many of the critical path's tokens no ordinary build borrows: two, MEASURED 2026-12-23 by a replay of two days
// (`docs/records/measurements/2026-12-23/511-t14-lent-places/results.md`). One costs ordinary builds less and may leave a critical build on it alone.
const KEPT: usize = 2;

// The word a run whose slots are under `dir` follows; empty where none is given.
fn word(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> String {
    env(KNOB)
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::fs::read_to_string(dir.join(FILE)).ok())
        .map_or_else(String::new, |v| v.trim().to_owned())
}

// Whether a run whose slots are under `dir` waits on tokens alone and lends the idle ones; any word but `places` is the default.
pub(in crate::rustc) fn tokens(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> bool {
    word(env, dir) != PLACES
}

// Whether that run's short builds may start on the ninth token (497 T96): at any word but `places` and `eight`.
pub(in crate::rustc) fn ninth(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> bool {
    ![PLACES, EIGHT].contains(&word(env, dir).as_str())
}

// How many of the critical path's tokens that run lends to no ordinary build: one at `one`, none at `all`.
pub(in crate::rustc) fn kept(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> usize {
    match word(env, dir).as_str() {
        ALL => 0,
        ONE => 1,
        _ => KEPT,
    }
}
