// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// The pool's builders started by the lane's runner. Where the clone's `run-dispatch` knob is `runner`
// (`karo_lane::tiers::run_dispatches`), the runner itself hands a freed tree the next task, as it starts its fix-up builders
// ([`super::builder`]). Otherwise every builder's end, even one that owes nothing, would wake the coordinating session just to hand
// its tree the next task, and each wake re-reads the whole session.
//
// WHICH TASKS: the run list's where one stands (`make pool-run`). With none, every pick of the policy's
// ranking, under a stand-in for a list (`karo_lane::pool_hold::run::dispatching`), save a research task, whose session is started in a
// pages tree by the project's own program ([`crate::project_work`]). "The run list" below is either.
//
// WHICH RUNNER: promotion's ([`with_beside_as`]).
// Validation can be held or switched off for days, and starting builders is no part of putting work on main.
//
// NONE WITHOUT ROOM IN MEMORY ([`room`]): asked before each start, for it and every start under way beside it, whose builders the
// figures do not show yet ([`several`]). An end whose task would be briefed again is left unread until
// there is room, since an end is read once, and refused for want of memory its task would then be no one's to brief.
//
// - The pick is `make builder-next`'s as a free tree would be offered it ([`pick`]). It is the walk the pool-idle Stop and the
//   watchdog ask (`crate::offer::free_verdict`), so the memory line, the count and the overlaps refuse a task there first.
// - Its `make builder-brief` is run as an ordinary brief, with no `KARO_LANE_AGENT`, so it is held to the same tree, memory and
//   count checks as the session's ([`super::builder::brief_as`]).
// - A headless builder is started in the tree the block names, on the block and the task ([`prompt`]), its marker
//   `run-<feature>-<task>` ([`marker`]). One `run-dispatch` `move` line records it.
//
// The coordinator is woken only for what it owes ([`ended`], [`landed`], a sweep that panics, [`beside`]):
//
// - A run builder's end is read from its report file ([`report_of`]). One that handed in, or stopped before building, and asks
//   the session nothing ([`owes`]) writes an `owed` line marked [`INFO`], which wakes no one and stands in the log alone.
//   Its notes (`NOTE:`, [`notes`]) go on that line. Anything else - a FOR THE SESSION item that asks, no hand-in, no report -
//   writes one that wakes, naming the report or the output.
// - A brief refused, or a builder that did not start, is written [`INFO`]: the runner tries it again itself ([`next`]).
// - Every listed task, and every follow-up joined, being ticked is said once for `develop` and once for `origin/main`
//   ([`landed`]); only the standing list's landing on `develop` wakes. A withdrawn task counts as settled, since `make
//   task-withdraw` ticks its box.
//
// The session may still run `make builder-brief` by hand: that takes the tree first, and the runner's pick passes the task over
// as in flight. While this runner lives the session is not offered the runner's picks: `make builder-next`, the pool-idle Stop,
// `make lane-wait`'s offer and the watchdog pass over each listed task it would brief
// (`karo_queue::builder_queue::policy::run::runners`), where [`pick`] walks as the runner (`free_verdict`, `runner_walk_in`).
//
// A refused task is held back ([`held_back`]), the walk going on to the next listed one, for [`RETRY_S`], or until `staging` or
// the coordinator's `HEAD` moves ([`heads`]), which may have cleared the cause. Without the hold one refused brief would stay the
// walk's pick and leave every free tree idle. Its refusals write their move alone until it has been refused past
// [`refused::FREE_S`]. Each sweep briefs listed tasks, several at once ([`several`]), until a brief is refused or no free tree, count or
// pick is left.
//
// The sweeps run beside the batch step, every poll, its ends and its handouts each on a thread of their own ([`with_beside`]).
// Run after the step, they would wait out a gate's minutes, for which the step holds the runner's loop.
//
// A run builder that ends owing the session, its task still holding its tree with the work uncommitted (a BLOCKED review, its
// context cap), is briefed again there on a RESUME line ([`resume`]), its end then waking no one unless it left neither a report nor a
// handoff ([`handed_off`]), up to [`RESUMES`] times. Past
// them a fresh reviewer decides each restart ([`restart`]). The walk never offers a held tree's task, so without this it would
// wait for a brief by hand.
//
// DECISION: the knob's default is `session`, set before any live run had measured this kind of dispatch, and the heads that move
// release a back-off at once (unmeasured); a refusal for memory clears with no commit, so it waits the minute.

use std::path::{Path, PathBuf};
use std::time::Instant;

use karo_lane::lane_wake::heartbeat::SHOWN;
use karo_lane::lane_wake::silent::repair_of;
use karo_lane::lane_wake::INFO;
use karo_lane::pool_hold::run::Run;
use karo_lane_facts::agent;
use karo_queue::builder_queue::{policy, Idle, Verdict};
use karo_queue::handout::idle::stopped::{Stopped, PUT_OFF};
use serde_json::{json, Value};

use super::builder::{brief_as, command, FIELD};
use super::reap::not_before;
use super::{effort, model, outputs};
use crate::{log, moves};

// The move a run-list dispatch logs; `make builder-brief` refuses a hand brief of its task while its builder lives.
pub const DISPATCHED: &str = karo_gate_task_base::run_held::DISPATCHED;
// The move a run-list builder's end logs, once.
pub const ENDED: &str = karo_gate_task_base::run_held::ENDED;
// The move a refused brief or a failed start logs: that task is held back for a while under that run list ([`held_back`]).
pub const REFUSED: &str = karo_queue::builder_queue::policy::run::RUNNER_REFUSED;
// The move the run list's landing logs, once a branch.
pub const LANDED: &str = "run-landed";
// The move recording a run list's names as a sweep saw them.
pub const LISTED: &str = "run-listed";
// The `why` of the `owed` lines this module writes.
pub const WHY: &str = "run";
// The branches the run list's landing is said on, in order.
// NAMES MAIN: reads main beside staging or develop
pub const BRANCHES: [&str; 2] = ["develop", "origin/main"];
// GUESS knob (`LANE_RUN_RETRY_S`): how long a refused run-list task is held back before its brief is tried again, where [`heads`]
// have not moved. A minute runs a refused `make builder-brief` once in twelve polls and not at every one, and still asks a
// refusal for memory again well inside a builder's minutes.
// PROCESS: GUESS
pub const RETRY_S: f64 = 60.0;

// GUESS knob ([`resume`]): how many times the runner briefs a run-list task again in the tree it still holds after its builder
// stopped there with the work uncommitted, unreviewed; past it each restart is a reviewer's to decide ([`restart`]). The two
// stopped tasks it was set from each needed one fresh builder.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RESUMES: usize = karo_queue::handout::idle::stopped::RESUMES;

// The run list's next task as `make builder-next` would hand it a free tree now: its name and its `make builder-brief` command,
// where the run list stands and the pick is one of its tasks; none otherwise. A task `back` names ([`held_back`]) is passed over.
// `keyed`, for builders on an API key with budget left, walks past a soft cap's pause (`crate::offer::runner_pause`).
#[must_use]
pub fn pick(common: &Path, back: &[String], keyed: bool) -> Option<(String, String)> {
    pick_as(common, back, keyed, karo_lane::lane_log::tail::on())
}

// [`pick`], its walk kept where `kept`: the runner, which keeps its logs in memory, keeps its walk so too, and a poll that finds nothing
// changed walks nothing.
fn pick_as(common: &Path, back: &[String], keyed: bool, kept: bool) -> Option<(String, String)> {
    let run = karo_lane::pool_hold::run::dispatching(common)?;
    let held = |p: &karo_queue::handout::Pick| holds(back, p);
    let walk = || crate::offer::free_verdict(common, &held, keyed);
    let verdict = if kept {
        let tree = crate::git::pool_tree(common);
        policy::kept::verdict(&tree, &ground(common, back, keyed), walk)
    } else {
        walk()
    };
    of_verdict(verdict, &run)
}

// The name the runner's kept walk picks, for the offer's tests.
#[cfg(test)]
pub(crate) fn pick_kept(common: &Path, back: &[String]) -> Option<String> {
    pick_as(common, back, false, true).map(|(n, _)| n)
}

// What a walk holding `back` back reads that the ranking's print does not hold (`policy::kept::verdict`): those names, whether the pool
// is paused for the runner, the builder count, which a living sampler lowers and raises, which trees stand on disk, and what the
// processes alive say, the trees held idle and the stopped builders to brief again. All else it reads is a file or a ref of the print.
fn ground(common: &Path, back: &[String], keyed: bool) -> String {
    let trees = karo_text::builder_pool::read(common);
    let there: Vec<bool> = trees.iter().map(|t| t.tree.is_dir()).collect();
    let idle = karo_queue::handout::idle::held_idle_in(common, &super::proc(), &trees);
    let due: Vec<String> = stopped::due(common).iter().map(Stopped::name).collect();
    let paused = crate::offer::runner_pause(common, keyed);
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    format!("{back:?} {paused:?} {keyed} {builders} {there:?} {idle:?} {due:?}")
}

// Whether the names `back` ([`held_back`]) hold back the pick `p`: a task by its `<feature> <task>`, a lane repair by its own
// name `<feature> <tasks> (repair <id>)`. The two never hold back each other: a repair of a task is not that task.
#[must_use]
pub fn holds(back: &[String], p: &karo_queue::handout::Pick) -> bool {
    if p.repair {
        let name = format!("{} {} (repair ", p.key, p.tasks.join(","));
        return back.iter().any(|b| b.starts_with(&name));
    }
    p.tasks
        .iter()
        .any(|t| back.contains(&format!("{} {t}", p.key)))
}

// What [`held_back`] compares: the coordinator's `HEAD` and `staging`'s tip under `common`, as `git rev-parse` prints them (a name
// it cannot read printed as given, so an unread pair still compares equal).
#[must_use]
pub fn heads(common: &Path) -> String {
    let tree = crate::git::pool_tree(common);
    let out = karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["rev-parse", "HEAD", "refs/heads/staging"]),
    );
    out.map(|o| {
        String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
    .unwrap_or_default()
}

// The back-off: the tasks of the lane's `lines` whose last [`REFUSED`] move under the run list set at `run` is under `retry_s`
// old at `now` (epoch seconds) and names the same `heads` as now; the rest are briefed again. A refusal no time clears
// ([`refused::STANDS`]) is held back until the heads move, whatever its age, since only an edit of the task's lines clears it.
//
// UNDER THE STAND-IN FOR A LIST (`karo_lane::pool_hold::run::STAND_IN`) a task refused more than [`FREE_TRIES`] times since its last
// builder started waits twice as long after each refusal, up to [`BACK_MAX_S`], whatever the heads do. A list names a few tasks, all
// wanted now; the ranking holds hundreds, `staging` moves every few minutes, and the tasks no brief takes would be asked again
// at each move before the walk came to one that can start.
#[must_use]
pub fn held_back(lines: &[Value], run: &str, now: f64, retry_s: f64, heads: &str) -> Vec<String> {
    // each task's last refusal, and how many there were since its last builder started
    let mut last: Vec<(&str, &Value, i32)> = Vec::new();
    let moved = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["run"] == run);
    for l in moved {
        let task = l["task"].as_str().unwrap_or_default();
        let at = last.iter().position(|(t, ..)| *t == task);
        if l["move"] == REFUSED {
            let n = at.map_or(0, |i| last.remove(i).2);
            last.push((task, l, n + 1));
        } else if let Some(i) = at.filter(|_| l["move"] == DISPATCHED) {
            last[i].2 = 0;
        }
    }
    let slow = run == karo_lane::pool_hold::run::STAND_IN;
    last.into_iter()
        .filter(|(_, l, n)| {
            let at = l["utc"].as_str().and_then(karo_os::iso::parse);
            let age = now - at.unwrap_or(0.0);
            let same = l["heads"] == heads;
            if slow && *n > FREE_TRIES {
                let wait = retry_s * 2_f64.powi(n - FREE_TRIES);
                return age < wait.min(BACK_MAX_S) || (same && l[refused::STANDS] == true);
            }
            same && (age < retry_s || l[refused::STANDS] == true)
        })
        .map(|(t, ..)| t.to_owned())
        .collect()
}

// How many refusals in a row a task of the ranking has before its wait grows ([`held_back`]): a refusal that a hand-in or another
// brief clears has cleared by then.
// PROCESS: GUESS
const FREE_TRIES: i32 = 3;
// The longest wait, in seconds, of a task of the ranking refused again and again: ten minutes, after which its refusal is said to the
// session too ([`refused::FREE_S`]), so that one put first of all is not left longer. A brief takes about half a minute, so four such
// tasks take a fifth of the sweeps' time.
// PROCESS: GUESS
const BACK_MAX_S: f64 = 600.0;

// The run list's pick of verdict `v` ([`listed`]), none for a verdict that is no idle one.
#[must_use]
pub fn of_verdict(v: Option<Verdict>, run: &Run) -> Option<(String, String)> {
    match v {
        Some(Verdict::Idle(i)) => listed(&i, run),
        _ => None,
    }
}

// The pick of `idle` where `run` lists it by name: the first task's brief. A lane repair the
// walk names is taken too, listed or not, since the ranking keeps every one owed ahead of the list. It goes by its name, as `477
// T455 (repair r492)` (`karo_queue::builder_queue::policy::run::runner_name`), the walk's `, a FRESH builder` dropped. The
// session's offers pass a repair over as the runner's while the runner lives, so one not taken here would have no one to start
// it.
#[must_use]
pub fn listed(idle: &Idle, run: &Run) -> Option<(String, String)> {
    let (name, cmd) = match idle.unlisted.first() {
        _ if idle.pick.repair => (
            idle.tasks.trim_end_matches(", a FRESH builder").to_owned(),
            idle.command.clone(),
        ),
        Some(u) => (u.tasks.clone(), u.command.clone()),
        None => (idle.tasks.clone(), idle.command.clone()),
    };
    let ours = idle.pick.repair || run.takes(&name);
    (ours && cmd.starts_with("make builder-brief ")).then_some((name, cmd))
}

// The marker a run-list builder carries (`KARO_LANE_AGENT`), from its task's name: `477 T416` -> `run-477-T416`, a repair's by its
// repair alone, `477 T455 (repair r492)` -> `run-477-r492`. The marker names the builder's output file, and a repair of many
// tasks that named them all would pass the file system's 255 bytes for a name, so its builder could not start.
#[must_use]
pub fn marker(name: &str) -> String {
    let mut words = name.split_whitespace();
    let feature = words.next().unwrap_or_default();
    let rest: Vec<&str> = words.collect();
    match rest.iter().position(|w| *w == "(repair") {
        Some(i) => {
            let repair = rest.get(i + 1).map_or("", |r| r.trim_end_matches(')'));
            format!("run-{feature}-{repair}")
        }
        None => format!("run-{feature}-{}", rest.join("-")),
    }
}

// The run-list builder's prompt: the block, then its task.
#[must_use]
pub fn prompt(block: &str, name: &str) -> String {
    format!(
        "{}\nTHE TASK: {name}, the run list's next task, started headless by the lane's runner (477 T416): no session reads your final message - your report file is the record. Its FOR THE SESSION field wakes the coordinator unless it is `nothing owed`, `none`, or `NOTE:` and `RUNNER:` items alone, as does an end with nothing handed in or no report.\n",
        block.trim_end()
    )
}

// The report file the block's REPORT line names (`<git common dir>/karo-reports/<file>.md`), under `common`.
#[must_use]
pub fn report_of(common: &Path, block: &str) -> Option<PathBuf> {
    let line = block.lines().find(|l| l.starts_with("REPORT"))?;
    let at = line.find("karo-reports/")? + "karo-reports/".len();
    let file = line[at..].split_whitespace().next()?;
    let file = file.trim_end_matches(|c: char| !c.is_alphanumeric());
    let file = if Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    {
        file.to_owned()
    } else {
        format!("{file}.md")
    };
    Some(common.join("karo-reports").join(file))
}

// The `owed` line of the module, waking (`info` false) or not, and its `move` line, at `now`; the lines written.
fn said(common: &Path, now: &str, owed: &Value, mv: &Value) -> Vec<Value> {
    let first = log::written(common, now, "owed", owed);
    let then = first
        .is_some()
        .then(|| log::written(common, now, moves::MOVE, mv));
    first.into_iter().chain(then.flatten()).collect()
}

// The dispatch (see the module's comment) of `pick` ([`pick`]'s) at `now`, where the run list stands: its brief is run and its
// builder started, with one [`DISPATCHED`] move. A brief refused or a start failed writes a [`REFUSED`] move naming the [`heads`]
// it was refused under and the `step` it stopped at. An `owed` line goes with it: for a refused brief once, when the task has
// been refused past [`refused::FREE_S`]; for a launch's end, its tree released or kept, each time ([`launch`]). That line is
// [`INFO`], since the runner tries again itself. `env` names the programs (`super::PROGRAM`, `super::builder::SHELL`). Nothing is
// done under a test with no program named (`super::program`). The move of a task whose tree is held already says how many builders the
// hold had before ([`stopped::BEFORE`]). Returns the lines written.
#[must_use]
pub fn next(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    pick: Option<(String, String)>,
) -> Vec<Value> {
    let (Some((name, cmd)), Some(run)) = (pick, karo_lane::pool_hold::run::dispatching(common))
    else {
        return Vec::new();
    };
    let Some(program) = super::program(env, crate::gate::exe().is_none()) else {
        return Vec::new();
    };
    // a lane repair is dispatched by one path: it is passed over while the path that filed it dispatches it, and once that has
    // (`pick` was read before either); the next sweep's walk reads it as the runner's
    let turn = repair_of(&name).map(|r| (r, one_path::turn(common, r, 0.0)));
    if let Some((r, held)) = &turn {
        if held.is_none()
            || karo_queue::builder_queue::repairs::runner_owned(common)
                .iter()
                .any(|o| o == r)
        {
            return Vec::new();
        }
    }
    let unstarted = |u: launch::Unlaunched| {
        let why = u.why;
        let mut mv = json!({"move": REFUSED, "task": name, "run": run.utc, "said": why, "heads": heads(common), "step": u.step});
        if u.step == launch::LAUNCH {
            mv["tries"] = json!(launch::TRIES);
        }
        if let Some(t) = &u.released {
            mv["released"] = json!(t.to_string_lossy());
        }
        // a launch's end (its tree released or kept) is said every time, a brief's refusal once, past the bound
        let stands = u.step == launch::BRIEF && karo_lane_facts::builder_brief::stands(&why);
        if stands {
            mv[refused::STANDS] = json!(true);
        }
        let stood = if u.step == launch::BRIEF {
            let Some(minutes) = refused::minutes_owed(common, env, now, (&run.utc, &name), stands)
            else {
                return Vec::from_iter(log::written(common, now, moves::MOVE, &mv));
            };
            mv[refused::TOLD] = json!(true);
            format!("has started no builder in {minutes:.0} minutes")
        } else {
            "did not start a builder".to_owned()
        };
        let then = if stands {
            "no time clears it, so it is passed over and the next tasks briefed: mend its task's line, or split it".to_owned()
        } else if run.stands_in() {
            format!("it tries it again itself, less often each time; brief it by hand: {cmd}")
        } else {
            format!("it tries it again a minute on, or at once once staging or the coordinator's HEAD moves; brief it by hand: {cmd}")
        };
        let line =
            format!("lane: the runner's brief of the run list's {name} {stood} - {why}; {then}");
        let owed = json!({"why": WHY, "task": name, "line": line, INFO: true});
        said(common, now, &owed, &mv)
    };
    // the task's briefing lock is held from before its brief to after its dispatch line, so that a hand brief of it between the
    // two is refused (`run_held::enter`); it is let go when this returns
    let briefing = launch::briefing(common, env, &name, karo_gate_task_base::run_held::BRIEFS);
    // and while a hand brief of it, or another command, has that lock, none is started
    if briefing.missed() {
        return unstarted(launch::Unlaunched::brief(resume::MISSED.to_owned()));
    }
    // read before the brief adds its own line
    let before = stopped::before(common, &name);
    let mut mv = match started(common, env, &program, (&name, &cmd), "") {
        Ok(mv) => mv,
        Err(why) => return unstarted(why),
    };
    if before > 0 {
        mv[stopped::BEFORE] = json!(before);
    }
    dispatched(common, now, mv, &run.utc)
}

// Runs the brief `cmd` of the run list's `name` ([`brief_as`]) and starts its builder in the block's tree as `program` on
// [`prompt`], with `then` (a RESUME line, [`resume`]) after it. Returns the [`DISPATCHED`] move's fields but its `run`, its brief
// command (`cmd`) among them, so the runner can brief it again; or why none started, and at which step. A launch that started
// nothing is tried once more. Then the tree the brief took is released, except one its task held before the brief, a resume's, or
// one a live builder works under this very hold ([`launch`]).
fn started(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    program: &str,
    (name, cmd): (&str, &str),
    then: &str,
) -> Result<Value, launch::Unlaunched> {
    // the account is chosen before the brief takes a tree, so a refused one (every key spent) holds none
    let account = super::account::at_dispatch(common, env)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    let before = launch::held(common);
    let (block, tree) = brief_as(common, env, cmd, None)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    let mark = marker(name);
    let mut argv = command(program);
    argv.extend(super::builder::flags(env("HOME").as_deref(), &tree));
    let on = model::of(common, &tree, &log::read(common), name);
    let effort = match on.model {
        Some(_) if on.mends => Some(model::mends::effort(common)),
        Some(_) => Some(model::effort(common)),
        None => effort::of(common, name),
    };
    argv.extend(
        effort
            .iter()
            .flat_map(|e| ["--effort".to_owned(), (*e).to_owned()]),
    );
    argv.extend(
        on.model
            .iter()
            .flat_map(|m| ["--model".to_owned(), (*m).to_owned()]),
    );
    let told = if on.mends {
        model::mends::GIVE_BACK
    } else {
        ""
    };
    let fed = format!("{}{told}{then}", prompt(&block, name));
    // launched under the pool's turn, refused where a live builder the runner launched works the tree
    let go = || super::alone::start(common, &tree, &mark, &argv, (&fed, &account));
    // tried once more where the first started nothing
    let sent = match go().or_else(|first| go().map_err(|second| (first, second))) {
        Ok(sent) => sent,
        Err((first, second)) => {
            let own = [&first, &second]
                .iter()
                .any(|u| launch::own_hold(common, &tree, u));
            let kept = launch::kept(!then.is_empty(), before.contains(&tree), own);
            let at = (block.as_str(), tree.as_path());
            return Err(launch::unlaunched(common, env, at, (&first, &second), kept));
        }
    };
    let report = report_of(common, &block).map(|p| p.to_string_lossy().into_owned());
    let mut mv = json!({"move": DISPATCHED, "task": name, "pid": sent.pid, "agent_log": sent.log.to_string_lossy(), FIELD: tree.to_string_lossy(), "marker": mark, "report": report, "cmd": cmd});
    if let Some(e) = effort {
        mv[effort::FIELD] = json!(e);
    }
    if let Some(m) = on.model {
        mv[model::FIELD] = json!(m);
    }
    if let Some(arm) = on.arm {
        mv[model::ARM] = json!(arm);
    }
    if let Some(one) = env(super::account::ONE) {
        mv[super::account::FIELD] = json!(one);
    }
    Ok(mv)
}

// The [`DISPATCHED`] move `mv` under the run list set at `run` written at `now`; the line written.
fn dispatched(common: &Path, now: &str, mut mv: Value, run: &str) -> Vec<Value> {
    mv["run"] = json!(run);
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}

// The [`DISPATCHED`] moves of `lines` no [`ENDED`] move answers (by its output file).
fn open(lines: &[Value]) -> Vec<&Value> {
    unanswered(lines, DISPATCHED, ENDED)
}

// The `asked` moves of `lines` that no `answer` move answers, by the output file both name. The answers are gathered in one pass: the
// runner asks this several times a poll, and a search of the whole log for each move asked cost it seconds a time, more as the log grew.
fn unanswered<'a>(lines: &'a [Value], asked: &str, answer: &str) -> Vec<&'a Value> {
    let is = |l: &&Value, m: &str| l["event"] == moves::MOVE && l["move"] == m;
    let answered: std::collections::HashSet<Option<&str>> = lines
        .iter()
        .filter(|l| is(l, answer))
        .map(|l| l["agent_log"].as_str())
        .collect();
    lines
        .iter()
        .filter(|l| is(l, asked) && !answered.contains(&l["agent_log"].as_str()))
        .collect()
}

// Whether a run-list builder the runner started, or a reviewer of a restart, still lives (`proc`, the `/proc` read): the runner's
// idle clock holds while one does, so its end is read (`runner::work`).
#[must_use]
pub fn in_flight(common: &Path, proc: &Path) -> bool {
    let lines = log::read(common);
    open(&lines).iter().any(|d| lives(proc, d))
        || restart::in_flight(&lines, proc)
        || misses::in_flight(&lines, proc)
        || complaints::in_flight(&lines, proc)
        || pace::in_flight(&lines, proc)
        || step_readers::in_flight(&lines, proc)
        || crate::spec_cycle::sweep::in_flight(common, proc)
}

// Whether the builder of dispatch line `d` lives.
fn lives(proc: &Path, d: &Value) -> bool {
    let marker = d["marker"].as_str().unwrap_or_default();
    agent::lives(proc, d["pid"].as_u64().unwrap_or(0), marker)
}

// The end (see the module's comment): each run-list builder the runner started whose process no longer lives (`proc`) is read
// from its report at `now`, with one `owed` line, waking only where [`owes`] says so or where an earlier builder of the same
// repair also ended with it still open, and one [`ENDED`] move. One that owes and stopped in the tree its task still holds is
// briefed again there ([`resume::again`]; `env` names the program), its line then waking no one; its end is read only once there is
// [`room`]. Returns the lines written.
#[must_use]
pub fn ended(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    ended_until((common, env), now, proc, &|| false)
}

// [`ended`] until `stopping`, asked before each builder read: one left unread is read by the next runner's first sweep.
fn ended_until(
    (common, env): (&Path, &dyn Fn(&str) -> Option<String>),
    now: &str,
    proc: &Path,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    let lines = log::read(common);
    let mut made = Vec::new();
    let mut entries: Option<Vec<String>> = None;
    for d in open(&lines).into_iter().filter(|d| !lives(proc, d)) {
        // reading one may brief it again, a minute the runner's restart would wait
        if stopping() {
            break;
        }
        let name = d["task"].as_str().unwrap_or_default();
        let out = d["agent_log"].as_str().unwrap_or_default();
        // one the session stopped owes nothing, and is neither briefed again nor reviewed
        if let Some(s) = stop::of(&lines, d) {
            let (fields, mv) = stop::end(d, s);
            made.extend(said(common, now, &fields, &mv));
            continue;
        }
        let mut report = d["report"].as_str().unwrap_or_default().to_owned();
        // a report written before this builder started is another's of the same name, never its own
        let stale = super::reap::written(&report).is_some_and(|t| !not_before(t, started_at(d)));
        let text = (!report.is_empty() && !stale)
            .then(|| std::fs::read_to_string(&report).ok())
            .flatten();
        let mut owed = if stale {
            Some(STALE.to_owned())
        } else {
            owes(text.as_deref())
        };
        // what it owes may start a builder again, or its reviewer: left unread, so that the next sweep asks again
        if owed.is_some() && !room(common, env) {
            continue;
        }
        // a repair's builder that ends with its entry still open handed nothing in, whatever its report says
        let empty = repair_of(name).filter(|r| {
            entries
                .get_or_insert_with(|| {
                    karo_queue::builder_queue::repairs::open(common)
                        .into_iter()
                        .map(|e| e.id)
                        .collect()
                })
                .iter()
                .any(|e| e == r)
        });
        let before = empty.map_or(0, |r| {
            lines
                .iter()
                .filter(|l| l["event"] == moves::MOVE && l["move"] == ENDED && l["empty"] == r)
                .count()
        });
        // what the runner can do itself it does, once, now that the end is to be read; a repair with nothing handed in is not done,
        // so of its steps only the one that gives it to a Rust builder is taken, and it is then no empty end
        let mut turned = false;
        if owed.is_some() && text.is_some() {
            let read = (text.as_deref(), empty.is_some());
            (owed, turned) = steps::taken(common, env, now, d, read);
        }
        let empty = empty.filter(|_| !turned);
        // held off, not briefed again at once; one now a Rust builder's is offered at once
        let early = !turned && early::held(common, name, text.as_deref());
        // one held off that asks nothing is left to its hold: its end wakes no one
        owed = owed.filter(|_| !(early && text.as_deref().is_some_and(asks::nothing_asked)));
        let again = match owed {
            Some(_) if !early => resume::again(common, env, now, (&lines, d), text.as_deref()),
            _ => resume::Again::No,
        };
        let (rebriefed, note) = again.said();
        if let resume::Again::Started(_, kept) = &again {
            report.clone_from(kept);
        }
        // the handoff of one a builder or a reviewer took on
        let at = restart::At { common, env, now };
        let left = rebriefed.then(|| handed_off::left(at, d)).flatten();
        let lost = rebriefed && left.is_none() && text.is_none();
        owed = owed.map(|o| {
            let o = if rebriefed {
                handed_off::words(o, left.as_deref(), lost)
            } else {
                o
            };
            format!("{o}{note}")
        });
        let report = report.as_str();
        let reaped = report::reaped(&lines, out);
        let tree = d[FIELD].as_str().unwrap_or_default();
        let stalled = empty.filter(|_| before > 0);
        let noted = notes(text.as_deref()).map_or_else(String::new, |n| format!(", noted: {n}"));
        let line = match (&owed, empty) {
            // the second empty end of one repair is a stall, said whatever this end's report says
            _ if stalled.is_some() => format!(
                "lane: STALLED - the runner's builders of {name} ended {} times with repair {} still open - nothing handed in (this end: {}; its report {report}; {}; its tree {tree}{reaped}); the runner briefs it again each time: read the reports, then mend it, brief it by hand or close it (make repair-moot R={} REASON=)",
                before + 1,
                empty.unwrap_or_default(),
                owed.as_deref().unwrap_or("it said it handed in, nothing owed"),
                outputs(out),
                empty.unwrap_or_default()
            ),
            (None, Some(r)) => format!("lane: the runner's run-list builder for {name} said it handed in, nothing owed, but its repair {r} is still open - nothing handed in (its report {report}{reaped})"),
            (None, None) if turned => format!("lane: the runner's run-list builder for {name} gave it to a Rust builder, nothing owed{noted} (its report {report}{reaped})"),
            (None, None) if early => format!("lane: the runner's run-list builder for {name} stopped and its task is held off (make pool-hold lists it), nothing owed{noted} (its report {report}{reaped})"),
            (None, None) => format!("lane: the runner's run-list builder for {name} handed in, nothing owed{noted} (its report {report}{reaped})"),
            (Some(o), _) => format!(
                "lane: the runner's run-list builder for {name} ended - {o} (its report {report}; {}; its tree {tree}{reaped})",
                outputs(out)
            ),
        };
        let mut fields = json!({"why": WHY, "task": name, "line": line});
        if stalled.is_none() && (owed.is_none() || rebriefed) {
            fields[INFO] = json!(true);
            // its successor reads the handoff, so the end is marked as shown too
            if left.is_some() {
                fields[SHOWN] = json!(true);
            }
        }
        let mut mv = json!({"move": ENDED, "task": name, "agent_log": out, "owes": owed.is_some()});
        if let Some(r) = empty {
            mv["empty"] = json!(r);
        }
        // outside the designated work it wakes no one, and is briefed again once that is over
        if matches!(again, resume::Again::PutOff) {
            fields[INFO] = json!(true);
            mv[PUT_OFF] = json!(true);
        }
        made.extend(said(common, now, &fields, &mv));
    }
    made
}

// What a run builder's end owes where its report file was written before it started.
pub const STALE: &str = "its report predates its start, another builder's of the same name, so it wrote none of its own";

// When the builder of dispatch line `d` started, in epoch seconds: its line's `utc`, 0 where unread.
fn started_at(d: &Value) -> f64 {
    d["utc"]
        .as_str()
        .and_then(karo_os::iso::parse)
        .unwrap_or(0.0)
}

// Why a run-list builder whose report is written is reaped, its `reap` move's `why`.
pub const REPORTED: &str = "its report is written";
// Why a run-list builder whose task was withdrawn in its tree is reaped with no grace, its `reap` move's `why`.
pub const WITHDRAWN: &str = "its task is withdrawn";

// The words a run-list builder's end line adds where the runner ended it ([`outlived`]).
pub const ENDED_BY_RUNNER: &str = "its process outlived its report and the runner ended it";

// The reap of a run-list builder that outlives its report, as `super::reap` reaps the lane's own agents. A Stop hook on the host
// can hold such a builder open for hours, its tree held and its end never read. Each builder the runner started ([`open`]) that
// still lives (`proc`) and whose report file is written, or whose output holds its final message (`super::reap::ran_out`), is
// ended by `super::reap::Sweep::end` past `grace` after the later of that write and its output's, its `reap` moves keyed by its
// output file. Its end is then read by [`ended`], whose line says so ([`ENDED_BY_RUNNER`]).
//
// A report counts only where its builder is finished ([`report`]: handed in, or it says it stops); any other is a draft. A live
// `make` of the builder's own holds the end up to a bound, past which the two are ended. One whose task was withdrawn in its tree
// since its start (a `withdrawn` line of the pool's log) and whose report is written is ended with no grace ([`WITHDRAWN`]), so
// that the handout does not take its tree while it lives. Returns the move lines written.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it
#[must_use]
pub fn outlived(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = karo_os::iso::parse(now) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let reaped: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == super::reap::REAP)
        .collect();
    let sweep = super::reap::Sweep {
        common,
        now,
        clock,
        proc,
        grace,
        reaped: &reaped,
    };
    // a builder whose task is withdrawn in its tree and whose report is written is ended with no grace
    let at_once = super::reap::Sweep {
        grace: 0.0,
        ..sweep
    };
    let pool = withdrawals(common);
    let mut made = Vec::new();
    let live = open(&lines)
        .into_iter()
        .filter(|d| lives(proc, d))
        .filter_map(|d| Some((u32::try_from(d["pid"].as_u64()?).ok()?, d)));
    for (pid, d) in live {
        let out = d["agent_log"].as_str().unwrap_or_default();
        let path = d["report"].as_str().unwrap_or_default();
        // a report older than its builder's start is another's, and would have a builder at work ended by it
        let reported = super::reap::written(path).filter(|t| not_before(*t, started_at(d)));
        if let (Some(r), Some(w)) = (reported, withdrawn_at(&pool, d)) {
            made.extend(at_once.end(pid, (r.max(w), WITHDRAWN), out, ("agent_log", out)));
            continue;
        }
        let checks = reported.map(|_| report::checking(proc, d, clock));
        let written = reported.and_then(|t| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            match checks? {
                report::Checking::Waits => None,
                _ if report::finished(&log::pool(common), d, &text) => Some((t, REPORTED)),
                report::Checking::Overdue => Some((t, report::OVERDUE)),
                report::Checking::No => None,
            }
        });
        let Some(done) =
            written.or_else(|| super::reap::ran_out(d).map(|t| (t, super::reap::RAN_OUT)))
        else {
            continue;
        };
        let end = sweep.end(pid, done, out, ("agent_log", out));
        if end.is_some() && checks == Some(report::Checking::Overdue) {
            report::end_checks(proc, d);
        }
        made.extend(end);
    }
    made
}

// The `withdrawn` lines of the pool's log under `common` (`make builder-done ALREADY_BUILT=`'s, the task crate's
// `builder_done/withdrawn.rs`).
fn withdrawals(common: &Path) -> Vec<Value> {
    let mut lines = karo_lane::lane_log::kept::pool_lines(common, &["\"withdrawn\""]);
    lines.retain(|l| l["event"] == "withdrawn");
    lines
}

// When the task of dispatch line `d` was withdrawn in its tree, in epoch seconds: the last of `pool`'s withdrawals there since
// the builder started, which are its own because a tree has one launched builder at a time; none where none was.
fn withdrawn_at(pool: &[Value], d: &Value) -> Option<f64> {
    let start = started_at(d);
    pool.iter()
        .filter(|l| l["tree"] == d[FIELD])
        .filter_map(|l| l["utc"].as_str().and_then(karo_os::iso::parse))
        .filter(|t| *t >= start)
        .reduce(f64::max)
}

// The run list's sweep at `now`: its [`ends`], then its [`handouts`], as a test asks them one after the other; the lines written.
#[must_use]
pub fn sweep(common: &Path, env: Env<'_>, now: &str, proc: &Path) -> Vec<Value> {
    let mut made = ends(common, env, now, proc);
    made.extend(handouts(common, env, now));
    made
}

// The ends ([`with_beside`]'s first thread) at `now`. First, whatever the knobs say, each of the runner's builders whose final
// message stands is ended (`super::finished`), what follows a repair builder's end is done (`moves::ended`) and the GM's corrections are
// answered or filed ([`misses`]) and his complaints carried on ([`complaints`]), and the look at finished tasks taken and read ([`pace`]). Then, where the
// `run-dispatch` knob is `runner`, each builder that outlives its report is ended ([`outlived`]) and each ended builder read, one
// that owes briefed again. `proc` is `/proc`; `env` names the programs, the home of the transcripts and the graces.
#[must_use]
pub fn ends(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    ends_until((common, env), now, proc, &|| false)
}

// [`ends`] until `stopping`, asked between its steps, as [`handouts_until`]'s are: a runner that a landing moved waits for no whole sweep.
// Every step reads the logs anew, so the next runner's first sweep takes up what was left.
#[must_use]
pub fn ends_until(
    (common, env): (&Path, &dyn Fn(&str) -> Option<String>),
    now: &str,
    proc: &Path,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    use super::finished;
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let stood = crate::locks::knob(env, finished::KNOB, finished::FINAL_S);
    let stood = stood.unwrap_or(finished::FINAL_S);
    let at = || restart::At { common, env, now };
    let run = || karo_lane::tiers::run_dispatches(common);
    let steps: [&dyn Fn() -> Vec<Value>; 12] = [
        &|| finished::reap(common, now, proc, &home, stood),
        &|| moves::ended(common, env, now, proc),
        // the GM's corrections, whose two days run whatever the knob says
        &|| misses::sweep(at(), proc),
        // and what they complained of, whose number is taken again whatever the knob says
        &|| complaints::sweep(at(), proc),
        // and the look at finished tasks, which shows what slows the builders
        &|| pace::sweep(at(), proc),
        // and the features held to the price the GM was told
        &|| priced::sweep(at()),
        // and the readers of the builders' steps that landed on staging, whose verdicts promotion would else wait for
        &|| step_readers::sweep(at(), proc),
        // and the spec cycles asked for, which run whatever the knob says
        &|| crate::spec_cycle::sweep::sweep(at(), proc),
        // and the settings' trials whose hours have passed
        &|| trials::sweep(at()).into_iter().collect(),
        &|| {
            run()
                .then(|| outlived(common, now, proc, super::reap::grace(env)))
                .unwrap_or_default()
        },
        // the restart reviews asked before this sweep are read first, then the ends that ask new ones
        &|| {
            (run() && room(common, env))
                .then(|| restart::sweep(at(), proc))
                .unwrap_or_default()
        },
        &|| {
            run()
                .then(|| ended_until((common, env), now, proc, stopping))
                .unwrap_or_default()
        },
    ];
    let mut made = Vec::new();
    for step in steps {
        if stopping() {
            break;
        }
        made.extend(step());
    }
    made
}

// The handouts ([`with_beside`]'s second thread) at `now`. First, whatever `run-dispatch` says, the correctness tier's repairs that
// memory held back are briefed (`super::builder::tier::unheld`), ahead of any pick. Then, where that knob is `runner`,
// the listed tasks are dispatched ([`dispatch_all`]). One whose builder's end is not read yet ([`open`]) is left to the [`ends`], which
// may brief it again. The [`tells`] are made first, as a test asks them one after the other.
#[must_use]
pub fn handouts(common: &Path, env: Env<'_>, now: &str) -> Vec<Value> {
    let mut made = tells(common, env, now, &|| false);
    made.extend(handouts_until(common, env, now, &|| false));
    made
}

// What no builder's start waits for, on a thread of its own ([`with_beside`]): the landing said, and what the project runs
// beside the builders swept. Ahead of the picks these two held every free builder's place for 21 s a pass, research switched off (S2641, 2026-12-28).
#[must_use]
pub fn tells(common: &Path, env: Env<'_>, now: &str, stopping: &dyn Fn() -> bool) -> Vec<Value> {
    if !karo_lane::tiers::run_dispatches(common) {
        return Vec::new();
    }
    let mut made = landed(common, now);
    made.extend(crate::project_work::sweep(common, env, now, stopping));
    made
}

// [`handouts`] until `stopping`, asked before each brief: the runner goes on as a moved tool only once its sweeps end ([`beside`]).
#[must_use]
pub fn handouts_until(
    common: &Path,
    env: Env<'_>,
    now: &str,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    // develop's shared tools that do not build open one repair, ahead of the picks below; a look that fails is made again next time
    let _ = tools_red::look(common, env, now);
    landing::designation_kept(common, env, now);
    let mut made = super::builder::tier::unheld(common, env);
    if !karo_lane::tiers::run_dispatches(common) {
        return made;
    }
    // the picks and the notices after them read one ranking: each notice that made its own held the next pass back by seconds
    let _one = policy::sweep::Sweep::begin();
    let retry_s = crate::locks::knob(env, "LANE_RUN_RETRY_S", RETRY_S).unwrap_or(RETRY_S);
    made.extend(soft_cap::at_cap(common, env, now));
    // a soft cap's pause holds none of the runner's builders on an API key with budget left
    let keyed = soft_cap::passes(common, env);
    if let Some(why) = karo_lane::lane_hold::winding(common) {
        made.extend(empty::said(common, now, &why, keyed));
        return made;
    }
    made.extend(room_said(common, env, now));
    let (began, swept) = (karo_os::iso::parse(now).unwrap_or(0.0), Instant::now());
    // the places whose trees are made as they are first taken too, the light builders' and those a raised count gives
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let most = karo_text::builder_pool::read(common).len().max(builders)
        + karo_lane::tiers::lights(common);
    let filled = several::fill(
        common,
        env,
        (now, retry_s),
        &|back| {
            if stopping() {
                return None;
            }
            // a stopped builder's task is briefed again before any new pick, looked for at each: a pass runs for minutes
            let secs = began + swept.elapsed().as_secs_f64();
            stopped::pick(common, back, (secs, retry_s), keyed)
                .or_else(|| pick(common, &[back, &unread(common)].concat(), keyed))
                // a pick takes up to half a minute, and its brief as long again
                .filter(|_| !stopping())
        },
        most,
    );
    made.extend(filled.made);
    if stopping() {
        return made;
    }
    // a listed or designated task the brief refuses as built, passed over by the walk, is said once
    made.extend(built::said(common, now, !made.is_empty()));
    // what is left to start is read once the free trees are filled
    made.extend(dry::said(
        common,
        now,
        karo_lane::tiers::lights(common),
        keyed,
    ));
    let lights = karo_lane::tiers::lights(common);
    made.extend(short::said(common, now, (lights, keyed), !made.is_empty()));
    // a listed or designated task the ranking sets aside for its size, which no brief of the runner's reaches
    made.extend(sized::said(common, now, !made.is_empty()));
    // and the places still empty, with why the sweep began no more
    made.extend(empty::said(common, now, &filled.why, keyed));
    made
}

// The cgroup [`room`] reads in place of the container's own, named by a test alone.
pub const CGROUP: &str = "LANE_RUN_CGROUP";

// Whether the container has room in memory for one more builder (`karo_gate_memory::mem_limit::start_room`), by the figures the clone of
// `common` records (`karo_lane::tiers::start_room`), read at each ask. Its cgroup is read in the gate's own program alone, or a test
// would pass or fail by what else the machine does.
#[must_use]
pub fn room(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    room_for(common, env, 1)
}

// [`room`] for `builders` more: the one about to start and those under way beside it, whose memory the figures do not show yet.
fn room_for(common: &Path, env: &dyn Fn(&str) -> Option<String>, builders: usize) -> bool {
    let own = || crate::gate::exe().map(|_| "/sys/fs/cgroup".to_owned());
    let cgroup = env(CGROUP).or_else(own);
    cgroup.is_none_or(|c| {
        let (mib, stall_pct) = karo_lane::tiers::start_room(common);
        let asks = mib.saturating_mul(builders as u64);
        karo_gate_memory::mem_limit::start_room(Path::new(&c), (asks, stall_pct))
    })
}

// The moves the lane's log takes as memory begins to refuse the starts and as it ends, to be set beside the tasks handed in.
pub const NO_ROOM: &str = "run-no-room";
pub const ROOM: &str = "run-room";

// One of those moves at `now` where [`room`] is no longer what the last of them said; the line written.
fn room_said(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Vec<Value> {
    let lines = log::read(common);
    let said = |l: &&Value| l["move"] == NO_ROOM || l["move"] == ROOM;
    let refusing = lines
        .iter()
        .rev()
        .find(said)
        .is_some_and(|l| l["move"] == NO_ROOM);
    let mv = match (refusing, room(common, env)) {
        (false, false) => json!({"move": NO_ROOM}),
        (true, true) => json!({"move": ROOM}),
        _ => return Vec::new(),
    };
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}

// The names of the run-list builders whose end no [`ENDED`] move has said ([`open`]), at work or just gone.
#[must_use]
pub fn unread(common: &Path) -> Vec<String> {
    open(&log::read(common))
        .iter()
        .filter_map(|d| d["task"].as_str().map(str::to_owned))
        .collect()
}

// several starts of one sweep under way at once
pub mod several;

// `make builders-start`: the tasks the session names, started together.
pub mod named;
pub use several::{dispatch_all, Picker};
// the sweeps' threads beside a runner's loop
pub mod beside;
#[cfg(test)]
use beside::beside;
pub use beside::{with_beside, with_beside_as, Env};
// a listed or designated task passed over as built already, said once
pub mod built;
// the list running dry, said once
pub mod dry;
// the designated work running short, and a later task that serves its goal
pub mod short;
// a builder that stopped before building, its task held off
pub mod early;
// the builders' places a sweep left empty, and why
pub mod empty;
// an end whose builder left its handoff to the next
pub mod handed_off;
// a launch that started no builder: its step, its one retry, its tree released
pub mod launch;
// the builders' places as the runner counts them
pub mod places;
// one repair dispatched by one path, its turn
pub mod one_path;
// a brief refused, and for how long
pub mod refused;
// whether a builder is finished, or its report a draft
mod asks;
pub use asks::{asks, notes, owes};
pub mod report;
// the GM's corrections, answered once a day by one helper
pub mod misses;
// what the GM complained of, carried on until a test of what they see closes it
pub mod complaints;
// the look at finished tasks every four hours, and its reader
pub mod pace;
// each feature's spend beside its price
pub mod priced;
pub mod trials;
// the restarts past the runner's own, each a fresh reviewer's to decide
pub mod restart;
// what a task passed over is said under, once
mod said_once;
// a listed or designated task its brief's size sets aside, said once
pub mod sized;
// the readers of the builders' steps that landed on staging
pub mod step_readers;
// the steps of a builder's report that the runner takes itself
pub mod steps;
// `make run-stop`, the session's stop of a run-list builder
pub mod stop;
// a run-list task briefed again in the tree its stopped builder left it
pub mod resume;
// a task whose hand or repair builder stopped in its held tree, briefed again first
pub mod stopped;
// the pool paused by the runner at the weekly soft cap
pub mod soft_cap;
// develop's shared tools that do not build, one repair opened
pub mod tools_red;
// the run list's landing said
pub mod landing;
pub use landing::{landed, lists, ticked_on};

#[cfg(test)]
mod tests;
