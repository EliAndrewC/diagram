// THE CEILING ONLY PAST A HUNG HOLDER (477 T628's plan review, round 2): the ceiling let a call that had waited
// `L7R_BUILD_SLOT_CEILING` run without a slot whoever held them. Once every slot-taking cargo runs at its slot's -j (`jobs.rs`),
// so 9 rustc at once machine-wide, that escape fired exactly when the pool was full: each call past it added its -j on top. At -j
// 3 a cold build takes 2.2-2.4 times as long as at -j 22 (`docs/records/measurements/2026-12-16/477-t628-jobs/results.md`), so live
// holders past 900 s grow likelier. So past the ceiling a call keeps waiting while any slot it waits on is held by a LIVE compile
// of another process: the holder's signature names its pid (`(pid <n>`, as `slot.rs`'s `around_of`, the pre-warm's and
// `build-slot.sh`'s write it), and a cargo, rustc or clippy-driver runs in that pid's process tree. It runs without a slot only
// where no holder is: every holder gone, unnamed, or with no compiler of its own running - a hung holder, which would otherwise
// hold every later compile on the machine with it (the ceiling's reason, `slot.rs`). A holder in the waiter's own process is never
// waited on past the ceiling: it is the waiter's own run (a workspace build's `take_every`), and the test threads of one binary.

use std::path::Path;

use super::Slots;

// The compilers whose running in a holder's tree shows it live (a process's `comm`, at most 15 characters).
const COMPILERS: [&str; 3] = ["cargo", "rustc", "clippy-driver"];

// The pid a slot's signature names: the number after `(pid `.
pub(in crate::rustc) fn signer(text: &str) -> Option<u32> {
    let at = text.find("(pid ")? + "(pid ".len();
    let digits: String = text[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

// Whether a cargo, rustc or clippy-driver runs in `pid`'s process tree, read from `proc`.
pub(in crate::rustc) fn compiling(proc: &Path, pid: u32) -> bool {
    if !proc.join(pid.to_string()).exists() {
        return false;
    }
    super::super::alive::tree(proc, pid).into_iter().any(|p| {
        std::fs::read_to_string(proc.join(p.to_string()).join("comm"))
            .is_ok_and(|c| COMPILERS.contains(&c.trim()))
    })
}

// Whether any slot of `sets` is held by a live compile of another process (the module's rule), read from `proc`.
pub(in crate::rustc) fn live(sets: &[&Slots], proc: &Path) -> bool {
    let me = std::process::id();
    sets.iter()
        .flat_map(|s| (0..s.open()).map(move |i| super::slot_file(s, i)))
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .filter_map(|text| signer(&text))
        .filter(|&pid| pid != me)
        .any(|pid| compiling(proc, pid))
}
