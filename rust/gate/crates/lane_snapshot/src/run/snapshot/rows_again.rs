// EVERY CHANGE A REFUSAL NAMES, EJECTED IN ONE ATTEMPT (501 T15; the round arbiter's ruling `ask:lane-634-bar`): once a refused
// attempt's named changes are ejected and the candidate formed again without them, the push's own rows (`push-checks --every`, the
// first pass's own words for them, `land_run`'s `push_rows`) are asked over that candidate at once, by the candidate's own launcher,
// then the first pass's other gates that refuse a change ([`GATES`]), and each change they name is ejected as the attempt's were - or
// held out, where they name it for a wait - until they name none; then the next attempt runs. A first-pass hold is followed the same way.
//
// WHY: an ejection brings to light a refusal the change ejected hid. Each change ONE refusal names was ejected together already
// (lane-332 ejected nine, 2026-12-08); lane-634 (2026-12-21) met the next refusal one whole attempt later, three times: without 499
// T79 and the 40 changes built on it, 497 T44's archived plan line named a question page no file holds; without T44, 497 T26's plan.md
// named it. Past the gate's build, which the next attempt runs on, its attempts 2 to 4 ran 9.6, 7.5 and 9.6 minutes to say what these
// rows say alone in 1.4 (2026-12-22, method: `time` of one run in a pool tree at a load of 150).
//
// NOT ASKED: `review-gate.sh`, past 160 s at a load of 64 where the other three gates took 64 s at most (2026-12-22, method: each timed
// once in a pool tree), and it refused two attempts in the log's whole life, neither after an ejection. The next attempt asks it.
//
// NEVER BY AN OLDER BUILD: the launcher builds the candidate's gate where it is stale. The refused candidate's could hold a rule the
// ejected change added, and would name an innocent change for it.
//
// ONLY A ROW NAMING A CHANGE ACTS HERE. Rows naming none, a row over the fix-up's own delta, a run that could not start or a build
// that failed are left to the next attempt, which reads them as before (`read_refusal`: the fix-up, the stop, the stale snapshot).

use std::path::Path;
use std::process::Stdio;

use l7r_gate_land_run::{gate_row, push_row, push_rows};
use serde_json::json;

use super::super::{
    attempt_named, change_of, fixup, last_wrote, short, HandIn, LandArgs, Lane, REFUSAL,
};
use super::red::{self, Out, Snap};
use super::Held;
use crate::ask::program_in;
use crate::attribute::{self, Change, Refusal};
use crate::place::Place;

// The lane log's event of the rows asked again: `batch`, `n` (the refused attempt), `set`, `red` (the rows' units), `minutes`, `attempt`.
pub(super) const ROWS_AGAIN: &str = "rows-again";
// The candidate's launcher, from its root.
const LAUNCHER: &str = "scripts/gates/l7r-gate.sh";
// The first pass's gates asked beside the rows, scripts beside the launcher (the module's doc says which is left out).
const GATES: [&str; 3] = ["claims-gate.sh", "plan-gate.sh", "entry-gate.sh"];
// A refused first pass's opening, as `make land` prints it and `attribute` reads it.
const REFUSED: &str =
    "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:";

// What the rows asked again came to.
#[derive(Debug, PartialEq)]
pub(super) enum Again {
    // They name no change to take out, or the tree has no launcher: the next attempt runs.
    Clear,
    // The changes they name, ejected.
    Ejected(Out),
    // The changes they hold for a wait, by their indices, and the hold.
    Waits(Vec<usize>, Held),
}

// The changes of `todo` the rows name over the candidate in `s`'s tree, ejected or to be held out (the module's doc), attempt `n` the
// refused one.
//
// # Errors
//
// The rows' file or the log's line that could not be written, or an ejection's own.
pub(super) fn eject(l: &Lane, s: &Snap, todo: &[&HandIn], n: usize) -> Result<Again, String> {
    let launcher = s.tree.join(LAUNCHER);
    if !launcher.is_file() {
        return Ok(Again::Clear);
    }
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let said = asked(s, &launcher, &args);
    // the set shrinks at every asking, so its size tells an attempt's askings apart
    let name = format!("{}-{n}-rows-{}.log", s.id, todo.len());
    let (path, mut file, _) = attempt_named(l, &name)?;
    let at = path.to_string_lossy().into_owned();
    std::io::Write::write_all(&mut file, said.as_bytes())
        .map_err(|e| format!("lane: {at}: {e}"))?;
    let reds = attribute::reds(&[], ("", ""), &Place::read(s.tree, &[]), &said);
    let units: Vec<String> = reds.iter().map(|r| r.unit.clone()).collect();
    let set: Vec<String> = todo.iter().map(|h| short(&h.commit)).collect();
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    l.append(
        ROWS_AGAIN,
        &json!({"batch": s.id, "n": n, "set": set, "red": units, "minutes": minutes, "attempt": at}),
    )?;
    let changes: Vec<Change> = todo
        .iter()
        .map(|h| change_of(s.tree, h, args.mixed))
        .collect();
    if !fixup::own(l, s.id, s.tree, &reds, &changes).is_empty() {
        return Ok(Again::Clear);
    }
    // a failing line's file is its last writer's alone (494 T74), as an attempt's is
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let changes = last_wrote::narrowed(s.tree, &reds, &changes, &shas);
    match attribute::refusal(&reds, &changes) {
        Refusal::Named(named) => {
            red::placed_at(l, s, todo, &at, &named, REFUSAL, false).map(Again::Ejected)
        }
        Refusal::Held {
            rows,
            commands,
            waiting,
        } => {
            let hold = Held {
                rows,
                commands,
                changes: Vec::new(),
                attempt: at,
            };
            Ok(Again::Waits(waiting, hold))
        }
        Refusal::None | Refusal::Unnamed(_) => Ok(Again::Clear),
    }
}

// The rows asked by `launcher` in `s`'s tree, then the gates, told what the landing `args` tells them: a refusal as `make land`'s first
// pass prints it; what the rows' command said, no row of it, where nothing refused or it could not run (not started, or its build
// failed: the gates run the same build, so they are not asked).
fn asked(s: &Snap, launcher: &Path, args: &LandArgs) -> String {
    let root = s.tree.to_string_lossy();
    let (spec_dir, ticks) = (
        l7r_gate_core::spec_dir::rel(s.tree, &args.spec),
        ticks(args),
    );
    let env = [
        ("SPECIFY_FEATURE", args.spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
        ("L7R_LAND_TICKS", ticks.as_str()),
    ];
    let run = program_in(s.tree, launcher, &push_rows(&root), &env).output();
    let (code, out, err) = crate::ask::outcome(run);
    let text = out + &err;
    let refused = code == 1 && text.lines().any(|x| x.starts_with("sync-with-main: "));
    if code != 0 && !refused {
        return text;
    }
    let mut rows: Vec<String> = refused.then(|| push_row(&text)).into_iter().collect();
    rows.extend(gates(s.tree, &env));
    if rows.is_empty() {
        return text;
    }
    format!("{REFUSED}\n  {}\n", rows.join("\n  "))
}

// The tasks the first pass tells its checks: those of the landing's first feature, by their plain ids (`land_run`'s `groups.rs`).
fn ticks(args: &LandArgs) -> String {
    let features = args.f_arg.trim_start_matches("F=");
    let first = features.split(' ').next().unwrap_or_default();
    let tokens = args.t_arg.trim_start_matches("T=").split(' ');
    let of_first = tokens.filter_map(|t| match t.split_once(':') {
        Some((f, task)) => (f == first).then_some(task),
        None => Some(t),
    });
    of_first.collect::<Vec<_>>().join(" ")
}

// Each of [`GATES`] in `tree` that refused, as the first pass says it, all run at once under `env`. A claims refusal a check in flight
// may still answer is none, as the landing waits on it; nor is one whose marks in flight cannot be read.
fn gates(tree: &Path, env: &[(&str, &str)]) -> Vec<String> {
    let at = |g: &str| tree.join("scripts/gates").join(g);
    let there = GATES.into_iter().filter(|g| at(g).is_file());
    let begun: Vec<_> = there
        .map(|g| {
            let mut c = program_in(tree, &at(g), &[], env);
            (g, c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn())
        })
        .collect();
    let mut rows = Vec::new();
    for (g, child) in begun {
        let (code, out, err) =
            crate::ask::outcome(child.and_then(std::process::Child::wait_with_output));
        if code > 0 {
            let flight = l7r_gate_claims::claims::flight_live(tree).ok();
            rows.extend(flight.and_then(|f| gate_row(g, &(out + &err), &f)));
        }
    }
    rows
}

#[cfg(test)]
mod tests;
