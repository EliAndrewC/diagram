// An attempt (step 3 of the opening comment of `run.rs`): `make land` run in the lane's tree over a set, with its own attempt file,
// its `run` line and its `push` line. The gate is read as it runs ([`super::stream`]), and a red attempt's refusal is read for the
// road it takes ([`read_refusal`]).

use super::{
    again, attribute, before_push, change_of, disk_floor, fixup, gate_lock, git, in_tree, json,
    last_wrote, log, log_path_in, now_stamp, on_origin, repeat, short, spec_of, spec_taken, stream,
    ticked, unowned, Attempt, Change, Command, HandIn, Lane, Path, PathBuf, Redden, Refusal,
    SystemTime, ATTEMPTS, PUSH_FAILED,
};
use crate::drive;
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

// The attempts directory's file `name`, created, as [`attempt_file`], for a gate whose file is named otherwise, such as the gate
// run beside a fix-up's check (`snapshot::review::beside_gate`).
pub fn attempt_named(
    l: &Lane,
    name: &str,
) -> Result<(PathBuf, std::fs::File, std::fs::File), String> {
    // a hold that winds the lane down parks the batch here, before any gate starts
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

// Step 3: `make land` in `tree` over `todo`, attempt `n`. Its `run` line is written, and its `push` line where it pushed or where
// its push failed after a green gate (`"failed": true`; there is no red to read then, so no attribution). A red attempt is read
// against the gate's record (`attribute`) and handed back for its ejection. `took` is the `n` of the green gate beside the review
// that this attempt stands on, named on its `run` line.
pub fn land(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    (n, halving): (usize, bool),
    took: Option<u64>,
) -> Result<Attempt, String> {
    // the run's own minutes count from here; the batch's are their sum (`ended_batch`)
    let began = (l.now)();
    let args = LandArgs::of(tree, id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    // a set refused before on the same content is not run again, nor a batch past its bar ([`repeat`])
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
    // the gate is read as it runs ([`stream`]): a red that one pass fixes owes the batch's fix-up before the attempt ends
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
    // every attempt is told its own name, and a fix-up's what it keeps (`fixup/across.rs`)
    let told = fixup::across::told(l, id, tree, &shas, n);
    let env: Vec<(&str, &str)> = told.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let run = args.command(tree, id, &env);
    let status = crate::ask::ran(run, (file, err), |child| stream::wait(l, &watch, child));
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
    // the candidate's content, named on a red's `run` line ([`repeat`])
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
    // the green gate run beside the review, on whose stamp this `make land` stood (`review::TOOK`)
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

// A gate refused before it judged anything, which is no change's red: by the tree's gate lock ([`gate_lock`]) or by the disk floor
// of the build cache ([`disk_floor`]), each with its line.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop<'a> {
    Lock(&'a str),
    Floor(&'a str),
    // the external drive went away under it ([`drive`]): its folder is on the laptop's by now
    Drive(&'a str),
}

// The `why` of the `again` line a gate run again on the laptop's drive writes.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
pub const DRIVE: &str = "drive";

// The refusal a gate's `output` holds, the lock's first.
pub fn stop_of(output: &str) -> Option<Stop<'_>> {
    let floor = || disk_floor::refusal(output).map(Stop::Floor);
    let drive = || drive::refusal(output).map(Stop::Drive);
    let stop = gate_lock::refusal(output).map(Stop::Lock);
    stop.or_else(floor).or_else(drive)
}

// What follows where attempt `n` (its file `at`) of batch `id` is so refused. For the lock, its holder is waited out and the
// attempt run again. At the floor, it runs again where freeing the trees past the builder count gave space, else the runner stops
// with the batch open.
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
        Stop::Drive(line) => l.append(
            "again",
            &json!({"batch": id, "n": n, "why": DRIVE, "line": line, "attempt": at}),
        ),
    };
    waited.and(Ok(Attempt::Waited))
}

// A red attempt `n` (its file `at`) of batch `id` read against the gate's record over `t`, its span (`attribute`): its `Redden` for
// its ejection and its first-pass refusal.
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
    // a hooks-test killed before its summary still names its red suites
    let output = &format!("{output}{}", stream::hook_reds(l.common, (id, n), t.0));
    let reds = attribute::reds(&events, t, &Place::read(tree, &events), output);
    let changes: Vec<Change> = todo.iter().map(|h| change_of(tree, h, mixed)).collect();
    let mut redden = Redden {
        n,
        attempt: at.to_owned(),
        units: reds.iter().map(|r| r.unit.clone()).collect(),
        reds: reds.clone(),
        one_pass: fixup::one_pass(&reds),
        verdict: attribute::attribute(&reds, &changes),
        review: Vec::new(),
        own: fixup::own(l, id, tree, &reds, &changes),
        stray: fixup::stray(&reds, &changes),
        lint: fixup::head::of(&reds),
    };
    fixup::not_whole(&mut redden.units, &mut redden.one_pass, &reds, output);
    // a failing line is blamed on the last writer of its file alone
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let changes = last_wrote::narrowed(tree, &reds, &changes, &shas);
    (redden, attribute::refusal(&reds, &changes))
}

// `make land`'s arguments over `todo`, as step 3 runs it in `tree`; the snapshot's gated attempt runs its first pass with them too.
pub struct LandArgs {
    // The filing feature's spec directory's name: every feature of the set has its spec directory in the tree, asked before
    // anything runs; the first is the filing feature.
    pub spec: String,
    // The set holds several features' changes.
    pub mixed: bool,
    pub f_arg: String,
    pub t_arg: String,
    pub note: String,
}

impl LandArgs {
    pub fn of(tree: &Path, id: &str, todo: &[&HandIn]) -> Result<Self, String> {
        // the features and the tasks that each hand-in's message completes; the first feature is the filing one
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

    // `make land` in `tree` for batch `id`, its environment that of `run.rs`'s opening comment and `more`.
    #[must_use]
    pub fn command(&self, tree: &Path, id: &str, more: &[(&str, &str)]) -> Command {
        let spec_dir = karo_gate_core::spec_dir::rel(tree, &self.spec);
        let mut env = vec![
            ("SPECIFY_FEATURE", self.spec.as_str()),
            ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
            ("KARO_LANE_BATCH", id),
            ("KARO_LAND_ALONE", "1"),
            // PROCESS: UNLANDED_WORK_BACKED_UP.off_in_tool_trees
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

// A red attempt's first-pass refusal and its landing's output read for the road it takes: the runner stopped, a hold's wait, a
// refusal routed to its changes, or a red for its ejection.
pub fn read_refusal(
    l: &Lane,
    (id, tree): (&str, &Path),
    (n, halving): (usize, bool),
    output: &str,
    refused: Refusal,
    red: Redden,
) -> Result<Attempt, String> {
    let at = red.attempt.clone();
    // a fix-up owed while the gate ran ([`stream`]) answers the attempt, whatever its rows say: it is read as a red, which waits
    // for that fix-up
    if fixup::early_at(l.common, id, n, &at).is_some() {
        return Ok(Attempt::Red(red));
    }
    // the stamp still refusing after green gates is the lane's own red ([`again::stamp_refused`]), so never halved or ejected
    let stamp: Vec<&str> = red
        .units
        .iter()
        .filter_map(|u| u.strip_prefix(attribute::STAMP_UNIT))
        .map(str::trim)
        .collect();
    if !stamp.is_empty() {
        return again::stamp_refused(l, id, n, &stamp, &at);
    }
    // the claims round's stop after green gates is the session's to answer ([`again::claims_stopped`]), so never halved or bisected
    if let Some(line) = output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with(karo_gate_land_run::CLAIMS_STOPPED))
    {
        return again::claims_stopped(l, id, n, line, &at);
    }
    // a first-pass row over the fix-up's own delta is the fix-up's: it is read as its red, which drops the fix-up and runs the set
    // again (`red::red`), before any row is routed to a change or stops the runner
    if !matches!(refused, Refusal::None)
        && red.own.iter().any(|u| u.starts_with(attribute::ROW_UNIT))
    {
        return Ok(Attempt::Red(red));
    }
    // A first-pass refusal that names no change ejects nothing. A lock or an owed round is no change's fault, and it would refuse
    // their repairs again, and every half of a halving, which would so eject every change one by one. Such a refusal stops the
    // runner with the batch open, as a `make` with no exit code does, except in the cases below.
    if let Refusal::Unnamed(rows) = &refused {
        // a spec or archive row that `staging` has fixed since the snapshot is taken from it, and the attempt runs again
        if spec_taken::took(l, id, tree, rows)? {
            return Ok(Attempt::Again);
        }
        // a bisection's prefix refused on a spec row that a later commit of the batch fixed is no red of it: it is read as a
        // refusal naming no change, which the bisection gates alone and never pushes
        if spec_taken::fixed_later(l, id, tree, rows) {
            return Ok(Attempt::Refused(red, Vec::new()));
        }
        // a refusal that a fix-up can fix is the batch's one fix-up's ([`fixup::refused`])
        if !halving && fixup::refused(l, id, rows, &red) {
            return Ok(Attempt::Red(red));
        }
        // what is left is [`unowned`]'s: a snapshot batch ends, each file and its owner named, or waits on `develop`, a split part
        // refused on files is red, and anything else stops the runner
        let read = unowned::read(l, (id, tree), (n, halving), rows, (output, &at))?;
        return Ok(read.unwrap_or(Attempt::Red(red)));
    }
    // a hold is a wait: the changes it holds wait for the task that holds them to land, and the rest run again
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
    // A refusal before the push comes after a green gate, so it is no change's red and is never halved, ejected or pinned. The
    // ledger row's is run again once on main taken anew; any other stops the runner with the batch open ([`again`]).
    if let Some(line) = output.lines().find(|x| before_push(x)) {
        return again::before_ticks(l, id, n, line.trim(), &at);
    }
    // A first-pass row that names its change is routed and is no red: each change that any row names is ejected (`why` `refusal`)
    // with those rows whole, whose commands are its builder's answer. It is never halved and never a pin. A row that names several
    // changes routes each, the algorithmically easier route: a refusal is no judgment of the code, and a change named wrongly
    // answers it by handing in again, with no pin against it.
    if let Refusal::Named(named) = refused {
        return Ok(Attempt::Refused(red, named));
    }
    Ok(Attempt::Red(red))
}

// The runner stopped with batch `id` open: its own `owed` line, `"stopped": true` so no death line follows it (`wake::dead`), and
// the line as the step's error.
pub fn stopped<T>(l: &Lane, id: &str, line: String) -> Result<T, String> {
    stop(l, id, line, false)
}

// [`stopped`] by a line that asks nothing of the session (`INFO`), so it wakes no one: an earlier line of the batch told it all.
pub fn stopped_quietly<T>(l: &Lane, id: &str, line: String) -> Result<T, String> {
    stop(l, id, line, true)
}

fn stop<T>(l: &Lane, id: &str, line: String, info: bool) -> Result<T, String> {
    let line = said(l, line);
    let mut owed = json!({"batch": id, crate::lines::STOPPED: true, "line": line});
    if info {
        owed[karo_lane::lane_wake::INFO] = json!(true);
    }
    l.append("owed", &owed)?;
    Err(line)
}

// How a stop's line says what the runner left: the runner stopped, the batch open.
pub const OPEN: &str = "the runner stopped, the batch open";
// How it says it where the runner parks the batch and lives on, as it does where the runner dispatches the builders (`run-dispatch`
// `runner`; `rust/gate/crates/lane_runner/src/runner/parked.rs`). Told that the runner had stopped, the session would start one
// that is alive.
pub const PARKED_OPEN: &str = "the batch parked, the runner on and builders still dispatched";

// A stop's `line` as the runner of `l` says it: [`OPEN`] replaced by [`PARKED_OPEN`] where it parks the batch, else as written.
#[must_use]
pub fn said(l: &Lane, line: String) -> String {
    if karo_lane::tiers::run_dispatches(l.common) {
        line.replace(OPEN, PARKED_OPEN)
    } else {
        line
    }
}

#[cfg(test)]
mod tests;
