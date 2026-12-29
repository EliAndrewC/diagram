// Every change a refusal names, ejected in one attempt. Once a refused attempt's named changes are ejected and the candidate is
// formed again without them, that candidate is asked at once, by its own launcher, for the rows the push checks (`push-checks
// --every`, in `land_run`'s `push_rows` words), and then for the first pass's other gates that refuse a change ([`GATES`]). Each
// change they name is ejected as the attempt's were (`red/bisect/rows.rs`), or held out where they name it for a wait, until they name none; then the next
// attempt runs. A first-pass hold is followed the same way.
//
// An ejection can bring to light a refusal that the ejected change hid, such as a plan line that names a page only that change
// added. Left to the next attempt, each one costs up to ten minutes past the gate's build, where the push's rows alone take about a
// minute and a half and the other gates about as long again.
//
// `review-gate.sh` is not asked: on a loaded machine it ran past 160 seconds where each of the other gates took 64 at most, and it
// had never refused an attempt after an ejection when these gates were chosen. The next attempt asks it.
//
// The rows are never asked of an older build: the launcher builds the candidate's gate where it is stale. The refused candidate's
// build could hold a rule that the ejected change added, and would blame an innocent change for it.
//
// Only a row naming a change acts here. Rows naming none, a row over the fix-up's own delta, a run that could not start and a build
// that failed are left to the next attempt, which reads them (`read_refusal`: the fix-up, the stop, the stale snapshot). Where any
// row is over the fix-up's own delta, every row is left to it.

use std::path::Path;

use karo_gate_land_run::{gate_row, push_row, push_rows};
use karo_gate_lane_batch::run::fixup::head::Lint;
use karo_project::listed::LANDING;
use serde_json::json;

use super::super::{
    attempt_named, change_of, fixup, last_wrote, short, HandIn, LandArgs, Lane, Redden,
};
use super::red::{bisect::rows, Out, Snap};
use super::Held;
use crate::ask::program_in;
use crate::attribute::{self, Change, Refusal, Verdict};
use crate::place::Place;

// The lane log's event of the rows asked again: `batch`, `n` (the refused attempt), `set`, `red` (the rows' units), `minutes`, `attempt`. Of a
// prefix asked before a change they name (`red/bisect/rows.rs`): `prefix`, `k`, `target` and `code` in place of the set and the units.
pub(super) const ROWS_AGAIN: &str = "rows-again";
// The first pass's gates asked beside the rows, scripts beside the launcher (the module's doc says which is left out).
const GATES: [&str; 3] = ["claims-gate.sh", "plan-gate.sh", "entry-gate.sh"];
// A refused first pass's opening, as `make land` prints it and `attribute` reads it.
const REFUSED: &str =
    "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:";

// What the rows asked again came to.
#[derive(Debug, PartialEq)]
pub(super) enum Again {
    // They name no change to take out, or no launcher serves the tree: the next attempt runs.
    Clear,
    // The changes they name, ejected.
    Ejected(Out),
    // The changes they hold for a wait, by their indices, and the hold.
    Waits(Vec<usize>, Held),
}

// The changes of `todo` the rows name over the candidate in `s`'s tree, ejected or to be held out (the module's doc), attempt `n` the
// refused one and `fix` the batch's fix-up.
//
// # Errors
//
// The rows' file or the log's line that could not be written, or an ejection's own.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.refused_changes_ejected_together
pub(super) fn eject(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    (n, fix): (usize, Option<&str>),
) -> Result<Again, String> {
    let launcher = karo_os::kept_build::launcher(s.tree);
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
    // a failing line's file is its last writer's alone, as an attempt's is
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let changes = last_wrote::narrowed(s.tree, &reds, &changes, &shas);
    match attribute::refusal(&reds, &changes) {
        Refusal::Named(named) => {
            let r = Redden {
                n,
                attempt: at,
                units,
                reds,
                one_pass: Vec::new(),
                verdict: Verdict::Unplaced,
                review: Vec::new(),
                own: Vec::new(),
                stray: Verdict::Unplaced,
                lint: Lint::default(),
            };
            rows::refused(l, s, todo, &r, &named, fix).map(Again::Ejected)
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
        karo_gate_core::spec_dir::rel(s.tree, &args.spec),
        ticks(args),
    );
    let env = [
        ("SPECIFY_FEATURE", args.spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("KARO_LANE_BATCH", s.id),
        ("KARO_LAND_TICKS", ticks.as_str()),
    ];
    let mut cmd = program_in(s.tree, launcher, &push_rows(&root), &env);
    let run = karo_os::spawn::output(karo_os::kept_build::serve(&mut cmd, s.tree));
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
    let at = |g: &str| karo_os::kept_build::script(tree, &format!("scripts/gates/{g}"));
    let there = GATES.into_iter().filter(|g| at(g).is_file());
    let begun: Vec<_> = there
        .map(|g| {
            let mut c = program_in(tree, &at(g), &[], env);
            karo_os::kept_build::serve(&mut c, tree);
            (g, karo_os::spawn::started(&mut c))
        })
        .collect();
    let mut rows = Vec::new();
    for (g, child) in begun {
        let (code, out, err) = crate::ask::outcome(child.and_then(karo_os::spawn::Started::ended));
        if code > 0 {
            let flight = karo_os::listed::told(tree, (LANDING, "claims-in-flight"), "").ok();
            // no list of claims, none in flight
            let flight = flight.map(Option::unwrap_or_default);
            let flight = flight.map(|said| said.lines().map(str::to_owned).collect::<Vec<_>>());
            rows.extend(flight.and_then(|f| gate_row(g, &(out + &err), &f)));
        }
    }
    rows
}

#[cfg(test)]
mod tests;
