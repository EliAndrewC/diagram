// A gate red only in `hooks-test` has its failed suites run again, once and alone, before the red is placed or anything ejected.
// Some suites wait on the wall clock and fail under load, whatever the change; without the second run the lane ejects a sound
// change for one, at the price of a repair and a further gate. No list of known flaky suites is kept: a suite is flaky here only by
// going green alone, on this tree, now.
//
// When ([`alone`]): the attempt's gate was red in `hooks-test` and in nothing else, and its units name a suite (`hooks <guard
// file>`). Whether anything else was red is read from the words of `make done` ([`only_hooks`]), which name every red phase, and
// not from the units. Its `GATE FAILED:` line names that one phase, or, with no such line, it took its stale-stamp path (`make
// done: ...but the hooks stamp is stale ... running make hooks-test first`), which runs the suites over a gate already verified and
// so is red in them alone.
//
// How: `make hooks-test` in the lane's tree, under the lock the batch already holds, its output in
// `attempts/<batch>-<n>-hooks.log`. `SPECIFY_FEATURE` is the feature the landing's own `make` was given, the first of a set of
// several. The hooks runner's own selection runs the failed suites alone: every suite that went green in the gate is stamped at its
// content key and skipped, and no other phase of the gate runs beside them.
//
// - Green: one `flaky` line - `n`, `suites`, `logs` (each suite's kept log, as the gate's `HOOK TESTS FAILED` line names it),
//   `rerun` (this run's file), `tree` (the content that ran: `HEAD^{tree}` of the lane's tree), `again` true - and the same set
//   runs again, whole, as its next attempt. Nothing is placed, halved, ejected or pinned. The attempt is whole, and not a push on
//   the first one's record, because the push rests on the landing's own green `make done` and its stamp, which the red gate did not
//   write; so no other red can ride through. The second gate is short: it reuses each crate's last green result and the hooks stamp
//   the second run just wrote, both keyed by content.
// - Red, but some suite green alone: those suites are filed (`again` false) and the red is read again from the second run's output,
//   its units and verdict those of the suites still red. So a suite that passed alone ejects no change.
// - Red otherwise (every suite red again, or a second run that names no suite or could not run or be written): the red goes on as
//   it was.
//
// The loop ends by content. A set runs again for a flaky suite once on one content of the tree. The suites that passed alone are
// stamped at that content, so the next gate over it skips them. If it is red in `hooks-test` all the same, on a tree that a `flaky`
// line of the batch already names (read from the log, so a resumed batch counts its earlier one), the red is read as a red. A later
// red of this kind on other content - half of a halved set, the rest after an ejection, the set carried onto a moved `origin/main`
// - has a second run of its own.
//
// This is the one red the lane runs again: `halve::LANE_RETRY` is 0, and every other red is read as it stands.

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
// `make hooks-test`'s line for a red job, and its kept log's clause (the Makefile's `hooks-test` recipe; `hookrun.sh`).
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
pub fn alone(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    out: &mut Redden,
) -> Result<bool, String> {
    // each change's tasks named as the landing named them: `<feature>:<task>` in a set of several features
    let mixed = super::mixed(todo);
    let calls = Calls {
        content: git(tree, &["rev-parse", "HEAD^{tree}"]).1.trim().to_owned(),
        make: &|env| rerun(tree, env),
        changes: &|| todo.iter().map(|h| change_of(tree, h, mixed)).collect(),
    };
    alone_on(l, id, (tree, todo), out, &calls)
}

// The second run's command, `make hooks-test` in `tree` under `env`: a function of its own, so that a test can read the command
// without running `make`.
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
    // the feature the landing's own `make` was given (`land`): the first of the set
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
