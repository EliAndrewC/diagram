// THE POLICY: how a build waits, one word for the whole machine - the file [`FILE`] beside the slot files, read by each run at its
// start, or `KARO_BUILD_POLICY` in a run's own environment over it. `build-slot.sh`'s `_build_slot_word` reads the same.
//
// - `tokens`, the default: NO PLACES. A build waits for its first compiler token alone; the wide places stand at 16, past every
//   first token the pool gives, so none is waited for. IDLE TOKENS ARE LENT (`pool.rs`): a build grows by the lane's tokens while
//   nobody entitled to them waits, and gives each back once it has no crate ready for it. The critical path's two are kept back
//   from every ordinary build. A NINTH TOKEN (`pool.rs`' `QUICK`) is a short build's first where every other it may start on is
//   held.
// - `one`: `tokens` with only the first of the critical path's two kept back, and `all`: with both lent. The back-outs:
//   `echo one > ~/.cache/karo-build-slots/policy`, or `all`.
// - `eight`: `tokens` without the ninth. Its back-out: `echo eight > ~/.cache/karo-build-slots/policy`.
// - `places`: four wide places, nothing lent, no ninth token. The back-out of the whole:
//   `echo places > ~/.cache/karo-build-slots/policy`. Every build started after it follows.
//
// WHY NO PLACES: a build holds its first token to its end, so the four common tokens are four wide builds at once whatever the
// places. WHY LENT: half the pool stood idle for the lane and the critical path while long builds waited; a replay with those
// tokens lent cut the long builds' time from asked to done by more than half (`docs/process/audits/build-slot/part-5.md`).
// PROCESS: COMPILER_PLACES_SHARED.slots_hold_nothing_back

use std::path::Path;
use std::time::Duration;

// The machine's word, beside the slot files.
pub(in crate::rustc) const FILE: &str = "policy";
// A run's own word, over the machine's.
pub(in crate::rustc) const KNOB: &str = "KARO_BUILD_POLICY";
// The word that brings the places back.
const PLACES: &str = "places";
// The word that takes the ninth token away.
const EIGHT: &str = "eight";
// The words that keep back one of the critical path's tokens, and none.
const ONE: &str = "one";
const ALL: &str = "all";
// PROCESS: COMPILER_PLACES_SHARED.critical_first
// How many of the critical path's tokens no ordinary build borrows: two, MEASURED by a replay of two days
// (`docs/process/audits/build-slot/part-6.md`). One costs ordinary builds less and may leave a critical build on it alone.
const KEPT: usize = 2;
// How long the critical path's second token stands idle before a long build that waits may start on it (`pool.rs`, "ONE IDLE PLACE
// IS LENT"): seconds, a run's own over the machine's file beside the slots, or the word [`OFF`], the back-out:
// `echo off > ~/.cache/karo-build-slots/lend-idle`. `build-slot-pool.sh`'s `_build_slot_lend_idle` reads the same.
pub(in crate::rustc) const LEND: &str = "KARO_BUILD_LEND_IDLE";
pub(in crate::rustc) const LEND_FILE: &str = "lend-idle";
const OFF: &str = "off";
// PROCESS: COMPILER_PLACES_SHARED.idle_critical_place_lent
// Ten seconds (UNRESEARCHED, a knob): past the gap from one cargo call of a critical run to its next.
pub(in crate::rustc) const LEND_DEFAULT: Duration = Duration::from_secs(10);

// The word a run whose slots are under `dir` follows; empty where none is given.
fn word(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> String {
    said(env, KNOB, dir, FILE)
}

// What a run's own `knob` says, or without it `file` under `dir`; empty where neither does.
fn said(env: &dyn Fn(&str) -> Option<String>, knob: &str, dir: &Path, file: &str) -> String {
    env(knob)
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::fs::read_to_string(dir.join(file)).ok())
        .map_or_else(String::new, |v| v.trim().to_owned())
}

// Whether a run whose slots are under `dir` waits on tokens alone and lends the idle ones; any word but `places` is the default.
pub(in crate::rustc) fn tokens(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> bool {
    word(env, dir) != PLACES
}

// Whether that run's short builds may start on the ninth token: at any word but `places` and `eight`.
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

// How long the critical path's second token stands idle before that run may start a long build on it: none at `off`, and the
// default where the word is no number.
pub(in crate::rustc) fn lend(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> Option<Duration> {
    let word = said(env, LEND, dir, LEND_FILE);
    (word != OFF).then(|| word.parse().map_or(LEND_DEFAULT, Duration::from_secs))
}
