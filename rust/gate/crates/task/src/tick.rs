//! `l7r-gate tick <feature> <task> <note> [--boxes] [--note-from-env] [--landing]` - `make tick`: ONE task ticked in a spec-kit feature's
//! tasks.md, with its verify note. Ported from `scripts/tick-task.py` by feature 449 T131 (`ask:449-phase3-remainder` Q2 task A), every
//! refusal and line as the Python had them, the usage text naming `tick-task.py` byte for byte (`ask:449-usage-text`).
//!
//! WHY (feature 188, GM 2026-09-05: *"The idea of a make tick helper. does indeed seem good. So we should go ahead and do that."*). The
//! session that measured the cost of a one-line CSS change found about a third of its model turns were bookkeeping: hand-rolled regex
//! scripts to tick a task, two of which matched nothing and wrote nothing, and one heredoc that truncated a task file before reading it.
//! A single-purpose tool that REFUSES rather than guesses removes the class.
//!
//! `note` becomes `verify: DONE. <note>`; `--boxes` ticks a physical task's research boxes; `--note-from-env` takes the note from
//! `$TICK_NOTE`, because a note quoting code in backticks must never pass through a shell that would run it; `--landing` is `make land`'s
//! tick, written before the push that carries it, for a task named in `L7R_LAND_TICKS`. Refusals exit 2 and write nothing. The last tick
//! closes the feature only past the closing check (feature 375 FR-009/FR-014), and a tick archives the plan's finished sections (feature
//! 385 T63). `--land-check <feature> <note> <task>... [--boxes]` prints, as JSON, what `make land`'s first pass asks of each task, which
//! the land asks in process ([`land_check`]); `--resolve <feature>` prints the repository root and the feature's directory as JSON, no run
//! recorded - its caller `scripts/task-add.py` ported in T135 and asks [`repo_root`] and [`spec_dir`] in process, and the form is kept
//! (T119's rule that no command form vanishes unannounced). `--archive <feature>` moves the feature's ticked tasks to tasks-done.md, the
//! tick's last step alone (feature 449 T142).

pub mod briefed;
mod late;
mod owed;
pub mod refusal;
pub mod text;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_reviews::reviews::closing::landing::{self, Ticked};
use l7r_shared::py_text::strip;
use l7r_shared::pyjson::dumps;
use l7r_shared::speckit::{py_path, tasks};
use serde_json::{json, Value};

use crate::{raised, read_strict, reply, Reply};
pub use refusal::{Ask, Env, Section};
use text::Refused;

/// What raised, as its message: the Python's uncaught exception.
pub type Raise<T> = Result<T, String>;

/// The name the tick's automatic archive step is recorded under in the usage log (`usage_log` by the tool's one writer, feature 406
/// T03, D162), which `scripts/tool-registry.json` registers; the tick itself records no run, as `tick-task.py` recorded none.
const USAGE_LOG_TOOL: &str = "tick-archive";
const USAGE: &str =
    "usage: tick-task.py <feature> <task> <note> [--boxes]   (make tick F=188 T=T03 NOTE=...)";
const LAND_USAGE: &str = "usage: tick-task.py --land-check <feature> <note> <task>... [--boxes]";

/// The repository root: git's answer, or the nearest ancestor holding `specs/` (`tick-task.repo_root`; the land's copy since T121, one
/// copy again here).
#[must_use]
pub fn repo_root(start: &Path) -> PathBuf {
    let out = l7r_gate_core::spawn::output(
        crate::git_command()
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(start),
    );
    match out {
        Ok(o) if o.status.success() => PathBuf::from(strip(&String::from_utf8_lossy(&o.stdout))),
        _ => {
            let here = start.canonicalize().unwrap_or(start.to_path_buf());
            here.ancestors()
                .find(|c| c.join("specs").is_dir())
                .map_or(here.clone(), Path::to_path_buf)
        }
    }
}

/// `specs/<feature>` when that exists, else the ONE `specs/<feature>-*` - None when neither, or several (`tick-task.spec_dir`).
#[must_use]
pub fn spec_dir(root: &Path, feature: &str) -> Option<PathBuf> {
    let specs = root.join("specs");
    // `Path`'s own normal form, as the Python's `root / "specs" / feature` printed it
    let exact = py_path(&specs.join(feature).to_string_lossy());
    if exact.is_dir() {
        return Some(exact);
    }
    let prefix = format!("{feature}-");
    let mut hits: Vec<PathBuf> = std::fs::read_dir(&specs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(&prefix) && e.path().is_dir()
        })
        .map(|e| e.path())
        .collect();
    hits.sort();
    (hits.len() == 1).then(|| hits.remove(0))
}

/// What `make land`'s first pass asks of one task: the refusal [`text::tick`] raises ("" when it would tick), what [`refusal::refusal`]
/// says with the landed check left out ("" when none; not asked where the tick refused), and whether [`text::boxes_refusal`] finds a
/// research box open, which the land reads to choose `--boxes` for the task's tick under `BOXES=1` (feature 449 T121's choice, kept).
#[derive(Debug, PartialEq, Eq)]
pub struct Checked {
    pub task: String,
    pub tick: String,
    pub refusal: String,
    pub box_open: bool,
}

/// The first pass's question of every task in `dir`, its tasks.md read once (`land_check` in the Python, one process for every task as
/// `land.py`'s import asked them in one; in the land's own process since feature 449 T131).
///
/// `section` says whether the tasks' plan sections are owed ([`Section`]): `Closing` at a build half's hand-in alone, which also puts
/// off the feature-close check ([`close_owed`], 461 T60).
///
/// # Errors
/// What the Python raised: tasks.md missing or unreadable, a refusal that could not be asked.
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

/// [`checks`] of `tasks` in a landing that also ticks `batch`, its tasks of every feature qualified (468 T167): a round-arbiter
/// tooling fix pending on one of them for THIS feature's ruling is carried by the landing (`landing::fix_hold_landing`), so this
/// feature's hold excuses it - where only the fix's own feature's tasks were told, the home's ticks were refused in the very batch
/// that carried the fix (ask:468-tick-guard-deadlock).
///
/// # Errors
/// As [`checks`].
pub fn checks_of(
    root: &Path,
    dir: &Path,
    note: &str,
    (tasks, batch): (&[String], &[Ticked]),
    boxes: bool,
    env: Env,
    section: Section,
) -> Raise<Vec<Checked>> {
    // the whole open tasks, a rolled-over part's too (477 T330)
    let text = crate::open_tasks::read(dir)?;
    let deferred = l7r_shared::switches::research(root).deferred();
    // the plan judged once for the pass, on its first task to reach the gate (451 T464): nothing below writes what it reads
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
    // a build half's feature close is its closing half's to answer, as the section is (461 T60): put off with it, the landing asking
    if section != Section::Closing {
        close_owed(root, dir, (&text, note), env, batch, &mut out)?;
    }
    Ok(out)
}

/// The first pass's [`Ask`] of `task` of `dir` in a landing of `tasks` beside `batch` ([`checks_of`]'s), and the land's of a task its
/// tick finds no open box for in `dir` but the lane batch's snapshot holds open (477 T200): that one's [`refusal::refusal`] is asked with
/// `tasks_text` set to the snapshot's tasks.md, where its line is - [`checks_of`] asks none where the tick refused.
pub fn pass_ask<'a>(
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

/// THE CLOSING CHECK, ASKED WITH THE FIRST PASS (feature 451 T307 part 2). WHY: [`tick`] asks it only at the tick that leaves no open
/// box, which `make land` writes after its gate - so a landing of a feature's last tasks ran its whole gate and was then refused for a
/// missing report. Where the tasks that would tick are every open box of `text`, the closing check's reasons join the last one's
/// refusal, in the tick's own words.
fn close_owed(
    root: &Path,
    dir: &Path,
    (text, note): (&str, &str),
    env: Env,
    batch: &[Ticked],
    rows: &mut [Checked],
) -> Raise<()> {
    let open = l7r_shared::speckit::splitlines(text)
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
    let mut reasons = closing_reasons(&Ask::with_env(root, dir, &last.task, note, env))?;
    // a tooling fix pending on one of these tasks is settled before the ticks and carried by them (451 T182): no reason here
    let own: Vec<String> = rows.iter().map(|r| r.task.clone()).collect();
    let landing = [landing::of(dir, &own), batch.to_vec()].concat();
    let carried =
        landing::fix_hold_landing(dir, root, &landing, &crate::builder_done::holds_at).is_empty();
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

/// [`text::tick`] over tasks.md, a task archived in tasks-done.md read as "already ticked" where tasks.md no longer holds it (feature
/// 449 T142): the archive is the ticked tasks' place, not a task that never was. Its line is read as the tick reads one, `- [x]` in
/// lower case alone, so a task the tick called "no open task" before the archive (an old `- [X]`) it calls so after.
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

/// `--land-check <feature> <note> <task>... [--boxes]`: [`checks`] as JSON, `[{"task", "tick", "refusal", "box_open"}, ...]`.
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
            "tick: no single specs/{feature}* directory under {}\n",
            root.display()
        ),
        2,
    )
}

/// The closing check at the tick that would close the feature, in process (`reviews::closing`, where the Python ran `close-check
/// --reasons-json`), its implementation check `claims::impl_check` in process too (feature 449 T132): may it close? The refusal goes
/// to `err`.
fn closing(ask: &Ask, err: &mut String) -> Raise<bool> {
    let reasons = closing_reasons(ask)?;
    if reasons.is_empty() {
        return Ok(true);
    }
    let _ = writeln!(err, "{}", closing_said(&reasons));
    Ok(false)
}

/// The closing check's reasons for the feature of `ask`, none where it may close.
fn closing_reasons(ask: &Ask) -> Raise<Vec<String>> {
    let tools = l7r_gate_reviews::reviews::closing::Tools {
        tree: &ask.tree,
        impl_check: l7r_gate_claims::claims::impl_check::missing_each,
    };
    let mut found = l7r_gate_reviews::reviews::closing::reasons(
        &tools,
        &ask.root.join("specs"),
        &[ask.dir.to_path_buf()],
    )?;
    Ok(found.each.pop().unwrap_or_default())
}

/// The tick's refusal for the closing check's `reasons`.
fn closing_said(reasons: &[String]) -> String {
    format!(
        "tick: refused - this tick would close the feature, and:\n  {}",
        reasons.join("\n  ")
    )
}

/// One task ticked in `dir` of `root` - every refusal asked first (the landed check left out when `landing`), the closing check at the
/// last tick, the plan's finished sections archived after; the reply `make tick` prints. `make land` ticks its tasks through this in
/// process, its `L7R_LAND_TICKS` its own list.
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
    let path = dir.join("tasks.md");
    // 464 T69 (2): a hand tick on main under the staged tiers, refused before anything is read
    if let Some(why) = (!landing).then(|| refusal::on_main(root)).flatten() {
        return reply(out, format!("{why}\n"), 2);
    }
    // 477 T204: a fix pending on a task ticked in this tree settled before the refusals ask the open fixes
    settled_here(root, landing, &mut out, &mut err);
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
    // the whole open tasks, a rolled-over part's too (477 T330): the box, a late note and the GM's box may stand in different files
    let text = match crate::open_tasks::read(dir) {
        Ok(t) => t,
        Err(why) => return raised("tick", out, &err, &why),
    };
    // 477 T37: a note folded in while the task's builder was in flight kept open as a box of its own, never archived with it unbuilt -
    // and (477 T42) one its last hand-in's commit did not hold, filed after it
    let (text, kept_open) = late::split(root, dir, &text, task);
    let (new, line) = match tick_text(dir, &text, task, note, boxes) {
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
    // A TASK BUILT INSIDE ANOTHER'S SECTION (451 T307 part 2), its refusals asked above: its box says so, its stub goes
    let (new, host) = inside_box(dir, task, new, &line);
    // 477 T08: the GM's box, the one left open, ticked with the task where his review is owed nothing and the close check passes
    let (new, gm_said) = match gm_box(ask, new) {
        Ok(done) => done,
        Err(why) => return raised("tick", out, &err, &why),
    };
    let remaining = l7r_shared::speckit::splitlines(&new)
        .iter()
        .filter(|l| l.starts_with("- [ ] "))
        .count();
    if remaining == 0 && gm_said.as_ref().is_none_or(|(ticked, _)| !ticked) {
        // feature 375 FR-009/FR-014: the last tick closes the feature - its report and carried keys first; what the implementation check
        // printed passes through, as `close-check --reasons-json` let it (feature 449 T127)
        match closing(ask, &mut err) {
            Ok(true) => {}
            Ok(false) => return reply(out, err, 2),
            Err(why) => return raised("tick", out, &err, &why),
        }
    }
    if let Err(why) = crate::open_tasks::write(dir, &new) {
        return raised("tick", out, &err, &why);
    }
    let Ok(rel) = path.strip_prefix(root) else {
        return raised(
            "tick",
            out,
            &err,
            &format!(
                "ValueError: {} is not in the subpath of {}",
                path.display(),
                root.display()
            ),
        );
    };
    let shown: String = line.chars().take(90).collect();
    let _ = writeln!(
        out,
        "ticked {shown}\n{remaining} task(s) still open in {}",
        rel.display()
    );
    for said in &kept_open {
        let _ = writeln!(out, "{said}");
    }
    // ...and the fix pending on this task, now ticked, settled by its own tick (477 T204)
    settled_here(root, landing, &mut out, &mut err);
    if let Some((_, said)) = &gm_said {
        let _ = writeln!(out, "{said}");
    }
    if let Some(h) = &host {
        match inside_written(ask, h) {
            Ok(said) => out.push_str(&said),
            Err(why) => return raised("tick", out, &err, &why),
        }
    }
    let changed = archived(dir, "tick", true, &mut out, &mut err);
    // one step, the plan's archive and the tasks', recorded on every tick (before T142, only where a plan.md stood)
    let outcome = if changed { "changed" } else { "unchanged" };
    l7r_shared::usage::record(root, USAGE_LOG_TOOL, "step", outcome);
    reply(out, err, 0)
}

/// The finished text of feature directory `dir` archived, each step said under `tool`'s name: the tick's tail, and `make task-add`'s
/// first step (484 T59), so a baselined tasks.md or plan.md `check md-size` holds at its row has room for a filing. Whether a plan
/// section or a ticked task moved; `plan` false leaves plan.md as it stands (a filing that writes it no section).
pub(crate) fn archived(
    dir: &Path,
    tool: &str,
    plan: bool,
    out: &mut String,
    err: &mut String,
) -> bool {
    // THE PLAN ARCHIVED AT THE TICK (feature 385 T63, the GM 2026-10-18: "perhaps that should be something that is run automatically
    // when certain actions are taken"): 385's plan.md reached 168 KB with 54 finished sections, every review reading them, because
    // `make plan-archive` was a step to remember. Recorded by the one usage-log writer as an automatic step (feature 406 T03, D162).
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
    // ...AND THE TICKED TASKS (feature 449 T142, the GM 2026-11-15: "please do that, because I imagine that will make our long-running
    // featuers with tons of tasks much more token efficient"): 449's tasks.md held 131 ticked tasks of 137. The task is ticked whatever
    // the archive does; one that cannot move stays in tasks.md, said.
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
    // ...AND THE OPEN TASKS ROLLED OVER AT THE BAR (477 T330): a late note kept open as a box of its own grows tasks.md, so what is
    // left past the md-size bar after the archive moves its oldest tasks into `tasks/` parts, as task-add's filing does
    match l7r_shared::speckit::archive::tasks_parts::write(dir) {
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
    // ...AND FOLDED INTO PARTS (451 T537, the GM 2026-11-27 on sessions "blowing through their own context windows"): where the
    // feature's records are split (`make archive-split`), what this tick archived joins the parts; a flat record past
    // `archive::TRIGGER` (the md-size bar, 20,000 bytes since 477 T201) is split here unasked (473 T01)
    match l7r_shared::speckit::archive::fold(dir, false) {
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
    // ...AND STAGED (464 T81): the parts, the index and a first flat tail are new files, which a filing of tracked changes (make
    // file-staged) never took - 34 left untracked on 2026-11-29/30 until named by hand
    if let Err(why) = l7r_shared::speckit::archive::stage(dir) {
        let _ = writeln!(
            err,
            "{tool}: the archive's new files stay unstaged - {why}; git add them before filing"
        );
    }
    !(moved.is_empty() && archived.is_empty())
}

/// A HAND TICK SETTLES THE FIXES PENDING ON TASKS TICKED IN ITS TREE (477 T204, `landing::settle_ticked`): after 477 T198 no lane
/// landing ticks, so a fix pending on a task ticked by hand (477 T187's `ask:r376-t24-unrevertable`) was settled by nothing and held
/// every tick of its home. A landing's tick (`landing`) leaves it to its own tick commit (`landing::settle_landing`). What it settled
/// goes to `out`; a pending file or log it cannot write to `err`, the tick going on.
fn settled_here(root: &Path, landing: bool, out: &mut String, err: &mut String) {
    if landing {
        return;
    }
    match landing::settle_ticked(
        root,
        &l7r_gate_core::record::repo::utc_now(),
        &crate::builder_done::holds_at,
    ) {
        Ok(said) => out.push_str(&said),
        Err(why) => {
            let _ = writeln!(
                err,
                "tick: a fix pending on a ticked task stays pending - {why}"
            );
        }
    }
}

/// THE GM'S BOX TICKED WITH THE LAST TASK (477 T08): where the tick leaves the GM-review box the one open box, no row of
/// gm-review.jsonl waits on the GM and the close check passes, the box is ticked in `new` as `make gm-reviewed` ticks it
/// (`reviews::gm_review`, through the same check), so tasks.md agrees with the state rule, which reads such a feature closed (477 T04,
/// T07). WHY: 385, 413, 431, 450 and 453 read closed or owing with their box left open, nothing ever ticking it. A row still
/// unreviewed leaves the box to the GM, nothing said; an owed close check leaves it open, said - the task's tick stands either way.
/// What it says: `(ticked, the line)`, none where the box is not the one left open or a row waits.
fn gm_box(ask: &Ask, new: String) -> Raise<(String, Option<(bool, String)>)> {
    let lines = l7r_shared::speckit::splitlines(&new);
    let mut open = lines.iter().filter(|l| l.starts_with("- [ ] "));
    let gm = match (open.next(), open.next()) {
        (Some(only), None) if l7r_shared::speckit::gm_box_open(only) => (*only).to_owned(),
        _ => return Ok((new, None)),
    };
    if l7r_shared::speckit::gm_rows(ask.dir)? > 0 {
        return Ok((new, None));
    }
    let reasons = closing_reasons(ask)?;
    if !reasons.is_empty() {
        let said = format!(
            "tick: the GM review box stays open - its close check owes: {}",
            reasons.join("; ")
        );
        return Ok((new, Some((false, said))));
    }
    let ticked = new.replacen(&gm, &gm.replacen("- [ ] ", "- [x] ", 1), 1);
    let said =
        "tick: the GM review box ticked too - no row of his to review, the close check passed";
    Ok((ticked, Some((true, said.to_owned()))))
}

/// `new`, the tasks' text with `task` ticked on `line`, with ` built inside T<host>` appended to that line where a section names the
/// task built inside it ([`l7r_gate_plan::plan::built_inside`]); and that host.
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

/// The tick of a task built inside `host`'s section, after its box (451 T307 part 2): its unfilled stub removed from plan.md, where
/// one stands, and a `TaskBuiltInside` line written to the feature's event log; what it says.
fn inside_written(ask: &Ask, host: &l7r_gate_plan::plan::Host) -> Raise<String> {
    let (dir, task) = (ask.dir, ask.task);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut said = format!("tick: {task} closed built inside {}'s section", host.task);
    // the stub taken from the file holding it: plan.md or a rolled-over part (477 T238); a plan.md gone is an empty plan
    for path in l7r_shared::speckit::archive::plan_parts::files(dir) {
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
            let _ = l7r_shared::speckit::archive::plan_parts::tidy(dir);
            break;
        }
    }
    let row = json!({"ev": "TaskBuiltInside", "src": "tick", "task": task, "host": host.task, "what": host.what});
    let row = row.as_object().cloned().unwrap_or_default();
    if let Some(log) =
        l7r_shared::guards::event_log_hooks::append_row_with(ask.root, Some(&name), row, ask.env)
    {
        let _ = write!(said, "; recorded in {}", log.display());
    }
    Ok(said + "\n")
}

/// `--resolve <feature>`: `[root, dir or null]`, the root and the feature's directory as the tick finds them.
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

/// `--archive <feature>`: the tick's archive step alone - every ticked task that may move, to tasks-done.md (feature 449 T142) - for a
/// feature whose tasks were ticked before the tick moved them and that has no plan.md for `make plan-archive` to run it; no run recorded.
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

/// `l7r-gate tick ...` from `cwd`, the process's environment read.
#[must_use]
pub fn cli(words: &[String], cwd: &Path) -> Reply {
    cli_with(words, cwd, &|k| std::env::var(k).ok())
}

/// `l7r-gate tick ...` from `cwd`, `env` what the environment says.
pub fn cli_with(words: &[String], cwd: &Path, env: Env) -> Reply {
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
    // the plan review of 405 D24: `--landing` is `make land`'s alone
    if landing && !l7r_shared::py_text::split(&ticks).contains(&task.as_str()) {
        return reply(String::new(), format!("tick: refused - --landing is `make land`'s, for a task it names in L7R_LAND_TICKS; {task} is not one - make land F={feature} T={task}\n"), 2);
    }
    // 477 T450: a hand tick of a task the lane owes its tick on main, refused until the lane says it cannot make it
    if let Some(why) = (!landing)
        .then(|| owed::refused(&root, &dir, feature, task))
        .flatten()
    {
        return reply(String::new(), format!("{why}\n"), 2);
    }
    tick(&Ask::with_env(&root, &dir, task, note, env), boxes, landing)
}

#[cfg(test)]
mod tests;
