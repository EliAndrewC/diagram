// A HAND-IN WAITS FOR ITS DEPENDENCY'S REPAIR (feature 470 T36): a hand-in's `done` line names the commits its tree's base held
// that `origin/main` lacked (`built_on`, written by `make builder-done`); where one of them, X, has been ejected from `staging`
// by a revert this snapshot holds, the base did not hold that revert too, and no later hand-in of X's tasks (its repair, or work
// that supersedes it) is on `staging` up to the snapshot's tip, the dependent WAITS: the tier's snapshot is cut short of it - and
// short of X and of X's revert where the chain holds them, since a prefix through X holds X's red and one through the revert
// lacks what the dependent was built on - so `develop` moves only to the commit before. Once the repair reaches `staging` (or
// `make repair-moot` answers X's repair, or X itself by `C=`, 470 T64) the wait lifts and the whole chain runs as before. One `waits` line a dependent and
// dependency, written again only where another wait was the last said, so the newest is the one that holds
// (`lane_log/promotion.rs`'s `standing`, which `make lane`, the status line and a builder's critical slot read, 494 T58).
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
// A HAND-IN OF DOCUMENTS ALONE WAITS FOR NOTHING (494 T52, [`documents`]): no check compiles, runs or declares it reads a file of its
// own change, so no check can be red for the missing dependency and charge it. WHY: 490 T84 (cd9d5727f4), 496 T04 and 496 T05, built
// on trees whose base held 489 T99, held `develop` from 02:07Z 2026-12-19 until its repair r634 was handed in at 03:02Z, 19 commits
// waiting. Where its files lie is a DECISION ([`document`]); a hand-in git cannot read waits as before.
//
// EACH COMMIT'S EJECTION ASKED ONCE A READING (494 T52, [`Logs`]): through one index of the lane's log, where every `built_on` commit of
// every hand-in scanned the log whole - 5.4 s of CPU a reading of those 19 (a test build, 34,549 lines), at every 5 s poll.
//
// A RED CHANGE WHOSE REVERT CANNOT BE MADE WAITS FOR ITS OWN REPAIR (497 T61, `unreverted.rs`): no revert takes it out, so the snapshot is
// cut short of it until the repair is on `staging`; its `waits` line names the change as both `change` and `on`, and no revert.
//
// A DECISION of T36 (the record silent): the dependent is HELD, never ejected with its dependency - its work stays on `staging`
// and needs no builder; the cost is that `develop` waits on the repair for every hand-in after the cut too.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_land::land::branches::STAGING;
use l7r_lane::lane_log::promotion::WAITS;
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

// A change the chain holds before the repair it needs: a prefix ending between them runs with the repair applied (`red.rs`, step 2b).
#[derive(Debug, Clone)]
pub(super) struct Repair {
    // The change's chain index and the repair's, and the repair's commit.
    pub from: usize,
    pub to: usize,
    pub commit: String,
    // The change is the one the repair mends, red without it and never reverted (497 T61), not a dependent of an ejected one.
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

// Whether `x`'s ejection is answered up to `at`: a later hand-in of its tasks, or one answering its repair ([`later`]), that
// `at` holds and its revert does not, its repair answered moot, or `x` itself answered moot by change (470 T64, `make
// repair-moot C=`: a change the tripwire held names no repair to moot). A later hand-in ejected itself (a red repair reverted on
// `staging`) answers nothing, so the dependent goes on waiting until a hand-in of the same tasks stands (lane-97's tier review,
// finding f148: 14 of the 98 `eject` lines named a repair, r111 and r115 each ejected twice; a second ejection of a task goes to the round arbiter with no repair of its own).
fn answered(tree: &Path, t: &Logs, x: &str, revert: &str, repair: &str, at: &str) -> bool {
    if mooted(t.pool, repair).is_some() || crate::moot::change_mooted(t.pool, x) {
        return true;
    }
    later(t, x, repair).any(|c| holds(tree, c, at) && !holds(tree, c, revert))
}

// The later hand-ins that may repair `x`, none ejected: each sharing a task of `x`'s own hand-in, and each `done` line answering
// `repair`, the eject's (489 T09: a tier repair is handed in keyed `main r<n>`, `repair_of` r<n> and no task of its own, so it
// shares none with the change it repairs, and a change that was itself such a repair is no hand-in at all - r603's c8101e5a3f
// reached `staging` while 477 T740, built on r602's ejected f9f6f87844, waited 3.4 h on it).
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
    shared
        .chain(answering)
        .filter(move |c| !names(c, x) && !t.index.ejected(c, t.lane))
}

// What one reading of a chain reads: every hand-in, the pool's log, the lane's and its index.
struct Logs<'a> {
    all: Vec<HandIn>,
    pool: &'a [Value],
    lane: &'a [Value],
    index: Mentions,
}

impl<'a> Logs<'a> {
    fn new(pool: &'a [Value], lane: &'a [Value]) -> Self {
        Self {
            all: log::hand_ins(pool),
            pool,
            lane,
            index: Mentions::new(lane),
        }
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

// Whether the hand-in `change` holds documents alone (the module's doc): each path its own commit changes is one ([`document`]) and no
// crate of `tree` declares its tests read it. False where git cannot say.
fn documents(tree: &Path, change: &str) -> bool {
    let parent = format!("{change}^");
    let args = ["diff", "--name-only", "--no-renames", &parent, change];
    crate::git::git(tree, &args).is_some_and(|said| {
        let paths: Vec<&str> = said.lines().collect();
        paths.iter().all(|p| document(p)) && !l7r_gate_rustc::rustc::declared(tree, &paths)
    })
}

// The repair of each dependent of the chain whose dependency was ejected (470 T63, the module's doc): the dependent's chain index,
// the repair's and its commit - the first later hand-in of the dependency's tasks or answering its repair ([`later`]) the chain
// holds after the dependent, that its revert does not hold and that is not ejected. A dependency with no such repair on the
// chain (one on `develop` already, or none) names nothing: the prefix holds its repair, or the wait holds the chain. An unreverted red
// change's own repair is named the same way (497 T61), the change as its dependent.
pub(super) fn repaired(
    common: &Path,
    tree: &Path,
    chain: &[String],
    pool: &[Value],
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
                .filter(|c| !holds(tree, c, &revert))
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
pub fn built_on<'a>(pool: &'a [Value], change: &str) -> Vec<&'a str> {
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

// The waits of the chain `develop`..`at` (the module's doc), in its order: each unreverted red change whose repair it lacks (497 T61,
// `unreverted.rs`), waiting on itself, then each dependent of an ejected change.
pub(super) fn all(
    common: &Path,
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &[Value],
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
            // 494 T52: documents alone, which no check can find red for what is missing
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
    pool: &[Value],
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
