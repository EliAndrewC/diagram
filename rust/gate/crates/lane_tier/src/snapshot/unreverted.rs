// A red change left on `staging` with its repair fixed on top: the correctness tier ejected it and its revert could not be made (an
// `integrate` entry of a tier snapshot, `why` `on-top` or `revert`), so every chain through it is red until the repair is in.
// [`standing`] names each such change of a chain, its entry, and the repair the chain holds after it, where it does. Read by:
//
// - `waits.rs`: with no repair on the chain the snapshot is cut short of the change, as of a hand-in whose dependency is out;
// - `carry.rs`: a cut another wait makes between the change and its repair is carried through the repair;
// - `red.rs`: a bisection's prefix between them runs with the repair applied, and a failing case the entry names is charged to no
//   other change (`red/on_top.rs`).
//
// A change held for the round arbiter with nothing reverted (an `eject` line marked `on_top` that names the `arbiter`'s trigger) stands
// the same way, with no entry of its own ([`held`]). Its repair is the one the ruling files, and until then the trigger is named for it.
//
// Without this a snapshot cut between the two is red in the case already filed, and an innocent change behind it is ejected for it.
//
// The repair is the hand-in whose `done` line names the entry (`repair_of`); one ejected in its turn is answered by its own repair.
// A hand-in that only shares the task is none, since a task may hand in two halves. An entry or a change answered moot stands no
// longer, nor does one whose ejected repair, itself or by its own repair, was answered moot, however far along: the work is back and no
// further repair comes, so the snapshot would be cut short of the change for ever (`waits.rs` reads a moot so too).

use std::path::Path;

use karo_lane::lane_log::{ejected, mooted, names};
use karo_lane::repair_type::ON_TOP;
use karo_queue::builder_queue::repairs::{staged::WHY_ON_TOP, INTEGRATE};
use serde_json::{json, Value};

use super::waits::repair_of;

// The `why` of an entry whose revert stopped (`eject_revert.rs`'s `cannot`).
const WHY_REVERT: &str = "revert";

// One such change of a chain.
#[derive(Debug, Clone)]
pub(super) struct Unreverted {
    // Its chain index and commit.
    pub at: usize,
    pub change: String,
    // Its repair entry, whole, and that entry's id; for a held change what its `eject` line gives of one ([`held`]).
    pub entry: Value,
    pub repair: String,
    // The repair the chain holds: its index and commit.
    pub fixed: Option<(usize, String)>,
    // Whether it was answered moot, so that it stands no longer.
    pub moot: bool,
}

// What answers a red change: a repair that stands, by its index and commit, or a moot. A repair is the lesser, so that it is taken
// before a moot beside it: the bisection and the carry need its commit.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Answer {
    Fixed(usize, String),
    Moot,
}

// The unreverted red changes of `chain` that stand, from the repair entries under `common` and both logs.
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too
pub(super) fn standing(
    common: &Path,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Vec<Unreverted> {
    let mut all = entries(common, chain, pool, lane);
    all.retain(|u| !u.moot);
    all
}

// Those changes, the ones answered moot with them.
pub(super) fn entries(
    common: &Path,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Vec<Unreverted> {
    crate::repairs::read(common)
        .into_iter()
        .filter(|e| {
            let is = |k: &str, v: &str| e[k] == v;
            is("kind", INTEGRATE) && (is("why", WHY_ON_TOP) || is("why", WHY_REVERT)) && of_tier(e)
        })
        .chain(held(lane))
        .filter_map(|entry| {
            let repair = entry["repair"].as_str()?.to_owned();
            let named = entry["ejected"][0].as_str()?;
            let at = chain.iter().position(|c| names(c, named))?;
            let change = chain[at].clone();
            let (fixed, moot) = match answer(chain, pool, lane, &repair, at) {
                Some(Answer::Fixed(j, commit)) => (Some((j, commit)), false),
                other => (None, other.is_some()),
            };
            Some(Unreverted {
                at,
                change,
                entry,
                repair,
                fixed,
                moot,
            })
        })
        .collect()
}

// Whether an entry or an `eject` line is of a tier snapshot.
fn of_tier(e: &Value) -> bool {
    e["batch"].as_str().is_some_and(|b| b.starts_with("check-"))
}

// The changes of `lane` held for the round arbiter with nothing reverted, each as an entry: its change, batch and red units, and as its
// `repair` the one its ruling filed (the `why` `arbiter` line of its batch), or the arbiter's trigger until then.
fn held(lane: &[Value]) -> impl Iterator<Item = Value> + '_ {
    lane.iter()
        .filter(|l| {
            l["event"] == "eject" && l[ON_TOP] == true && l["arbiter"].is_string() && of_tier(l)
        })
        .map(|l| {
            let ruled = lane.iter().rfind(|r| {
                r["event"] == "eject"
                    && r["why"] == "arbiter"
                    && r["of_batch"] == l["batch"]
                    && r["change"] == l["change"]
            });
            let repair = ruled.map_or(&l["arbiter"], |r| &r["repair"]);
            json!({"repair": repair, "ejected": [l["change"]], "batch": l["batch"], "units": l["units"]})
        })
}

// What answers the red change at index `at` of `chain`, whose repair is `repair` (empty where its ejection filed none): a moot of
// either, else a hand-in after it that answers `repair` and stands. One ejected since is asked the same of its own repair, always
// further along the chain.
fn answer(
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
    repair: &str,
    at: usize,
) -> Option<Answer> {
    if mooted(pool, repair).is_some() || crate::moot::change_mooted(pool, &chain[at]) {
        return Some(Answer::Moot);
    }
    pool.iter()
        .filter(|l| !repair.is_empty() && l["event"] == "done" && l["repair_of"] == repair)
        .filter_map(|l| l["commit"].as_str())
        .filter_map(|c| chain.iter().position(|x| names(x, c)))
        .filter(|j| *j > at)
        .filter_map(|j| {
            let commit = &chain[j];
            if !ejected(commit, lane) {
                return Some(Answer::Fixed(j, commit.clone()));
            }
            answer(chain, pool, lane, &repair_of(lane, commit), j)
        })
        .min()
}
