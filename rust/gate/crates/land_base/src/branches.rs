// The two branches of the tools, `refs/heads/staging` and `refs/heads/develop`, in the clone's repository, which the clone, every pool
// tree and both tiers' trees share. Neither is ever checked out: a tree stands detached at a commit or on a task's own branch. Each
// moves only forward (its new value has its old value as an ancestor) and only by `git update-ref <ref> <new> <old>`, git's
// compare-and-swap, so two writers never lose one another's move: the one that loses is told the tip that stands and does its step
// again ([`advance`], [`Swap::Lost`]). No lock is held past git's own for the move, which another's move waits out
// ([`REF_LOCK_WAIT_MS`]).
//
// `make tiers-init` (`l7r-gate land --tiers-init`, [`init`]) makes both at `origin/main` after a fetch, and does nothing where they
// stand. The local refs are the truth: nothing here reads origin's copies of them.
//
// [`advance`] is the one function that moves either ref alone ([`advance_both`] moves the two at once, for the move of `specs/`), for the hand-in, the filings, the taking of main, the correctness tier and the
// ejection alike. After each swap it asks the backup push's check ([`super::backup`]).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;

use super::unfinished::git;

// Where builders hand in and main is taken.
pub const STAGING: &str = "refs/heads/staging";
// What the correctness tier ran green, and the filings that change documents alone.
pub const DEVELOP: &str = "refs/heads/develop";
// Main as last fetched.
pub const MAIN: &str = "origin/main";
// The old value that makes `git update-ref` a creation: it fails where the ref exists.
const NONE: &str = "0000000000000000000000000000000000000000";

// How long a swap waits for another git process to let go of the ref's lock (`<ref>.lock`), in milliseconds, before it is refused:
// git's own retry (`core.filesRefLockTimeout`). A GUESS knob, `docs/process/audits/ref-lock-wait.md`. Git's default, 0.1 s, is too
// short: a hand-in fails on a lock another process holds for a moment.
// PROCESS: GUESS
pub const REF_LOCK_WAIT_MS: u32 = 10_000;
// The wait [`advance`] runs under. A test that holds the lock for good waits it out, so tests take a short one; yet it is longer than
// the lane's flow test needs, which lets its lock go about 0.5 s after the hand-in commits
// (`rust/gate/crates/lane/src/flow/tests/hand_in.rs`) and builds this crate with `testkit` on.
// PROCESS: NONE
const WAITED_IN_TESTS_MS: u32 = 2_000;

fn waited_ms() -> u32 {
    if l7r_gate_core::program::real() {
        REF_LOCK_WAIT_MS
    } else {
        WAITED_IN_TESTS_MS
    }
}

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
    advance_within(root, name, new, old, waited_ms())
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
        super::backup::after_swap(root, name); // past its bound: a detached backup push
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

// `staging` and `develop` moved to `new` from the tips `staging` and `develop`, by one transaction of git's: both or neither, so that no
// merge between the two finds the move of `specs/` on one side alone (`make specs-move PUT=1`).
//
// # Errors
//
// A tip that `new` does not hold, or a transaction git refused, another writer's move of either among them: neither ref moved.
pub fn advance_both(root: &Path, new: &str, staging: &str, develop: &str) -> Result<(), String> {
    for (name, old) in [(STAGING, staging), (DEVELOP, develop)] {
        if git(root, &["merge-base", "--is-ancestor", old, new])?.0 != 0 {
            return Err(format!(
                "{name} moves only forward: {new} does not hold {old} - nothing moved"
            ));
        }
    }
    let words = format!("update {STAGING} {new} {staging}\nupdate {DEVELOP} {new} {develop}\n");
    let wait = format!("core.filesRefLockTimeout={}", waited_ms());
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(root);
    cmd.args(["-c", &wait, "update-ref", "--stdin"]);
    let out = l7r_base::spawn::fed(&mut cmd, words);
    let out = out.map_err(|e| format!("git update-ref: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("neither branch moved - {}", why.trim()));
    }
    super::backup::after_swap(root, STAGING);
    super::backup::after_swap(root, DEVELOP);
    Ok(())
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
