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
//   evidence, since it says nothing of the machine the test runs on now.
// - Where nothing is run: a red no such run answers (a lint, a guard message, a path a shell check names), or a red target none of
//   whose reds was read. The list is then not known whole, and the builder is started.
// - Green: a `recheck` line (`code` 0), the repair answered moot (`crate::moot`, by its own evidence), and an `owed` line that owes
//   nothing. The tip may be the snapshot itself: a red that does not come back there is the machine's or a flake's, and a builder
//   would find nothing either.
// - Red, at the first red target, or anything that cannot be asked or closed: the builder is started as ever.
//
// The repair's turn (`one_path`) is held from the first look to the moot, so that the run list starts no builder on it meanwhile.

use std::path::Path;

use l7r_gate_land_base::branches::short;
use serde_json::{json, Value};

use super::{events, git, line, named, probe, Snap, Tier, REPORTED_STEPS};
use crate::attribute::{self, Red, Rerun};
use crate::dispatch::builder::tier;
use crate::dispatch::run::one_path;
use crate::place::Place;

// The `owed` line `fields` of the repair of `units`, whose code stands on `staging`: written as owing nothing where the repair's red
// tests pass on `staging`'s tip (the module's doc), else its builder started ([`tier::owe`]).
//
// # Errors
//
// A line that could not be written.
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
    let Some(targets) = targets(t.common, snap, units) else {
        return Ok(None);
    };
    let Some((tree, tip)) = (t.tree)("")
        .ok()
        .and_then(|p| git(&p, &["rev-parse", "HEAD"]).map(|tip| (p, tip.trim().to_owned())))
    else {
        return Ok(None);
    };
    let attempt = snap
        .attempt
        .with_file_name(format!("{}-{repair}-tip.log", snap.id));
    let began = (t.now)();
    let mut code = 0;
    let mut ran = Vec::new();
    for target in &targets {
        let (c, said) = crate::snapshot::timed(t, &tree, target, &attempt);
        ran.push(said);
        code = c;
        if code != 0 {
            break;
        }
    }
    line(
        t.common,
        crate::moot::RECHECK,
        &json!({"id": snap.id, "snapshot": snap.s, "repair": repair, "staging": tip, "checks": ran, "code": code,
                "minutes": crate::snapshot::minutes_since(t, began), "attempt": attempt.to_string_lossy()}),
    )?;
    if code != 0 {
        return Ok(None);
    }
    let green = format!(
        "its red tests, run afresh, pass on staging's tip {} ({}; {})",
        short(&tip),
        targets.join(", "),
        attempt.display()
    );
    let now = l7r_gate_core::record::repo::utc_now();
    let closed = crate::moot::moot(t.common, Some(repair), Some(&green), &now);
    Ok((closed.code == 0)
        .then(|| format!("{green}: repair {repair} answered moot, no builder started")))
}

// The runs that answer every red of `units`: a target of the snapshot (`rust-changed`, as a bisection's repair names) stands for every
// red read of the snapshot. None where a unit was read as no red, or a red is one no such run answers ([`Red::rerun`]).
fn targets(common: &Path, snap: &Snap, units: &[String]) -> Option<Vec<String>> {
    let events = events(common, snap.span);
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let place = Place::read(snap.tree, &events);
    let mut reds = attribute::reds(&events, snap.span, &place, &output);
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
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
    let (mut crates, mut suites): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for red in asked {
        let (into, more) = match red.rerun(snap.tree)? {
            Rerun::Crates(dirs) => (&mut crates, dirs),
            Rerun::Suite(guard) => (&mut suites, vec![guard]),
        };
        for m in more {
            if !into.contains(&m) {
                into.push(m);
            }
        }
    }
    let mut out: Vec<String> = crates.iter().map(|c| probe(c)).collect();
    if !suites.is_empty() {
        out.push(named::alone(&suites));
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests;
