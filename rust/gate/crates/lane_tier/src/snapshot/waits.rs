// A hand-in waits for its dependency's repair. A hand-in's `done` line says what its tree's base held, by the base's commit or by a list
// (`lane_log::built`; written by `make builder-done`, because the base ref goes when the tree is released). What the base held is read,
// and not the tasks its task line names, because a hand-in can rest on a change its line never named. The hand-in
// waits where one of those commits, X, has been ejected from `staging` by a revert this snapshot holds, the base did not hold that
// revert too, and no later hand-in of X's tasks (its repair, or work that supersedes it) is on `staging` up to the snapshot's tip, nor
// the repair of a repair ejected in its turn (`later.rs`).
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
// - A dependent that is a `[blocking]` cure: the snapshot cut before it is red in what the cure mends, `develop`'s own red. `develop`
//   is run before anything is charged with it (`red/bisect/beyond.rs`).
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
// Each commit's ejection is asked once a reading, through one index of the lane's log (`later.rs`'s `Logs`). A scan of the whole log for every
// `built_on` commit of every hand-in takes seconds, and the tier polls every few seconds.

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_land_base::branches::{DEVELOP, STAGING};
use karo_lane::lane_log::built;
use karo_lane::lane_log::promotion::WAITS;
use karo_lane::lane_log::tail::Rows;
use karo_lane::lane_log::{mooted, names};
use serde_json::{json, Value};

use super::later::Logs;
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
    // The ejected changes never reverted that the repair is fixed on top of, by index and commit, oldest first (`later.rs`): a prefix
    // that lacks one runs with it applied before the repair.
    pub under: Vec<(usize, String)>,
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

// Whether the hand-in `c` came after the revert of the ejected change `from` it answers, where one was made: one that revert holds is
// an earlier half of its tasks, no repair.
fn since(tree: &Path, lane: &[Value], c: &str, from: &str) -> bool {
    revert_of(lane, from).is_none_or(|r| !holds(tree, c, &r))
}

// Whether `x`'s ejection is answered up to `at`: its repair answered moot, or `x` itself answered moot by change (`make repair-moot
// C=`; a change held for the round arbiter has an ejection that names no repair, so there is none to moot), or a later hand-in that
// `at` holds and may repair it ([`Logs::after`]). One never ejected answers. One ejected itself answers where its own ejection was
// answered moot, or where it was never reverted and `develop` holds it: an eject never reverts what `develop` holds
// (`eject_revert/develop.rs`), so its work is there for a dependent, its own red mended on top. One that `develop` lacks does not
// count, since a prefix short of it lacks the work; else the dependent waits until the ejected one's own repair stands.
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair
fn answered(tree: &Path, t: &Logs, x: &str, at: &str) -> bool {
    let moot = |x: &str, repair: &str| {
        mooted(t.pool, repair).is_some() || crate::moot::change_mooted(t.pool, x)
    };
    let stands = |c: &str| revert_of(&t.moves, c).is_none() && holds(tree, c, DEVELOP);
    let keeps = |c: &str, from: &str| holds(tree, c, at) && since(tree, &t.moves, c, from);
    moot(x, &repair_of(&t.moves, x))
        || t.after(x, keeps).any(|l| {
            l.ejected
                .is_none_or(|r| moot(l.commit, &r) || stands(l.commit))
        })
}

// Whether `path` is a document by where it lies: the specs, the docs but the settings the tools read, the research record, the tools' logs, and a
// directory's `CLAUDE.md`, never compiled in (`karo_gate_core::build::runs_in`).
fn document(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let under = |dirs: &[&str]| dirs.iter().any(|d| path.starts_with(d));
    name == "CLAUDE.md"
        || karo_text::logs_dir::holds(path)
        || (under(&["specs/", "docs/", "research/"]) && !karo_text::settings_dir::holds(path))
}

// Whether the hand-in `change` holds documents alone: each path its own commit changes is one ([`document`]) and no crate of `tree`
// declares its tests read it. False where git cannot say.
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.documents_wait_for_nothing
fn documents(tree: &Path, change: &str) -> bool {
    let parent = format!("{change}^");
    let args = ["diff", "--name-only", "--no-renames", &parent, change];
    crate::git::git(tree, &args).is_some_and(|said| {
        let paths: Vec<&str> = said.lines().collect();
        paths.iter().all(|p| document(p)) && !karo_gate_rustc_base::declared(tree, &paths)
    })
}

// The repair of each dependent of the chain whose dependency was ejected: the dependent's chain index, the repair's and its commit
// - the first later hand-in that may repair it ([`Logs::after`]), the repair of an ejected repair with them, which the chain holds
// after the dependent, that its revert does not hold and that is not ejected. A dependency with no such repair on the chain (one on `develop` already, or
// none) names nothing: the prefix holds its repair, or the wait holds the chain. An unreverted red change's own repair is named the
// same way, the change as its dependent. Each repair is named with the red changes it is fixed on top of ([`Logs::under`]).
//
// # Errors
//
// A base git could not read.
pub(super) fn repaired(
    common: &Path,
    tree: &Path,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Result<Vec<Repair>, String> {
    let logs = Logs::new(pool, lane);
    let apart = built::rows(common);
    let (built, ejected) = logs.built(common, &apart, chain)?;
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
                under: logs.under(chain, to),
                own,
            })
        })
        .collect();
    // Where the chain holds a repair of each ejected change that was reverted, by that change. Each is asked once a reading, whatever number
    // of the chain's changes were built on it: asked again for each of a chain of 31, it stood promotion still for 8 minutes (check-3923).
    let repairs: BTreeMap<&str, Vec<usize>> = ejected
        .iter()
        .filter(|x| revert_of(&logs.moves, x).is_some())
        .map(|x| {
            let later = logs.after(x, |c, from| since(tree, &logs.moves, c, from));
            let stands = later.filter(|l| l.ejected.is_none());
            (*x, stands.filter_map(|l| at_of(l.commit)).collect())
        })
        .collect();
    for (i, built_on) in built.iter().enumerate() {
        for x in built_on {
            let found = repairs
                .get(x)
                .and_then(|at| at.iter().copied().filter(|j| *j > i).min());
            if let Some(j) = found {
                if !out.iter().any(|r| (r.from, r.to) == (i, j)) {
                    out.push(Repair {
                        from: i,
                        to: j,
                        commit: chain[j].clone(),
                        under: logs.under(chain, j),
                        own: false,
                    });
                }
            }
        }
    }
    Ok(out)
}

// The waits of the chain `develop`..`at`: each unreverted red change whose repair it lacks (`unreverted.rs`), waiting on itself,
// then each dependent of an ejected change, in the chain's order.
//
// # Errors
//
// A base git could not read.
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.held_where_it_stands
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.read_from_its_base
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too
pub(super) fn all(
    common: &Path,
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Result<Vec<Wait>, String> {
    let logs = Logs::new(pool, lane);
    let apart = built::rows(common);
    let (built, ejected) = logs.built(common, &apart, chain)?;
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
    // Whether each ejected change's revert is held and unanswered: git and the logs asked once a reading, as in [`repaired`]
    let mut waiting: BTreeMap<&str, bool> = BTreeMap::new();
    for (i, (change, built_on)) in chain.iter().zip(&built).enumerate() {
        for x in built_on.iter().filter(|x| ejected.contains(*x)) {
            let Some(revert) = revert_of(&logs.moves, x) else {
                continue;
            };
            if built_on.iter().any(|b| names(b, &revert)) {
                continue;
            }
            let waits = waiting
                .entry(*x)
                .or_insert_with(|| holds(tree, &revert, at) && !answered(tree, &logs, x, at));
            if !*waits {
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
                repair: repair_of(&logs.moves, x),
                cut,
            });
        }
    }
    Ok(found)
}

// The first wait of the chain `develop`..`at`: the one whose cut stands earliest.
//
// # Errors
//
// A base git could not read.
pub(super) fn first(
    common: &Path,
    tree: &Path,
    at: &str,
    chain: &[String],
    pool: &Rows,
    lane: &[Value],
) -> Result<Option<Wait>, String> {
    let waits = all(common, tree, at, chain, pool, lane)?;
    Ok(waits.into_iter().min_by_key(|w| w.cut))
}

// The commit the snapshot `develop` `d`..`at` is cut to where a hand-in in it waits (`d` itself where nothing before the cut is
// left to run), its `waits` line written where it is not the last said; none where nothing waits.
//
// # Errors
//
// The `waits` line that could not be written, or a base git could not read: no snapshot runs past a wait that was not asked.
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it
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
    let Some(w) = first(common, tree, at, &chain, &pool, &lane)? else {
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
