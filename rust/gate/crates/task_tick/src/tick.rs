// `l7r-gate tick <feature> <task> <note> [--boxes] [--note-from-env] [--landing]` - `make tick`: one task ticked in a feature's tasks.md,
// with its verify note. It is a tool of its own, and one that refuses rather than guesses, because a tick written by a script made up on
// the spot can match nothing and say nothing, or cut the file short.
//
// - `note` becomes `verify: DONE. <note>`.
// - `--boxes` ticks a physical task's research boxes.
// - `--note-from-env` takes the note from `$TICK_NOTE`, because a note quoting code in backticks must never pass through a shell that would
//   run it.
// - `--landing` is `make land`'s tick, written before the push that carries it, for a task named in `L7R_LAND_TICKS`.
//
// A refused tick writes nothing to the feature's files. The last tick closes the feature only past the closing check, and a tick archives
// the plan's finished sections and the ticked tasks.
//
// Its other forms:
//
// - `--land-check <feature> <note> <task>... [--boxes]` prints as JSON what `make land`'s first pass asks of each task ([`checks`]); the
//   landing itself asks in process.
// - `--resolve <feature>` prints the repository's root and the feature's directory as JSON. No command of ours calls it; it is kept so that
//   no command form disappears unannounced.
// - `--archive <feature>` moves the feature's ticked tasks to tasks-done.md, one part of the tick's last step.

pub mod briefed;
mod carried;
mod late;
pub mod leaving;
pub mod refusal;
pub mod text;

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_reviews::reviews::closing::landing::{self, Ticked};
use l7r_lane_facts::switches::DEFERRED_ANSWER;
use l7r_records::features::{lookup::is_home_dir, shelf, task_view, tasks};
use l7r_text::pyjson::dumps;
use serde_json::{json, Value};

use crate::{raised, read_strict, reply, Reply};
pub use refusal::{Ask, Env, Section};
use text::Refused;

// The error of a [`Raise`] is the message of what failed, some worded as the Python exception each stands for.
pub use l7r_gate_task_base::place::{repo_root, spec_dir, Raise};

// The name the tick's automatic archive step is recorded under in the usage log (`usage_log`), registered in `scripts/tool-registry.json`.
// The tick itself records no run.
const USAGE_LOG_TOOL: &str = "tick-archive";

// The environment word `land --tick` sets where it files the tick's commit onto `staging`. The tick then writes the box alone and leaves
// the archive move to that filing, which makes it on the commit `staging` takes after its merge, so that no tasks-done.md or part is
// written on two sides.
pub const ARCHIVED_AT_FILING: &str = "L7R_TICK_ARCHIVED_AT_FILING";

// The usage texts keep the name of the script this command replaced; tests hold them word for word.
const USAGE: &str =
    "usage: tick-task.py <feature> <task> <note> [--boxes]   (make tick F=188 T=T03 NOTE=...)";
const LAND_USAGE: &str = "usage: tick-task.py --land-check <feature> <note> <task>... [--boxes]";

// What `make land`'s first pass asks of one task. `tick` is the refusal [`text::tick`] raises, "" when it would tick. `refusal` is what
// [`refusal::refusal`] says with the landed check left out, "" when none; it is not asked where the tick refused. `box_open` says whether
// [`text::boxes_refusal`] finds a research box open, which the landing reads to choose `--boxes` for the task's tick under `BOXES=1`.
#[derive(Debug, PartialEq, Eq)]
pub struct Checked {
    pub task: String,
    pub tick: String,
    pub refusal: String,
    pub box_open: bool,
}

// The first pass's question of every task in `dir`, its tasks.md read once.
//
// `section` says whether the tasks' plan sections are owed ([`Section`]). `Closing`, a build half's hand-in alone, also puts off the
// feature-close check ([`close_owed`]).
//
// # Errors
// tasks.md is missing or unreadable, or a refusal could not be asked.
pub fn checks(
    root: &Path,
    dir: &Path,
    note: &str,
    tasks: &[String],
    boxes: bool,
    env: Env,
    section: Section,
) -> Raise<Vec<Checked>> {
    checks_of(root, dir, note, (tasks, &[]), boxes, env, section)
}

// [`checks`] of `tasks` in a landing that also ticks `batch`, its tasks of every feature, each named with its feature. A round-arbiter
// tooling fix may stand in a task of another feature than the one whose ruling asked for it. Where the landing carries that fix, it excuses
// this feature's hold (`landing::fix_hold_landing`); told of this feature's tasks alone, the check would refuse their ticks in the very
// batch that carries the fix.
//
// # Errors
// As [`checks`].
pub fn checks_of(
    root: &Path,
    dir: &Path,
    note: &str,
    (tasks, batch): (&[String], &[Ticked]),
    boxes: bool,
    env: Env,
    section: Section,
) -> Raise<Vec<Checked>> {
    // the whole open tasks, a rolled-over part's too
    let text = crate::open_tasks::whole(dir)?;
    let deferred = l7r_lane_facts::switches::research(root).deferred();
    // the plan is judged once for the pass, on its first task to reach the gate: nothing below writes what it reads
    let shared = l7r_gate_plan::plan::Shared::default();
    let mut out = Vec::new();
    for task in tasks {
        let box_open = !text::boxes_refusal(&text, task, false, deferred).is_empty();
        let row = match tick_text(dir, &text, task, note, false) {
            Err(Refused::Value(why) | Refused::Exit(why)) => Checked {
                task: task.clone(),
                tick: why,
                refusal: String::new(),
                box_open,
            },
            Ok(_) => {
                let mut ask = pass_ask((root, dir, task, note), env, (tasks, batch), section);
                ask.shared = Some(&shared);
                Checked {
                    task: task.clone(),
                    tick: String::new(),
                    refusal: refusal::refusal(&ask, false, boxes)?.0,
                    box_open,
                }
            }
        };
        out.push(row);
    }
    // a build half's feature close is its closing half's to answer, as the section is, so it is put off with it
    if section != Section::Closing {
        close_owed(root, dir, (&text, note), env, batch, &mut out)?;
    }
    Ok(out)
}

// The first pass's [`Ask`] of `task` of `dir` in a landing of `tasks` beside `batch`.
fn pass_ask<'a>(
    (root, dir, task, note): (&'a Path, &'a Path, &'a str, &'a str),
    env: Env<'a>,
    (tasks, batch): (&[String], &[Ticked]),
    section: Section,
) -> Ask<'a> {
    let mut ask = Ask::with_env(root, dir, task, note, env);
    ask.landing = tasks.to_vec();
    ask.batch = batch.to_vec();
    ask.section = section;
    ask
}

// The closing check, asked with the first pass. [`tick`] asks it only at the tick that leaves no open box, which `make land` writes after
// its gate, so a landing of a feature's last tasks would run its whole gate and only then be refused for a missing report. Where the tasks
// that would tick are every open box of `text`, the closing check's reasons join the last one's refusal, in the tick's own words.
fn close_owed(
    root: &Path,
    dir: &Path,
    (text, note): (&str, &str),
    env: Env,
    batch: &[Ticked],
    rows: &mut [Checked],
) -> Raise<()> {
    if is_home_dir(dir) {
        return Ok(());
    }
    let open = l7r_records::features::splitlines(text)
        .iter()
        .filter(|l| l.starts_with("- [ ] "))
        .count();
    let ticking = rows.iter().filter(|r| r.tick.is_empty()).count();
    let Some(last) = rows.iter().rfind(|r| r.tick.is_empty()) else {
        return Ok(());
    };
    if open != ticking {
        return Ok(());
    }
    // what a task can hold is no reason here: the tick files that task
    let mut reasons = closes_of(&Ask::with_env(root, dir, &last.task, note, env))?.reasons;
    // a tooling fix pending on one of these tasks is carried by the landing that ticks them, so it is no reason here
    let own: Vec<String> = rows.iter().map(|r| r.task.clone()).collect();
    let landing = [landing::of(dir, &own), batch.to_vec()].concat();
    let carried = landing::fix_hold_landing(dir, root, &landing, &[]).is_empty();
    reasons.retain(|r| !(carried && r.contains("tooling fix is open")));
    if let Some(last) = rows
        .iter_mut()
        .rfind(|r| r.tick.is_empty())
        .filter(|_| !reasons.is_empty())
    {
        let sep = if last.refusal.is_empty() { "" } else { "\n" };
        last.refusal = format!("{}{sep}{}", last.refusal, closing_said(&reasons));
    }
    Ok(())
}

// [`text::tick`] over tasks.md, a task that has moved to tasks-done.md refused as "already ticked" and not as "no open task". Only a `-
// [x]` in lower case counts there, as it does in tasks.md.
fn tick_text(
    dir: &Path,
    text: &str,
    task: &str,
    note: &str,
    boxes: bool,
) -> Result<(String, String), Refused> {
    match text::tick(text, task, note, boxes) {
        Err(Refused::Value(why))
            if why.starts_with("no open task")
                && tasks::done_text(dir)
                    .unwrap_or_default()
                    .lines()
                    .any(|l| text::task_line("x", task).is_match(l).unwrap_or(false)) =>
        {
            Err(Refused::Value(format!("{task} is already ticked")))
        }
        other => other,
    }
}

// `--land-check <feature> <note> <task>... [--boxes]`: [`checks`] as JSON, `[{"task", "tick", "refusal", "box_open"}, ...]`.
fn land_check_cli(words: &[String], cwd: &Path, env: Env) -> Reply {
    let boxes = words.iter().any(|a| a == "--boxes");
    let args: Vec<&String> = words.iter().filter(|a| *a != "--boxes").collect();
    if args.len() < 3 {
        return reply(String::new(), format!("{LAND_USAGE}\n"), 2);
    }
    let root = repo_root(cwd);
    let Some(dir) = spec_dir(&root, args[0]) else {
        return no_dir(args[0], &root);
    };
    let tasks: Vec<String> = args[2..].iter().map(|t| (*t).clone()).collect();
    match checks(&root, &dir, args[1], &tasks, boxes, env, Section::Owed) {
        Ok(rows) => {
            let list: Vec<Value> = rows
                .into_iter()
                .map(|r| json!({"task": r.task, "tick": r.tick, "refusal": r.refusal, "box_open": r.box_open}))
                .collect();
            reply(
                format!("{}\n", dumps(&Value::Array(list), None, true)),
                String::new(),
                0,
            )
        }
        Err(why) => raised("tick", String::new(), "", &why),
    }
}

fn no_dir(feature: &str, root: &Path) -> Reply {
    reply(
        String::new(),
        format!(
            "tick: no single feature {feature} under {}\n",
            root.display()
        ),
        2,
    )
}

// The closing check at the tick that would close the feature: may it close? The refusal goes to `err`, and the task that holds what it
// closes without to `out`.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
fn closing(ask: &Ask, out: &mut String, err: &mut String) -> Raise<bool> {
    let close = closes_of(ask)?;
    if !close.reasons.is_empty() {
        let _ = writeln!(err, "{}", closing_said(&close.reasons));
        return Ok(false);
    }
    if let Some(said) = close.hold(ask.dir)? {
        let _ = writeln!(out, "tick: {said}");
    }
    Ok(true)
}

// What the closing check says of the feature of `ask`.
fn closes_of(ask: &Ask) -> Raise<l7r_gate_reviews::reviews::closing::Closes> {
    closes_in(&ask.tree, &ask.root, ask.dir)
}

// What the closing check says of the feature at `dir` of the repository `root`, by the exempt list of the tree `tree`.
//
// # Errors
// As `reviews::closing::closes`.
pub fn closes_in(
    tree: &Path,
    root: &Path,
    dir: &Path,
) -> Raise<l7r_gate_reviews::reviews::closing::Closes> {
    let tools = l7r_gate_reviews::reviews::closing::Tools {
        tree,
        impl_check: l7r_gate_claims::claims::impl_check::missing_each,
    };
    l7r_gate_reviews::reviews::closing::closes(&tools, &root.join("specs"), dir)
}

// The tick's refusal for the closing check's `reasons`.
fn closing_said(reasons: &[String]) -> String {
    format!(
        "tick: refused - this tick would close the feature, and:\n  {}",
        reasons.join("\n  ")
    )
}

// One task ticked in `dir` of `root`; the reply is what `make tick` prints. Every refusal is asked first (the landed check left out when
// `landing`), then the closing check at the last tick, and what is finished is archived after. `make land` ticks its tasks through this in
// process.
#[must_use]
pub fn tick(ask: &Ask, boxes: bool, landing: bool) -> Reply {
    let Ask {
        root,
        dir,
        task,
        note,
        ..
    } = *ask;
    let (mut out, mut err) = (String::new(), String::new());
    // where the open tasks stand: the standalone tasks' home has no list
    let path = if is_home_dir(dir) {
        dir.to_path_buf()
    } else {
        dir.join("tasks.md")
    };
    // a hand tick on main under the staged tiers, refused before anything is read
    if let Some(why) = (!landing).then(|| refusal::on_main(root)).flatten() {
        return reply(out, format!("{why}\n"), 2);
    }
    // the refusals read a tooling fix pending on a task ticked in this tree as done, so nothing is settled here
    let (why, message) = match refusal::refusal(ask, !landing, boxes) {
        Ok(found) => found,
        Err(why) => return raised("tick", out, &err, &why),
    };
    if !message.is_empty() {
        let _ = writeln!(out, "{message}");
    }
    if !why.is_empty() {
        return reply(out, format!("{why}\n"), 2);
    }
    // the whole open tasks, a rolled-over part's too: the box, a late note and the GM's box may stand in different files
    let text = match crate::open_tasks::whole(dir) {
        Ok(t) => t,
        Err(why) => return raised("tick", out, &err, &why),
    };
    // a note folded into the task while its builder was at work, or filed after its last hand-in, may not be built: it is kept open as a
    // box of its own and not archived with the task
    let late = match late::split(root, dir, &text, task) {
        Ok(late) => late,
        Err(why) => return raised("tick", out, &err, &why),
    };
    let text = &late.text;
    let (new, line) = match tick_text(dir, text, task, note, boxes) {
        Ok(done) => done,
        Err(Refused::Value(why)) => {
            return reply(
                out,
                format!("tick: refused - {why} ({})\n", path.display()),
                2,
            )
        }
        Err(Refused::Exit(why)) => return reply(out, format!("{why}\n"), 1),
    };
    // a task built inside another's section, its refusals asked above: its box says so, and its stub goes
    let (new, host) = inside_box(dir, task, new, &line);
    // the tasks that only look something up, where they are all else left, are judged as gone: they go once the tick is written
    let (new, leaving) = match leaving::judged(ask, &new) {
        Ok(judged) => judged,
        Err(why) => return raised("tick", out, &err, &why),
    };
    // the GM's box, where it is the one left open, is ticked with the task if his review is owed nothing and the close check passes
    let (new, gm_said) = match gm_box(ask, new) {
        Ok(done) => done,
        Err(why) => return raised("tick", out, &err, &why),
    };
    let remaining = l7r_records::features::splitlines(&new)
        .iter()
        .filter(|l| l.starts_with("- [ ] "))
        .count();
    // the standalone tasks' home is no feature, and never closes
    let closes = remaining == 0 && !is_home_dir(dir);
    if closes && gm_said.as_ref().is_none_or(|(ticked, _)| !ticked) {
        // the last tick closes the feature, so what its close owes is asked first
        match closing(ask, &mut out, &mut err) {
            Ok(true) => {}
            Ok(false) => return reply(out, err, 2),
            Err(why) => return raised("tick", out, &err, &why),
        }
    }
    let unqueued = match written(ask, &new, &late, host.as_ref(), boxes) {
        Ok(unqueued) => unqueued,
        Err(why) => return raised("tick", out, &err, &why),
    };
    let rel = match from_root(&path, root) {
        Ok(rel) => rel,
        Err(why) => return raised("tick", out, &err, &why),
    };
    let shown: String = line.chars().take(90).collect();
    let _ = writeln!(
        out,
        "ticked {shown}\n{remaining} task(s) still open in {}",
        rel.display()
    );
    if unqueued {
        let _ = writeln!(out, "{task}'s line taken out of its queue.txt");
    }
    for said in &late.said {
        let _ = writeln!(out, "{said}");
    }
    if let Some((_, said)) = &gm_said {
        let _ = writeln!(out, "{said}");
    }
    if let Some(h) = &host {
        match inside_written(ask, h) {
            Ok(said) => out.push_str(&said),
            Err(why) => return raised("tick", out, &err, &why),
        }
    }
    if let Err(why) = leaving.go(ask, &mut out) {
        return reply(out, err + &why, 1);
    }
    // where the tick's commit is filed onto `staging`, the archive move is that filing's ([`ARCHIVED_AT_FILING`])
    if (ask.env)(ARCHIVED_AT_FILING).is_some() {
        return reply(out, err, 0);
    }
    let changed = archived(dir, "tick", true, &mut out, &mut err);
    // the plan's archive and the tasks' are recorded as one step, on every tick
    let outcome = if changed { "changed" } else { "unchanged" };
    l7r_base::usage::record(root, USAGE_LOG_TOOL, "step", outcome);
    reply(out, err, 0)
}

// The finished text of feature directory `dir` archived, each step said under `tool`'s name: the tick's last step, and that of the filing
// onto `staging`. Returns whether a plan section or a ticked task moved. `plan` false leaves plan.md as it stands, for a filing that writes
// it no section.
pub fn archived(dir: &Path, tool: &str, plan: bool, out: &mut String, err: &mut String) -> bool {
    // The plan's finished sections go at every tick, unasked: left as a step to remember, they pile up in plan.md and every review reads
    // them.
    let moved = if plan && dir.join("plan.md").is_file() {
        l7r_gate_plan::plan::archive_finished(dir)
    } else {
        Vec::new()
    };
    if !moved.is_empty() {
        let _ = writeln!(
            out,
            "{tool}: archived the plan sections of {} to plan-done.md",
            moved.join(", ")
        );
    }
    // The ticked tasks go too, so that whoever reads tasks.md reads the open ones. The task stays ticked whatever the archive does; one
    // that cannot move stays in tasks.md, and that is said.
    let archived = match tasks::archive(dir) {
        Ok(ids) => ids,
        Err(why) => {
            let _ = writeln!(err, "{tool}: the ticked tasks stay in tasks.md - {why}");
            Vec::new()
        }
    };
    if !archived.is_empty() {
        let _ = writeln!(
            out,
            "{tool}: archived the ticked task(s) {} to tasks-done.md",
            archived.join(", ")
        );
    }
    // Open tasks can run past the md-size bar by themselves, since a late note kept open as a box of its own adds to them. So what is left
    // past the bar after the archive moves its oldest tasks into `tasks/` parts, as the filing of a new task does.
    match l7r_records::features::archive::tasks_parts::write(dir) {
        Ok(parts) if !parts.is_empty() => {
            let _ = writeln!(out, "{tool}: tasks.md ran past the md-size bar, so its oldest open tasks moved whole into {}", parts.join(", "));
        }
        Ok(_) => {}
        Err(why) => {
            let _ = writeln!(
                err,
                "{tool}: tasks.md could not roll over (477 T330): {why}"
            );
        }
    }
    // Where the feature's records are split into parts (`make archive-split`), what this tick archived joins the parts. A flat record past
    // `archive::TRIGGER`, the md-size bar, is split here unasked.
    // PROCESS: PLAN_READ_BY_SECTION.cut_when
    match l7r_records::features::archive::fold(dir, false) {
        Ok(parts) if !parts.is_empty() => {
            let _ = writeln!(
                out,
                "{tool}: folded the archive into {} part(s) under {}/archive/",
                parts.len(),
                dir.display()
            );
        }
        Ok(_) => {}
        Err(why) => {
            let _ = writeln!(err, "{tool}: the archive stays flat - {why}");
        }
    }
    // The parts, the index and a first flat tail are new files, which a filing of tracked changes (`make file-staged`) does not take, so
    // they are staged here.
    if let Err(why) = l7r_records::features::archive::stage(dir) {
        let _ = writeln!(
            err,
            "{tool}: the archive's new files stay unstaged - {why}; git add them before filing"
        );
    }
    !(moved.is_empty() && archived.is_empty())
}

// What a tick writes, every refusal asked: the lists as `new` has them, the late notes kept open, the task's own file closed and its queue
// line taken out; whether there was one.
fn written(
    ask: &Ask,
    new: &str,
    late: &late::Split,
    host: Option<&l7r_gate_plan::plan::Host>,
    boxes: bool,
) -> Raise<bool> {
    crate::open_tasks::write(ask.dir, crate::open_tasks::lists(new))?;
    late.write(ask.dir)?;
    file_closed(ask.dir, ask.task, ask.note, host, boxes)?;
    l7r_lane::queue_line::take_out(ask.dir, &[ask.task])
}

// `path` from `root`.
fn from_root<'p>(path: &'p Path, root: &Path) -> Raise<&'p Path> {
    let outside = |_| {
        format!(
            "ValueError: {} is not in the subpath of {}",
            path.display(),
            root.display()
        )
    };
    path.strip_prefix(root).map_err(outside)
}

// The GM's box ticked with the last task. Where the tick leaves the GM-review box the one open box, no row of gm-review.jsonl waits on the
// GM and the close check passes, the box is ticked in `new` as `make gm-reviewed` ticks it, so that tasks.md agrees with the state rule,
// which reads such a feature as closed. A row still unreviewed leaves the box to the GM, and nothing is said. An owed close check leaves it
// open and says so. The task's tick stands either way.
//
// Returns the text and `(ticked, the line)`, none where the box is not the one left open or a row waits.
// PROCESS: GM_REVIEW_AFTER_LANDING.box_follows_rows
fn gm_box(ask: &Ask, new: String) -> Raise<(String, Option<(bool, String)>)> {
    if !l7r_records::features::only_gm_open(&new) || l7r_records::features::gm_rows(ask.dir)? > 0 {
        return Ok((new, None));
    }
    let close = closes_of(ask)?;
    if !close.reasons.is_empty() {
        let said = format!(
            "tick: the GM review box stays open - its close check owes: {}",
            close.reasons.join("; ")
        );
        return Ok((new, Some((false, said))));
    }
    let ticked = l7r_records::features::gm_boxes_ticked(&new);
    let mut said =
        "tick: the GM review box ticked too - no row of his to review, the close check passed"
            .to_owned();
    if let Some(held) = close.hold(ask.dir)? {
        let _ = write!(said, "\ntick: {held}");
    }
    Ok((ticked, Some((true, said))))
}

// `new`, the tasks' text with `task` ticked on `line`, with ` built inside T<host>` appended to that line where a section names the
// task built inside it ([`l7r_gate_plan::plan::built_inside`]); and that host.
fn inside_box(
    dir: &Path,
    task: &str,
    new: String,
    line: &str,
) -> (String, Option<l7r_gate_plan::plan::Host>) {
    let Some(host) = l7r_gate_plan::plan::built_inside(dir, task) else {
        return (new, None);
    };
    let suffix = l7r_gate_plan::plan::box_suffix(&host.task);
    (
        new.replacen(line, &format!("{line}{suffix}"), 1),
        Some(host),
    )
}

// `task`'s own file closed with what was verified, its research boxes ticked where `boxes` asks it, where the task is one; nothing where it
// is a line.
fn file_closed(
    dir: &Path,
    task: &str,
    note: &str,
    host: Option<&l7r_gate_plan::plan::Host>,
    boxes: bool,
) -> Raise<()> {
    let files = task_view::of_dir(dir);
    let Some(file) = task_view::holding(&files, task).filter(|f| f.open) else {
        return Ok(());
    };
    let verified = format!(
        "DONE. {}",
        note.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let mut fields = vec![(task_view::VERIFY, verified.as_str())];
    if let Some(host) = host {
        fields.push((task_view::BUILT_INSIDE, &host.task));
    }
    if boxes {
        let at = task_view::on_disk(dir, file);
        let new = task_view::boxes_ticked(&read_strict(&at)?, DEFERRED_ANSWER);
        crate::write_file(&at, new.as_bytes())?;
    }
    task_view::close(dir, file, &fields)
}

// The tick of a task built inside `host`'s section, after its box: its unfilled stub removed from plan.md, where one stands, and a
// `TaskBuiltInside` line written to the feature's event log. Returns what it says.
fn inside_written(ask: &Ask, host: &l7r_gate_plan::plan::Host) -> Raise<String> {
    let (dir, task) = (ask.dir, ask.task);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut said = format!("tick: {task} closed built inside {}'s section", host.task);
    // the stub is taken from the file holding it, plan.md or a rolled-over part; a plan.md gone is an empty plan
    for path in l7r_records::features::archive::plan_parts::files(dir) {
        let plan = path
            .is_file()
            .then(|| read_strict(&path))
            .transpose()?
            .unwrap_or_default();
        if let Ok(Some(left)) = l7r_gate_plan::plan::template::without_stub(&plan, task) {
            crate::write_file(&path, left.as_bytes())?;
            let rel = path
                .strip_prefix(dir)
                .unwrap_or(&path)
                .display()
                .to_string();
            let _ = write!(said, ", its unfilled plan stub removed from {name}/{rel}");
            let _ = l7r_records::features::archive::plan_parts::tidy(dir);
            break;
        }
    }
    let row = json!({"ev": "TaskBuiltInside", "src": "tick", "task": task, "host": host.task, "what": host.what});
    let row = row.as_object().cloned().unwrap_or_default();
    if let Some(log) =
        l7r_event_log::guards::event_log_hooks::append_row_with(ask.root, Some(&name), row, ask.env)
    {
        let _ = write!(said, "; recorded in {}", log.display());
    }
    Ok(said + "\n")
}

// `--resolve <feature>`: `[root, dir or null]`, the root and the feature's directory as the tick finds them.
fn resolve_cli(args: &[String], cwd: &Path) -> Reply {
    if args.len() != 1 {
        return reply(
            String::new(),
            "usage: l7r-gate tick --resolve <feature>\n".to_owned(),
            2,
        );
    }
    let root = repo_root(cwd);
    let dir = spec_dir(&root, &args[0]).map(|d| d.display().to_string());
    let said = json!([root.display().to_string(), dir]);
    reply(format!("{}\n", dumps(&said, None, true)), String::new(), 0)
}

// `--archive <feature>`: the ticked tasks' part of the archive step alone, every one that may move going to tasks-done.md. It is for a
// feature whose ticked tasks still stand in tasks.md and that has no plan.md for `make plan-archive` to run it. No run is recorded.
fn archive_cli(args: &[String], cwd: &Path) -> Reply {
    if args.len() != 1 {
        return reply(
            String::new(),
            "usage: l7r-gate tick --archive <feature>\n".to_owned(),
            2,
        );
    }
    let root = repo_root(cwd);
    let Some(dir) = spec_dir(&root, &args[0]) else {
        return no_dir(&args[0], &root);
    };
    match tasks::archive(&dir) {
        Ok(ids) => reply(
            format!(
                "tick --archive: {} ticked task(s) moved to {}/tasks-done.md: {}\n",
                ids.len(),
                dir.file_name().unwrap_or_default().to_string_lossy(),
                if ids.is_empty() {
                    "none".to_owned()
                } else {
                    ids.join(", ")
                }
            ),
            String::new(),
            0,
        ),
        Err(why) => reply(String::new(), format!("tick --archive: {why}\n"), 1),
    }
}

// `l7r-gate tick ...` from `cwd`, the process's environment read.
#[must_use]
pub fn cli(words: &[String], cwd: &Path) -> Reply {
    cli_with(words, cwd, &|k| std::env::var(k).ok())
}

// `l7r-gate tick ...` from `cwd`, `env` what the environment says.
pub fn cli_with(words: &[String], cwd: &Path, env: Env) -> Reply {
    cli_letting(words, cwd, env, None)
}

// [`cli_with`], a tick that leaves its feature only `lookups` letting them go ([`leaving`]).
pub fn cli_letting(
    words: &[String],
    cwd: &Path,
    env: Env,
    lookups: Option<&dyn leaving::Lookups>,
) -> Reply {
    match words.first().map(String::as_str) {
        Some("--land-check") => return land_check_cli(&words[1..], cwd, env),
        Some("--resolve") => return resolve_cli(&words[1..], cwd),
        Some("--archive") => return archive_cli(&words[1..], cwd),
        _ => {}
    }
    let flag = |f: &str| words.iter().any(|a| a == f);
    let (boxes, from_env, landing) = (flag("--boxes"), flag("--note-from-env"), flag("--landing"));
    let mut args: Vec<String> = words
        .iter()
        .filter(|a| !matches!(a.as_str(), "--boxes" | "--note-from-env" | "--landing"))
        .cloned()
        .collect();
    if from_env && args.len() == 2 {
        args.push(env("TICK_NOTE").unwrap_or_default());
    }
    if args.len() != 3 {
        return reply(String::new(), format!("{USAGE}\n"), 2);
    }
    let (feature, task, note) = (&args[0], &args[1], &args[2]);
    let root = repo_root(cwd);
    let Some(dir) = spec_dir(&root, feature) else {
        return no_dir(feature, &root);
    };
    let path = dir.join("tasks.md");
    if !path.is_file() {
        return reply(
            String::new(),
            format!("tick: {} does not exist\n", path.display()),
            2,
        );
    }
    let ticks = env("L7R_LAND_TICKS").unwrap_or_default();
    // `--landing` leaves the landed check out, so it is `make land`'s alone
    if landing && !l7r_text::py_text::split(&ticks).contains(&task.as_str()) {
        return reply(String::new(), format!("tick: refused - --landing is `make land`'s, for a task it names in L7R_LAND_TICKS; {task} is not one - make land F={feature} T={task}\n"), 2);
    }
    // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
    // no hand tick waits on the lane, because the lane ticks nothing
    let mut ask = Ask::with_env(&root, &dir, task, note, env);
    ask.lookups = lookups;
    let mut said = tick(&ask, boxes, landing);
    // what the task's hand-ins built with it under `ALSO=` was left open for this tick, and is ticked after it (`make land` ticks its own
    // list)
    if !landing {
        said = carried::after(&ask, said);
    }
    // a feature the ticks closed goes to the closed ones; a tick that `staging` takes leaves that to its filing, as it does the archive
    if said.code == 0 && env(ARCHIVED_AT_FILING).is_none() {
        match shelf::settle_uncommitted(&root) {
            Ok(moved) => {
                for line in moved {
                    let _ = writeln!(said.stdout, "tick: {line}");
                }
            }
            Err(why) => {
                let _ = writeln!(
                    said.stderr,
                    "tick: {task} stands ticked; its feature's folder was not settled - {why}"
                );
                said.code = 1;
            }
        }
    }
    said
}

#[cfg(test)]
mod tests;
