// A GATE RED ONLY IN `hooks-test` HAS ITS FAILED SUITES RUN AGAIN, ONCE AND ALONE (feature 461 T125; the round arbiter's tooling fix
// on `ask:lane-T82-T94`, 2026-11-28), before the red is placed or anything ejected. WHY: batch 461-10's attempt 2 was red in one
// case of 119, `l7r-guard.sh`'s load-timed `slow: one build tried` (got [0]), which had failed the same way twice that day on trees
// without the batch's change (14:10:51Z, 15:07:41Z); the lane ejected 461 T82/T94 for it - a gate, a second pin and an arbiter's
// round for a test with a wall-clock wait. No list of known-flaky suites (the arbiter's words): a suite is flaky here only by going
// green alone, on this tree, now.
//
// WHEN ([`alone`]): the attempt's gate was red in `hooks-test` and nothing else, and the attempt's units name a suite (`hooks <guard
// file>`). "Nothing else" is read from `make done`'s own words ([`only_hooks`]): its `GATE FAILED:` line naming that one phase (a
// red `static`, `format` or `seeds` writes no unit, so the units alone could not say "only"), or, with no such line, its stale-stamp
// path (`make done: ...but the hooks stamp is stale ... running make hooks-test first`), which runs the suites over a gate already
// verified and so is red in them alone.
//
// HOW: `make hooks-test` in the lane's tree, under the lock the batch already holds, its output `attempts/<batch>-<n>-hooks.log`,
// its `SPECIFY_FEATURE` the set's filing feature's as the landing's was (a set of several features, 461 T101: the first).
// The hooks runner's own selection runs the failed suites alone: every suite that went green in the gate is stamped at its content
// key and skipped, and no other phase of the gate runs beside them.
//
// - GREEN: one `flaky` line - `n`, `suites`, `logs` (each suite's kept log, as the gate's `HOOK TESTS FAILED` line names it),
//   `rerun` (this run's file), `tree` (the content run: the lane's tree's `HEAD^{tree}`), `again` true - and THE SAME SET RUNS
//   AGAIN, WHOLE, as its next attempt, as a set does after its first failed push; nothing is placed, halved, ejected or pinned.
//   WHY the whole attempt and not a push on the first's record: the push rests on the landing's own green `make done` and its
//   stamp, which that attempt's red gate did not write, and nothing here writes a gate's record by hand - so no other red can ride
//   through. The second gate reuses each crate's last green result and the hooks stamp the re-run just wrote (both keyed by
//   content, which the re-carry does not move): batch 462-11's second run over its same one change took 2.0 minutes after a first
//   of 9.0 (`lane.jsonl`, 2026-11-28; one observation, a guide, no bar).
// - RED, some suite green alone: those are filed (`again` false) and the red is read again from the re-run's output - its units
//   and its verdict the suites still red - so a suite that passed alone ejects no change; then FR-004 as before.
// - RED otherwise (every suite red again, a re-run naming no suite, one that could not run or be written): the red goes on as it
//   was, FR-004's.
//
// EVERY SUCH RED HAS ITS ONE RE-RUN, AND THE LOOP ENDS BY CONTENT: a set runs again for a flaky suite once on one content of the
// tree. The suites that passed alone are stamped at that content, so the gate run again over it skips them and cannot be red in
// them; were it red in `hooks-test` all the same, on the tree a `flaky` line of the batch already names (`tree`, read from the log
// so a resumed batch counts its earlier one), the red is read as a red, with no re-run. A later hooks-only red of the batch on
// other content - a halving's half, the rest after an ejection, the set carried onto a moved `origin/main` - has its own re-run.
// This is D6 step 5's "no retry of a flake" set aside for this one red by the arbiter's ruling: `halve::LANE_RETRY` stays 0, and
// every other red is read red at once.

use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::json;

use super::{change_of, features, git, in_tree, spec_of, HandIn, Lane, Redden, ATTEMPTS};
use crate::attribute::{self, Change};
use crate::log;
use crate::place::Place;

// `make done`'s line for a red gate, its red phases after it (the Makefile's `done` recipe).
const GATE: &str = "GATE FAILED:";
// The one phase a re-run answers.
const PHASE: &str = "hooks-test";
// A red suite's unit (`crate::attribute`: `hooks <guard file>`).
const UNIT: &str = "hooks ";
// `make hooks-test`'s line for a red job, and its kept log's clause (the Makefile's `hooks-test` recipe; `hookrun.sh`, 451 T414).
const FAILED: &str = "HOOK TESTS FAILED: ";
const KEPT: &str = "(whole log kept: ";
// `make done`'s line where it runs the suites over a gate already verified (the Makefile's `done` recipe), red in them alone.
const STALE: &str = "the hooks stamp is stale";

// Whether `output`'s gate was red in `hooks-test` and nothing else: its last [`GATE`] line names that phase alone, or it has none
// and took the stale-stamp path ([`STALE`]).
fn only_hooks(output: &str) -> bool {
    output
        .lines()
        .filter_map(|x| x.split_once(GATE))
        .map(|(_, phases)| phases.split(['\u{1b}', '(']).next().map(str::trim) == Some(PHASE))
        .next_back()
        .unwrap_or_else(|| output.contains(STALE))
}

// The kept logs `output` names for the jobs of `suites` (a suite's own job, or its shards `<suite>.<k>`).
fn kept(output: &str, suites: &[String]) -> Vec<String> {
    output
        .lines()
        .filter_map(|x| x.split_once(FAILED))
        .filter_map(|(_, rest)| rest.split_once(KEPT))
        .filter(|(job, _)| {
            let job = job.trim();
            suites.iter().any(|s| {
                job == s
                    || job
                        .strip_prefix(s.as_str())
                        .is_some_and(|k| k.starts_with('.'))
            })
        })
        .map(|(_, log)| log.split(')').next().unwrap_or_default().to_owned())
        .collect()
}

// The red attempt `out` of `todo` in `tree` (the module's doc): true where its failed suites went green alone and the set runs
// again, its `flaky` line written; false where the red goes on, `out` narrowed to the suites still red where some went green.
//
// # Errors
//
// A `flaky` line that could not be written; a set whose filing feature has no spec directory in the tree (`spec_of`).
pub(super) fn alone(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    out: &mut Redden,
) -> Result<bool, String> {
    // each change's tasks named as the landing named them, `<feature>:<task>` in a set of several features (461 T101)
    let mixed = super::mixed(todo);
    let calls = Calls {
        content: git(tree, &["rev-parse", "HEAD^{tree}"]).1.trim().to_owned(),
        make: &|env| rerun(tree, env),
        changes: &|| todo.iter().map(|h| change_of(tree, h, mixed)).collect(),
    };
    alone_on(l, id, (tree, todo), out, &calls)
}

// The re-run's own call (491 T19: a function of its own, so the command it makes is asked of it with no `make` run): `make
// hooks-test` in `tree` under `env`.
fn rerun(tree: &Path, env: &[(&str, &str)]) -> Command {
    in_tree(tree, &["--no-print-directory", PHASE], env)
}

// `make hooks-test` under an environment.
type Make<'a> = dyn Fn(&[(&str, &str)]) -> Command + 'a;

// What [`alone_on`] asks of the tree: the content the set ran on, `make hooks-test` there under an environment, and the set's
// changes as attribution reads them.
struct Calls<'a> {
    content: String,
    make: &'a Make<'a>,
    changes: &'a dyn Fn() -> Vec<Change>,
}

// [`alone`], its calls to the tree `calls`.
fn alone_on(
    l: &Lane,
    id: &str,
    (tree, todo): (&Path, &[&HandIn]),
    out: &mut Redden,
    calls: &Calls,
) -> Result<bool, String> {
    let output = std::fs::read_to_string(&out.attempt).unwrap_or_default();
    let suites: Vec<String> = out
        .units
        .iter()
        .filter_map(|u| u.strip_prefix(UNIT))
        .map(str::to_owned)
        .collect();
    let content = calls.content.as_str();
    let retried = log::read(l.common).iter().any(|x| {
        x["event"] == "flaky" && x["batch"] == id && x["again"] == true && x["tree"] == content
    });
    if !only_hooks(&output) || suites.is_empty() || retried {
        return Ok(false);
    }
    let rerun = l
        .common
        .join(log::DIR)
        .join(ATTEMPTS)
        .join(format!("{id}-{}-hooks.log", out.n));
    let Ok((file, err)) = std::fs::File::create(&rerun).and_then(|f| Ok((f.try_clone()?, f)))
    else {
        return Ok(false);
    };
    // the filing feature's, as the landing's own `make` was given it (`land`, 461 T101): the first feature of the set
    let features = features(todo);
    let spec = spec_of(tree, id, features.first().map_or("", String::as_str))?;
    let spec_dir = l7r_gate_core::spec_dir::rel(tree, &spec);
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", id),
    ];
    let green = (calls.make)(&env)
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(err))
        .status()
        .is_ok_and(|s| s.success());
    let at = rerun.to_string_lossy().into_owned();
    let line = |suites: &[String], again: bool| json!({"batch": id, "n": out.n, "suites": suites, "logs": kept(&output, suites), "rerun": at, "tree": content, "again": again});
    if green {
        l.append("flaky", &line(&suites, true))?;
        return Ok(true);
    }
    let reds = attribute::reds(
        &[],
        ("", ""),
        &Place::read(tree, &[]),
        &std::fs::read_to_string(&rerun).unwrap_or_default(),
    );
    let still: Vec<String> = reds.iter().map(|r| r.unit.clone()).collect();
    let passed: Vec<String> = suites
        .into_iter()
        .filter(|s| !still.contains(&format!("{UNIT}{s}")))
        .collect();
    if reds.is_empty() || passed.is_empty() {
        return Ok(false);
    }
    l.append("flaky", &line(&passed, false))?;
    let changes = (calls.changes)();
    out.verdict = attribute::attribute(&reds, &changes);
    out.one_pass = super::fixup::one_pass(&reds);
    out.own = super::fixup::own(l, id, tree, &reds, &changes);
    out.stray = super::fixup::stray(&reds, &changes);
    out.units = still;
    Ok(false)
}

#[cfg(test)]
mod tests;
