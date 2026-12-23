// `l7r-gate task-withdraw <feature> <task(s)>` - `make task-withdraw F= T= WHY=` (feature 451 T359): the way out for a filed task that
// turned out a duplicate or no defect. Before it the only way to close a box was a landing, which asks a plan section and its review
// of nothing: on 2026-11-26 `make land` refused T322, T323, T356 and T358 for their unfilled plan stubs.
//
// WHAT IT WRITES, and commits none of it:
// - THE BOX TICKED, its line's text kept and ` Withdrawn YYYY-MM-DD: <why>` appended. A ticked box at column 0 is the form every
//   reader of a closed task already takes - the state rule and `make open-features` count it ticked, the feature report counts it of
//   the total, the next tick archives its block to tasks-done.md - so no reader is taught a new mark; the word is a spec's own
//   closing status (`features::CLOSING`). It gets no `verify: DONE.` line: nothing was verified.
// - ITS UNFILLED PLAN STUB REMOVED from plan.md, or the rolled-over part holding it (477 T329): the template `make task-add` wrote
//   for the id, with or without the performance checklist, byte for byte. A section that has been filled in, or one `plan-review.json` holds a verdict for, is refused: that task
//   was worked, and it closes by a landing.
// - WHO AND WHY, one `TaskWithdrawn` line a task in the feature's event log, through the hooks' writer (the tree, the session).
//
// REFUSED, every task's reasons together and nothing written while one stands: a task started in any tree (a mark, `make
// task-unstart` named), held by a builder's pool tree with no start made (the pool's registry, `make builder-tree-release` named:
// 451 T366 - on 2026-11-26 `make task-withdraw F=451 T="T322 T359"` named no refusal for T359 while its builder held a tree), already ticked, not filed, with code carried in the clone (a commit since `origin/main` whose subject's head
// names the feature's number and the task: `451 T359: ...`, and that changes a file outside `specs/`, `docs/process/audits/` and
// `docs/records/review-ledger.md` - a filing or a move stays withdrawable, 464 T156), with an open box under its line (a `research: physical` task's boxes: a
// ticked task holding one is never archived), or the feature's last open boxes (the last tick runs the closing check; this does not).
// The reserved id stays taken (`task-ids.txt`): a withdrawn id is never filed again. The filing lock (`task_add`'s) is held from the
// read to the write, so a `make task-add` beside it loses nothing.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::escape::enough;
use l7r_base::py_text::strip;
use l7r_event_log::guards::event_log_hooks::append_row_with;
use l7r_gate_plan::plan::template::without_stub;
use l7r_records::features::archive::{plan_parts, tasks_parts};
use l7r_records::features::{marks, task_view, tasks as archive};
use serde_json::{json, Value};

use crate::tick::text::task_line;
use crate::tick::{repo_root, spec_dir, Env, Raise};
use crate::{common_text, git, now_secs, raised, read_strict, reply, utc_text, write_file, Reply};

const USAGE: &str = "usage: make task-withdraw F=<feature> T=<task(s)> WHY=\"<two words or more: the task it duplicates, or why it is no defect>\"\n";

// What the refusals read, once for every task asked.
struct Read {
    name: String,
    number: String,
    tasks: String,
    done: String,
    plan: String,
    review: Value,
    marks: Vec<Value>,
    pool: Vec<builder_pool::Tree>,
    subjects: String,
    // The builder's own pool tree, whose hold and start are the withdrawer's own (468 T104: `make builder-done ALREADY_BUILT=`).
    own: Option<PathBuf>,
}

// Whether `tree` is the withdrawer's own tree, by path as given or as resolved.
fn is_own(own: Option<&Path>, tree: &Path) -> bool {
    // a path that does not resolve is compared as given alone
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    own.is_some_and(|o| o == tree || real(o).is_some_and(|r| real(tree) == Some(r)))
}

// Does a commit subject name the task as its own: its head, before the first colon, opening with the feature's number and holding
// the task as a word (`451 T359: ...`, `451 T299 T282: ...`)? A subject that only mentions the id further on does not.
fn names(subject: &str, number: &str, task: &str) -> bool {
    let head = subject.split(':').next().unwrap_or_default();
    let mut words = head.split(|c: char| !c.is_ascii_alphanumeric());
    words.next() == Some(number) && words.any(|w| w == task)
}

// The subjects of the commits that carry code, from `git log --format=%x01%s --name-only`: a commit whose every changed path is under
// `specs/` or `docs/process/audits/`, or is a review ledger month file (`docs/records/review-ledger/`, 484 T04), is a filing, a move or a record, never a task's code (464 T156: on
// 2026-11-30 the commit "461 T251 moved to 462 T625; ..." changed only tasks.md and request.md and held T251's withdrawal).
fn code_subjects(log: &str) -> String {
    let record = |p: &str| {
        p.starts_with("specs/")
            || p.starts_with("docs/process/audits/")
            || l7r_records::ledger::folder::is_ledger(p)
    };
    log.split('\u{1}')
        .filter_map(|commit| {
            let mut lines = commit.lines();
            let subject = lines.next()?;
            lines
                .any(|p| !p.is_empty() && !record(p))
                .then(|| format!("{subject}\n"))
        })
        .collect()
}

// Why `task` is not withdrawn, or none.
fn refusal(read: &Read, task: &str) -> Option<String> {
    let Read { name, number, .. } = read;
    let (open, ticked) = (task_line(" ", task), task_line("[xX]", task));
    let hit = |p: &fancy_regex::Regex, l: &str| p.is_match(l).unwrap_or(false);
    let lines: Vec<&str> = read.tasks.lines().collect();
    let Some(at) = lines.iter().position(|l| hit(&open, l)) else {
        if lines.iter().any(|l| hit(&ticked, l)) || archive::archived(&read.done, task) {
            return Some(format!("{task} is already ticked"));
        }
        return Some(format!("{task} is no open task of {name}/tasks.md"));
    };
    let boxed = lines[at + 1..]
        .iter()
        .take_while(|l| !l.starts_with("- [") && !l.starts_with('#'))
        .any(|l| l.contains("- [ ]"));
    if boxed {
        return Some(format!("{task} holds an open box under its line (a `research: physical` task's): a ticked task with one open is never archived - close it by hand"));
    }
    let own = read.own.as_deref();
    let started = read.marks.iter().find(|m| {
        m["feature"].as_str() == Some(name)
            && marks::tasks_of(m).iter().any(|t| t == task)
            && !is_own(own, Path::new(m["tree"].as_str().unwrap_or_default()))
    });
    if let Some(mark) = started {
        let tree = mark["tree"].as_str().unwrap_or_default();
        let lead = mark["task"].as_str().unwrap_or(task);
        return Some(format!("{task} is started in {tree} (make task-start): unstart it there first - make -C {tree} task-unstart F={number} T={lead}"));
    }
    // a builder's pool tree held for it, whatever start was or was not made there (451 T366): the registry keys a feature by its
    // number, and a hold naming no feature is any feature's, as the pool itself reads one
    let pooled = read.pool.iter().find(|t| {
        t.tasks.iter().any(|held| held == task)
            && (t.feature.is_empty() || t.feature == *number)
            && !is_own(own, &t.tree)
    });
    if let Some(tree) = pooled {
        return Some(format!("{task} is held by a builder's pool tree ({}, held for {} since {}): its builder may be working it - free the tree first: make builder-tree-release T={task} F={number}", tree.tree.display(), tree.holder(), tree.since));
    }
    if let Some(subject) = read.subjects.lines().find(|s| names(s, number, task)) {
        return Some(format!("{task}'s code is carried in the clone (the commit \"{subject}\", since origin/main): a task with code closes by a landing - make land F={number} T={task}"));
    }
    if read.review["tasks"].get(task).is_some() {
        return Some(format!("{task}'s plan section carries a review verdict ({name}/plan-review.json): a reviewed task is no withdrawal but a landing - make land F={number} T={task}"));
    }
    if without_stub(&read.plan, task).is_err() {
        return Some(format!("{task}'s plan section has been filled in ({name}/plan.md): it is no withdrawal but a landing - make land F={number} T={task} - or empty the section back to its template first"));
    }
    None
}

// The tasks' text with `task`'s open box ticked and the withdrawal appended to its line.
fn ticked(tasks: &str, task: &str, date: &str, why: &str) -> String {
    let open = task_line(" ", task);
    tasks
        .split_inclusive('\n')
        .map(|l| {
            if open.is_match(l).unwrap_or(false) {
                let text = l.trim_end_matches('\n');
                format!("- [x]{} Withdrawn {date}: {why}\n", &text["- [ ]".len()..])
            } else {
                l.to_owned()
            }
        })
        .collect()
}

// Who and why, a line a task in the feature's event log (the hooks' writer gives it its time and the session's id): where it was
// written, as the last line says it, "" where no log could be made; where git could not name the tree, nothing is written and that
// is said (463 T96).
fn record(root: &Path, name: &str, tasks: &[String], why: &str, env: Env) -> String {
    let top = match crate::toplevel_or_dot(root) {
        Ok(top) => top,
        Err(e) => return format!("; not recorded in the event log - {e}"),
    };
    let mut log = None;
    for t in tasks {
        let row = json!({"ev": "TaskWithdrawn", "src": "task-withdraw", "task": t, "why": why, "tree": top.to_string_lossy()});
        let row = row.as_object().cloned().unwrap_or_default();
        log = append_row_with(root, Some(name), row, env).or(log);
    }
    log.map_or_else(String::new, |p| format!("; recorded in {}", p.display()))
}

// Every start mark under `common` but a gone tree's: a mark of a tree that no longer exists is no start (451 T437), its
// `make -C` one that could not run.
fn started(common: &Path) -> Vec<Value> {
    let all = marks::all(common);
    all.into_iter()
        .filter(|m| !marks::gone(common, m))
        .collect()
}

// What a withdrawal in feature directory `d` of the repository at `root` reads: its open tasks and finished ones, the whole plan,
// its plan review, the start marks, the pool, the code subjects since `origin/main`, and the tree whose own start is `own`.
fn read_of(root: &Path, d: &Path, own: Option<&Path>) -> Raise<Read> {
    let name = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let number = name.split('-').next().unwrap_or_default().to_owned();
    let plan_path = d.join("plan.md");
    let common = PathBuf::from(common_text(root)?);
    // the whole plan, its rolled-over parts too (477 T329): a filled section in a part refuses as one in plan.md does
    let plan = if plan_path.is_file() {
        read_strict(&plan_path)?;
        plan_parts::full(d)
    } else {
        String::new()
    };
    Ok(Read {
        // the whole open tasks, a rolled-over part's too (477 T330): a box in a part is withdrawn there
        tasks: crate::open_tasks::whole(d)?,
        done: archive::done_text(d)?,
        review: std::fs::read_to_string(d.join("plan-review.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null),
        marks: started(&common),
        pool: builder_pool::read(&common),
        subjects: code_subjects(&String::from_utf8_lossy(
            &git(
                root,
                &["log", "--format=%x01%s", "--name-only", "origin/main..HEAD"],
            )
            .1,
        )),
        plan,
        name,
        number,
        own: own.map(Path::to_path_buf),
    })
}

// The tasks withdrawn: what was printed, or the refusal.
fn withdraw(
    cwd: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
    env: Env,
    own: Option<&Path>,
) -> Raise<Result<String, Reply>> {
    let root = repo_root(cwd);
    let Some(d) = spec_dir(&root, feature).filter(|d| d.join("tasks.md").is_file()) else {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-withdraw: no single feature {feature} with a tasks.md under {}\n",
                root.display()
            ),
            2,
        )));
    };
    let _held = match crate::task_add::lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return Ok(Err(refused)),
    };
    let read = read_of(&root, &d, own)?;
    let (name, number) = (&read.name, &read.number);
    let mut why_not: Vec<String> = tasks.iter().filter_map(|t| refusal(&read, t)).collect();
    if why_not.is_empty() && open_boxes(&read.tasks) <= tasks.len() {
        why_not.push(format!("{} would leave {name} no open box: the feature's last tick runs the closing check, which a withdrawal does not - close it with make tick F={number}", tasks.join(" ")));
    }
    if !why_not.is_empty() {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-withdraw: refused, nothing written (451 T359):\n  {}\n",
                why_not.join("\n  ")
            ),
            2,
        )));
    }
    let date = &utc_text(now_secs())[..10];
    let mut text = read.tasks.clone();
    // each file a stub may stand in, plan.md and its rolled-over parts (477 T329), the stub taken from the one holding it
    let mut plans: Vec<(PathBuf, String, bool)> = plan_parts::files(&d)
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| read_strict(&p).map(|t| (p, t, false)))
        .collect::<Raise<_>>()?;
    let mut out = String::new();
    let rel = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
    let mut holders: Vec<PathBuf> = Vec::new();
    let files = task_view::of_dir(&d);
    for t in tasks {
        text = ticked(&text, t, date, why);
        let own = task_view::holding(&files, t).filter(|f| f.open);
        // a task that is a file of its own is closed as a tick closes it
        let held = own.map_or_else(|| tasks_parts::holding(&d, t), |f| root.join(&f.path));
        let mut said = String::new();
        for (path, plan, changed) in &mut plans {
            if let Ok(Some(left)) = without_stub(plan, t) {
                said = format!(", its unfilled plan stub removed from {}", rel(path));
                (*plan, *changed) = (left, true);
                break;
            }
        }
        let _ = writeln!(
            out,
            "task-withdraw: {name} {t} ticked `Withdrawn {date}: {why}` in {}{said}",
            rel(&held)
        );
        if !holders.contains(&held) {
            holders.push(held);
        }
    }
    crate::open_tasks::write(&d, crate::open_tasks::lists(&text))?;
    let said = format!(
        "{date}: {}",
        why.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    for file in tasks.iter().filter_map(|t| task_view::holding(&files, t)) {
        if file.open {
            task_view::close(&d, file, &[(task_view::WITHDRAWN, &said)])?;
        }
    }
    let mut changed = holders.iter().map(|h| rel(h)).collect::<Vec<_>>().join(" ");
    for (path, plan, _) in plans.iter().filter(|p| p.2) {
        write_file(path, plan.as_bytes())?;
        let _ = write!(changed, " {}", rel(path));
    }
    let _ = plan_parts::tidy(&d);
    let recorded = record(&root, name, tasks, why, env);
    let _ = writeln!(
        out,
        "task-withdraw: changed {changed} - nothing staged or committed{recorded}"
    );
    Ok(Ok(out))
}

// The open boxes of a tasks.md's `text`.
fn open_boxes(text: &str) -> usize {
    text.lines().filter(|l| l.starts_with("- [ ] ")).count()
}

// WHETHER `tasks` ARE THE LAST OPEN BOXES of `feature`'s tasks.md in `cwd`'s repository (468 T143): what a withdrawal refuses, since
// the feature's last tick runs the closing check and a withdrawal does not - so `make builder-done ALREADY_BUILT=` ticks them in its
// place. False where no single spec directory holds a tasks.md (the withdrawal's own refusal says so).
#[must_use]
pub fn last_boxes(cwd: &Path, feature: &str, tasks: &[String]) -> bool {
    spec_dir(&repo_root(cwd), feature)
        .and_then(|d| crate::open_tasks::whole(&d).ok())
        .is_some_and(|text| every_open_named(&text, tasks))
}

// Whether every open box of `text` is one of `tasks` (477 T187): a count compared with `tasks.len()` read a landing of T1 and a task with
// no box here (its box in a lane batch's snapshot alone) as closing a feature that still held T2 open.
fn every_open_named(text: &str, tasks: &[String]) -> bool {
    let named: Vec<String> = tasks.iter().map(|t| archive::id_key(t)).collect();
    text.lines()
        .filter(|l| l.starts_with("- [ ] "))
        .all(|l| archive::line_id(l).is_some_and(|id| named.contains(&archive::id_key(id))))
}

// `l7r-gate task-withdraw <feature> <task(s)>` from `cwd`, `why` what `TASK_WHY` says.
#[must_use]
pub fn cli(args: &[String], cwd: &Path, why: &str) -> Reply {
    cli_with(args, cwd, why, &|k| std::env::var(k).ok())
}

// [`cli`] with the environment's variables read through `env` (a closure in the tests).
pub(crate) fn cli_with(args: &[String], cwd: &Path, why: &str, env: Env) -> Reply {
    let why = strip(why);
    let tasks = args
        .get(1)
        .map(|t| crate::task_start::members(t))
        .unwrap_or_default();
    if args.len() != 2 || tasks.is_empty() {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    if !enough(why) {
        return reply(String::new(), format!("task-withdraw: WHY needs a REASON - two words and eight characters: the task it duplicates, or why it is no defect\n{USAGE}"), 2);
    }
    match withdraw(cwd, &args[0], &tasks, why, env, None) {
        Ok(Ok(out)) => reply(out, String::new(), 0),
        Ok(Err(refused)) => refused,
        Err(raise) => raised("task-withdraw", String::new(), "", &raise),
    }
}

// THE WITHDRAWAL A BUILDER MAKES OF ITS OWN TASK (468 T104, `make builder-done ALREADY_BUILT=`): the tasks withdrawn in the tree
// `own`, as `make task-withdraw` withdraws them, but for the hold and the start that are `own`'s - the builder's own, which the
// hand-in releases and ends after; every other refusal stands. What was printed, or the refusal's text.
//
// # Errors
// The refusal, nothing written, or a step that failed.
pub fn in_own_tree(
    own: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
) -> Result<String, String> {
    let env = |k: &str| std::env::var(k).ok();
    let raise = |r: String| raised("task-withdraw", String::new(), "", &r).stderr;
    withdraw(own, feature, tasks, strip(why), &env, Some(own))
        .map_err(raise)?
        .map_err(|refused| refused.stderr)
}

#[cfg(test)]
mod tests;
