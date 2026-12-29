// A `develop` ahead of main by commits none of which is a hand-in. The snapshot's changes are hand-ins ([`super::in_chain`]), so
// a `develop` that holds only `make file-staged` commits, takings of main and session entries forms no snapshot batch, and without
// this step the runner would go idle with main left behind. Where the snapshot holds no change for main:
//
// 1. `origin/main` is fetched (a failure stops nothing) and `develop`'s tip D is read against it. Nothing is done where D holds
//    nothing that main lacks. Nothing is done either where D does not hold main, main having moved since `staging` took it: the
//    correctness tier takes main into `staging` and moves `develop` onto the merge, and the next step reads that tip.
// 2. A span with an integrate repair's commit ([`super::review_only`]), which owes the tier review, or with an engine path
//    (`karo_gate_tree::delta::is_engine`, the push's own rule), which owes a gate, is landed as a batch of its own
//    ([`super::alone`]). A tip whose batch ended red stands held. The step then answers true, which keeps the runner from going
//    idle, and an `owed` line [`HELD`] for D is written again each time [`HOLD_WAIT_S`] has passed since the last, so that the hold
//    is neither silent nor said at each poll.
// 3. D is not fast-forwarded where no `moved` line of the correctness tier names it as a tip the tier ran green ([`ran`]). A filing
//    that only adds a task or a feature goes onto `develop` at once with no tier run (`karo_gate_land_filing::fast_track`), so no check has
//    read it. Nothing is written: that filing's merge put `staging` ahead of `develop`, so the tier's next snapshot holds D. The
//    step answers true until the tier has moved `develop` to a tip of its own.
// 4. Else a filings batch: a `batch` line (`mode` `snapshot`, `changes` empty, [`super::FILINGS`] the number of commits), main
//    fast-forwarded to D (`crate::snapshot::direct`, never forced), the mirror refreshed, a `push` line, the `landed` line (no
//    hand-in, so nothing landed and no tick) and one `owed` line. It needs no gate and no review: nothing in it is engine code or a
//    change, and the correctness tier ran its checks green on D. A push that is refused or fails ends the batch the same way with
//    [`HELD`]'s `owed` line, so that the same tip is pushed again only once [`HOLD_WAIT_S`] has passed, not at each poll.

use std::path::Path;

use karo_gate_land_base::branches::short;
use serde_json::{json, Value};

use super::{git, holds, rev_list, review_only, Lane, FILINGS, HOLD_WAIT_S, MODE};
use crate::batch;

// The `why` of the `owed` line that says a tip of `develop`, ahead of main with no change for it, is held.
pub const HELD: &str = "filings-held";

// Whether an `owed` line [`HELD`] was written for tip `d` less than [`HOLD_WAIT_S`] before `now`. A line with no `at`, as old logs
// have, counts as long past.
fn said(lane: &[Value], d: &str, now: f64) -> bool {
    lane.iter().any(|x| {
        x["event"] == "owed"
            && x["why"] == HELD
            && x["snapshot"] == d
            && now - x["at"].as_f64().unwrap_or(0.0) < HOLD_WAIT_S
    })
}

// Whether a `moved` line of the correctness tier moved `develop` to `d` after a green run of `d` itself. What it ran is `ran` where
// it ran a bisection's prefix, else `snapshot`. Where the line's `to` names another commit, that one is the snapshot merged with a
// filing made during the run (`fast_track::promote`), which no check has run.
fn ran(lane: &[Value], d: &str) -> bool {
    lane.iter().any(|x| {
        let ran = if x["prefix"].is_null() {
            &x["snapshot"]
        } else {
            &x["ran"]
        };
        x["tier"] == crate::tier::TIER
            && x["event"] == "moved"
            && ran == d
            && x.get("to").is_none_or(|to| to == d)
    })
}

// The engine paths `d` changes against `origin/main`, one it moves out of the engine among them.
fn engine(dir: &Path, d: &str) -> Vec<String> {
    git(
        dir,
        &["diff", "--no-renames", "--name-only", "origin/main", d],
    )
    .1
    .lines()
    .filter(|p| karo_gate_tree::delta::is_engine(p))
    .map(str::to_owned)
    .collect()
}

// The `owed` line [`HELD`] of tip `d`, `batch` the batch that ended on it where one did.
pub(super) fn hold(l: &Lane, d: &str, batch: Option<&str>, why: &str) -> Result<(), String> {
    let line = format!(
        "lane: develop {} is ahead of main with no hand-in, and is not fast-forwarded onto it: {why}; the runner stays up and says this again each {} minutes while develop stands here",
        short(d),
        (HOLD_WAIT_S / 60.0).round()
    );
    let mut fields = json!({"why": HELD, "snapshot": d, "line": line, "at": (l.now)()});
    if let Some(id) = batch {
        fields["batch"] = json!(id);
    }
    l.append("owed", &fields)
}

// What [`step`] reads: how many commits `develop` is ahead of main by, whether it holds main, whether its tip was said held within
// the bound, whether it holds engine code or a repair of its own ([`super::alone`]), and whether a run of the tier moved it there.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each a fact read on its own, the road the one decision over them (491 T05)"
)]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Desc {
    ahead: usize,
    holds: bool,
    said: bool,
    own: bool,
    ran: bool,
}

// What the step does with such a tip.
#[derive(Debug, PartialEq, Eq)]
enum Road {
    // nothing is ahead, or `staging` has main to take first (step 1)
    Nothing,
    // held, and the runner kept from going idle (steps 2 and 3)
    Held,
    // engine code or an integrate repair with no hand-in: a batch of its own, reviewed and gated
    Alone,
    // the filings batch
    Push,
}

// The road for `d`. A tip that no tier run moved `develop` to waits for the tier.
fn road(d: &Desc) -> Road {
    match d {
        d if d.ahead == 0 || !d.holds => Road::Nothing,
        d if d.said => Road::Held,
        d if d.own => Road::Alone,
        d if !d.ran => Road::Held,
        _ => Road::Push,
    }
}

// The step where `develop`'s snapshot `d` holds no change for main: true where a batch ran, or where `d` stands held ahead of main,
// which keeps the runner from going idle.
//
// # Errors
//
// A line that could not be written, or the run's own (`outrun`).
pub(in crate::run) fn step(
    l: &Lane,
    d: &str,
    lane: &[Value],
    current: bool,
) -> Result<bool, String> {
    let coordinator = l.coordinator_tree();
    let _ = git(&coordinator, &["fetch", "-q", "origin", "main"]);
    let ahead = rev_list(&coordinator, &[&format!("origin/main..{d}")]).len();
    let holds = ahead > 0 && holds(&coordinator, d, "origin/main");
    let said = said(lane, d, (l.now)());
    // read only where they decide, so that an idle poll stops at the two above
    let read = holds && !said;
    let review = if read {
        review_only(l.common, &coordinator, d)
    } else {
        Vec::new()
    };
    let code = if read {
        engine(&coordinator, d)
    } else {
        Vec::new()
    };
    let desc = Desc {
        ahead,
        holds,
        said,
        own: !review.is_empty() || !code.is_empty(),
        ran: ran(lane, d),
    };
    act(l, d, lane, current, (&desc, &review, &code))
}

// The road `desc` gives, taken; `review` and `code` are what [`super::alone`] is formed from.
fn act(
    l: &Lane,
    d: &str,
    lane: &[Value],
    current: bool,
    (desc, review, code): (&Desc, &[String], &[String]),
) -> Result<bool, String> {
    match road(desc) {
        Road::Nothing => Ok(false),
        Road::Held => Ok(true),
        Road::Alone => super::alone::step(l, d, lane, (review, code), current),
        Road::Push => batch(l, d, lane, desc.ahead, current),
    }
}

// The filings batch over `d`, `n` commits ahead: its `batch` line, the push, the mirror refreshed where the push went, its end.
fn batch(l: &Lane, d: &str, lane: &[Value], n: usize, current: bool) -> Result<bool, String> {
    let id = batch::next_id(lane);
    let moved = super::outrun(l, &id, current)?;
    form(l, d, (&id, n), moved)
}

// [`batch`]'s forming and push of batch `id`, none where the runner's tree's tool has `moved` under it.
fn form(l: &Lane, d: &str, (id, n): (&str, usize), moved: bool) -> Result<bool, String> {
    if moved {
        return Ok(false);
    }
    l.append(
        "batch",
        &json!({"batch": id, "mode": MODE, "snapshot": d, "changes": [], FILINGS: n}),
    )?;
    let coordinator = l.coordinator_tree();
    let pushed = crate::snapshot::direct::push(&coordinator, d);
    l.append(
        "push",
        &json!({"batch": id, "set": [], "code": i32::from(pushed.is_err()), "failed": pushed.is_err()}),
    )?;
    // PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
    let mirror = pushed.map(|()| crate::snapshot::direct::mirror(&coordinator));
    ended(l, d, id, n, mirror).map(|()| true)
}

// Batch `id`'s end: its `landed` line and its one `owed` line. `pushed` is the push's failure, or else how the mirror's refresh
// went.
fn ended(
    l: &Lane,
    d: &str,
    id: &str,
    n: usize,
    pushed: Result<Result<(), String>, String>,
) -> Result<(), String> {
    let mut landed =
        json!({"batch": id, "landed": [], "ejected": [], "runs": 0, "minutes": 0.0, FILINGS: n});
    let mirror = match pushed {
        Ok(mirror) => mirror,
        Err(e) => {
            landed["why"] = json!(e);
            l.append("landed", &landed)?;
            let why = format!("the push of its {n} filing commit(s) was refused or failed: {e}");
            return hold(l, d, Some(id), &why);
        }
    };
    landed["mirror"] = json!(mirror.is_ok());
    if let Err(e) = mirror {
        landed["mirror_why"] = json!(e);
    }
    l.append("landed", &landed)?;
    let owed = format!(
        "lane: batch {id} fast-forwarded main to develop {} - {n} filing commit(s), no hand-in (no gate, no tick)",
        short(d)
    );
    // marked as information: it asks nothing of the session, so it need not wake it
    let info = karo_lane::lane_wake::INFO;
    l.append("owed", &json!({"batch": id, "line": owed, info: true}))
}

#[cfg(test)]
mod tests;
