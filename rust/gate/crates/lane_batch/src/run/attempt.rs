// THE ATTEMPT (feature 461 T14, step 3 of the module's doc; moved out of `run.rs` by 468 T18 at the 1,000-line bar): `make land` run
// in the lane's tree over a set - its own attempt file, its `run` line and its `push` line - the gate read as it runs (468 T18,
// [`super::stream`]), and a red attempt's refusal read for the road it takes.

use super::{
    again, attribute, before_push, change_of, disk_floor, fixup, gate_lock, git, in_tree, json,
    last_wrote, log, log_path_in, now_stamp, on_origin, repeat, short, spec_of, spec_taken, stream,
    ticked, unowned, Attempt, Change, Command, HandIn, Lane, Path, PathBuf, Redden, Refusal,
    SystemTime, ATTEMPTS, PUSH_FAILED,
};
use crate::place::Place;

// The landing's `NOTE=`: the subjects of `shas` in `tree`, and the batch `id`.
#[must_use]
pub fn note_of(tree: &Path, id: &str, shas: &[&str]) -> String {
    let mut args = vec!["log", "--no-walk=unsorted", "--format=%s"];
    args.extend(shas.iter().copied());
    note(id, &git(tree, &args).1)
}

// [`note_of`], `subjects` one a line.
fn note(id: &str, subjects: &str) -> String {
    let subjects: Vec<&str> = subjects.lines().collect();
    format!(
        "NOTE={} - landed by the lane, batch {id}",
        subjects.join("; ")
    )
}

// Attempt `n`'s own file of batch `id`, created: its path and two handles on it, the landing's stdout and stderr.
pub fn attempt_file(
    l: &Lane,
    id: &str,
    n: usize,
) -> Result<(PathBuf, std::fs::File, std::fs::File), String> {
    attempt_named(l, &format!("{id}-{n}.log"))
}

// The attempts directory's file `name`, created, as [`attempt_file`] - for a gate whose file is named otherwise (468 T224: the gate
// beside a fix-up's check, `snapshot::review::beside_gate`).
pub fn attempt_named(
    l: &Lane,
    name: &str,
) -> Result<(PathBuf, std::fs::File, std::fs::File), String> {
    // 477 T751: the wind-down's safe point, before any gate starts
    super::park::before(l, "a gate attempt")?;
    let attempt = l.common.join(log::DIR).join(ATTEMPTS).join(name);
    let (file, err) = std::fs::create_dir_all(attempt.parent().unwrap_or(l.common))
        .and_then(|()| std::fs::File::create(&attempt))
        .and_then(|f| Ok((f.try_clone()?, f)))
        .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    Ok((attempt, file, err))
}

// The round arbiter's ask of a batch past its bar ([`repeat::guard`]): `make arbiter-ask` in `tree` under `spec`, its output kept beside
// the attempt's log `kept`.
fn bar_asker<'a>(
    tree: &'a Path,
    spec: &'a str,
    kept: &'a str,
) -> impl Fn(&str, &str, &str) -> String + 'a {
    move |subject, why, files| crate::ask::ask_in(tree, spec, subject, why, files, kept)
}

// Step 3: `make land` in `tree` over `todo`, attempt `n`; its `run` line, and its `push` line where it pushed, or where its push
// failed after a green gate (`"failed": true`, 461 T19: no red to read, so no attribution); a red attempt read against the gate's
// record (`attribute`, T15) and handed back for its ejection. `took`: the `n` of the green gate beside the review it stands on, named
// on its `run` line (468 T215).
pub fn land(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    (n, halving): (usize, bool),
    took: Option<u64>,
) -> Result<Attempt, String> {
    // the run's own minutes, from here: the batch's are their sum (`ended_batch`, 461 T99)
    let began = (l.now)();
    let args = LandArgs::of(tree, id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    // 499 T36: a set refused before on the same content is not run again, nor a batch past its bar ([`repeat`])
    let content = repeat::content(tree);
    let kept = l
        .common
        .join(log::DIR)
        .join(ATTEMPTS)
        .join(format!("{id}-{n}.log"));
    let kept = kept.to_string_lossy();
    let asker = bar_asker(tree, spec, &kept);
    repeat::guard(l, id, n, (&shas, &content), &asker)?;
    let (attempt, file, err) = attempt_file(l, id, n)?;
    let t0 = now_stamp(SystemTime::now());
    // the gate read as it runs (468 T18, [`stream`]): a red one pass fixes owes the batch's fix-up before the attempt ends
    let watch = stream::Watch {
        id,
        tree,
        todo,
        n,
        halving,
        attempt: &attempt,
        t0: &t0,
        spec,
        mixed,
        also: &[],
        beside: false,
    };
    // every attempt told its own, and a fix-up's what it keeps (468 T19, `fixup/across.rs`)
    let told = fixup::across::told(l, id, tree, &shas, n);
    let env: Vec<(&str, &str)> = told.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let status = args
        .command(tree, id, &env)
        .stdout(file)
        .stderr(err)
        .spawn()
        .and_then(|child| stream::wait(l, &watch, child));
    let t1 = now_stamp(SystemTime::now());
    // a make that cannot be started, or one killed, is exit -1: no change's fault, so nothing is ejected - the runner stops, the batch
    // open
    let code = status.map_or(-1, |s| s.code().unwrap_or(-1));
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let at = attempt.to_string_lossy().into_owned();
    let pushed = code == 0 || on_origin(tree, &shas, &log::read(l.common));
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let reds = || {
        let t = (t0.as_str(), t1.as_str());
        reds_of(l, (id, tree), todo, (spec, mixed), t, &output, (n, &at))
    };
    let ended = Ended {
        n,
        halving,
        took,
        code,
        minutes,
        pushed,
        output: &output,
        at: &at,
        content: &content,
        reds: &reds,
    };
    ended_as(l, (id, tree), &shas, &ended)
}

// An attempt's `make land` as it ended: its number, a halving under way, the green gate it stood on, its exit, its minutes, its set on
// `origin/main`, what it printed, its file, and its reds' reading, asked of a red alone.
struct Ended<'a> {
    n: usize,
    halving: bool,
    took: Option<u64>,
    code: i32,
    minutes: f64,
    pushed: bool,
    output: &'a str,
    at: &'a str,
    // the candidate's content, named on a red's `run` line (499 T36, [`repeat`])
    content: &'a str,
    reds: &'a dyn Fn() -> (Redden, Refusal),
}

// What an attempt's end is.
#[derive(Debug, PartialEq, Eq)]
enum Came<'a> {
    Pushed,
    // its gate green, its push failed: the landing's line
    PushFailed(&'a str),
    // refused before it judged anything
    Stop(Stop<'a>),
    // no exit code: it could not start, or was killed
    Killed,
    Red,
}

// The end of a `make land` of exit `code`, its set on `origin/main` (`pushed`) or not, that printed `output`.
fn came(code: i32, pushed: bool, output: &str) -> Came<'_> {
    if pushed {
        return Came::Pushed;
    }
    if code == -1 {
        return Came::Killed;
    }
    if let Some(line) = output.lines().find(|x| x.contains(PUSH_FAILED)) {
        return Came::PushFailed(line.trim());
    }
    // the gate lock's refusal and the disk floor's are no red: read before the reds, which they would leave placed on no change
    stop_of(output).map_or(Came::Red, Came::Stop)
}

// The attempt `e` over the changes `shas`: its `run` line, its `push` line, and the road its end takes.
fn ended_as(
    l: &Lane,
    (id, tree): (&str, &Path),
    shas: &[&str],
    e: &Ended,
) -> Result<Attempt, String> {
    let (n, code, at) = (e.n, e.code, e.at);
    let set: Vec<String> = shas.iter().map(|s| short(s)).collect();
    let came = came(code, e.pushed, e.output);
    let red = (came == Came::Red).then(|| (e.reds)());
    let units = red.as_ref().map_or(Vec::new(), |(r, _)| r.units.clone());
    let mut line = json!({"batch": id, "n": n, "set": set, "code": code, "minutes": e.minutes, "attempt": at, "red": units});
    // the green gate beside the review this run stood on, `make land` on its stamp (468 T215, `review::TOOK`)
    if let Some(b) = e.took {
        line[crate::lines::TOOK] = json!(b);
    }
    if came == Came::Red && !e.content.is_empty() {
        line[repeat::CONTENT] = json!(e.content);
    }
    l.append("run", &line)?;
    if let Some((redden, refused)) = red {
        return read_refusal(l, (id, tree), (n, e.halving), e.output, refused, redden);
    }
    match came {
        Came::Pushed => {
            l.append("push", &json!({"batch": id, "set": set, "code": code}))?;
            Ok(Attempt::Pushed)
        }
        Came::PushFailed(line) => {
            let fields = json!({"batch": id, "set": set, "code": code, "failed": true});
            l.append("push", &fields)?;
            Ok(Attempt::PushFailed {
                line: line.to_owned(),
                attempt: at.to_owned(),
            })
        }
        Came::Stop(stop) => stopped_by(l, (id, tree), n, &stop, at),
        Came::Killed | Came::Red => stopped(
            l,
            id,
            format!("lane: batch {id}: make land ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"),
        ),
    }
}

// A GATE REFUSED BEFORE IT JUDGED ANYTHING, no change's red: by the tree's gate lock (464 T88, [`gate_lock`]) or the build cache's
// disk floor (477 T664 r604, [`disk_floor`]), each with its line.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop<'a> {
    Lock(&'a str),
    Floor(&'a str),
}

// The refusal a gate's `output` holds, the lock's first.
pub fn stop_of(output: &str) -> Option<Stop<'_>> {
    let floor = || disk_floor::refusal(output).map(Stop::Floor);
    gate_lock::refusal(output).map(Stop::Lock).or_else(floor)
}

// Attempt `n` (its file `at`) of batch `id` so refused: the lock's holder waited out, the attempt run again; at the floor, run
// again where free trees past the builder count gave space (494 T61), else the runner stopped, the batch open.
pub fn stopped_by(
    l: &Lane,
    (id, tree): (&str, &Path),
    n: usize,
    stop: &Stop,
    at: &str,
) -> Result<Attempt, String> {
    let waited = match stop {
        Stop::Lock(line) => gate_lock::wait(l, id, n, tree, line, at),
        Stop::Floor(line) => disk_floor::freed(l, id, n, line, at),
    };
    waited.and(Ok(Attempt::Waited))
}

// A red attempt `n` (its file `at`) of batch `id` read against the gate's record over `t`, its span (`attribute`, T15): its
// `Redden` for its ejection and its first-pass refusal.
fn reds_of(
    l: &Lane,
    (id, tree): (&str, &Path),
    todo: &[&HandIn],
    (spec, mixed): (&str, bool),
    t: (&str, &str),
    output: &str,
    (n, at): (usize, &str),
) -> (Redden, Refusal) {
    let events = log::lines_of(&log_path_in(tree, spec, l.env));
    // a hooks-test killed before its summary still names its red suites (501 T77)
    let output = &format!("{output}{}", stream::hook_reds(l.common, (id, n), t.0));
    let reds = attribute::reds(&events, t, &Place::read(tree, &events), output);
    let changes: Vec<Change> = todo.iter().map(|h| change_of(tree, h, mixed)).collect();
    let mut redden = Redden {
        n,
        attempt: at.to_owned(),
        units: reds.iter().map(|r| r.unit.clone()).collect(),
        one_pass: fixup::one_pass(&reds),
        verdict: attribute::attribute(&reds, &changes),
        review: Vec::new(),
        own: fixup::own(l, id, tree, &reds, &changes),
        stray: fixup::stray(&reds, &changes),
        lint: fixup::head::of(&reds),
    };
    fixup::not_whole(&mut redden.units, &mut redden.one_pass, &reds, output);
    // a failing line's file is its last writer's alone (494 T74)
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let changes = last_wrote::narrowed(tree, &reds, &changes, &shas);
    (redden, attribute::refusal(&reds, &changes))
}

// `make land`'s arguments over `todo`, as step 3 runs it in `tree` (and the snapshot's gated attempt its first pass, 464 T67).
pub struct LandArgs {
    // The filing feature's spec directory's name: every feature of the set has its spec directory in the tree, asked before
    // anything runs; the first is the filing feature.
    pub spec: String,
    // The set holds several features' changes (461 T101).
    pub mixed: bool,
    pub f_arg: String,
    pub t_arg: String,
    pub note: String,
}

impl LandArgs {
    pub fn of(tree: &Path, id: &str, todo: &[&HandIn]) -> Result<Self, String> {
        // the features and tasks it ticks, each hand-in's its message completes (461 T250): the first feature is the filing one
        let (features, mixed, tasks) = ticked(tree, todo);
        let specs = features
            .iter()
            .map(|f| spec_of(tree, id, f))
            .collect::<Result<Vec<_>, _>>()?;
        let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
        Ok(Self {
            spec: specs.into_iter().next().unwrap_or_default(),
            mixed,
            f_arg: format!("F={}", features.join(" ")),
            t_arg: format!("T={}", tasks.join(" ")),
            note: note_of(tree, id, &shas),
        })
    }

    // `make land` in `tree` for batch `id`, its environment the module's doc's and `more`.
    #[must_use]
    pub fn command(&self, tree: &Path, id: &str, more: &[(&str, &str)]) -> Command {
        let spec_dir = l7r_gate_core::spec_dir::rel(tree, &self.spec);
        let mut env = vec![
            ("SPECIFY_FEATURE", self.spec.as_str()),
            ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
            ("L7R_LANE_BATCH", id),
            ("L7R_LAND_ALONE", "1"),
            ("SYNC_BACKUP", "off"),
        ];
        env.extend(more.iter().copied());
        let args = [
            "--no-print-directory",
            "land",
            &self.f_arg,
            &self.t_arg,
            &self.note,
        ];
        in_tree(tree, &args, &env)
    }
}

// A red attempt's first-pass refusal and its landing's output read for the road it takes (the module's doc, 461 T15, T109): the
// runner stopped, a hold's wait, a refusal routed, or a red for its ejection.
pub fn read_refusal(
    l: &Lane,
    (id, tree): (&str, &Path),
    (n, halving): (usize, bool),
    output: &str,
    refused: Refusal,
    red: Redden,
) -> Result<Attempt, String> {
    let at = red.attempt.clone();
    // THE FIX-UP OWED WHILE THE GATE RAN (468 T18, [`stream`]) answers the attempt, whatever its rows: read as its red, which waits
    if fixup::early_at(l.common, id, n, &at).is_some() {
        return Ok(Attempt::Red(red));
    }
    // THE STAMP STILL REFUSING AFTER GREEN GATES IS THE LANE'S OWN RED (468 T218, [`again::stamp_refused`]): never halved or ejected
    let stamp: Vec<&str> = red
        .units
        .iter()
        .filter_map(|u| u.strip_prefix(attribute::STAMP_UNIT))
        .map(str::trim)
        .collect();
    if !stamp.is_empty() {
        return again::stamp_refused(l, id, n, &stamp, &at);
    }
    // THE CLAIMS ROUND'S STOP AFTER GREEN GATES IS THE SESSION'S (477 T239, [`again::claims_stopped`]): never halved or bisected
    if let Some(line) = output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with(l7r_gate_land_run::CLAIMS_STOPPED))
    {
        return again::claims_stopped(l, id, n, line, &at);
    }
    // A FIRST-PASS ROW OVER THE FIX-UP'S OWN DELTA IS THE FIX-UP'S (461 T168, `fixup`'s doc): read as its red, which drops it and runs
    // the set again (`red::red`), before any row is routed to a change or stops the runner
    if !matches!(refused, Refusal::None)
        && red.own.iter().any(|u| u.starts_with(attribute::ROW_UNIT))
    {
        return Ok(Attempt::Red(red));
    }
    // A FIRST-PASS REFUSAL NAMING NO CHANGE EJECTS NOTHING (461 T15's plan review, round 1): a lock or an owed round is no change's
    // fault and refuses their repairs again - and every half a halving ran, so halving it would eject every change one by one (461
    // T24) - so the runner stops with the batch open, as at exit -1; a hold waits, and a refusal whose rows name changes routes them
    // (461 T109, below); a split's part refused on rows naming files is that part's red (499 T35, [`unowned`])
    if let Refusal::Unnamed(rows) = &refused {
        // ... but a spec or archive row `staging` has fixed since the snapshot is taken from it, the attempt run again (465 T11)
        if spec_taken::took(l, id, tree, rows)? {
            return Ok(Attempt::Again);
        }
        // ... and a bisection's prefix refused on a spec row a later commit of the batch fixed is no red of it: read as a refusal
        // naming no change, which the bisection gates alone and never pushes (465 T16, lane-53's finding f88)
        if spec_taken::fixed_later(l, id, tree, rows) {
            return Ok(Attempt::Refused(red, Vec::new()));
        }
        // ... and a refusal a fix-up can fix is the batch's one fix-up's (462 T627, [`fixup::refused`])
        if !halving && fixup::refused(l, id, rows, &red) {
            return Ok(Attempt::Red(red));
        }
        // ... and one on files no change holds ends a snapshot batch, naming each and its owner (468 T11, [`unowned`]); a split's part
        // is red (499 T35); else it stops
        let read = unowned::read(l, (id, tree), (n, halving), rows, (output, &at))?;
        return Ok(read.unwrap_or(Attempt::Red(red)));
    }
    // A HOLD IS A WAIT (461 T109): the changes it holds wait for the task holding them to land, the rest run again
    if let Refusal::Held {
        rows,
        commands,
        waiting,
    } = refused
    {
        return Ok(Attempt::Held {
            waiting,
            rows,
            commands,
            attempt: at,
        });
    }
    // A REFUSAL BEFORE THE PUSH IS BOOKKEEPING (461 T109, T117; the round arbiter's ruling on `ask:lane-T301`): its gate ran green, so
    // it is no change's red - never halved, ejected or pinned; the ledger row's is run again once on main taken anew, any other stops
    // the runner with the batch open ([`again`])
    if let Some(line) = output.lines().find(|x| before_push(x)) {
        return again::before_ticks(l, id, n, line.trim(), &at);
    }
    // A FIRST-PASS ROW NAMING ITS CHANGE IS ROUTED, NOT RED (461 T109; the round arbiter's ruling on `ask:lane-T301`, batch 462-10's
    // r15): each change any row names ejected `refusal` with those rows whole, their commands its builder's answer - never halved,
    // never a pin; a row naming several changes routes each (the algorithmically easier route: a refusal is no judgment of the
    // code, and a change it names wrongly answers it by handing in again, at no pin)
    if let Refusal::Named(named) = refused {
        return Ok(Attempt::Refused(red, named));
    }
    Ok(Attempt::Red(red))
}

// The runner stopped with batch `id` open: its own `owed` line, `"stopped": true` so no death line follows it (`wake::dead`), and
// the line as the step's error.
pub fn stopped<T>(l: &Lane, id: &str, line: String) -> Result<T, String> {
    let line = said(l, line);
    l.append(
        "owed",
        &json!({"batch": id, crate::lines::STOPPED: true, "line": line}),
    )?;
    Err(line)
}

// How a stop's line says what the runner left (461 T15): the runner stopped, the batch open.
pub const OPEN: &str = "the runner stopped, the batch open";
// How it says it where the runner parks the batch and lives on (499 T88): at `run-dispatch` `runner` a failed step parks the batch
// (`lane_runner/src/runner/parked.rs`, 499 T39), so a line that said the runner stopped told the session to start one that lives.
pub const PARKED_OPEN: &str = "the batch parked, the runner on and builders still dispatched";

// A stop's `line` as the runner of `l` says it: [`OPEN`] read [`PARKED_OPEN`] where it parks the batch (499 T88), as written.
#[must_use]
pub fn said(l: &Lane, line: String) -> String {
    if l7r_lane::tiers::run_dispatches(l.common) {
        line.replace(OPEN, PARKED_OPEN)
    } else {
        line
    }
}

#[cfg(test)]
mod tests;
