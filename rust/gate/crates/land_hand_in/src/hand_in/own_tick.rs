// THE HAND-IN CARRIES ITS TICK (486 T05; plan D2, spec US1 scenarios 1 and 2, FR-001, FR-002): after the apply verifies and the
// first pass is clear, and before the one commit, the tree (base plus work) is ticked by the tick `make tick` ticks with
// (`l7r_gate_task_tick::tick::tick`, in process) for each task the hand-in completes - its own tasks its message completes
// (`Completes:`/`Leaves open:`, the measurement's account, `completes::ticked`) and each it builds inside it (`Built here:`, which
// `make builder-done ALSO=` writes, and the hand-in itself for a task its CLEAR plan section names, `section_built.rs`;
// `on_main::inside`) - every check that tick runs at the promotion today run here, the landed
// check alone left out (`--landing`'s form, as the promotion's tick leaves it: main does not hold the work yet). Its writes - the
// box, the verify note, the archive move - are staged by the commit's `git add -A` into the hand-in's one commit, so the task's state
// is written once, by its hand-in, with its work.
//
// - A box already ticked in the tree is passed over, never refused (a lost swap's carry and a resume apply a commit already holding
//   its tick; a filing may have ticked it).
// - A BUILD HALF ticks nothing: its commit stays off `staging` and its closing half's hand-in carries the tick (461 T133, D17).
// - A REFUSED TICK REFUSES THE HAND-IN (FR-002, SC-005): the tree put back as a refused apply leaves it - the work uncommitted on its
//   old base, the scratch refs gone, nothing committed, `staging` unmoved - and the tick's words printed.
//
// - THE CLOSING TICK'S FEATURE REPORT (486 T15, plan D2): where a feature's ticks here close it (its last open boxes, no
//   `report.md`), the report is written first by `make feature-report WRITE=1`'s writer (`closing_report::write`) and goes into the
//   same commit; a writer's refusal refuses the hand-in as a refused tick does, its words said.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use l7r_base::names::own;
use l7r_gate_core::Reply;
use l7r_gate_task_tick::tick;
use l7r_queue::builder_queue::policy::{completes, on_main};

use super::super::closing_report;
use super::super::unfinished::lines;
use super::{must, rerun, said, staged, stepped, Hand};

// What times a part of the tick (477 T623): its name and when it began, the hand-in's `Found::part`.
pub(super) type Mark<'a> = &'a dyn Fn(&'static str, SystemTime);

// The note each tick writes beside its box.
pub(super) const NOTE: &str =
    "ticked by its hand-in, in the commit holding its work (486 T05, plan D2)";

// The hand-in's own tick in its tree, everything already staged (`staged` those paths, `began` its `tick` line's start): `Ok` what
// the tick said and the paths it alone wrote - never the work's own, so never what makes a hand-in more than tooling
// (`direct.rs`) - everything staged again; `Err` the refusal to reply, the tick's writes put back (tracked files to the index, the
// files it added removed), so the tree stands as a first pass's refusal leaves it: the work applied, uncommitted, a resume's hand
// resolutions kept - which the scratch commit does not hold, so step 4's put-back would lose them. A build half ticks nothing.
pub(super) fn in_commit(
    hand: &Hand,
    message: &str,
    staged: &[String],
    began: SystemTime,
) -> Result<Result<(String, Vec<String>), Reply>, String> {
    let began_index = SystemTime::now();
    // the index as the work staged it: a refused tick's own staged writes (an archive part it added) are put back to it
    let index = must(&hand.tree, &["write-tree"])?;
    hand.f.part("index", began_index);
    let ticks = if staged::build_half(hand.f) {
        Ok(String::new())
    } else {
        let pairs = tasks_of(hand.f.feature(), hand.f.tasks(), message);
        let repair = hand.f.repair();
        ticked(
            &hand.tree,
            &pairs,
            staged,
            repair.as_deref(),
            &closing_report::write,
            &|name, at| hand.f.part(name, at),
        )
        .map(|said| said + &waiting_said(hand.f.feature(), hand.f.tasks(), message))
    };
    stepped(hand.f, "tick", began, i32::from(ticks.is_err()));
    let said_ticks = match ticks {
        Ok(said_ticks) => said_ticks,
        Err(why) => {
            must(&hand.tree, &["read-tree", index.trim()])?;
            must(&hand.tree, &["checkout", "-q", "--", "."])?;
            must(&hand.tree, &["clean", "-q", "-f", "-d"])?;
            let (tree, base) = (hand.tree.display(), Hand::short(&hand.base));
            return Ok(Err(said(format!("hand-in: refused by the tick - nothing committed and no branch moved, the work applied onto {tree}'s base {base} uncommitted, the tick's writes put back; answer it, then run it again ({}):\n  {}\n", rerun(hand), why.trim_end().replace('\n', "\n  ")), 2)));
        }
    };
    must(&hand.tree, &["add", "-A"])?;
    let now = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    let tick_only = now.into_iter().filter(|p| !staged.contains(p)).collect();
    Ok(Ok((said_ticks, tick_only)))
}

// The tasks a hand-in of `tasks` under `feature` with commit message `message` ticks, as `(feature, task)` in the hand-in's order
// then the message's: those its message completes, then each it builds inside it; task ids alone (a lane repair's `r<n>` is none).
// What it builds inside a hand-in that completes none of its own tasks is none ([`waiting`]).
pub(super) fn tasks_of(feature: &str, tasks: &[String], message: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |f: &str, t: &str| {
        let pair = (f.to_owned(), t.to_owned());
        if l7r_base::py_text::is_task(t) && !out.contains(&pair) {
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

// WHAT WAITS FOR ITS HOST'S TICK (495 T73): each task `message` builds inside a hand-in of `tasks` that completes none of them - a
// procedure task's, whose `Leaves open:` keeps its box for its close-out - as `(feature, task)`; `make tick` of the host ticks them
// after it (`l7r_gate_task_tick::tick`'s `carried`, from the `done` line's `also`). WHY: their tick asks the host's close-out, which
// runs after the hand-in, so 495 T68's hand-in on 2026-12-20 was refused for ALSO=T05 and the session withdrew T05 by hand.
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
            .any(|t| l7r_base::py_text::is_task(own("", t).1))
}

// Each of `pairs` still open in `tree` ticked there, feature by feature, the tick's own lines returned; `Err` the first refusal,
// said as the hand-in says it; `changed` the tree's changed paths against its base; `repair` the lane repair the tree was last
// briefed for, whose ejected task its tick takes (477 T653, `tick::Ask::repair`); `write` the feature report's writer, run first
// where a feature's ticks close it ([`closing_report::written`]). The tree is left as the ticks wrote it either way: the caller
// commits it or puts it back.
// `mark` times each part as the hand-in's `tick:<part>` line (477 T623): `root`, `report` and one `tick` a task ticked.
pub fn ticked(
    tree: &Path,
    pairs: &[(String, String)],
    changed: &[String],
    repair: Option<&str>,
    write: closing_report::Writer,
    mark: Mark,
) -> Result<String, String> {
    let began = SystemTime::now();
    let root = tick::repo_root(tree);
    mark("root", began);
    let at = tree.to_string_lossy().into_owned();
    // the tick's tools are the tree's own; the rest of the builder's environment (a PLAN_REVIEW_OK it was given) reaches it
    let env = move |k: &str| {
        if k == "L7R_GATE_TREE" {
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
            // several directories of the number hold its box, which one the tick cannot tell: refused, as the tick refuses it
            // either layout (498 T03)
            let several = l7r_gate_core::spec_dir::all(&root)
                .iter()
                .filter(|d| l7r_gate_core::spec_dir::name(d).starts_with(&format!("{feature}-")))
                .count();
            if several > 1 {
                return Err(format!("no single specs/{feature}* directory under {} - {several} match, so {}' box cannot be told; one feature number names one directory", root.display(), own.join(", ")));
            }
            // none holds a box to tick: said, nothing ticked (the queue and the lane read no box of it either)
            let _ = writeln!(
                out,
                "hand-in: no specs/{feature}* directory - {} not ticked",
                own.join(", ")
            );
            continue;
        };
        // THE CLOSING TICK'S FEATURE REPORT (486 T15, plan D2): where these ticks close the feature, its report is written first, by
        // `make feature-report WRITE=1`'s writer, so the closing check reads it and the commit's `git add -A` takes it with the ticks
        let text = l7r_records::features::tasks::all_text(&dir)?;
        let open: Vec<String> = own
            .iter()
            .filter(|t| !l7r_records::features::tasks::archived(&text, t))
            .cloned()
            .collect();
        let began = SystemTime::now();
        let report = closing_report::written(tree, feature, &open, write);
        mark("report", began);
        if let Err(e) = report {
            return Err(format!(
                "{feature}'s ticks close the feature, and its report could not be written - `make feature-report F={feature} WRITE=1` says why:\n{}",
                e.trim_end()
            ));
        }
        for task in &own {
            let text = l7r_records::features::tasks::all_text(&dir)?;
            if l7r_records::features::tasks::archived(&text, task) {
                continue;
            }
            let mut ask = tick::Ask::with_env(&root, &dir, task, NOTE, &env);
            ask.landing.clone_from(&own);
            // a wording-only section judged by the tree's own changes, not every hand-in on `staging` since its start
            ask.changed = Some(changed.to_vec());
            ask.repair = repair.map(str::to_owned);
            let began = SystemTime::now();
            let said = tick::tick(&ask, false, true);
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

#[cfg(test)]
mod tests;
