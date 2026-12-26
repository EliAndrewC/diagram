// The hand-in onto `staging`, the knob `hand-in-base` at `staged`:
//
// - The base is `staging`'s tip ([`base`]). Nothing is fetched: `staging` is the clone's own ref and nothing here reads
//   `origin/main`. The tree is detached there and the scratch commit applied as at every base. A conflict there is with another
//   builder's hand-in since this tree started, and is the builder's: left in the tree, its paths named.
// - The landing's first pass is not asked: it belongs to the promotion of develop to main. [`super::pass`] keeps what the work
//   itself must answer. The work is committed on the tip and `staging` moved to the commit by the swap ([`moved`],
//   `branches::advance`, the one function that moves it).
// - A lost swap, where another hand-in or a taking of main moved `staging` first, is carried ([`carried`]): the commit is applied
//   onto the tip that stands by the same no-commit carry, committed there and the swap tried again, at most [`HAND_IN_TRIES`]
//   times. Its Decisions list is not asked again, and its generated records are written again only where `staging`'s move reaches
//   them. Where the move is a filing the work reads nothing of, nothing but the commit and the swap is done again
//   (`past_filing.rs`). A carry that stops in conflict is the conflict above, the builder's; past the bound the work is left as a
//   stop the next run resumes.
// - A swap git refused, `staging` still where it was (its lock held past `branches::REF_LOCK_WAIT_MS`), leaves the same stop
//   ([`refused`]). HEAD left on the new commit would have the next run refused as no longer on its base.
// - A build half goes onto `staging` as any other hand-in does, so its code lands at once. Its task stays open for its closing half:
//   nothing is ticked (`own_tick.rs`) and its message says so ([`left_open`]). Kept off `staging` until its closing half handed in,
//   a green fix would reach nobody for as long as that half waited for a builder.
// - The `done` line's `base` ([`word`]) says which: `staged`, `origin` or `clone`. (`start` is an older line's, of a build half kept
//   off `staging`.)
//
// Under every setting a stop on a conflict writes one `hand-in-conflict` line on the pool's log ([`stopped`]), so that the
// conflicts met at the hand-in can be counted against those returned later (`make tier-counts`).

use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_queue::builder_queue::policy::completes;
use l7r_text::builder_pool::Base;

use super::super::branches::{self, short, Swap, STAGING};
use super::super::carry::apply::Applied;
use super::{io, kept_times, must, outcome, placed, said, scratch_ref, FirstPass, Hand, REFS};

// A lost swap of `staging` is carried onto the tip that stands and tried again at most this many times before the hand-in stops. It
// is a guess (`docs/process/audits/hand-in-tries.md`): a swap is lost only where another writer moved `staging` since this hand-in
// read its base. No hand-in waits for another and a carry builds nothing, so one more is cheaper than a stop its builder must answer.
// PROCESS: GUESS
pub const HAND_IN_TRIES: usize = 10;

// The kind a build half's brief names (`builder_brief.rs`).
const BUILD_HALF: &str = "build-half";

pub(super) fn build_half(f: &Found) -> bool {
    f.kind().as_deref() == Some(BUILD_HALF)
}

// `message` leaving each task of the build half `f` open for its closing half, on a bare `Leaves open:` line put before its body; as
// it stands for any other kind, and where it leaves the task open already. Every reader of what a commit completes
// (`policy::completes::ticked`) then sees its tasks open from git alone, on `develop` and main too, and none is owed a tick.
pub(super) fn left_open(f: &Found, message: String) -> String {
    if !build_half(f) || completes::ticked(f.feature(), f.tasks(), &message).is_empty() {
        return message;
    }
    let (subject, body) = message.split_once('\n').unwrap_or((&message, ""));
    let tasks = f.tasks().join(", ");
    format!("{subject}\n\n{} {tasks}\n{body}", completes::LEAVES)
}

// Whether this hand-in's commit moves `staging`: at `staged`.
pub fn onto(knob: Base) -> bool {
    knob == Base::Staged
}

// The `done` line's `base`: the word of the base the commit stands on.
pub fn word(knob: Base) -> &'static str {
    match knob {
        Base::Clone => "clone",
        Base::Origin => "origin",
        Base::Staged => "staged",
    }
}

// The base at `staged`: `staging`'s tip. A `staging` that does not exist is the refusal to say, nothing done.
pub fn base(tree: &std::path::Path) -> Result<Result<String, Reply>, String> {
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

// `staging` moved to the commit `sha` from the base it stands on; the tip that stands, where the swap was lost.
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
// the commit `sha` left for the next run ([`left`]).
pub fn refused(hand: &mut Hand, sha: &str, why: &str) -> Result<Reply, String> {
    sha.clone_into(&mut hand.sha);
    left(hand)?;
    Ok(said(format!("hand-in: STOPPED - nothing committed: {STAGING} could not be moved: {why}\nthe work is uncommitted on {}'s base {}, kept at {REFS}{}; run it again: {}\n", hand.tree.display(), short(&hand.base), hand.key, super::rerun(hand)), 1))
}

// A lost swap carried: the commit `sha` (parent the old base) applied onto `tip` uncommitted, and on to the commit and the swap
// again, its first pass answered. Past [`HAND_IN_TRIES`] carries the work is left uncommitted on the old base, kept at the scratch
// refs, which is the state a stop leaves; the next run reads the base again and applies the work onto the tip as it is then.
pub fn carried(hand: &mut Hand, sha: &str, tip: String, first: FirstPass) -> Result<Reply, String> {
    sha.clone_into(&mut hand.sha);
    if hand.tries == HAND_IN_TRIES {
        left(hand)?;
        return Ok(said(format!("hand-in: STOPPED - nothing committed: the swap of {STAGING} was lost {} times running (it stands at {}) - the work is uncommitted on {}'s base {}, kept at {REFS}{}; run it again: {}\n", HAND_IN_TRIES + 1, short(&tip), hand.tree.display(), short(&hand.base), hand.key, super::rerun(hand)), 1));
    }
    hand.tries += 1;
    hand.base = tip;
    hand.carried = true;
    // the carry onto the tip that stands is its own line, `carry`, as the first apply's is `apply`
    let began = std::time::SystemTime::now();
    // the work's sources keep their times across it, so a build of the work stands (`kept_times.rs`)
    let times = kept_times::read_kept(&hand.tree, sha)?;
    let applied = placed(hand);
    kept_times::put_back(&hand.tree, &times);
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
