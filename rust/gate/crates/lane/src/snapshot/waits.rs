// A HAND-IN WAITS FOR ITS DEPENDENCY'S REPAIR (feature 470 T36): a hand-in's `done` line names the commits its tree's base held
// that `origin/main` lacked (`built_on`, written by `make builder-done`); where one of them, X, has been ejected from `staging`
// by a revert this snapshot holds, the base did not hold that revert too, and no later hand-in of X's tasks (its repair, or work
// that supersedes it) is on `staging` up to the snapshot's tip, the dependent WAITS: the tier's snapshot is cut short of it - and
// short of X and of X's revert where the chain holds them, since a prefix through X holds X's red and one through the revert
// lacks what the dependent was built on - so `develop` moves only to the commit before. Once the repair reaches `staging` (or
// `make repair-moot` answers X's repair, or X itself by `C=`, 470 T64) the wait lifts and the whole chain runs as before. One `waits` line a dependent and
// dependency, written once.
//
// WHY: r133 - 468 T62 (987ad24ce3) was built on a tree whose base held 468 T58 (14923e0a7f); check-631 ejected T58 at 06:11Z, T62
// was handed in onto the revert at 06:17Z, and check-633 ran T62 without T58 and ejected it (6e4421c8fc), while T58's repair
// (cace09658c) reached `staging` later. 470 T34 starts a tree at `staging`'s tip only for a dependency its task line names; T62's
// named none. The base's commits are recorded at the hand-in because the base ref (`refs/l7r/base/<f>-<t>`) goes at the release.
//
// A PREFIX BETWEEN A DEPENDENT AND THE REPAIR (470 T63): once the repair is on `staging` the wait lifts, but a snapshot red for
// another change is bisected (`red.rs`), and a prefix ending at or after the dependent and before the repair lacks the repair - run
// as it stands it is red for the dependency's absence and charges the dependent. [`repaired`] names each such dependent and its
// repair; the bisection runs those prefixes with the repair applied uncommitted, as a span's revert is, and moves `develop` to none.
//
// A DECISION of T36 (the record silent): the dependent is HELD, never ejected with its dependency - its work stays on `staging`
// and needs no builder; the cost is that `develop` waits on the repair for every hand-in after the cut too.

use std::path::Path;

use l7r_gate_land::land::branches::STAGING;
use l7r_shared::lane_log::{ejected, mooted, names, HandIn};
use serde_json::{json, Value};

use super::{chain, line};
use crate::log;

// The tier's line of a dependent held short of the snapshot.
pub const EVENT: &str = "waits";

// A dependent that waits: its commit, the dependency, that dependency's revert and repair, and the chain index the cut stands at.
#[derive(Debug)]
pub(super) struct Wait {
    change: String,
    on: String,
    revert: String,
    repair: String,
    cut: usize,
}

fn holds(tree: &Path, sha: &str, tip: &str) -> bool {
    crate::lane::git(tree, &["merge-base", "--is-ancestor", sha, tip]).is_some()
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

// Whether `x`'s ejection is answered up to `at`: a later hand-in of its tasks, or one answering its repair ([`later`]), that
// `at` holds and its revert does not, its repair answered moot, or `x` itself answered moot by change (470 T64, `make
// repair-moot C=`: a change the tripwire held names no repair to moot). A later hand-in ejected itself (a red repair reverted on
// `staging`) answers nothing, so the dependent goes on waiting until a hand-in of the same tasks stands (lane-97's tier review,
// finding f148: 14 of the 98 `eject` lines named a repair, r111 and r115 each ejected twice; a second ejection of a task goes to the round arbiter with no repair of its own).
fn answered(t: &Ask, x: &str, revert: &str, repair: &str, at: &str) -> bool {
    if mooted(t.pool, repair).is_some() || crate::moot::change_mooted(t.pool, x) {
        return true;
    }
    later(t.all, t.pool, t.lane, x, repair)
        .any(|c| holds(t.tree, c, at) && !holds(t.tree, c, revert))
}

// The later hand-ins that may repair `x`, none ejected: each sharing a task of `x`'s own hand-in, and each `done` line answering
// `repair`, the eject's (489 T09: a tier repair is handed in keyed `main r<n>`, `repair_of` r<n> and no task of its own, so it
// shares none with the change it repairs, and a change that was itself such a repair is no hand-in at all - r603's c8101e5a3f
// reached `staging` while 477 T740, built on r602's ejected f9f6f87844, waited 3.4 h on it).
fn later<'a>(
    all: &'a [HandIn],
    pool: &'a [Value],
    lane: &'a [Value],
    x: &'a str,
    repair: &'a str,
) -> impl Iterator<Item = &'a str> {
    let hx = all.iter().find(|h| names(&h.commit, x));
    let shared = all
        .iter()
        .filter(move |o| hx.is_some_and(|hx| o.shares(hx)))
        .map(|o| o.commit.as_str());
    let answering = pool
        .iter()
        .filter(move |l| !repair.is_empty() && l["event"] == "done" && l["repair_of"] == repair)
        .filter_map(|l| l["commit"].as_str());
    shared
        .chain(answering)
        .filter(move |c| !names(c, x) && !ejected(c, lane))
}

// What [`answered`] reads: the tree, every hand-in, the pool's log and the lane's.
struct Ask<'a> {
    tree: &'a Path,
    all: &'a [HandIn],
    pool: &'a [Value],
    lane: &'a [Value],
}

// The repair of each dependent of the chain whose dependency was ejected (470 T63, the module's doc): the dependent's chain index,
// the repair's and its commit - the first later hand-in of the dependency's tasks or answering its repair ([`later`]) the chain
// holds after the dependent, that its revert does not hold and that is not ejected. A dependency with no such repair on the
// chain (one on `develop` already, or none) names nothing: the prefix holds its repair, or the wait holds the chain.
pub(super) fn repaired(
    tree: &Path,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Vec<(usize, usize, String)> {
    let all = log::hand_ins(pool);
    let at_of = |sha: &str| chain.iter().position(|c| names(c, sha));
    let mut out = Vec::new();
    for (i, change) in chain.iter().enumerate() {
        for x in built_on(pool, change) {
            if !ejected(x, lane) {
                continue;
            }
            let Some(revert) = revert_of(lane, x) else {
                continue;
            };
            let repair = repair_of(lane, x);
            let found = later(&all, pool, lane, x, &repair)
                .filter(|c| !holds(tree, c, &revert))
                .filter_map(|c| at_of(c).filter(|j| *j > i))
                .min();
            if let Some(j) = found {
                if !out.iter().any(|(a, b, _)| (*a, *b) == (i, j)) {
                    out.push((i, j, chain[j].clone()));
                }
            }
        }
    }
    out
}

// The commits the `done` line of the hand-in `change` names its base held (`built_on`).
pub(crate) fn built_on<'a>(pool: &'a [Value], change: &str) -> Vec<&'a str> {
    pool.iter()
        .find(|l| {
            l["event"] == "done"
                && l["handed_in"] == true
                && l["commit"].as_str().is_some_and(|c| names(change, c))
        })
        .map(|done| {
            done["built_on"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect()
        })
        .unwrap_or_default()
}

// The first wait of the chain `develop`..`at` (the module's doc): the one whose cut stands earliest.
pub(super) fn first(
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Option<Wait> {
    let all = log::hand_ins(pool);
    let ask = Ask {
        tree,
        all: &all,
        pool,
        lane,
    };
    let at_of = |sha: &str| chain.iter().position(|c| names(c, sha));
    let mut found: Option<Wait> = None;
    for (i, change) in chain.iter().enumerate() {
        let built_on = built_on(pool, change);
        for x in &built_on {
            if !ejected(x, lane) {
                continue;
            }
            let Some(revert) = revert_of(lane, x) else {
                continue;
            };
            if built_on.iter().any(|b| names(b, &revert)) || !holds(tree, &revert, at) {
                continue;
            }
            let repair = repair_of(lane, x);
            if answered(&ask, x, &revert, &repair, at) {
                continue;
            }
            let cut = [Some(i), at_of(x), at_of(&revert)]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(i);
            if found.as_ref().is_none_or(|f| cut < f.cut) {
                found = Some(Wait {
                    change: change.clone(),
                    on: (*x).to_owned(),
                    revert,
                    repair,
                    cut,
                });
            }
        }
    }
    found
}

// The commit the snapshot `develop` `d`..`at` is cut to where a hand-in in it waits (`d` itself where nothing before the cut is
// left to run), its `waits` line written once; none where nothing waits.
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
    let pool = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let lane = log::read(common);
    let Some(w) = first(tree, at, &chain, &pool, &lane) else {
        return Ok(None);
    };
    let to = w
        .cut
        .checked_sub(1)
        .map_or_else(|| d.to_owned(), |k| chain[k].clone());
    let said = own.iter().any(|l| {
        l["event"] == EVENT && l["change"] == w.change.as_str() && l["on"] == w.on.as_str()
    });
    if !said {
        line(
            common,
            EVENT,
            &json!({"change": w.change, "on": w.on, "revert": w.revert, "repair": w.repair, "cut": to}),
        )?;
    }
    Ok(Some(to))
}
