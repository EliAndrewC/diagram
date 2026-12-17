// (The landing log: these lines feed the task time breakdown, `make task-time`, 451 T243, which reads a landing's `end` for what landed.)
//
// THE LANDING'S PHASE LINES (feature 451 T06, plan D5, FR-003; the GM's approved "make land its phases' seconds"): a landing was one
// span in the event log, so its first pass, its gate, the claims wait and its push could not be told apart, and a refused landing was
// counted only by guessing from a tool response. Each step now writes one `Phase` line at its end, through the writer the hooks use
// (`append_row_for`, filed in the landed feature's log, a task never started in the clone too), and the landing writes a last `end`
// line with its exit code, the tasks it was asked to land and whether its push went out (`landed`), whether it landed, was refused or
// raised - the readers count a refused landing (rework, FR-005) and a landing of a task (D10, D11) from that one line.
//
// The steps tile the landing, every part of it booked to one:
// - `carry`: the landed tasks' done commits HEAD lacks, carried first ([`super::carry_done`], 451 T397) - written only where one waits;
// - `cheap`: the first pass (every cheap refusal, [`super::cheap`]);
// - `gate`: the second pass whole ([`super::long_runs`]) - the delta's engine reads, the green-gate stamp, the gates it names or the
//   machinery's guard suites, a landing cohort run alone, the records and maps they regenerated committed, the work-budget review;
// - `cohort`: `make cohort-landing`, beside the gate or after it - NESTED in the `gate` line's span, never past it;
// - `claims`: the wait for the claims round and the ledger rows its passes owe;
// - `push`: the ticks, their commit, the one push carrying both, a failed push's revert;
// - `end`: the landing from its arguments read to its verdict - written THE MOMENT THE PUSH WENT OUT (exit 0, or 3 with the ticks
//   standing), `landed` true and its code the push's, so no later stop leaves a pushed landing reading unlanded (T06's plan review,
//   T06-stop-after-push); else at the landing's exit, `landed` false;
// - `after-push`: the push's tail, after the `end` - the fresh block's start and the work-budget view; a raise there is its own
//   line's code, the landing's `end` standing.
//
// A step that did not run writes no line (a refused first pass writes `cheap` and `end`). A stopped landing (`make land-stop`, TERM)
// writes none past its last finished step: its handler exits at once ([`super::stop`]), and a file write is no signal handler's work.

use std::path::Path;
use std::time::SystemTime;

use l7r_shared::env::Rooted;
use l7r_shared::guards::event_log_hooks::{append_row_with, phase_row};
use serde_json::{json, Value};

use super::Land;

// The make target a landing runs under where no `make` is above it: `make land`'s (`land-batch` is the same command, plan D2's
// bucket `land` both).
const LAND: &str = "land";

impl Land {
    // One step timed: `go` run, its line written at its end with its exit code - 1 where it raised, as the landing's own raise exits.
    pub(super) fn phase(
        &self,
        step: &str,
        go: impl FnOnce() -> Result<i32, String>,
    ) -> Result<i32, String> {
        let began = SystemTime::now();
        let done = go();
        self.phase_line(step, began, code_of(&done));
        done
    }

    // A step's line, `began` its start, `code` how it went.
    pub(super) fn phase_line(&self, step: &str, began: SystemTime, code: i32) {
        let tasks = self.landing_tasks.borrow();
        let _ = append_row_with(
            &self.root,
            Some(&self.landing_feature.borrow()),
            row(&self.root, step, began, code, &self.make_target, &tasks),
            self.root.reader(),
        );
    }

    // The landing of `tasks`, its `end` line written whatever it comes to - at the push, where it went out ([`Land::end_now`]), else at
    // its exit; `began` is when its arguments were read.
    #[cfg(test)]
    pub(super) fn landing(
        &self,
        d: &Path,
        tasks: &[String],
        note: &str,
        began: SystemTime,
    ) -> Result<i32, String> {
        self.landing_of(&[super::Group::one(d, tasks)], note, began)
    }

    // [`Land::landing`] of several features' groups, or one's (461 T101, [`super::groups`]).
    pub(super) fn landing_of(
        &self,
        groups: &[super::Group],
        note: &str,
        began: SystemTime,
    ) -> Result<i32, String> {
        self.began.set(Some(began));
        let done = self.land_groups(groups, note);
        if !self.ended.get() {
            self.end_now(code_of(&done));
        }
        done
    }

    // The landing's `end` line, now, once: its code, the tasks asked, and whether its push went out.
    pub(super) fn end_now(&self, code: i32) {
        self.ended.set(true);
        let began = self.began.get().unwrap_or_else(SystemTime::now);
        let tasks = self.landing_tasks.borrow();
        let mut line = row(&self.root, "end", began, code, &self.make_target, &tasks);
        line.insert("landed".into(), Value::Bool(self.pushed.get()));
        let _ = append_row_with(
            &self.root,
            Some(&self.landing_feature.borrow()),
            line,
            self.root.reader(),
        );
    }
}

// THE HAND-IN'S PHASE LINES (feature 462 T586; the GM 2026-11-28: "twenty minutes as the floor of a tiny change is unacceptable").
// WHY: `make builder-done` held a builder 39 to 157 foreground seconds in the six smallest tasks of 2026-11-28 and the record could
// not say on what - no cargo line lies under it (`docs/records/measurements/2026-11-28/small-task-floor/results.md`, cut 3). Each step of a
// hand-in now writes one line, `src` [`HAND_IN`] - never `land`, whose lines the readers count as landings (`task_time.rs`, the
// `end` line) - with the make target it ran under (`builder-done`), its first task and its feature:
// - `found` (the pool tree found and its refusals asked), `ready` (the tree's start read, its scratch ref looked for and today's
//   refusals asked, `Found::unready`; a fix-up's or an integrate repair's entry, HEAD and `Found::unfit`), `fetch` (`git fetch
//   origin`), `base` (at `staged`, `staging`'s tip read), `resume` (a standing hand-in's stop read again: its base file, the paths
//   still unmerged resolved by their rules, its end verified), `apply` (the scratch commit, the tree detached at the base, the work
//   applied there), `settle` (the apply's outcome settled: the re-run's form, the rules' list, everything staged and the markers
//   scanned; an integrate repair's Decisions list - its code the refusal's), `first-pass` (the landing's
//   first pass whole, its code 1 where it refused), `tick` (486 T05: the hand-in's own tick, its code 1 where it refused),
//   `commit` (the work staged and committed on the base), `swap` (at `staged`, 461
//   T133: `staging` moved to the commit, its code 1 where the swap was lost; a fix-up's batch ref moved), `carry` (a lost swap's
//   commit applied onto the tip that stands, before its `settle` or `commit` again), `keep` (the commit kept, the tree released,
//   the next dispatch printed), `lane-start` (the lane's runner started, written by the binary) and `end` (the hand-in whole, its
//   exit code). `fetch` runs at the base `origin` alone: at `staged` the base is `staging`'s tip (`base`), at `clone` or a build
//   half's `start` the tree's HEAD, and no hand-in of 2026-11-29 wrote one for that reason (462 T604). WHY the lines from `ready` to `carry` (462 T610): the time between the steps summed 32.2 s over 12 hand-ins on
//   2026-11-29 (most 15.4 s), 2.4-3.5 s before `apply` and 2.4-3.7 s before `first-pass` under load, and a fix-up or integrate
//   hand-in wrote only `found` and `end` (464 T05: 15.6 s with no step line);
// - inside `first-pass`'s span, one line a check, `pass:<name>` ([`Land::pass_step`]): `history`, `task-rows`, `records`,
//   `coverage-exempt`, `ledger`, `others`, each gate by its script's name, and `push-checks`;
// - inside `apply`'s and `keep`'s spans, one line a part, `<step>:<part>`, each code 0 (462 T604; `Found::part`), written just
//   before its step's: `apply:sweep` (the stray profraw files), `apply:scratch` (everything staged and the scratch commit made),
//   `apply:detach` (the scratch refs and the base file written, the tree detached at the base) and `apply:pick` (the no-commit
//   apply and its verified end); `keep:refs` (the done refs), `keep:log` (the pool log's `done` line), `keep:arbiter` (a round
//   arbiter's pending fix kept on the commit), `keep:release` (the tree released), `keep:marks` (the tasks' starts ended) and
//   `keep:next` (the next dispatch, the scheduling policy's pick) - a fix-up's or an integrate repair's keep its `log`, `release`
//   and `marks` alone. WHY: on 2026-11-29 `apply` ran 0.6 s at its median and 12.6 s at its most, `keep` 0.7 s and 15.6 s, over
//   134 and 136 lines, and neither step's length followed how far the base had moved (the 12.6 s apply's base 4 files on, a 2.1 s
//   one's work 10,087 files): its line could not say which part ran long. And (477 T623) `tick`'s: `tick:stage` (everything staged
//   and the staged paths read), `tick:index` (the index written), `tick:root` (the tree's root read), `tick:report` (a closing
//   tick's feature report asked) and one `tick:tick` a task ticked. WHY: 477's hand-ins spent 200-490 s in `tick` on 2026-12-15..17
//   (median 223 s where a swap was then lost) while the tick run alone over the same records took 3-6 s.
//
// A step that did not run writes none; a landing's own first pass writes none of these.
pub(super) const HAND_IN: &str = "hand-in";

// One line of a hand-in's, filed in `feature`'s log from `root`, the builder's tree.
pub(super) fn hand_in_line(
    root: &Rooted,
    (feature, tasks): (&str, &[String]),
    step: &str,
    began: SystemTime,
    code: i32,
) {
    hand_in_span(
        root,
        (feature, tasks),
        step,
        (began, SystemTime::now()),
        code,
    );
}

// [`hand_in_line`] of a span already ended: a step's part, timed where it ran (462 T604).
pub(super) fn hand_in_span(
    root: &Rooted,
    (feature, tasks): (&str, &[String]),
    step: &str,
    span: (SystemTime, SystemTime),
    code: i32,
) {
    let make = run_target(Path::new("/proc"), std::process::id());
    let mut row = phase_row(HAND_IN, step, span, code, &make, root);
    row.insert("task".into(), json!(tasks.first()));
    row.insert("feature".into(), Value::from(feature));
    let _ = append_row_with(root, Some(feature), row, root.reader());
}

impl Land {
    // One check of the first pass timed where the pass is a hand-in's: its `pass:<name>` line, code 1 where it raised.
    pub(super) fn pass_step<T>(
        &self,
        name: &str,
        go: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let began = SystemTime::now();
        let done = go();
        self.pass_line(name, began, i32::from(done.is_err()));
        done
    }

    // A first-pass check's line, where the pass is a hand-in's.
    pub(super) fn pass_line(&self, name: &str, began: SystemTime, code: i32) {
        if self.hand_in.borrow().is_some() {
            let tasks = self.landing_tasks.borrow();
            let feature = self.landing_feature.borrow();
            hand_in_line(
                &self.root,
                (&feature, &tasks),
                &format!("pass:{name}"),
                began,
                code,
            );
        }
    }
}

// The `end` line of a landing refused before it began (`main`'s refusals: no note, no feature directory), filed in the feature its
// `F=` names where it names one.
pub(super) fn end(
    root: &Rooted,
    feature: &str,
    tasks: &[String],
    began: SystemTime,
    done: &Result<i32, String>,
    make: &str,
) {
    let mut line = row(root, "end", began, code_of(done), make, tasks);
    line.insert("landed".into(), Value::Bool(false));
    let _ = append_row_with(root, Some(feature), line, root.reader());
}

// A step's exit code: its own, or 1 for a raise (the landing's raise exits 1, `finish`).
fn code_of(done: &Result<i32, String>) -> i32 {
    done.as_ref().map_or(1, |c| *c)
}

// One line of the landing's, in the one form (`phase_row`, 451 T153).
fn row(
    root: &Path,
    step: &str,
    began: SystemTime,
    code: i32,
    make: &str,
    tasks: &[String],
) -> serde_json::Map<String, Value> {
    let mut row = phase_row("land", step, (began, SystemTime::now()), code, make, root);
    if let Some(first) = tasks.first() {
        row.insert("task".into(), Value::from(first.as_str()));
    }
    if step == "end" {
        row.insert("tasks".into(), json!(tasks));
    }
    row
}

// The landing's make target (plan D4's `make`, as T05's checks name theirs): `shared::make::outermost_goal` (moved there by 451 T153,
// every Phase writer's one reading); `land` where no `make` is above it or its command line names no goal.
pub(super) fn run_target(proc_root: &Path, pid: u32) -> String {
    l7r_shared::make::outermost_goal(proc_root, pid).unwrap_or_else(|| LAND.to_owned())
}

#[cfg(test)]
mod tests;
