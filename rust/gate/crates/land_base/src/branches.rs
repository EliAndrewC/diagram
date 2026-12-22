// THE TWO BRANCHES OF THE TOOLS (feature 461 T131, plan D16): `refs/heads/staging` and `refs/heads/develop`, in the clone's
// repository, which the clone, every pool tree and both tiers' trees share. Neither is ever checked out - every tree stands
// detached at a commit. Each moves only FORWARD (its new value has its old value as an ancestor) and only by `git update-ref <ref>
// <new> <old>`, git's compare-and-swap, so two writers never lose one another's move: the one that loses is told the tip that
// stands and does its step again ([`advance`], [`Swap::Lost`]). No lock is held past git's own for the move, which another's move
// waits out ([`REF_LOCK_WAIT_MS`]).
//
// `make tiers-init` (`l7r-gate land --tiers-init`, [`init`]) makes both at `origin/main` after a fetch, and is a no-op where they
// stand. The local refs are the truth: nothing here reads origin's copies of them.
//
// [`advance`] is THE ONE FUNCTION that moves either ref: the taking of main ([`super::take_main`]) calls it, and the hand-in
// onto staging (T133), the correctness tier (T135), the ejection (T136) are to; after each swap it asks the backup push's check ([`super::backup`], T145)
// and, for `staging`, starts the shared build of its tools ([`super::tools_look`], 501 T73).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;

use super::unfinished::git;

// Where builders hand in (plan D17) and main is taken (D18).
pub const STAGING: &str = "refs/heads/staging";
// What the correctness tier ran green (plan D20).
pub const DEVELOP: &str = "refs/heads/develop";
// Main as last fetched.
pub const MAIN: &str = "origin/main";
// The old value that makes `git update-ref` a creation: it fails where the ref exists.
const NONE: &str = "0000000000000000000000000000000000000000";

// How long a swap waits for another git process to let go of the ref's lock (`<ref>.lock`), in milliseconds, before it is refused:
// git's own retry (`core.filesRefLockTimeout`, 0.1 s where unset). A GUESS knob, `docs/process/audits/ref-lock-wait.md`. WHY (494
// T53): 496 T06's hand-in (2026-12-18) failed on a `staging.lock` another git process held for a moment.
// PROCESS: GUESS
pub const REF_LOCK_WAIT_MS: u32 = 10_000;
// The wait [`advance`] runs under: a test that holds the lock for good waits it out, so a short one there - yet past the lane's flow
// test, which lets its lock go about 0.5 s after the hand-in commits (`lane/src/flow/tests/hand_in.rs`): since 497 T92 that test
// builds this crate with `testkit` on, where the one crate's `cfg(test)` left it the whole wait.
// PROCESS: NONE
#[cfg(not(any(test, feature = "testkit")))]
const WAITED_MS: u32 = REF_LOCK_WAIT_MS;
// PROCESS: NONE
#[cfg(any(test, feature = "testkit"))]
const WAITED_MS: u32 = 2_000;

// What a swap came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Swap {
    // The ref now names the new commit.
    Moved,
    // Another writer moved it first: the tip that stands, for the caller to do its step again on.
    Lost(String),
}

// The commit `name` (a ref or a revision) names in `root`'s repository, none where it names nothing.
//
// # Errors
//
// git that could not be run.
pub fn tip(root: &Path, name: &str) -> Result<Option<String>, String> {
    let (rc, out) = git(
        root,
        &["rev-parse", "-q", "--verify", &format!("{name}^{{commit}}")],
    )?;
    Ok((rc == 0).then(|| out.trim().to_owned()))
}

// `name` (one of the two refs) moved from `old` to `new` by the swap, forward only.
//
// # Errors
//
// A move that is not forward (`old` no ancestor of `new`) - refused, nothing written; a swap git refused while the ref still
// stands at `old`; git that could not be run.
pub fn advance(root: &Path, name: &str, new: &str, old: &str) -> Result<Swap, String> {
    advance_within(root, name, new, old, WAITED_MS)
}

// [`advance`], a held lock waited out for at most `wait_ms`.
fn advance_within(
    root: &Path,
    name: &str,
    new: &str,
    old: &str,
    wait_ms: u32,
) -> Result<Swap, String> {
    if git(root, &["merge-base", "--is-ancestor", old, new])?.0 != 0 {
        return Err(format!(
            "{name} moves only forward: {new} does not hold {old} - nothing moved"
        ));
    }
    let wait = format!("core.filesRefLockTimeout={wait_ms}");
    let (rc, out) = git(root, &["-c", &wait, "update-ref", name, new, old])?;
    if rc == 0 {
        super::backup::after_swap(root, name); // stood past its bound: a detached backup push (461 T145)
        super::tools_look::after_swap(root, name); // staging's new tip: its tools built before a tree asks (501 T73)
        return Ok(Swap::Moved);
    }
    match tip(root, name)? {
        Some(stands) if stands != old => Ok(Swap::Lost(stands)),
        _ => Err(format!(
            "git update-ref {name} {new} {old} failed: {}",
            out.trim()
        )),
    }
}

// Both refs made at `origin/main` after a fetch, one line a ref: made, or where it stands (a no-op).
//
// # Errors
//
// The fetch failed, `origin/main` names nothing, or a ref could not be made - as a line saying which; a ref made before the
// failure stands.
pub fn init(root: &Path) -> Result<String, String> {
    let (rc, out) = git(root, &["fetch", "-q", "origin"])?;
    if rc != 0 {
        return Err(format!(
            "git fetch origin failed in {}: {}",
            root.display(),
            out.trim()
        ));
    }
    let main = tip(root, MAIN)?.ok_or_else(|| format!("{MAIN} names no commit after the fetch"))?;
    let mut said = String::new();
    for name in [STAGING, DEVELOP] {
        if tip(root, name)?.is_none() {
            // a creation by the swap: of two inits racing, one makes the ref and the other is refused, and run again finds it standing
            let (rc, out) = git(root, &["update-ref", name, &main, NONE])?;
            if rc != 0 {
                return Err(format!("git update-ref {name} failed: {}", out.trim()));
            }
            let _ = writeln!(said, "tiers-init: {name} made at {MAIN} {}", short(&main));
            continue;
        }
        let at = tip(root, name)?.unwrap_or_default();
        let _ = writeln!(
            said,
            "tiers-init: {name} stands at {} - nothing to do",
            short(&at)
        );
    }
    Ok(said)
}

// A sha's first ten characters, as a line names it.
#[must_use]
pub fn short(sha: &str) -> String {
    sha.chars().take(10).collect()
}

// `l7r-gate land --tiers-init` (`make tiers-init`), from any tree of the clone.
#[must_use]
pub fn init_cli(cwd: &Path) -> Reply {
    match init(cwd) {
        Ok(stdout) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("tiers-init: refused - {why}\n"),
            code: 2,
        },
    }
}

#[cfg(test)]
mod tests;
