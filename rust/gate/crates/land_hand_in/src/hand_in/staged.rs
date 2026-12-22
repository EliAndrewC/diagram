// THE HAND-IN ONTO `staging` (feature 461 T133, plan D17; D4 as amended 2026-11-28), the knob `hand-in-base` at `staged`:
//
// - the base is `staging`'s tip T ([`base`]; no fetch: `staging` is the clone's own ref and nothing here reads `origin/main`),
//   the tree detached there and the scratch commit applied as at every base; a conflict there is with another builder's hand-in
//   since this tree started, the BUILDER'S: left in the tree, its paths named, as at every base;
// - NO first pass is asked (462 T592, the GM's ruling of 2026-11-29: the hand-in's checks belong at the develop-to-main promotion,
//   the landing's own first pass; [`super::pass`] keeps only the commit message's Decisions list and a measurement's record), the work
//   committed on T, and `staging` moved from T to the commit by the swap ([`moved`], `branches::advance`, the one function that
//   moves it);
// - a LOST swap (another hand-in, or main taken, moved `staging` first) is carried ([`carried`]): the commit applied onto the tip
//   that stands by the same no-commit carry, committed there and the swap tried again - its Decisions list not asked again, its
//   generated records written again only where `staging`'s move reaches them (501 T75), and nothing but the swap where it is a filing
//   the work reads nothing of (501 T91, `past_filing.rs`) - at most [`HAND_IN_TRIES`] times; a carry that
//   stops in conflict is the conflict above, the builder's; past the bound the work is left as a stop the next run resumes;
// - a swap git REFUSED, `staging` still at T (its lock held past `branches::REF_LOCK_WAIT_MS`), leaves the same stop ([`refused`],
//   494 T53): before it HEAD stayed on the new commit, and the next run was refused as no longer on its base;
// - A BUILD HALF STAYS OFF `staging` ([`onto`]): its base is its own tree's HEAD, the base it started at, its commit kept at its
//   done ref only and applied onto its closing half's tree (D14), whose hand-in is the one commit that reaches `staging` - so
//   `staging` never holds a task whose plan section is still owed;
// - the `done` line's `base` ([`word`]) says which: `staged`, `start` for a build half, `origin` or `clone` under the others.
//
// Under every setting a stop on a conflict writes ONE `hand-in-conflict` line on the pool's log ([`stopped`], D23), so the conflicts
// met at hand-in can be counted against those returned later (`make tier-counts`, 461 T141).

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;

use super::super::branches::{self, short, Swap, STAGING};
use super::super::carry::apply::Applied;
use super::{io, kept_times, must, outcome, placed, said, scratch_ref, FirstPass, Hand, REFS};

// A lost swap of `staging` is carried onto the tip that stands and tried again at most this many times before the hand-in stops (a
// GUESS knob, `docs/process/audits/hand-in-tries.md`: a swap is lost only to another hand-in or a tier's move during one commit's span,
// seconds; three in a row is a writer in a loop, which a fourth carry would not outlast - the same reading as `TAKE_TRIES`).
pub const HAND_IN_TRIES: usize = 3;

// The kind a build half's brief names (`builder_brief.rs`).
const BUILD_HALF: &str = "build-half";

pub(super) fn build_half(f: &Found) -> bool {
    f.kind().as_deref() == Some(BUILD_HALF)
}

// Whether this hand-in's commit moves `staging`: at `staged`, and not a build half's.
pub fn onto(f: &Found, knob: Base) -> bool {
    knob == Base::Staged && !build_half(f)
}

// The `done` line's `base`: the word of the base the commit stands on.
pub fn word(f: &Found, knob: Base) -> &'static str {
    match knob {
        Base::Clone => "clone",
        Base::Origin => "origin",
        Base::Staged if build_half(f) => "start",
        Base::Staged => "staged",
    }
}

// The base at `staged` (D17 step 2): `staging`'s tip - or, for a build half, its own tree's HEAD as found - a `staging` that does
// not exist the refusal to say, nothing done.
pub fn base(f: &Found, tree: &std::path::Path) -> Result<Result<String, Reply>, String> {
    if build_half(f) {
        return must(tree, &["rev-parse", "HEAD"]).map(Ok);
    }
    Ok(branches::tip(tree, STAGING)?.ok_or_else(|| {
        said(format!("hand-in: refused - nothing done: hand-in-base is staged and {STAGING} does not exist - make tiers-init in the clone makes it, then run this again\n"), 2)
    }))
}

// One `hand-in-conflict` line where an apply stopped in a conflict no rule resolves (every setting; a resume still stopped on the
// same conflict writes none).
pub fn stopped(f: &Found, applied: &Result<Applied, String>) {
    if let Ok(Applied::Conflict(stops)) = applied {
        f.conflicted(stops);
    }
}

// D17 step 4's move: `staging` from the base the commit `sha` stands on to it - the tip that stands where the swap was lost.
pub fn moved(hand: &Hand, sha: &str) -> Result<Option<String>, String> {
    between();
    match branches::advance(&hand.tree, STAGING, sha, &hand.base)? {
        Swap::Moved => Ok(None),
        Swap::Lost(tip) => Ok(Some(tip)),
    }
}

// The commit `hand.sha`, not moved onto `staging`, left as a stop the next run resumes: kept at the scratch refs, the work
// uncommitted on the base it stands on, HEAD there.
fn left(hand: &Hand) -> Result<(), String> {
    for task in hand.f.tasks() {
        let name = scratch_ref(hand.f.feature(), task);
        must(&hand.tree, &["update-ref", &name, &hand.sha])?;
    }
    io(std::fs::write(hand.file("base"), &hand.base))?;
    must(&hand.tree, &["reset", "-q", &hand.base]).map(drop)
}

// A swap git refused with `staging` still at the base (a lock held past the wait, `branches::REF_LOCK_WAIT_MS`), `why` its words:
// the commit `sha` left for the next run ([`left`]; 494 T53).
pub fn refused(hand: &mut Hand, sha: &str, why: &str) -> Result<Reply, String> {
    sha.clone_into(&mut hand.sha);
    left(hand)?;
    Ok(said(format!("hand-in: STOPPED - nothing committed: {STAGING} could not be moved: {why}\nthe work is uncommitted on {}'s base {}, kept at {REFS}{}; run it again: {}\n", hand.tree.display(), short(&hand.base), hand.key, super::rerun(hand)), 1))
}

// A lost swap carried: the commit `sha` (parent the old base) applied onto `tip` uncommitted and on to the commit and the swap
// again, its first pass answered; past [`HAND_IN_TRIES`] carries, the work left uncommitted on the old base, kept at the scratch
// refs - the state a stop leaves - for the next run, which reads the base again (461 T146) and applies it onto the tip as it is then.
pub fn carried(hand: &mut Hand, sha: &str, tip: String, first: FirstPass) -> Result<Reply, String> {
    sha.clone_into(&mut hand.sha);
    if hand.tries == HAND_IN_TRIES {
        left(hand)?;
        return Ok(said(format!("hand-in: STOPPED - nothing committed: the swap of {STAGING} was lost {} times running (it stands at {}) - the work is uncommitted on {}'s base {}, kept at {REFS}{}; run it again: {}\n", HAND_IN_TRIES + 1, short(&tip), hand.tree.display(), short(&hand.base), hand.key, super::rerun(hand)), 1));
    }
    hand.tries += 1;
    hand.base = tip;
    hand.carried = true;
    // 462 T610: the carry onto the tip that stands is its own line, `carry`, as the first apply's is `apply`
    let began = std::time::SystemTime::now();
    // ...and the work's sources keep their times across it, so a build of the work stands (501 T75, `kept_times.rs`)
    let times = kept_times::read_kept(&hand.tree, sha)?;
    let applied = placed(hand);
    kept_times::put_back(&times);
    stopped(hand.f, &applied);
    let unverified = !matches!(applied, Ok(Applied::Verified { .. }));
    super::stepped(hand.f, "carry", began, i32::from(unverified));
    match applied {
        Ok(applied) => outcome(hand, applied, first),
        Err(why) => {
            hand.undo()?;
            Err(format!(
                "{why} - the work is back in the tree uncommitted, on its old base"
            ))
        }
    }
}

// What the kept line adds at `staged`: `staging` moved, and how many lost swaps were carried first.
pub(super) fn said_moved(onto: bool, tries: usize) -> String {
    match (onto, tries) {
        (false, _) => String::new(),
        (true, 0) => format!(", {STAGING} moved to it"),
        (true, n) => format!(
            ", {STAGING} moved to it (carried onto its new tip {n} time(s) after a lost swap)"
        ),
    }
}

// The test seam between a commit and its swap: a second writer moving `staging` first.
#[cfg(test)]
thread_local! {
    pub(super) static BETWEEN: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(super) fn between() {
    // taken out while it runs, so a hand-in it runs itself meets no seam
    let seam = BETWEEN.with(|b| b.borrow_mut().take());
    if let Some(seam) = seam {
        seam();
        BETWEEN.with(|b| *b.borrow_mut() = Some(seam));
    }
}

#[cfg(not(test))]
pub(super) fn between() {}
