// `make task-progress`: the tasks in flight. One block for each thing running now - each builder under its pool tree, each
// landing in flight, each page session - with its minutes so far by the task time breakdown's own categories; then a line each
// for the pool's free trees and for the tasks carried into the clone that no landing has placed. `make task-time` books a task
// only when it lands, so this is what shows where a task's time goes before then.
//
// IT REUSES THE BOOKING. A builder's minutes are [`super::book::book`]'s over a world of that builder's family alone - its own
// lines, the agents it dispatched and theirs, their Bash runs - summed over every key, so they have the landed report's
// categories and rules. The booking reads closed gaps only, so two things are added: a call open at this moment is closed at
// `now` (by a line made here and never written), and the model turn open at this moment is a row of its own.
//
// WHAT IS RUNNING is read from the pool's registry first (`builder-pool.json`: one block a held tree), then from the lines. An
// agent is running when no stop follows its last line and its session's latest `Stop` does not rule it out: that `Stop` names
// it in flight, or is older than the agent's last line, or there is none. The second test is there because an agent that was
// cut off also has no stop.
//
// NO PHASE IS EVER OPEN IN THE LOG: a `Phase` line is written when its step ends (`event_log/phase.rs` has no start form). So
// the step a builder is in now is shown as its open make run with its last finished phase, and the time of the phase running at
// this moment is in the run's own category until its line lands.
//
// A builder that was RESUMED is read whole. It is running where a start or a call of its own follows its last stop, and stopped
// at its last stop otherwise. Its minutes are its turns and runs in every span; the time it was stopped between them is a wait
// and no turn.
//
// A pool tree's `Phase` lines can name another task than its holder's. Each is booked to the task that the pool's log
// (`builder-pool.log`) says held the tree at that time ([`held::retask`], as in the landed report), and a builder's family
// reads only its own tree's lines.
//
// THE READ-BACK. Lines are read from the earliest held tree's take or from [`BACK_H`] hours ago, whichever is earlier. With
// `--back <N>h` they are read from N hours ago, whatever is held. A session's carry before then is not read.
//
// A HAND-IN OUTLIVES THE READ-BACK, since it releases its tree and may wait for hours. So the tasks waiting to be promoted are not
// found in the lines: they are the pool log's hand-ins whose commit `staging` holds and `develop` does not ([`promotable`]), as the
// branches stand now, whatever moment is asked.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use karo_gate_core::plan::git_line;
use karo_gate_core::record::args::{given_root, parse_with, Spec};
use karo_lane_facts::context::context;
use karo_text::builder_pool::{self, Tree};
use karo_text::layout::common_git_dir;

use super::super::events::{is, names, or_s, t_of, ts, Event, Raised};
use super::super::reply;
use super::super::where_time::columns::{self, spent, Run, Runs, Subagents};
use super::book::{self, actor, ran, review_cat, run_cat, Pick};
use super::{all_logs, bases, held, iso_of, load, sums, tiers};
use crate::Reply;

mod paged;
mod render;
mod scene;

use scene::{Scene, Seen};

// The hours read back where no held tree is older. A GUESS, a knob (`--back`): set to hold a builder's whole run.
pub const BACK_H: f64 = 2.0;

// The row a running builder's open model turn is listed under: its tool is not known until the turn ends.
pub const OPEN_TURN: &str = "builders: the turn open now (its tool not yet known)";

// One agent of a block, as it stands now.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentNow {
    pub aid: String,
    pub kind: String,
    // Its dispatch: its first start in the lines read.
    pub t0: f64,
    // Its last stop, where no line of its follows it.
    pub stop: Option<f64>,
    // Its last own line.
    pub last: f64,
    // It stopped and ran on: a start or a call of its own after a stop.
    pub resumed: bool,
    // Whether it is running now, by the test in the opening comment.
    pub running: bool,
    // Its context in tokens, and where the figure is from.
    pub ctx: Option<(u64, &'static str)>,
}

// One thing in flight under a task: a pool tree's holder and its builders, or a builder no tree is held for.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Block {
    // Who holds it, as a reader names it (`451 T293`).
    pub holder: String,
    // Its pool tree's directory name and when it was placed.
    pub tree: Option<(String, f64)>,
    // Its builders, in dispatch order.
    pub agents: Vec<AgentNow>,
    // What each is doing at this moment, one line each.
    pub steps: Vec<String>,
    // Its minutes so far: (category, seconds), the largest first.
    pub rows: Vec<(String, f64)>,
    // When its task was carried into the clone, where it was.
    pub carried: Option<f64>,
}

// One landing in flight.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Landing {
    // Its feature and tasks.
    pub name: String,
    // When its run began.
    pub t0: f64,
    // Its last finished phase and when that ended.
    pub phase: Option<(String, f64)>,
    // Its minutes so far by category.
    pub rows: Vec<(String, f64)>,
}

// One page session's runner in flight: its own line, the task its sessions' lines name, its open session's context and its
// sessions' minutes so far by category.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageNow {
    // The runner's line: its log, the brief it is in, its last line and how many of its briefs ended.
    pub line: String,
    // The task its sessions' lines name (`451 T3`), `no task` where none does.
    pub task: String,
    // The session started and not ended, where one is.
    pub open: Option<String>,
    // That session's context in tokens, and where the figure is from.
    pub ctx: Option<(u64, &'static str)>,
    // Its sessions' minutes so far: (category, seconds), the largest first.
    pub rows: Vec<(String, f64)>,
}

// What the report shows.
#[derive(Debug, Default)]
pub struct View {
    // The moment it describes, and where the lines were read from.
    pub span: (f64, f64),
    // The builders' blocks.
    pub blocks: Vec<Block>,
    // The landings in flight.
    pub landings: Vec<Landing>,
    // One entry for each page session's runner in flight, booked as a builder's family is.
    pub pages: Vec<PageNow>,
    // One line a review agent the session itself dispatched.
    pub others: Vec<String>,
    // The pool's free trees: (directory name, free since).
    pub free: Vec<(String, String)>,
    // One line a task carried into the clone that no landing has placed or landed.
    pub staged: Vec<String>,
    // The builders' context cap, tokens.
    pub cap: u64,
}

// The lines read, the transcripts' ends and commands, and the moment.
struct Read<'a> {
    stream: &'a [Event],
    aside: &'a [Event],
    subs: &'a Subagents,
    queued: &'a HashMap<String, f64>,
    goal: &'a str,
    span: (f64, f64),
}

impl Read<'_> {
    // The Bash runs of `lines` (each call open now closed at the moment), and their minutes by category as the breakdown books them.
    fn booked(
        &self,
        lines: &[Event],
        phases: &[Event],
    ) -> Result<(Runs, Vec<(String, f64)>), Raised> {
        let w = columns::Window {
            end: self.span.1,
            enqueued: self.queued,
            stopped: &self.subs.stopped,
            queued: &self.subs.queued,
            goal: self.goal,
        };
        let runs = columns::runs(lines, phases, &[], &w)?;
        let starts: Vec<Event> = lines
            .iter()
            .filter(|e| is(e, "ev", "SubagentStart") || is(e, "ev", "SubagentStop"))
            .cloned()
            .collect();
        let mut agents = columns::flight(&runs, &starts, lines, self.span.1)?.agents;
        spent::clip(&mut agents, self.span);
        let ledger = book::book(&book::World {
            stream: lines.into(),
            runs: &runs,
            commands: &self.subs.commands,
            agents: &agents,
            pages: &[],
            window: self.span,
            batches: &[],
            carried: &HashMap::new(),
            lanes: &[],
        })?;
        let mut rows: Vec<(String, f64)> = sums(&ledger, Pick::Where(&|_| true))
            .0
            .into_iter()
            .map(|(cat, c)| (cat, c.min))
            .filter(|(_, s)| *s > 0.0)
            .collect();
        rows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        Ok((runs, rows))
    }

    // The `Phase` and `BgEnd` lines a block's runs are tied to: a pool tree's own phases, else (no tree) the phases no pool tree
    // wrote that name `task`.
    fn phases(&self, tree: Option<&str>, task: &str, pool: &[String]) -> Vec<Event> {
        self.aside
            .iter()
            .filter(|e| {
                let from = tiers::dir_name(&or_s(e, "clone"));
                !is(e, "ev", "Phase")
                    || tree.map_or_else(
                        || !pool.contains(&from) && or_s(e, "task") == task,
                        |t| from == t,
                    )
            })
            .cloned()
            .collect()
    }

    // A run as a reader meets it now: its make targets or its program, how long it has run, and its last finished phase. Every
    // target of a compound command is named, or `make docs; make builder-checks` would show as `make docs` for the whole call.
    fn run_now(&self, r: &Run, phases: &[Event]) -> String {
        let makes = ran(r, &self.subs.commands);
        let name = if makes.len() > 1 {
            makes
                .iter()
                .map(|m| format!("make {m}"))
                .collect::<Vec<_>>()
                .join(" then ")
        } else {
            run_cat(r, &self.subs.commands).1
        };
        let last = phases
            .iter()
            .filter(|p| is(p, "ev", "Phase") && ts(&or_s(p, "t0")).is_ok_and(|a| a >= r.t0))
            .filter_map(|p| Some((ts(&or_s(p, "t1")).ok()?, p)))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        format!(
            "{}{}, {} min in; {}",
            name,
            if r.bg { " in the background" } else { "" },
            render::m(self.span.1 - r.t0),
            last.map_or_else(
                || "no phase of it has finished".to_owned(),
                |(t1, p)| format!(
                    "its last finished phase: {} {}, ended {}",
                    or_s(p, "src"),
                    or_s(p, "step"),
                    render::hms(t1)
                )
            )
        )
    }
}

// Whether background run `r`, a builder's or a landing's, is in flight at `now`. Two tests must both hold:
// - no end of it was found, or one at or after `now`: the transcripts are read seconds after `now` is taken, and can hold a
//   later end;
// - its session's latest stop line that lists background tasks does not rule it out ([`Scene::shell_in_flight`]).
//
// A subagent's open background run is bounded by the second alone. Its end is its transcript's `queued_command` row, and a
// shell that died with no notice writes none. But the session's `Stop` and every agent's `SubagentStop` list all of the
// session's shells, so a dead one is dropped at the first such line after it died.
fn live(scene: &Scene, r: &Run, now: f64) -> bool {
    r.bg && (r.open || r.t1 >= now) && scene.shell_in_flight(&r.sid, &r.bg_id, r.t0)
}

// The context of agent `aid` of session `sid`: its transcript's last call where a transcript is found, else its stop's.
fn context_of(projects: &Path, sid: &str, aid: &str, seen: &Seen) -> Option<(u64, &'static str)> {
    let live = names(projects).into_iter().find_map(|p| {
        let path: PathBuf = projects
            .join(p)
            .join(sid)
            .join("subagents")
            .join(format!("agent-{aid}.jsonl"));
        context(&path)
    });
    live.map(|n| (n, "its transcript's last call"))
        .or(seen.ctx.map(|n| (n, "at its stop")))
}

// One block: the builders `mine`, their family's minutes and what each is doing now.
fn block(
    read: &Read,
    scene: &Scene,
    mine: &[String],
    (tree, pool): (Option<&Tree>, &[String]),
    projects: &Path,
) -> Result<Block, Raised> {
    let now = read.span.1;
    let family = scene.family(mine);
    let mut lines: Vec<Event> = read
        .stream
        .iter()
        .filter(|e| family.contains(&scene::who(e)))
        .cloned()
        .collect();
    lines.extend(
        scene
            .open
            .iter()
            .filter(|e| family.contains(&actor(e)))
            .map(|e| scene::closed(e, now)),
    );
    let first = &scene.seen[&mine[0]];
    let name = tree.map(|t| tiers::dir_name(&t.tree.to_string_lossy()));
    let phases = read.phases(name.as_deref(), &first.task, pool);
    let (runs, mut rows) = read.booked(&lines, &phases)?;
    let mut out = Block {
        holder: tree.map_or_else(|| first.name(), Tree::holder),
        tree: name.zip(tree.map(|t| ts(&t.since).unwrap_or(read.span.0))),
        ..Block::default()
    };
    let mut turn = 0.0;
    for aid in mine {
        let s = &scene.seen[aid];
        let running = scene.running(aid);
        let opens: Vec<&Event> = scene.open.iter().filter(|e| actor(e) == *aid).collect();
        let mut doing: Vec<String> = Vec::new();
        for o in &opens {
            doing.push(match runs.runs.iter().find(|r| r.id == or_s(o, "id")) {
                Some(r) => read.run_now(r, &phases),
                None => format!(
                    "a {} call, {} min in",
                    or_s(o, "tool"),
                    render::m(now - t_of(o)?)
                ),
            });
        }
        if running && opens.is_empty() {
            turn += now - s.last;
            doing.push(format!(
                "a model turn, {} min since its last call ended",
                render::m(now - s.last)
            ));
        }
        for r in runs
            .runs
            .iter()
            .filter(|r| r.by == *aid && live(scene, r, now))
        {
            doing.push(read.run_now(r, &phases));
        }
        for (kid, k) in scene
            .seen
            .iter()
            .filter(|(kid, k)| k.parent == *aid && scene.running(kid))
        {
            doing.push(format!(
                "waiting on its {} agent {} ({}), {} min in",
                k.kind,
                render::short(kid),
                review_cat(&k.kind).unwrap_or("a builder of its own"),
                render::m(now - k.t0)
            ));
        }
        doing.sort();
        if doing.is_empty() {
            doing.push("nothing of its is in flight: it waits on the session (a carry, a landing, or its closing builder)".to_owned());
        }
        out.steps.push(format!(
            "{} now: {}",
            render::short(aid),
            doing.join("; and ")
        ));
        out.agents.push(AgentNow {
            aid: aid.clone(),
            kind: s.kind.clone(),
            t0: s.t0,
            stop: s.stop,
            last: s.last,
            resumed: s.resumed,
            running,
            ctx: context_of(projects, &s.sid, aid, s),
        });
    }
    if turn > 0.0 {
        rows.push((OPEN_TURN.to_owned(), turn));
        rows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    out.rows = rows;
    Ok(out)
}

// The landings in flight and the staged tasks, from the main sessions' own lines.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the lines read, top to bottom: split, each half would take the other's state"
)]
fn landings(
    read: &Read,
    scene: &Scene,
    pool: (&[tiers::Take], &[tiers::HandIn]),
    view: &mut View,
) -> Result<(), Raised> {
    let now = read.span.1;
    let mut lines: Vec<Event> = read
        .stream
        .iter()
        .filter(|e| scene::who(e).starts_with("s:"))
        .cloned()
        .collect();
    let synth: HashSet<String> = scene
        .open
        .iter()
        .filter(|e| actor(e).starts_with("s:"))
        .map(|e| {
            lines.push(scene::closed(e, now));
            or_s(e, "id")
        })
        .collect();
    let (runs, _) = read.booked(&lines, read.aside)?;
    let carried = tiers::carries(&runs, &read.subs.commands, pool);
    let batches = tiers::batches((&lines, read.aside), &runs, &read.subs.commands, &carried)?;
    let mut flying: Vec<String> = Vec::new();
    for r in runs.runs.iter().filter(|r| {
        r.by.is_empty()
            && ran(r, &read.subs.commands).iter().any(|m| m == "land")
            && (synth.contains(r.id.as_str()) || live(scene, r, now))
    }) {
        let batch = batches.iter().find(|b| {
            b.attempts
                .iter()
                .any(|a| a.open && (a.t0 - r.t0).abs() < 0.5)
        });
        let (feature, tasks) = batch.map_or_else(
            || (String::new(), vec![r.task.to_string()]),
            |b| (b.feature.clone(), b.tasks.clone()),
        );
        let phase = read
            .aside
            .iter()
            .filter(|p| is(p, "ev", "Phase") && is(p, "make", "land") && or_s(p, "sid") == r.sid)
            .filter_map(|p| Some((ts(&or_s(p, "t0")).ok()?, ts(&or_s(p, "t1")).ok()?, p)))
            .filter(|(a, _, _)| *a >= r.t0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(_, t1, p)| (format!("{} {}", or_s(p, "src"), or_s(p, "step")), t1));
        let own: Vec<Event> = lines
            .iter()
            .filter(|e| or_s(e, "id") == r.id)
            .cloned()
            .collect();
        flying.extend(tasks.iter().map(|t| format!("{feature} {t}")));
        view.landings.push(Landing {
            name: format!("{} {}", scene::number(&feature), tasks.join(" "))
                .trim()
                .to_owned(),
            t0: r.t0,
            phase,
            rows: read.booked(&own, read.aside)?.1,
        });
    }
    let mut told: HashSet<String> = HashSet::new();
    // a task's LATEST carry is the one a landing waits on
    for (_, at, detail) in carried.iter().rev() {
        let (number, tasks) = held::holder(detail);
        let number = number.as_str();
        for task in &tasks {
            let mine = |b: &&book::Batch| b.listed(number, task).is_some();
            let landed = batches
                .iter()
                .filter(mine)
                .any(|b| b.landed().is_some_and(|t| t >= *at));
            let key = format!("{number} {task}");
            for b in view.blocks.iter_mut().filter(|b| b.holder == key) {
                // latest first: an earlier carry never replaces the one already written
                b.carried = b.carried.or(Some(*at));
            }
            if landed
                || flying.iter().any(|f| {
                    scene::number(f.split(' ').next().unwrap_or("")) == number
                        && f.ends_with(&format!(" {task}"))
                })
                || !told.insert(key.clone())
            {
                continue;
            }
            let failed = batches
                .iter()
                .filter(mine)
                .flat_map(|b| &b.attempts)
                .filter(|a| !a.landed && !a.open && a.t0 >= *at)
                .map(|a| a.t1)
                .reduce(f64::max);
            view.staged.push(format!(
                "{key}: carried {}, {} min ago; {}",
                render::hms(*at),
                render::m(now - at),
                failed.map_or_else(
                    || "no `make land` has named it".to_owned(),
                    |t| format!(
                        "a landing naming it went red at {} and none has run since",
                        render::hms(t)
                    )
                )
            ));
        }
    }
    Ok(())
}

// Lists the hand-ins of `handed`, made by `now`, that wait to be promoted: `staging` holds their commit and `develop` does not. A
// task already listed by its carry keeps that line.
fn promotable(root: &Path, handed: &[tiers::HandIn], now: f64, view: &mut View) {
    let range = "refs/heads/develop..refs/heads/staging";
    let ahead = git_line(root, &["rev-list", range, "--"]);
    let ahead: HashSet<&str> = ahead.split_whitespace().collect();
    for (at, _, commit, detail) in handed {
        let (number, tasks) = held::holder(detail);
        let listed = tasks.iter().any(|t| {
            let name = format!("{number} {t}: ");
            view.staged.iter().any(|s| s.starts_with(&name))
        });
        if *at <= now && !listed && ahead.contains(commit.as_str()) {
            view.staged.push(format!(
                "{detail}: handed in {}, {} min ago; on `staging`, not yet on `develop`",
                render::hms(*at),
                render::m(now - at)
            ));
        }
    }
}

// The view of the clone `root` at `now`; `back_h` hours are read back where given.
//
// # Errors
//
// A log, line or transcript the reader cannot read.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the lines read, top to bottom: split, each half would take the other's state"
)]
pub fn view(root: &Path, projects: &Path, now: f64, back_h: Option<f64>) -> Result<View, Raised> {
    let common = common_git_dir(root);
    let trees = builder_pool::read(&common);
    let held = trees
        .iter()
        .filter(|t| !t.free())
        .filter_map(|t| ts(&t.since).ok());
    let lo = back_h.map_or_else(
        || held.fold(now - BACK_H * 3600.0, f64::min),
        |h| now - h * 3600.0,
    );
    // a log not written since the read-back holds no line of it
    let logs: Vec<(String, PathBuf)> = all_logs(root)
        .into_iter()
        .filter(|(_, p)| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .is_none_or(|d| d.as_secs_f64() >= lo)
        })
        .collect();
    let mut got = load(&logs, &iso_of(lo), &iso_of(now.ceil()))?;
    let pools = held::logs(&bases(root));
    let (takes, handed) = (tiers::takes_in(&pools), tiers::hand_ins_in(&pools));
    // the set-aside lines are not cut at the window's end by the reader: a view as of a past moment reads none after it
    got.aside.retain(|e| t_of(e).is_ok_and(|t| t <= now));
    held::retask(&mut got.aside, &held::of(root), "");
    let mut sids: Vec<String> = got.stream.iter().map(|e| or_s(e, "sid")).collect();
    sids.sort();
    sids.dedup();
    let span = (lo, now);
    let subs = columns::read_subagents(&sids, projects, span, columns::Each::default());
    let queued = &subs.enqueued;
    let goal = columns::default_goal(&karo_text::makefile::text(root).unwrap_or_default());
    let read = Read {
        stream: &got.stream,
        aside: &got.aside,
        subs: &subs,
        queued,
        goal: &goal,
        span,
    };
    let scene = Scene::of(&got.stream)?;
    let pool: Vec<String> = trees
        .iter()
        .map(|t| tiers::dir_name(&t.tree.to_string_lossy()))
        .collect();
    let mut view = View {
        span,
        cap: karo_lane_facts::knobs::context_cap_at(&common),
        ..View::default()
    };
    let runners = paged::runners(&common, span);
    let mut placed: HashSet<String> = HashSet::new();
    for tree in &trees {
        if tree.free() {
            view.free.push((
                tiers::dir_name(&tree.tree.to_string_lossy()),
                tree.since.clone(),
            ));
            continue;
        }
        let since = ts(&tree.since).unwrap_or(lo);
        let mine: Vec<String> = scene
            .order
            .iter()
            .filter(|a| {
                let s = &scene.seen[*a];
                s.builder()
                    && s.t0 >= since
                    && tree.tasks.contains(&s.task)
                    && scene::number(&s.feature) == tree.feature
            })
            .cloned()
            .collect();
        if mine.is_empty() {
            view.blocks.push(Block {
                holder: tree.holder(),
                tree: Some((tiers::dir_name(&tree.tree.to_string_lossy()), since)),
                ..Block::default()
            });
            continue;
        }
        placed.extend(scene.family(&mine));
        view.blocks
            .push(block(&read, &scene, &mine, (Some(tree), &pool), projects)?);
    }
    for aid in scene.order.iter().filter(|a| scene.running(a)) {
        let s = &scene.seen[aid];
        // a page session's agents are its own, booked in its block
        if placed.contains(aid) || runners.iter().any(|r| r.has(&s.sid)) {
            continue;
        }
        if s.builder() {
            placed.extend(scene.family(std::slice::from_ref(aid)));
            view.blocks.push(block(
                &read,
                &scene,
                std::slice::from_ref(aid),
                (None, &pool),
                projects,
            )?);
        } else {
            view.others.push(format!(
                "{} agent {} ({}), dispatched by the session: {} min in",
                s.kind,
                render::short(aid),
                s.name(),
                render::m(now - s.t0)
            ));
        }
    }
    landings(&read, &scene, (&takes, &handed), &mut view)?;
    promotable(root, &handed, now, &mut view);
    for r in runners {
        view.pages.push(paged::book(&read, &scene, r, projects)?);
    }
    Ok(view)
}

// `karo-gate measure task-progress [--root R] [--back <N>h] [--at <ISO UTC>]`; `now` is the moment described where `--at` names
// none.
#[must_use]
pub fn cli(args: &[String], projects: &Path, now: f64) -> Reply {
    let specs = [
        Spec::value("--root"),
        Spec::value("--back"),
        Spec::value("--at"),
    ];
    let usage =
        "usage: karo-gate measure task-progress [--root <tree>] [--back <N>h] [--at <ISO UTC>]\n";
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{usage}{why}\n"), 2),
    };
    let back = p.text("--back", "");
    let back_h = back.strip_suffix('h').and_then(|n| n.parse::<f64>().ok());
    if !back.is_empty() && back_h.is_none() {
        return reply(
            String::new(),
            format!("task-progress: BACK={back}: <N>h, e.g. BACK=6h\n{usage}"),
            2,
        );
    }
    let root = match given_root(p.text("--root", ".")) {
        Ok(root) => root,
        Err(said) => return said,
    };
    // `--at <ISO>`: the view as of a past moment, from the lines up to it (a replay: a transcript read today can name a later end)
    let now = match p.text("--at", "") {
        "" => Ok(now),
        at => ts(at),
    };
    let seen = now.and_then(|now| view(&root, projects, now, back_h));
    match seen {
        Ok(v) => reply(render::render(&v), String::new(), 0),
        Err(why) => reply(String::new(), format!("{why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
