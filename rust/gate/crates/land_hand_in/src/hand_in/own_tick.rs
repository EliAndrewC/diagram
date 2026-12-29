// The hand-in carries its tick, so a task's state is written once, by its hand-in, in the commit that holds its work. After the
// apply verifies and the first pass is clear, and before the commit, the tree is ticked in process by the tick `make tick` ticks
// with (`karo_gate_task_tick::tick::tick`), for each task the hand-in completes:
// - its own tasks that its message completes (`Completes:`/`Leaves open:`, `completes::ticked`);
// - each task it builds inside it (`on_main::inside`): the `Built here:` lines, which `make builder-done ALSO=` writes, and the
//   hand-in itself for a task its plan section names (`section_built.rs`).
//
// Every check that tick makes runs here but the one that the work is on main (`--landing`'s form), which it is not yet. The tick's
// writes - the box, the verify note, the archive move - are staged into the hand-in's commit.
//
// - A box already ticked in the tree is passed over, never refused: a lost swap's carry and a resume apply a commit already holding
//   its tick, and a filing may have ticked it. One closed as withdrawn is opened again first ([`reopened`]): S1902, withdrawn 33 s
//   before its builder started, was handed in with its section unasked and its file still saying withdrawn (S2513).
// - A build half ticks nothing: its closing half's hand-in carries the tick, and its message leaves the task open
//   (`staged::left_open`).
// - A refused tick refuses the hand-in, the tick's words printed and its writes put back, with nothing committed and `staging`
//   unmoved.
// - Where a feature's ticks here close it (its last open boxes, no `report.md`), its report is written first by `make
//   feature-report WRITE=1`'s writer (`closing_report::write`) and goes into the same commit. A writer's refusal refuses the
//   hand-in as a refused tick does.
// - A feature the work or its ticks closed goes to `specs/closed/features/`, and one they reopened back, in the same commit
//   (`features::shelf`, 498 FR-012); a move that fails refuses the hand-in as a refused tick does.
// - What the feature left to look up or to check goes to standalone tasks, filed in the same commit: its decisions drawn `UNRESEARCHED`
//   ([`unresearched`]), its own open tasks that only look something up (`task_add::lookups`), and what its closing check says a task may
//   hold (the tick itself).
// - A task id the commit would put on a second task line refuses the hand-in the same way (`twice.rs`).
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use karo_gate_core::Reply;
use karo_gate_task_add::task_add::lookups;
use karo_gate_task_tick::tick;
use karo_queue::builder_queue::policy::{completes, on_main};
use karo_records::features::{lookup, shelf, task_file, task_view};
use karo_text::names::own;

use super::super::closing_report;
use super::{by_reading, must, rerun, said, staged, stepped, Hand};

// What times a part of the tick: its name and when it began, the hand-in's `Found::part`.
pub(super) type Mark<'a> = &'a dyn Fn(&'static str, SystemTime);

// The note each tick writes beside its box.
pub(super) const NOTE: &str =
    "ticked by its hand-in, in the commit holding its work (486 T05, plan D2)";

// The hand-in's own tick in its tree, everything already staged; `staged` is those paths, `began` its `tick` line's start. A build
// half ticks nothing.
//
// `Ok` is what the tick said, everything staged again.
//
// `Err` is the refusal to reply. The tick's writes are put back, tracked files to the index and the files it added removed, so the
// tree stands as a first pass's refusal leaves it: the work applied, uncommitted, a resume's hand resolutions kept. Putting back
// the scratch commit instead would lose those, since it does not hold them.
pub(super) fn in_commit(
    hand: &Hand,
    message: &str,
    staged: &[String],
    began: SystemTime,
) -> Result<Result<String, Reply>, String> {
    let began_index = karo_os::cpu::began();
    // the index as the work staged it, to which a refused tick's own staged writes (an archive part it added) are put back
    let index = must(&hand.tree, &["write-tree"])?;
    hand.f.part("index", began_index);
    let ticks = if staged::build_half(hand.f) {
        Ok(String::new())
    } else if let Some(why) = unfiled_rest(&hand.tree, hand.f.feature(), message) {
        Err(why)
    } else {
        let pairs = closed(hand.f, message);
        let filed = unresearched(hand, staged);
        let repair = hand.f.repair();
        ticked(
            &hand.tree,
            &pairs,
            (staged, Some(index.trim())),
            repair.as_deref(),
            &|t, f| closing_report::write(t, f, hand.named.home),
            &|name, at| hand.f.part(name, at),
        )
        .map(|said| filed + &said + &waiting_said(hand.f.feature(), hand.f.tasks(), message))
    };
    let ticks = ticks.and_then(|said| Ok(said + &settled(hand, message, staged)?));
    let ticks = ticks.and_then(|said| twice::refused(&hand.tree, &hand.base).map(|()| said));
    stepped(hand.f, "tick", began, i32::from(ticks.is_err()));
    let said_ticks = match ticks {
        Ok(said_ticks) => said_ticks,
        Err(why) => {
            // `--reset` keeps the file times of each entry that stands; a plain `read-tree` drops them all, and the next staging would
            // read every file of the tree
            must(&hand.tree, &["read-tree", "--reset", index.trim()])?;
            must(&hand.tree, &["checkout", "-q", "--", "."])?;
            must(&hand.tree, &["clean", "-q", "-f", "-d"])?;
            let (tree, base) = (hand.tree.display(), Hand::short(&hand.base));
            return Ok(Err(said(format!("hand-in: refused by the tick - nothing committed and no branch moved, the work applied onto {tree}'s base {base} uncommitted, the tick's writes put back; answer it, then run it again ({}):\n  {}\n", rerun(hand), why.trim_end().replace('\n', "\n  ")), 2)));
        }
    };
    // the last question, of a task id written twice, staged all that the ticks wrote, and nothing is written after it
    Ok(Ok(said_ticks))
}

// The refusal of a `Leaves open: T<n> -> T<m>` line of `message` none of whose rests is an open task in `tree`, each rest read in its own
// feature. The readers of the line take a rest that is not open for one closed since (`policy::completes::closed_rests`), so a mistyped
// one would have its task ticked with that work unbuilt.
// PROCESS: TASK_TICK_BRANCH.hand_in_accounts_for_tasks
pub(super) fn unfiled_rest(tree: &Path, feature: &str, message: &str) -> Option<String> {
    let open = |(f, t): &completes::Task| {
        let text = tick::spec_dir(tree, f)
            .map(|d| task_view::open_tasks(&d))
            .unwrap_or_default();
        text.lines().any(|l| l.starts_with(&format!("- [ ] {t} ")))
    };
    let rests = completes::rests(message, feature);
    let (left, _) = rests.iter().find(|(_, filed)| !filed.iter().any(open))?;
    let task = &left[0].1;
    let line = completes::LEAVES;
    Some(format!("the message's `{line}` line for {task} names no open task its rest was filed as - make task-add F=<feature> KIND=<kind>/<domain> TITLE=\"<the rest of {task}>\", then write `{line} {task} -> T<the id it printed>`"))
}

// The decisions the work draws `UNRESEARCHED` in the files of `staged`, each held by a standalone Research task filed in the hand-in's one
// commit, so that none keeps its feature open; a line for each task. It asks the claims only where a changed file holds the label. A
// backlog that cannot be read is said and refuses nothing: the claims gate judges the claims, and `make research-backlog FILE=1` files
// them later.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.follow_up_filed
fn unresearched(hand: &Hand, staged: &[String]) -> String {
    let labeled = |p: &&String| {
        let text = std::fs::read(hand.tree.join(p)).unwrap_or_default();
        (p.starts_with("rust/")
            || p.starts_with("map-data/buildings/")
            || p.starts_with("research/"))
            && String::from_utf8_lossy(&text).contains("UNRESEARCHED")
    };
    if !staged.iter().any(|p| labeled(&p)) {
        return String::new();
    }
    let from = format!("{} {}", hand.f.feature(), hand.f.tasks().join(", "));
    let work = serde_json::json!({"from": from, "files": staged}).to_string();
    let listed = (karo_project::listed::LANDING, "follow-ups");
    match karo_os::listed::told(&hand.tree, listed, &work) {
        Ok(said) => {
            let said = said.unwrap_or_default();
            said.lines().map(|s| format!("hand-in: {s}\n")).collect()
        }
        Err(why) => format!("hand-in: the UNRESEARCHED decisions have no task yet, make research-backlog FILE=1 files them - {}\n", why.trim_end()),
    }
}

// Each feature the work or its ticks closed or reopened moved to the folder of its state, in the hand-in's one commit; a line for each.
fn settled(hand: &Hand, message: &str, staged: &[String]) -> Result<String, String> {
    let homes: Vec<String> = closed(hand.f, message)
        .iter()
        .filter_map(|(feature, _)| tick::spec_dir(&hand.tree, feature))
        .map(|d| lookup::place_of(&d).1)
        .collect();
    let changed = staged.iter().chain(&homes).map(String::as_str);
    let moved = shelf::settle(&hand.tree, changed)?;
    Ok(moved.iter().map(|m| format!("hand-in: {m}\n")).collect())
}

// The tasks the hand-in `f` of commit message `message` ticks ([`tasks_of`]), none for a build half.
pub(super) fn closed(f: &super::Found, message: &str) -> Vec<(String, String)> {
    if staged::build_half(f) {
        return Vec::new();
    }
    tasks_of(f.feature(), f.tasks(), message)
}

// The tasks `done` taken off the priority under `common` ([`karo_lane::pool_hold::first::landed`]); a line where it cannot be written,
// which costs a place among the first and no hand-in.
pub(super) fn off_the_list(common: &Path, done: &[(String, String)]) -> String {
    karo_lane::pool_hold::first::landed(common, done, &karo_gate_core::record::repo::utc_now())
        .err()
        .map_or_else(String::new, |why| {
            format!("hand-in: its tasks still stand on the priority's list, which could not be written: {why}\n")
        })
}

// The tasks a hand-in of `tasks` under `feature` with commit message `message` ticks, as `(feature, task)` in the hand-in's order
// then the message's: those its message completes, then each it builds inside it; task ids alone (a lane repair's `r<n>` is none).
// What it builds inside a hand-in that completes none of its own tasks is none ([`waiting`]).
pub(super) fn tasks_of(feature: &str, tasks: &[String], message: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |f: &str, t: &str| {
        let pair = (f.to_owned(), t.to_owned());
        if karo_text::py_text::is_task(t) && !out.contains(&pair) {
            out.push(pair);
        }
    };
    let done = completes::ticked(feature, tasks, message);
    for t in &done {
        let (f, id) = own(feature, t);
        add(f, id);
    }
    if !waits(tasks, &done) {
        for (f, t, _) in on_main::inside(feature, message) {
            add(&f, &t);
        }
    }
    out
}

// What waits for its host's tick: each task `message` builds inside a hand-in of `tasks` that completes none of them, as `(feature,
// task)`. Such a hand-in is a procedure task's, whose `Leaves open:` keeps its box for its close-out. The tick of what it built
// asks that close-out, which runs after the hand-in, so a tick here would be refused; `make tick` of the host ticks them after it
// (`karo_gate_task_tick::tick`'s `carried`, from the `done` line's `also`).
pub(super) fn waiting(feature: &str, tasks: &[String], message: &str) -> Vec<(String, String)> {
    if !waits(tasks, &completes::ticked(feature, tasks, message)) {
        return Vec::new();
    }
    let inside = on_main::inside(feature, message).into_iter();
    inside.map(|(f, t, _)| (f, t)).collect()
}

// The line the hand-in says of what [`waiting`] leaves to the host's tick, or "" where nothing waits.
pub(super) fn waiting_said(feature: &str, tasks: &[String], message: &str) -> String {
    let left = waiting(feature, tasks, message);
    if left.is_empty() {
        return String::new();
    }
    let named: Vec<String> = left.iter().map(|(f, t)| format!("{f} {t}")).collect();
    format!(
        "hand-in: {} not ticked - built here, it waits for its host, which this hand-in leaves open: `make tick F={feature} T=<host>` ticks it after the host\n",
        named.join(", ")
    )
}

// Whether a hand-in of `tasks` completing `done` leaves what it builds inside it to its host's tick: it holds a task and completes
// none of them.
fn waits(tasks: &[String], done: &[String]) -> bool {
    done.is_empty()
        && tasks
            .iter()
            .any(|t| karo_text::py_text::is_task(own("", t).1))
}

// Each of `pairs` still open in `tree` ticked there, feature by feature, the tick's own lines returned; `Err` the first refusal,
// said as the hand-in says it. The tree is left as the ticks wrote it either way: the caller commits it or puts it back.
// - `changed`: the tree's changed paths against its base.
// - `read`: git's tree of all it holds, which the first tick reads by where nothing here has written before it.
// - `repair`: the lane repair the tree was last briefed for, whose ejected task its tick takes (`tick::Ask::repair`).
// - `write`: the feature report's writer, run first where a feature's ticks close it ([`closing_report::written`]).
// - `mark`: times each part as the hand-in's `tick:<part>` line: `root`, `report` and one `tick` a task ticked.
pub fn ticked(
    tree: &Path,
    pairs: &[(String, String)],
    (changed, read): (&[String], Option<&str>),
    repair: Option<&str>,
    write: closing_report::Writer,
    mark: Mark,
) -> Result<String, String> {
    let began = karo_os::cpu::began();
    let root = tick::repo_root(tree);
    mark("root", began);
    let at = tree.to_string_lossy().into_owned();
    // the tick's tools are the tree's own; the rest of the builder's environment (a PLAN_REVIEW_OK it was given) reaches it
    let env = move |k: &str| {
        if k == "KARO_GATE_TREE" {
            Some(at.clone())
        } else {
            std::env::var(k).ok()
        }
    };
    let mut features: Vec<&str> = Vec::new();
    for (f, _) in pairs {
        if !features.contains(&f.as_str()) {
            features.push(f);
        }
    }
    let mut out = String::new();
    for feature in features {
        let own: Vec<String> = pairs
            .iter()
            .filter(|(f, _)| f == feature)
            .map(|(_, t)| t.clone())
            .collect();
        let Some(dir) = tick::spec_dir(&root, feature) else {
            // several directories of the number hold its box and the tick cannot tell which, so it is refused as the tick refuses
            // it, open or closed
            let several = karo_gate_core::spec_dir::all(&root)
                .iter()
                .filter(|d| karo_gate_core::spec_dir::name(d).starts_with(&format!("{feature}-")))
                .count();
            if several > 1 {
                return Err(format!("no single feature {feature} under {} - {several} match, so {}' box cannot be told; one feature number names one directory", root.display(), own.join(", ")));
            }
            // none holds a box to tick: said, nothing ticked (the queue and the lane read no box of it either)
            let _ = writeln!(
                out,
                "hand-in: no feature {feature} - {} not ticked",
                own.join(", ")
            );
            continue;
        };
        out += &reopened(&dir, feature, &own)?;
        // the report first, where these ticks close the feature, so that the closing check reads it and the commit's `git add -A`
        // takes it
        let text = karo_records::features::tasks::all_text(&dir)?;
        let open: Vec<String> = own
            .iter()
            .filter(|t| !karo_records::features::tasks::archived(&text, t))
            .cloned()
            .collect();
        // the feature's own open tasks that only look something up go before the report, whose writer reads what is left open
        let went = lookups::let_go(tree, feature, &open, &env);
        let went = went.map_err(|e| {
            let e = e.trim_end();
            format!("{feature}'s last open tasks only look something up, and could not be made standalone:\n{e}")
        })?;
        out += &went.unwrap_or_default();
        let began = karo_os::cpu::began();
        let report = closing_report::written(tree, feature, &open, write);
        mark("report", began);
        let wrote = report.as_ref().is_ok_and(|wrote| *wrote);
        if let Err(e) = report {
            return Err(format!(
                "{feature}'s ticks close the feature, and its report could not be written - `make feature-report F={feature} WRITE=1` says why:\n{}",
                e.trim_end()
            ));
        }
        for task in &own {
            let text = karo_records::features::tasks::all_text(&dir)?;
            if karo_records::features::tasks::archived(&text, task) {
                continue;
            }
            let mut ask = tick::Ask::with_env(&root, &dir, task, NOTE, &env);
            ask.landing.clone_from(&own);
            // a wording-only section judged by the tree's own changes, not every hand-in on `staging` since its start
            ask.changed = Some(changed.to_vec());
            ask.repair = repair.map(str::to_owned);
            let began = karo_os::cpu::began();
            // a tick reads what the tree changes before it writes
            let read = read.filter(|_| out.is_empty() && !wrote);
            let said = by_reading(tree, read, || tick::tick(&ask, false, true));
            mark("tick", began);
            if said.code != 0 {
                return Err(format!(
                    "{feature} {task}'s tick refused:\n{}{}",
                    said.stdout, said.stderr
                ));
            }
            out.push_str(&said.stdout);
        }
    }
    Ok(out)
}

// Each of `own`, the tasks this hand-in completes under `feature` in `dir`, that was withdrawn while its builder worked: opened again,
// so that the tick asks of it what it asks of any task, its plan review among them, and its file says it was built. A line for each.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged
fn reopened(dir: &Path, feature: &str, own: &[String]) -> Result<String, String> {
    let mut out = String::new();
    let files = task_view::of_dir(dir);
    for task in own {
        let file = task_view::holding(&files, task).filter(|f| !f.open);
        let withdrawn = |f: &&task_file::Listed| {
            f.task
                .as_ref()
                .is_ok_and(|t| t.other(task_view::WITHDRAWN).is_some())
        };
        if let Some(file) = file.filter(withdrawn) {
            task_view::reopen_withdrawn(dir, file)?;
            let _ = writeln!(
                out,
                "hand-in: {feature} {task} was withdrawn while it was built - opened again and ticked as built"
            );
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
mod twice;
