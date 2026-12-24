// A hand-in waits for its dependency's repair. A hand-in's `done` line names the commits its tree's base held that `origin/main`
// lacked (`built_on`, written by `make builder-done`; recorded then because the base ref goes when the tree is released). Those
// commits are read, and not the tasks its task line names, because a hand-in can rest on a change its line never named. The hand-in
// waits where one of those commits, X, has been ejected from `staging` by a revert this snapshot holds, the base did not hold that
// revert too, and no later hand-in of X's tasks (its repair, or work that supersedes it) is on `staging` up to the snapshot's tip.
// Run without X, the dependent would be red for X's absence and be ejected for it.
//
// The tier's snapshot is then cut short of the dependent - and short of X and of X's revert where the chain holds them, since a
// prefix through X holds X's red and one through the revert lacks what the dependent was built on - so `develop` moves only to the
// commit before. The wait lifts once the repair reaches `staging`, or `make repair-moot` answers X's repair, or X itself by `C=`.
// One `waits` line is written for a dependent and dependency, and again only where another wait was the last said, so the newest is
// the one that holds (`lane_log/promotion.rs`'s `standing`, which `make lane`, the status line and a builder's critical slot read).
//
// The dependent is held, never ejected with its dependency: its work stays on `staging` and needs no builder. The cost is that
// `develop` waits on the repair for every hand-in after the cut too.
//
// - A prefix between a dependent and the repair: once the repair is on `staging` the wait lifts, but a snapshot red for another
//   change is bisected (`red.rs`), and a prefix ending at or after the dependent and before the repair would charge the dependent
//   with the dependency's absence. [`repaired`] names each such dependent and its repair; the bisection runs those prefixes with
//   the repair applied uncommitted, as a span's revert is, and moves `develop` to none of them.
// - A hand-in of documents alone waits for nothing ([`documents`]): no check compiles, runs or declares it reads a file of its own
//   change, so no check can be red for the missing dependency and charge it. A hand-in whose files git cannot list waits like any
//   other.
// - A red change whose revert cannot be made waits for its own repair (`unreverted.rs`): no revert takes it out, so the snapshot is
//   cut short of it until the repair is on `staging`. Its `waits` line names the change as both `change` and `on`, and no revert.
//
// Each commit's ejection is asked once a reading, through one index of the lane's log ([`Logs`]). A scan of the whole log for every
// `built_on` commit of every hand-in takes seconds, and the tier polls every few seconds.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_land_base::branches::{DEVELOP, STAGING};
use l7r_lane::lane_log::promotion::WAITS;
use l7r_lane::lane_log::tail::Rows;
use l7r_lane::lane_log::{mooted, names, HandIn, Mentions};
use serde_json::{json, Value};

use super::{chain, unreverted};
use crate::log;
use crate::tier::line;

// A dependent that waits: its commit, the dependency, that dependency's revert and repair, and the chain index the cut stands at.
#[derive(Debug)]
pub(super) struct Wait {
    pub change: String,
    on: String,
    revert: String,
    pub repair: String,
    cut: usize,
}

// A change the chain holds before the repair it needs: a prefix ending between them runs with the repair applied (`red.rs`).
#[derive(Debug, Clone)]
pub(super) struct Repair {
    // The change's chain index and the repair's, and the repair's commit.
    pub from: usize,
    pub to: usize,
    pub commit: String,
    // The change is the one the repair mends, red without it and never reverted, not a dependent of an ejected one.
    pub own: bool,
}

fn holds(tree: &Path, sha: &str, tip: &str) -> bool {
    crate::git::git(tree, &["merge-base", "--is-ancestor", sha, tip]).is_some()
}

// The revert on `staging` of `x` (as the reverted change or one reverted with it): the last `revert` line naming it, its `to`.
pub(super) fn revert_of(lane: &[Value], x: &str) -> Option<String> {
    let named = |l: &Value| {
        l["reverted"].as_str().is_some_and(|c| names(x, c))
            || l["with"]
                .as_array()
                .is_some_and(|w| w.iter().filter_map(Value::as_str).any(|c| names(x, c)))
    };
    lane.iter()
        .rev()
        .find(|l| l["event"] == "revert" && l["branch"] == STAGING && named(l))
        .and_then(|l| l["to"].as_str().map(str::to_owned))
}

// The repair the last `eject` line naming `x` filed it under (empty where none names one).
pub(super) fn repair_of(lane: &[Value], x: &str) -> String {
    lane.iter()
        .rev()
        .find(|l| l["event"] == "eject" && l["change"].as_str().is_some_and(|c| names(x, c)))
        .and_then(|l| l["repair"].as_str())
        .unwrap_or_default()
        .to_owned()
}

// Whether `x`'s ejection is answered up to `at`: a later hand-in of its tasks, or one answering its repair ([`later`]), that `at`
// holds and its revert does not; its repair answered moot; or `x` itself answered moot by change (`make repair-moot C=`): a change
// held for the round arbiter has an ejection that names no repair, so there is none to moot, and without this only a later hand-in
// of its tasks would answer it. A later hand-in ejected itself answers only where `develop` holds it still ([`Logs::stands`]); else
// the dependent goes on waiting until one stands.
fn answered(tree: &Path, t: &Logs, x: &str, revert: &str, repair: &str, at: &str) -> bool {
    if mooted(t.pool, repair).is_some() || crate::moot::change_mooted(t.pool, x) {
        return true;
    }
    later(t, x, repair).any(|c| holds(tree, c, at) && !holds(tree, c, revert) && t.stands(tree, c))
}

// The later hand-ins that may repair `x`, ejected ones with them: each sharing a task of `x`'s own hand-in, and each `done` line answering
// `repair`, the eject's. The second is needed because a tier repair is handed in under its repair's id (`main r<n>`) and no task of
// its own: it shares none with the change it repairs, and a change that was itself such a repair is no hand-in at all.
fn later<'a>(t: &'a Logs, x: &'a str, repair: &'a str) -> impl Iterator<Item = &'a str> {
    let hx = t.all.iter().find(|h| names(&h.commit, x));
    let shared = t
        .all
        .iter()
        .filter(move |o| hx.is_some_and(|hx| o.shares(hx)))
        .map(|o| o.commit.as_str());
    let answering = t
        .pool
        .iter()
        .filter(move |l| !repair.is_empty() && l["event"] == "done" && l["repair_of"] == repair)
        .filter_map(|l| l["commit"].as_str());
    shared.chain(answering).filter(move |c| !names(c, x))
}

// What one reading of a chain reads: every hand-in, the pool's log, the lane's and its index.
struct Logs<'a> {
    all: Vec<HandIn>,
    pool: &'a Rows,
    lane: &'a [Value],
    index: Mentions,
}

impl<'a> Logs<'a> {
    fn new(pool: &'a Rows, lane: &'a [Value]) -> Self {
        Self {
            all: log::hand_ins(pool),
            pool,
            lane,
            index: Mentions::new(lane),
        }
    }

    // Whether the hand-in `c` is still in: never ejected, or ejected with no revert on `staging` and held by `develop`. An eject never
    // reverts what `develop` holds (`eject_revert/develop.rs`), so such a change's work is there for a dependent, its own red mended
    // on top. One that `develop` lacks does not count: a prefix short of it lacks the work.
    fn stands(&self, tree: &Path, c: &str) -> bool {
        !self.index.ejected(c, self.lane)
            || (revert_of(self.lane, c).is_none() && holds(tree, c, DEVELOP))
    }

    // What each change of `chain` was built on, and those of them all ejected since, each asked once.
    fn built(&self, chain: &[String]) -> (Vec<Vec<&'a str>>, BTreeSet<&'a str>) {
        let built: Vec<Vec<&str>> = chain.iter().map(|c| built_on(self.pool, c)).collect();
        let all: BTreeSet<&str> = built.iter().flatten().copied().collect();
        let ejected = all
            .into_iter()
            .filter(|x| self.index.ejected(x, self.lane))
            .collect();
        (built, ejected)
    }
}

// Whether `path` is a document by where it lies: the specs, the docs but the settings the tools read, the research record, and a
// directory's `CLAUDE.md`, never compiled in (`l7r_gate_core::build::runs_in`).
fn document(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let under = |dirs: &[&str]| dirs.iter().any(|d| path.starts_with(d));
    name == "CLAUDE.md" || (under(&["specs/", "docs/", "research/"]) && !under(&["docs/settings/"]))
}

// Whether the hand-in `change` holds documents alone: each path its own commit changes is one ([`document`]) and no crate of `tree`
// declares its tests read it. False where git cannot say.
fn documents(tree: &Path, change: &str) -> bool {
    let parent = format!("{change}^");
    let args = ["diff", "--name-only", "--no-renames", &parent, change];
    crate::git::git(tree, &args).is_some_and(|said| {
        let paths: Vec<&str> = said.lines().collect();
        paths.iter().all(|p| document(p)) && !l7r_gate_rustc_base::declared(tree, &paths)
    })
}

// The repair of each dependent of the chain whose dependency was ejected: the dependent's chain index, the repair's and its commit
// - the first later hand-in of the dependency's tasks or answering its repair ([`later`]) the chain holds after the dependent, that
// its revert does not hold and that is not ejected. A dependency with no such repair on the chain (one on `develop` already, or
// none) names nothing: the prefix holds its repair, or the wait holds the chain. An unreverted red change's own repair is named the
// same way, the change as its dependent.
pub(super) fn repaired(
    common: &Path,
    tree: &Path,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Vec<Repair> {
    let logs = Logs::new(pool, lane);
    let (built, ejected) = logs.built(chain);
    let at_of = |sha: &str| chain.iter().position(|c| names(c, sha));
    let mut out: Vec<Repair> = unreverted::standing(common, chain, pool, lane)
        .into_iter()
        .filter_map(|u| {
            let (to, commit) = u.fixed?;
            let (from, own) = (u.at, true);
            Some(Repair {
                from,
                to,
                commit,
                own,
            })
        })
        .collect();
    for (i, built_on) in built.iter().enumerate() {
        for x in built_on.iter().filter(|x| ejected.contains(*x)) {
            let Some(revert) = revert_of(lane, x) else {
                continue;
            };
            let repair = repair_of(lane, x);
            let found = later(&logs, x, &repair)
                .filter(|c| !logs.index.ejected(c, lane) && !holds(tree, c, &revert))
                .filter_map(|c| at_of(c).filter(|j| *j > i))
                .min();
            if let Some(j) = found {
                if !out.iter().any(|r| (r.from, r.to) == (i, j)) {
                    out.push(Repair {
                        from: i,
                        to: j,
                        commit: chain[j].clone(),
                        own: false,
                    });
                }
            }
        }
    }
    out
}

// The commits the `done` line of the hand-in `change` names its base held (`built_on`).
#[must_use]
pub fn built_on<'a>(pool: &'a Rows, change: &str) -> Vec<&'a str> {
    let hand_in = |l: &Value| {
        l["event"] == "done"
            && l["handed_in"] == true
            && l["commit"].as_str().is_some_and(|c| names(change, c))
    };
    let row = pool.iter().position(hand_in);
    row.map(|i| pool.built_on(i)).unwrap_or_default()
}

// The waits of the chain `develop`..`at`: each unreverted red change whose repair it lacks (`unreverted.rs`), waiting on itself,
// then each dependent of an ejected change, in the chain's order.
pub(super) fn all(
    common: &Path,
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Vec<Wait> {
    let logs = Logs::new(pool, lane);
    let (built, ejected) = logs.built(chain);
    let at_of = |sha: &str| chain.iter().position(|c| names(c, sha));
    let mut found: Vec<Wait> = unreverted::standing(common, chain, pool, lane)
        .into_iter()
        .filter(|u| u.fixed.is_none())
        .map(|u| Wait {
            on: u.change.clone(),
            change: u.change,
            revert: String::new(),
            repair: u.repair,
            cut: u.at,
        })
        .collect();
    for (i, (change, built_on)) in chain.iter().zip(&built).enumerate() {
        for x in built_on.iter().filter(|x| ejected.contains(*x)) {
            let Some(revert) = revert_of(lane, x) else {
                continue;
            };
            if built_on.iter().any(|b| names(b, &revert)) || !holds(tree, &revert, at) {
                continue;
            }
            let repair = repair_of(lane, x);
            if answered(tree, &logs, x, &revert, &repair, at) {
                continue;
            }
            // documents alone, which no check can find red for what is missing
            if documents(tree, change) {
                break;
            }
            let cut = [Some(i), at_of(x), at_of(&revert)]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(i);
            found.push(Wait {
                change: change.clone(),
                on: (*x).to_owned(),
                revert,
                repair,
                cut,
            });
        }
    }
    found
}

// The first wait of the chain `develop`..`at`: the one whose cut stands earliest.
pub(super) fn first(
    common: &Path,
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Option<Wait> {
    let waits = all(common, tree, at, chain, pool, lane);
    waits.into_iter().min_by_key(|w| w.cut)
}

// The commit the snapshot `develop` `d`..`at` is cut to where a hand-in in it waits (`d` itself where nothing before the cut is
// left to run), its `waits` line written where it is not the last said; none where nothing waits.
//
// # Errors
//
// The `waits` line that could not be written.
pub(super) fn cut(
    common: &Path,
    tree: &Path,
    own: &[Value],
    d: &str,
    at: &str,
) -> Result<Option<String>, String> {
    let chain = chain(tree, d, at);
    let pool = crate::log::pool(common);
    let lane = log::read(common);
    let Some(w) = first(common, tree, at, &chain, &pool, &lane) else {
        return Ok(None);
    };
    let to = w
        .cut
        .checked_sub(1)
        .map_or_else(|| d.to_owned(), |k| chain[k].clone());
    let said = own
        .iter()
        .rev()
        .find(|l| l["event"] == WAITS)
        .is_some_and(|l| l["change"] == w.change.as_str() && l["on"] == w.on.as_str());
    if !said {
        line(
            common,
            WAITS,
            &json!({"change": w.change, "on": w.on, "revert": w.revert, "repair": w.repair, "cut": to}),
        )?;
    }
    Ok(Some(to))
}
