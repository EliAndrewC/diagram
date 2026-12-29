// `karo-gate queue` and `builder-next`: the scheduling policy asked for its next task, so that no session has to remember by itself to
// keep tasks in flight. The ranking is `karo_queue::builder_queue`'s, which the Stop guard reads too
// (`rust/guard/builders/src/guards/pool_idle_hooks.rs`); this module is the two commands over it and `make builder-done`'s first line.
//
// - `make builder-next [F=<feature>]` prints the policy's pick, `F=` its preferred feature, ranked over every lane repair and open task of
//   the clone and split as the pool-idle Stop guard splits it, with its exact `make builder-brief` command; a task's pick is followed by
//   the other tasks ranked next. It says too the pool's count against the recorded one; with no work to hand out, why. No command here
//   keeps a rule of its own, so none names a brief that `make builder-brief` would turn away as a departure from the policy.
// - `make queue [F=<feature>]` lists every piece of work the policy would hand out now, in its order, then what the GM called out lately
//   that stands behind other work, then the same pick.
// - [`dispatch`] is that pick as `make builder-done`'s step 1.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_queue::builder_queue::{self as queue, policy};
use karo_queue::handout;
use karo_text::builder_pool;

use crate::builder_tree::{self, feature_key, refused, Pool};
use crate::reply;

pub use in_flight::in_flight;

// Feature `key`'s directory as the queue's commands find it: the clone's, open or closed; else, the one
// `staging` holds, named under the clone though the clone lacks it. Read from
// the clone alone, a feature filed onto `staging` would be refused as having no directory until main held it.
fn dir_of(p: &Pool, key: &str) -> Result<PathBuf, String> {
    let here = karo_gate_task_base::feature_at(&p.clone, key);
    if here.is_ok() || !karo_os::work_base::tiered(&p.common) {
        return here.map_err(|why| format!("{why} ({})", p.clone.display()));
    }
    let at = karo_records::features::lookup::At::Rev(&p.clone, crate::builder_brief::STAGING);
    match karo_records::features::lookup::feature(at, key) {
        Ok(f) => Ok(p.clone.join(f.path)),
        Err(staged) => Err(format!(
            "{}; {staged} ({})",
            here.err().unwrap_or_default(),
            p.clone.display()
        )),
    }
}

// `make queue`'s list: every piece of work the ranking `r` offers, in the order it is handed out, each with why it stands there.
// PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
fn listing(r: &policy::Ranking) -> String {
    let mut out = format!("queue: {} free to hand out, in order\n", r.work.len());
    for (i, w) in r.work.iter().enumerate() {
        let _ = writeln!(out, "  {:>3}  {:<14} {}", i + 1, w.work.name(), w.why);
    }
    out
}

// The lines naming each task of the ranking `r` that holds what the GM called out lately and stands behind other work, each with the
// command that puts it first; empty where there is none.
// PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
fn called_out(p: &Pool, r: &policy::Ranking) -> String {
    let behind = queue::called_out::behind(&p.clone, r, karo_os::iso::now());
    if behind.is_empty() {
        return String::new();
    }
    let mut out = format!(
        "queue: {} task(s) the GM called out in the last {} days stand behind other work; each goes first unless he put it off:\n",
        behind.len(),
        queue::called_out::FRESH_DAYS
    );
    for (at, key, id) in behind {
        let _ = writeln!(out, "  {at:>3}  make prioritize T={id} F={key}");
    }
    out
}

// The policy's handout as the commands say it, every handout path reading the one policy and none keeping a rule of its own: of
// [`policy::ranked`]'s ranking, split as the pool-idle Stop guard splits it, the work to hand out (`pick`: a repair, or a
// task by its brief); where the pick is a task, the other tasks ranked next, under one heading, each by its brief (`more`, said after the pick, empty where none); and the repairs passed over and a malformed record's errors (`rest`),
// `pad` before each line.
struct Said {
    more: String,
    pick: Option<Pick>,
    rest: String,
    // Every take refused for the clone's own commits (`karo_lane::clone_refused`), said in place of any pick.
    refused: Option<String>,
    // The run list's tasks passed over above the pick, by place, each with why.
    over: Vec<(usize, policy::Passed)>,
}

// The work to hand out: its command, what it is (the lane's repair said as a fresh builder's, or a task by where its box stands) and why
// the policy ranks it first.
struct Pick {
    command: String,
    what: String,
    why: String,
}

impl Pick {
    // As `make builder-done`'s step 1 says it: the command, then what and why on its line.
    fn line(&self) -> String {
        format!(
            "{}   ({}: the scheduling policy's pick - {})\n",
            self.command, self.what, self.why
        )
    }

    // As `make builder-next` and `make queue` say it: what and why under `verb`, the command alone on the next line.
    fn block(&self, verb: &str) -> String {
        format!(
            "{verb}: {}, the scheduling policy's pick ({}), overlapping no task in flight:\n  {}\n",
            self.what, self.why, self.command
        )
    }
}

// A repair's pick, said as a fresh builder's with what the lane ejected and what to read.
fn repair_pick(w: &policy::Ranked, id: &str, ready: &[queue::repairs::Repair]) -> Pick {
    let told = ready.iter().find(|o| o.id == id).map_or_else(String::new, |o| {
        format!(
            ", the lane ejected {} from batch {} ({}); {} - a FRESH builder, never one kept past its report",
            o.changes.iter().map(|c| c.get(..10).unwrap_or(c)).collect::<Vec<_>>().join(" "),
            o.batch,
            o.why,
            o.read()
        )
    });
    Pick {
        command: w.work.command.clone(),
        what: format!("{} (repair {id}){told}", w.work.name()),
        why: w.why.clone(),
    }
}

// A task's pick: its `make builder-brief`, with where its box stands.
fn task_pick(p: &Pool, w: &policy::Ranked) -> Pick {
    let at = dir_of(p, &w.work.key).ok().map_or_else(String::new, |d| {
        // the task's own file, or the list its line stands in; a standalone task has no list
        let task = w.work.tasks.first().map_or("", String::as_str);
        let own = karo_records::features::task_view::file_of(&d, task).map(|(at, _)| at);
        let tasks = own.unwrap_or_else(|| {
            let alone = karo_records::features::lookup::is_home_dir(&d);
            d.join(if alone {
                format!("{task}.md")
            } else {
                "tasks.md".to_owned()
            })
        });
        let under = tasks
            .strip_prefix(&p.clone)
            .unwrap_or(&tasks)
            .display()
            .to_string();
        format!(", open in {under}")
    });
    Pick {
        command: w.work.command.clone(),
        what: format!("{}{at}", w.work.name()),
        why: w.why.clone(),
    }
}

// The ranking walked as the pool-idle Stop walks it (`karo_queue::builder_queue::served`): each pick is asked of the handout's own
// refusal (`karo_queue::handout::refusal`) over the pool of `p` and `builders`, and the first it serves is the pick; where it refuses
// every one, the ranking's first. Named unasked, the ranking's first could be one the handout refuses while a lower pick it would serve
// goes unnamed.
fn walked<'a>(
    p: &Pool,
    work: &[&'a policy::Ranked],
    builders: usize,
) -> Option<queue::Served<'a, handout::Refusal>> {
    let trees = builder_pool::read(&p.common);
    let held: Vec<builder_pool::Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let read = queue::memo::reading(&p.common);
    let pool = handout::Pool {
        common: &p.common,
        counted: builder_tree::count::held(&p.common, Path::new("/proc"), &trees).len(),
        held: &held,
        builders,
        read: Some(&read),
        lights: &queue::light::Lights::new(&p.clone, &p.common),
    };
    let mut owed = None;
    queue::served(work, &mut |pick| {
        handout::refusal_in(&pool, pick, &mut owed)
    })
}

fn said(p: &Pool, r: &policy::Ranking, pad: &str, builders: usize) -> Said {
    let _memo = queue::memo::Scope::begin(); // the walk asks each pick the same of `staging` and `develop`
    let (all, taken) = crate::builder_brief::offered::of(p, r); // the runner's picks and the built ones passed over
    let walk = walked(p, &all, builders);
    // while every take is refused for the clone's own commits no pick is named, the refusal and its route said instead
    if let Some(queue::Served {
        refused: Some(handout::Refusal::Clone(why)),
        ..
    }) = &walk
    {
        return Said {
            more: String::new(),
            pick: None,
            rest: String::new(),
            refused: Some(why.take()),
            over: policy::run::passed_over(r, None),
        };
    }
    let (rest, pick, passed) = walk.map_or((Vec::new(), None, Vec::new()), |s| {
        (s.above, Some(s.pick), s.passed)
    });
    let mut more = String::new();
    if !rest.is_empty() {
        let _ = writeln!(more, "{pad}ranked next (.settings/builder-policy.toml) - each briefed the same way, or quieted where it waits: the task it waits on in its file's waits-on, the GM, a lane batch or the session by make pool-hold ON=:");
    }
    for u in &rest {
        let _ = writeln!(
            more,
            "{pad}{}   ({}: {})",
            u.work.command,
            u.work.name(),
            u.why
        );
    }
    // the ranking's own offer, never a second read of the lane's log and repairs
    let offered = &r.offered;
    let over = policy::run::passed_over(r, pick.map(|w| &w.work));
    let pick = pick.as_ref().map(|w| match &w.work.source {
        policy::Source::Repair(id) => repair_pick(w, id, &offered.ready),
        policy::Source::Unlisted(_) => task_pick(p, w),
    });
    // a pick below work the handout refuses is briefed with its SCHED_OK (the brief's departure test ranks the refused work first), and
    // each piece passed is said with its refusal
    let names: Vec<&str> = passed.iter().map(|(n, _)| n.as_str()).collect();
    let pick = pick.map(|mut k| {
        k.command = handout::sched_ok(&k.command, &names);
        k
    });
    let mut rest = String::new();
    for (name, why) in &passed {
        let _ = writeln!(rest, "{pad}passed over, ranked above the pick - make builder-tree refuses it now: {name} ({})", why.passed());
    }
    for (o, why) in &offered.passed {
        let _ = writeln!(rest, "{pad}repair passed over: {} - {why}", o.name());
    }
    for l in r.read.why.lines().chain(taken.iter().map(String::as_str)) {
        let _ = writeln!(rest, "{pad}{l}");
    }
    // a task whose own brief the sizing refuses is never the pick; it is named here so that it is split
    if !r.oversized.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}set aside, its own brief refused by the sizing rule - split the task:"
        );
    }
    for u in &r.oversized {
        let _ = writeln!(rest, "{pad}  {}   ({}: {})", u.command, u.name, u.why);
    }
    // PROCESS: TASK_TICK_BRANCH.done_on_develop
    // a hand-in already on origin/main or develop owes its tick, never a builder; one on staging alone is listed below
    let (promotion, tick): (Vec<_>, Vec<_>) = r.owed.iter().partition(|o| o.promotion());
    if !tick.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}owed its tick, passed over - its hand-in already on develop or origin/main, its box open:"
        );
    }
    for o in &tick {
        let _ = writeln!(
            rest,
            "{pad}  make tick F={} T={} NOTE=\"<what was verified>\"   ({}: {})",
            o.key,
            o.task,
            o.name(),
            o.why()
        );
    }
    // and the work handed in onto staging alone with its box still open: its hand-in did not tick it and no promotion will, so it is
    // owed its promotion, then `make tick` once develop holds it
    // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
    if !promotion.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}handed in, owed its promotion, passed over - its hand-in on staging alone, its box left open, owed `make tick` once develop holds it:"
        );
    }
    for o in &promotion {
        let _ = writeln!(rest, "{pad}  {}: {}", o.name(), o.why());
    }
    Said {
        more,
        pick,
        rest,
        refused: None,
        over,
    }
}

// The run list's tasks passed over above the pick of the pool `p`, as `make pool-run` lists them.
pub(crate) fn passed_over(p: &Pool) -> Vec<(usize, policy::Passed)> {
    let r = policy::ranked(&p.clone, "");
    said(p, &r, "", queue::builders(Some(&p.clone))).over
}

// PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
// The next dispatch, as `make builder-done` prints it after `  1. `: the scheduling policy's handout over every repair and open task of
// the clone ([`said`]), the done task's own feature preferred, with what it passed over; or a plain line where there is none.
pub(crate) fn dispatch(p: &Pool, feature: &str) -> String {
    let _memo = queue::memo::Scope::begin(); // as [`run`]'s
    let key = feature_key(feature);
    let r = policy::ranked(&p.clone, &key);
    let s = said(p, &r, "     ", queue::builders(Some(&p.clone)));
    if let Some(why) = s.refused {
        return format!("no next dispatch: {why}\n");
    }
    let picked = s.pick.map_or_else(
        || format!("no next dispatch: the scheduling policy ranks no work free to hand out (make builder-next F={key} says why)\n"),
        |pick| pick.line() + &s.more,
    );
    picked + &s.rest
}

// The boxes a wait is checked against (`waits.rs`) for feature directory `dir`: its open tasks' text and its archived tasks', each the clone's own and
// `staging`'s after it, where the ranking reads them and the coordinator files. The coordinator's tree
// syncs from main alone, so from the clone's files a task filed by a hand-in could not be waited on until its batch reached main, though
// `make builder-next` offers it.
fn boxes(p: &Pool, dir: &Path) -> (String, String) {
    // the whole open tasks, here and on `staging`
    let mut open = karo_records::features::tasks::open_text(dir).unwrap_or_default();
    let mut done = karo_records::features::tasks::done_text(dir).unwrap_or_default();
    if karo_os::work_base::tiered(&p.common) {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let spec =
            karo_gate_task_base::feature_path_at(&p.clone, crate::builder_brief::STAGING, &name)
                .unwrap_or_else(|| karo_records::features::lookup::place_of(dir).1);
        let show = |rel: &str| {
            let at = format!("{}:{spec}/{rel}", crate::builder_brief::STAGING);
            let shown = crate::git_out(&p.clone, &["show", &at]).ok()?;
            Some(String::from_utf8_lossy(&shown.stdout).into_owned())
        };
        let staged = karo_records::features::task_view::open_tasks_at(
            &show,
            &p.clone,
            crate::builder_brief::STAGING,
            &spec,
        );
        open = karo_records::features::tasks::joined(&open, &staged);
        done = karo_records::features::tasks::joined(
            &done,
            &karo_records::features::tasks::done_text_at(
                &p.clone,
                crate::builder_brief::STAGING,
                &name,
            ),
        );
    }
    (open, done)
}

// Why no pick, each class of work in one clause: the lane's ready repairs and the open tasks, those the ranking passed over counted here
// and listed by reason after it.
fn no_pick(passed: &[policy::Passed]) -> String {
    let tasks = if passed.is_empty() {
        "no open task of an open FAITHFUL feature stands outside a held tree, a hand-in or its tick"
            .to_owned()
    } else {
        format!("{} open task(s) passed over, by reason:", passed.len())
    };
    format!("no lane repair is ready, and {tasks}")
}

// What `make builder-next` says first of all: each task whose builder stopped in the tree it still holds, with its brief again, by the
// git common directory `common` and the processes of `proc`; nothing while the pool is paused.
fn stopped_first(common: &Path, proc: &Path) -> String {
    if karo_lane::pool_hold::paused(common).is_some() {
        return String::new();
    }
    let now = std::time::SystemTime::now();
    let all = karo_queue::handout::idle::stopped::stopped(common, proc, now);
    all.iter().map(|s| s.said("builder-next")).collect()
}

// `karo-gate queue|builder-next <args>` from `cwd`.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    run(verb, args, cwd, queue::builders(Some(cwd)))
}

pub fn run(verb: &str, args: &[String], cwd: &Path, builders: usize) -> Reply {
    let p = match builder_tree::pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("{verb}: {no}\n")),
    };
    // the ranking, the walk and the count of the builders in flight read the logs once between them: nothing below writes one
    let _memo = queue::memo::Scope::begin();
    let feature = args.first().map_or("", String::as_str);
    // the scheduling policy's handout over the whole clone: F= names the feature preferred, never a rule of its own
    let r = policy::ranked(&p.clone, &feature_key(feature));
    let s = said(&p, &r, "  ", builders);
    // the pick, then the other tasks ranked next
    let handout = match (&s.refused, &s.pick) {
        // no pick while every take is refused for the clone's own commits
        (Some(why), _) => format!("{verb}: no pick - {why}\n"),
        (None, pick) => pick
            .as_ref()
            .map_or_else(String::new, |pick| pick.block(verb) + &s.more),
    };
    let named = s.pick.is_some() || s.refused.is_some();
    // a task whose builder stopped in its held tree is briefed again before any new pick, and the priority's
    // tasks left out are said, with F= naming no feature too
    let (mut out, left) = if verb == "builder-next" {
        (
            stopped_first(&p.common, Path::new("/proc")),
            crate::pool_hold::run::first_lines(verb, &policy::run::priority_over(&r)),
        )
    } else {
        (String::new(), String::new())
    };
    // an F= that names no feature is said, and refused where there is nothing else to say
    let key = feature_key(feature);
    let unknown = match dir_of(&p, &key).err().filter(|_| !key.is_empty()) {
        Some(why) if named || !out.is_empty() => format!("{verb}: {why}\n"),
        Some(why) => return refused(format!("{verb}: {why}\n")),
        None => String::new(),
    };
    if verb == "queue" {
        out += &listing(&r);
        out += &called_out(&p, &r);
        out += &handout;
    } else if named {
        out += &handout;
    } else {
        // no pick: each class's reason, with each open box of a feature its spec's Status closes, which no walk reaches
        let mut passed = r.passed.clone();
        passed.extend(policy::closed::passed(&p.clone, &r));
        let _ = writeln!(out, "builder-next: no pick - {}", no_pick(&passed));
        out += &policy::passed::summary(&passed, "  ");
    }
    out += &s.rest;
    if verb == "builder-next" {
        out += &crate::pool_hold::ended::lines(&p.common);
        out += &crate::pool_hold::run::next_line(&r); // the run list's left or done line
        out += &crate::pool_hold::run::over_lines(verb, &s.over);
        out += &left;
        let trees = builder_pool::read(&p.common);
        let (flying, line) = in_flight(&p.common, &trees, builders);
        out += &line;
        // PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
        // each SCHED_OK set-aside kept over an hour is said, whatever the pick, so that no task sits aside unnamed
        let sched = karo_queue::sched_pass::read(&p.common);
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // only a pass the ranking still sets its pick aside by (its pick's state unchanged, as `held_over` and the repairs' offer read
        // it): one whose pick has changed stays in sched-pass.json until its lapse, and would be said set aside beside the offered pick
        let stands = |s: &karo_queue::sched_pass::Pass| {
            let said = s.said();
            r.passed.iter().any(|q| q.why == said)
                || r.offered.passed.iter().any(|(_, why)| *why == said)
        };
        for s in karo_queue::sched_pass::stale(&sched, at)
            .into_iter()
            .filter(|s| stands(s))
        {
            let hours = s.age(at).unwrap_or_default() / 3600;
            let _ = writeln!(out, "builder-next: set aside by a SCHED_OK over an hour, {} since {} ({hours} h) - {}; make pool-hold CLEAR=1 TASKS=\"{}\" ends it, or it lapses at its bound", s.name, s.utc, s.line, s.name);
        }
        // at the count the handout refuses a tree to tasks holding none; it is said here, so that a session sees it before it briefs
        let held = flying;
        if held >= builders {
            let _ = writeln!(out, "builder-next: at the count - {held} builders' tree(s) held, the count {builders}: the next handout to tasks holding no tree is refused until a builder hands in (make builder-done), a repair or fix-up the lane owes excepted (470 T66)");
        }
        // a stepped count holding the pool under the recorded one is said, with its reading and age
        let recorded = queue::recorded(Some(cwd), queue::BUILDERS);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if let Some(held) = (builders < recorded)
            .then(|| karo_lane::builder_auto::holding(&p.common, Path::new("/proc"), recorded, now))
            .flatten()
        {
            let _ = write!(out, "builder-next: {held}");
        }
    }
    reply(out, unknown, 0)
}

mod in_flight;
#[cfg(test)]
mod tests;
mod waits;
pub(crate) mod waits_on;
