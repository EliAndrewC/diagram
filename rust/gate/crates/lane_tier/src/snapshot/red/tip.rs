// A repair `staging` no longer needs. Before the builder of a red repair is started, the repair's red tests are run afresh on
// `staging`'s tip, in the tier's own tree. `staging` moves on while a snapshot is run and bisected, so a red may be mended by the time
// its repair is filed, and a builder would compile its crates only to see its tests pass. The landing tier asks the same of a batch's
// red (`lane_snapshot`'s `recheck.rs`).
//
// - Which repairs: those whose red code stands on `staging`. That is a change whose revert could not be made, `develop`'s own red, and
//   the hand-ins' red behind a merge of main. Never a change its revert took out: its tests pass on `staging` because it is gone, and
//   closing its repair would lose it. Nor a red merge of main: one entry stands for a merge and is never filed twice, so a red that
//   came back would have no repair.
// - What is run ([`targets`]): each crate its reds name, `rust-test` asked fresh, and its red hook suites by name. A kept green is no
//   evidence, since it says nothing of the machine the test runs on now. A red check of the quick kind (`order.rs`) is run itself, before
//   them: it takes seconds, whatever file mends it.
// - Where nothing is run: a red no such run answers (a lint, a guard message), or a red target none of
//   whose reds was read. The list is then not known whole, and the builder is started.
// - Green: a `recheck` line (`code` 0), the repair answered moot (`crate::moot`, by its own evidence), and an `owed` line that owes
//   nothing. The tip may be the snapshot itself: a red that does not come back there is the machine's or a flake's, and a builder
//   would find nothing either.
// - Red, at the first red target, or anything that cannot be asked or closed: the builder is started as ever.
//
// [`mends`] asks the same of the snapshot's whole red while it is searched and before a change is charged, so that a fix on `staging`
// ends the search whoever wrote it and whatever its subject says. It is asked only where `staging` has moved, since the snapshot or
// since the last tip tried for it, in a crate or a suite of the red, or at all where a quick check is red: a tip is tried once, and an
// unrelated commit costs seconds at most.
//
// [`beside`] asks it of one change's own red, just before that change is ejected, where a commit that came onto `staging` since the snapshot
// touches the change's files. Such a commit may be the change's mend, and the ejection would take it out as well (check-3953, 2026-12-25).
// Here a red that no short run answers is asked by its whole check: that costs one prefix more, and the ejection it may spare a repair.
//
// [`reasked`] asks it once more of a repair still open: at each step of the tier, each red change left on `staging` whose repair no
// hand-in answers, over the runs its last `recheck` line names, where `staging` has moved in them since. A mend filed by hand after the
// repair was, with nothing in it that names the repair, is thus seen by the lane, and the snapshots that wait for the repair go on
// (r724's stood 8 minutes until a moot by hand, 2026-12-26). It is not asked while a builder works on the repair, whose hand-in answers it.
// Where a stop of the lane fell between a green line and its moot, the next step asks again.
//
// The repair's turn (`one_path`) is held from the first look to the moot, so that the run list starts no builder on it meanwhile.

use std::path::Path;

use l7r_gate_land_base::branches::{short, STAGING};
use serde_json::{json, Value};

use super::fixed::Fixed;
use super::{events, git, line, named, Snap, Tier, REPORTED_STEPS};
use crate::attribute::afresh::Afresh;
use crate::attribute::{self, Red};
use crate::dispatch::builder::tier;
use crate::dispatch::run::one_path;
use crate::place::Place;
use crate::snapshot::{order, unreverted, untested};

// What a red is asked again by.
#[derive(Debug, Default, PartialEq, Eq)]
struct Runs {
    // the checks run whole, as the tier's `make` is given them
    checks: Vec<String>,
    afresh: Afresh,
}

impl Runs {
    // The `make` targets, the whole checks first.
    fn targets(&self) -> Vec<String> {
        [self.checks.clone(), self.afresh.targets()].concat()
    }

    // Whether a change of `path` may turn them: any may turn a whole check.
    fn touched_by(&self, path: &str) -> bool {
        !self.checks.is_empty() || touches(&self.afresh, path)
    }
}

// The `owed` line `fields` of the repair of `units`, whose code stands on `staging`: written as owing nothing where the repair's red
// tests pass on `staging`'s tip (the module's doc), else its builder started ([`tier::owe`]).
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
pub(super) fn owe(t: &Tier, snap: &Snap, units: &[String], fields: &Value) -> Result<(), String> {
    let repair = fields["repair"].as_str().unwrap_or_default();
    let Some(said) = answered(t, snap, units, repair)? else {
        return tier::owe(t.common, t.env, fields).map(|_| ());
    };
    let mut owed = fields.clone();
    owed["line"] = json!(format!(
        "{} - {said}",
        fields["line"].as_str().unwrap_or_default()
    ));
    owed["info"] = json!(true);
    line(t.common, "owed", &owed)
}

// Repair `repair` answered moot by a green run of its red tests on `staging`'s tip: what was found, in words. None where its builder
// is to be started.
fn answered(
    t: &Tier,
    snap: &Snap,
    units: &[String],
    repair: &str,
) -> Result<Option<String>, String> {
    let turn = one_path::turn(t.common, repair, 0.0);
    if turn.is_none() || one_path::at_work(t.common, Path::new("/proc"), repair).is_some() {
        return Ok(None);
    }
    let Some(runs) = again(t, snap, units, None) else {
        return Ok(None);
    };
    closed(t, &Asked::of(snap), &runs, repair)
}

// Repair `repair` answered moot where `runs` pass on `staging`'s tip: what was found, in words; its turn is the caller's.
fn closed(t: &Tier, asked: &Asked, runs: &Runs, repair: &str) -> Result<Option<String>, String> {
    let Some((_, green)) = passes(t, asked, runs, Some(repair))? else {
        return Ok(None);
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let closed = crate::moot::moot(t.common, Some(repair), Some(&green), &now);
    Ok((closed.code == 0)
        .then(|| format!("{green}: repair {repair} answered moot, no builder started")))
}

// Each red change of `chain` whose repair is open asked again where `staging` has moved in its red tests' crates or suites (the
// module's doc): a repair that passes is answered moot, and an `owed` line that owes nothing says so.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
pub(in crate::snapshot) fn reasked(t: &Tier, tree: &Path, chain: &[String]) -> Result<(), String> {
    let (pool, lane) = (crate::log::pool(t.common), crate::log::read(t.common));
    let mut open = unreverted::standing(t.common, chain, &pool, &lane);
    open.retain(|u| u.fixed.is_none());
    for u in open {
        let of =
            |l: &&Value| l["event"] == crate::moot::RECHECK && l["repair"] == u.repair.as_str();
        let Some(last) = lane.iter().rfind(of) else {
            continue;
        };
        let runs = runs_of(last);
        let text = |k: &str| last[k].as_str().unwrap_or_default();
        let moved = || {
            let since = [
                "diff",
                "--no-renames",
                "--name-only",
                text("staging"),
                STAGING,
            ];
            let paths = git(tree, &since).unwrap_or_default();
            paths.lines().any(|p| runs.touched_by(p))
        };
        if runs.targets().is_empty() || !(last["code"] == 0 || moved()) {
            continue;
        }
        let turn = one_path::turn(t.common, &u.repair, 0.0);
        let free = turn.is_some() && !worked(t.common, Path::new("/proc"), &u.repair);
        let asked = Asked {
            id: text("id"),
            s: text("snapshot"),
            beside: Path::new(text("attempt")),
        };
        let close = || closed(t, &asked, &runs, &u.repair);
        if let Some(said) = free.then(close).transpose()?.flatten() {
            let words = format!(
                "lane: the red change {} of {} is mended on staging - {said}",
                short(&u.change),
                asked.id
            );
            line(
                t.common,
                "owed",
                &json!({"id": asked.id, "snapshot": asked.s, "why": super::RED, "repair": u.repair, "line": words, "info": true}),
            )?;
        }
    }
    Ok(())
}

// Whether a builder of `repair` lives under `proc`, the run list's or one the tier's runner started.
fn worked(common: &Path, proc: &Path, repair: &str) -> bool {
    let of = |l: &Value| l["repair"] == repair;
    one_path::at_work(common, proc, repair).is_some() || tier::at_work(common, proc).iter().any(of)
}

// The runs a `recheck` line names; none where it was written before they were named.
fn runs_of(line: &Value) -> Runs {
    let list = |k: &str| {
        let named = line[k].as_array().into_iter().flatten();
        named
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    Runs {
        checks: list("whole"),
        afresh: Afresh {
            crates: list("crates"),
            suites: list("suites"),
            whole: true,
        },
    }
}

// The tip of `staging` that mends the snapshot's whole red (the module's doc); none where nothing is to be asked, or it is red there.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
pub(super) fn mends(t: &Tier, snap: &Snap) -> Result<Option<Fixed>, String> {
    let Some(tip) = git(snap.tree, &["rev-parse", "-q", "--verify", STAGING]) else {
        return Ok(None);
    };
    let lane = crate::log::read(t.common);
    let tried = lane
        .iter()
        .rfind(|l| l["event"] == crate::moot::RECHECK && l["id"] == snap.id)
        .and_then(|l| l["staging"].as_str())
        .unwrap_or(snap.s);
    let since = ["diff", "--no-renames", "--name-only", tried, tip.trim()];
    let moved = git(snap.tree, &since).unwrap_or_default();
    if moved.is_empty() {
        return Ok(None);
    }
    let Some(runs) = again(t, snap, snap.red, None) else {
        return Ok(None);
    };
    if !moved.lines().any(|p| runs.touched_by(p)) {
        return Ok(None);
    }
    Ok(
        passes(t, &Asked::of(snap), &runs, None)?.map(|(tip, green)| Fixed {
            commit: tip,
            how: format!("on staging, {green}"),
            repair: None,
        }),
    )
}

// Whether a run short of the snapshot's whole red checks answers its red, so that [`mends`] can ask it.
pub(super) fn askable(t: &Tier, snap: &Snap) -> bool {
    again(t, snap, snap.red, None).is_some()
}

// The tip of `staging` where the change `sha`, red in `units` and about to be ejected, passes with a commit that came after the snapshot
// and touches its files (the module's doc); none where there is no such commit, or it is red there.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection
pub(super) fn beside(
    t: &Tier,
    snap: &Snap,
    sha: &str,
    units: &[String],
) -> Result<Option<Fixed>, String> {
    if !followed(snap, sha) {
        return Ok(None);
    }
    let lane = crate::log::read(t.common);
    let ran = |l: &&Value| {
        l["event"] == "run" && l["id"] == snap.id && l["prefix"] == sha && l["code"] != 0
    };
    // the red of the prefix that ends at the change, where one was run: the snapshot's may be other changes' too
    let (own, output) = lane.iter().rfind(ran).map_or_else(
        || (units.to_vec(), None),
        |l| {
            let red = l["red"].as_array().into_iter().flatten();
            let red = red.filter_map(|v| v.as_str().map(str::to_owned));
            let attempt = l["attempt"].as_str().unwrap_or_default();
            (red.collect(), std::fs::read_to_string(attempt).ok())
        },
    );
    let own: Vec<String> = own
        .into_iter()
        .filter(|u| units.contains(u) || snap.red.contains(u))
        .collect();
    let runs = again(t, snap, &own, output.as_deref()).unwrap_or_else(|| whole(t, snap, &own));
    let tip = git(snap.tree, &["rev-parse", STAGING]).unwrap_or_default();
    let known = lane.iter().any(|l| {
        l["event"] == crate::moot::RECHECK
            && l["id"] == snap.id
            && l["staging"] == tip.trim()
            && l["code"] != 0
            && runs_of(l).targets() == runs.targets()
    });
    if known {
        return Ok(None);
    }
    Ok(
        passes(t, &Asked::of(snap), &runs, None)?.map(|(tip, green)| Fixed {
            commit: tip,
            how: format!(
                "on staging by a later commit that touches the files of {}, which goes on with it, {green}",
                short(sha)
            ),
            repair: None,
        }),
    )
}

// Whether a commit that came onto `staging` after the snapshot touches a file of the change `sha`.
fn followed(snap: &Snap, sha: &str) -> bool {
    let shown = [
        "diff-tree",
        "--no-commit-id",
        "--no-renames",
        "--name-only",
        "-r",
        sha,
    ];
    let files = git(snap.tree, &shown).unwrap_or_default();
    let since = ["diff", "--no-renames", "--name-only", snap.s, STAGING];
    let moved = git(snap.tree, &since).unwrap_or_default();
    files.lines().any(|f| moved.lines().any(|m| m == f))
}

// The snapshot's red checks among `units`, or all of them where the units name none, each run whole, the quick ones first.
fn whole(t: &Tier, snap: &Snap, units: &[String]) -> Runs {
    let mut red = snap.red.to_vec();
    if units.iter().any(|u| red.contains(u)) {
        red.retain(|c| units.contains(c));
    }
    let order = order::of(t, snap.tree, &red);
    let checks = order.quick.iter().chain(&order.slow);
    Runs {
        checks: checks
            .map(|c| untested::words(&named::target(c, units), snap.since))
            .collect(),
        afresh: Afresh::default(),
    }
}

// Whether `path` is a file of one of `runs`' crates, or one named for a suite's guard: the guard itself or its tests.
fn touches(runs: &Afresh, path: &str) -> bool {
    let stem = |g: &str| g.split('.').next().unwrap_or_default().to_owned();
    let under = |c: &String| {
        path.strip_prefix(c.as_str())
            .is_some_and(|r| r.starts_with('/'))
    };
    runs.crates.iter().any(under) || runs.suites.iter().any(|g| path.contains(&stem(g)))
}

// The snapshot a red was found in: its id, its commit, and a file its attempts lie beside.
struct Asked<'a> {
    id: &'a str,
    s: &'a str,
    beside: &'a Path,
}

impl<'a> Asked<'a> {
    fn of(snap: &Snap<'a>) -> Self {
        Self {
            id: snap.id,
            s: snap.s,
            beside: snap.attempt,
        }
    }
}

// `runs` made on `staging`'s tip in the tier's tree, their `recheck` line written: the tip and what was found, in words, where every
// one is green. None at the first red one, or where the tree cannot be brought.
fn passes(
    t: &Tier,
    asked: &Asked,
    runs: &Runs,
    repair: Option<&str>,
) -> Result<Option<(String, String)>, String> {
    let targets = runs.targets();
    let Some((tree, tip)) = (t.tree)("")
        .ok()
        .and_then(|p| git(&p, &["rev-parse", "HEAD"]).map(|tip| (p, tip.trim().to_owned())))
    else {
        return Ok(None);
    };
    let attempt = asked.beside.with_file_name(format!(
        "{}-{}-tip.log",
        asked.id,
        repair.unwrap_or(&short(&tip))
    ));
    let began = (t.now)();
    let (mut code, mut left) = (0, false);
    let mut ran = Vec::new();
    for target in &targets {
        let (c, said) = crate::snapshot::timed(t, &tree, target, &attempt);
        // tests left in promotion are no pass: the repair stays open
        left |= !said[untested::UNTESTED].is_null();
        ran.push(said);
        code = c;
        if code != 0 {
            break;
        }
    }
    line(
        t.common,
        crate::moot::RECHECK,
        &json!({"id": asked.id, "snapshot": asked.s, "repair": repair, "staging": tip, "whole": runs.checks, "crates": runs.afresh.crates, "suites": runs.afresh.suites, "checks": ran, "code": code,
                "minutes": crate::snapshot::minutes_since(t, began), "attempt": attempt.to_string_lossy()}),
    )?;
    if code != 0 || left {
        return Ok(None);
    }
    let green = format!(
        "its red tests, run afresh, pass on staging's tip {} ({}; {})",
        short(&tip),
        targets.join(", "),
        attempt.display()
    );
    Ok(Some((tip, green)))
}

// The runs that answer every red of `units`: the quick checks among them whole, and what [`afresh`] finds for the others. None where it finds none.
// Where a prefix's `output` is given, the crates and suites that it does not name are left out.
fn again(t: &Tier, snap: &Snap, units: &[String], output: Option<&str>) -> Option<Runs> {
    let (red, mut others): (Vec<String>, Vec<String>) = units
        .iter()
        .cloned()
        .partition(|u| snap.red.contains(u) && !named::runs_hooks(u));
    let order = order::of(t, snap.tree, &red);
    others.extend(order.slow);
    let checks = order.quick;
    let mut afresh = if others.is_empty() && !checks.is_empty() {
        Afresh::default()
    } else {
        afresh(t.common, snap, &others, &checks)?
    };
    let shown = |c: &String| output.is_some_and(|o| o.contains(c.as_str()));
    if afresh.crates.iter().chain(&afresh.suites).any(shown) {
        afresh.crates.retain(shown);
        afresh.suites.retain(shown);
    }
    Some(Runs { checks, afresh })
}

// The crates and suites that answer every red of `units`, those of the `quick` checks left out: a target of the snapshot (`rust-changed`, as a bisection's repair names) stands for every
// red read of the snapshot. None where a unit was read as no red, or a red is one no such run answers ([`Red::rerun`]).
fn afresh(common: &Path, snap: &Snap, units: &[String], quick: &[String]) -> Option<Afresh> {
    let events = events(common, snap.span);
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let place = Place::read(snap.tree, &events);
    let mut reds = attribute::reds(&events, snap.span, &place, &output);
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
    reds.retain(|r| !quick.iter().any(|q| r.unit == *q || r.of_step(q)));
    let mut asked: Vec<&Red> = Vec::new();
    for u in units {
        if snap.red.contains(u) {
            // a red of the target's own kind was read, or the reds read are not all there are
            let hooks = named::runs_hooks(u);
            reds.iter().find(|r| named::is_suite(&r.unit) == hooks)?;
            asked.extend(&reds);
        } else {
            asked.push(reds.iter().find(|r| r.unit == *u)?);
        }
    }
    let afresh = Afresh::of(asked.into_iter().map(Some), snap.tree);
    afresh.whole.then_some(afresh)
}

#[cfg(test)]
mod tests;
