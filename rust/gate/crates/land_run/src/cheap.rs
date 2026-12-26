// Pass 1: every refusal the landing would meet that costs seconds to ask, all of them, and the records the landing writes for
// itself on the way: the carried claims findings and the known drifts, filed onto `staging` (`carry_filed.rs`). The ledger rows,
// the make-targets page, `refs.json` and the claims' moved rows are the hand-in's to write.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_task_tick::tick::Section;
use l7r_records::features::{rulings, splitlines};
use l7r_text::py_text::strip;

use super::{head, name_of, py_read, rel_of, Group, Land};
use crate::Reply;

// Its name in the tooling home (`l7r_os::tooling_home`).
const PHASE_TEMPLATE: &str = "templates/phase-checklist.md";
static PHASE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*phase:\s*([a-z_]+)\s*$"));
static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[([ xX])\] (\d\. \*\*[^*]+\*\*)"));
static FILED_INTO: LazyLock<Regex> =
    LazyLock::new(|| re(r"filed into (\S+) [ST]\d+(?:; commit (\S+) and)?"));

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A reply as a command's run is read: its code, its stdout then its stderr.
fn said(r: Reply) -> (i32, String) {
    (r.code, r.stdout + &r.stderr)
}

// The gates the first pass asks, in its order: the push's own, so none of them is met for the first time after the gate.
const GATES: &[&str] = &[
    "claims-gate.sh",
    "review-gate.sh",
    "plan-gate.sh",
    "entry-gate.sh",
];

// The gate whose refusal a check in flight may still answer.
const CLAIMS: &str = "claims-gate.sh";
// The gates of [`GATES`] that take a range as their first argument (`origin/main...HEAD` unset), given the hand-in base at hand-in.
const RANGED: [&str; 2] = ["review-gate.sh", "plan-gate.sh"];
// The variable that tells the checks that read their own delta the hand-in base: `push-checks`, `entry-gate.sh`'s `record-owed`
// and the claims gate, each through `l7r_gate_core::delta_base`.
const DELTA_BASE: &str = l7r_gate_core::delta_base::VAR;

// The first pass's two modes: the landing's, and the hand-in's in a builder's tree. At hand-in the delta is the working tree
// against `base`, and the records are written into the tree uncommitted. It asks what the builder can answer: each task's tick
// check, the phase checklist, open claims, the named files, the stale coverage-exempt entry, the ledger rows owed, the four gates
// and the push's table. It does not ask what is the lane's: another writer's changes, the active task's hold, the red-gate
// tripwire. Neither mode asks the gate's stamp rows or runs coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pass {
    // `make land`'s first pass.
    Landing,
    // The hand-in's, over a tree applied onto `base` and not yet committed.
    HandIn {
        // The commit the work was applied onto.
        base: String,
        // Whether the tasks' plan sections are owed here: `Closing` for a build half's.
        section: Section,
    },
}

// The rows of the push's table (`cohort`'s `push::CHECKS`) the first pass cannot ask before its gate: the green-gate stamp, which
// the gate itself writes (and the landing's second pass reads, `long_runs`).
pub(super) const AFTER_GATE: [&str; 2] = ["gate-stamp selftest", "gate-stamp"];
// ...and the row it asks in its own form, naming the tasks it lands as the push will find them ticked (`--landing --tasks`).
pub(super) const OWN_FORM: [&str; 1] = ["ledger-owed"];

impl Land {
    // `l7r-gate claims --root <root> --delta-base=<base> <args>`, in process: the hand-in's base, or an empty one. This process
    // is never handed the `L7R_DELTA_BASE` the gates are, so the base is always given: an export of that variable then never
    // narrows a landing.
    pub fn claims(&self, args: &[&str]) -> (i32, String) {
        let root = self.root.to_string_lossy().into_owned();
        let base = self.hand_in.borrow().clone().unwrap_or_default();
        let mut all = vec!["--root".to_owned(), root, format!("--delta-base={base}")];
        all.extend(args.iter().map(|a| (*a).to_owned()));
        said(self.inproc.claims(&all))
    }

    // `l7r-gate reviews ledger-owed <args>`, in process, run from the root as the command is.
    fn ledger(&self, args: &[&str]) -> (i32, String) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        said(self.inproc.ledger(&args, &self.root))
    }

    // The ledger rows the landing still owes, as the push's ledger row asks: '' where none, else the refusal naming `make
    // ledger-owed WRITE=`. Asked in the first pass and again after the claims wait, since checks run meanwhile. The landing owes
    // the rows of its own tasks' passes and of every pass no other landing writes; another open task's plan review is left to
    // that task's landing (`reviews`' `ledger_passes/left.rs`).
    //
    // A lane batch's ask (`L7R_LANE_BATCH`, in the lane's tree) counts only its own tasks' passes and leaves the coordinating
    // session's to the session's own filing (`left/lane.rs`); the variable reaches the ask in process. A hand-in's ask, whose root
    // is the pool tree the registry holds for `tasks`, counts only those tasks' passes the same way (`left/hand_in.rs`), by the
    // registry alone.
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
    pub(super) fn ledger_refusal(&self, d: &Path, tasks: &[String]) -> String {
        let ledger = self.root.join(l7r_records::ledger::folder::DIR);
        let (name, ticks, at) = (name_of(d), tasks.join(" "), ledger.to_string_lossy());
        let asked = [
            "--ledger",
            &at,
            "--refuse",
            "--landing",
            &name,
            "--tasks",
            &ticks,
        ];
        let (_rc, owed) = self.ledger(&asked);
        if owed.contains("| ? |") {
            return "review passes with no ledger row - make ledger-owed WRITE=\"<where you recorded what you did>\"".to_owned();
        }
        String::new()
    }

    // Every carried claims finding filed, for a landing of the features in `dirs`: asked in the first pass and again in the claims
    // wait, where a round beside the gate can meet new carries. The findings are the whole delta's, so the first feature whose ask
    // passes has filed every one of them, or found none, and no later feature is asked: an
    // ask that is not refused reads every claim of the tree.
    pub(super) fn file_batch_carries(&self, dirs: &[&Path]) -> Result<(), String> {
        for d in dirs {
            if self.file_carries(d)? {
                break;
            }
        }
        Ok(())
    }

    // The carried findings filed as an open task of the feature `d`, and filed onto `staging`; whether the ask passed.
    // PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
    pub(super) fn file_carries(&self, d: &Path) -> Result<bool, String> {
        let name = name_of(d);
        let num = name.split('-').next().unwrap_or_default();
        let (rc, out) = self.claims(&["carry", "--feature", num]);
        if rc == 0 && out.contains("filed into") {
            self.say(&format!("land: {}", strip(&out)));
            // a delta that holds no engine code has its findings filed into the claims feature, which the reply names
            let named = FILED_INTO.captures(&out).ok().flatten();
            let rel = named.as_ref().map_or_else(
                || rel_of(&self.root, d),
                |m| l7r_gate_core::spec_dir::rel(&self.root, &m[1]),
            );
            // the task's own file, which the reply names, taken out of the landing's tree with the row
            let task = named
                .and_then(|m| Some(m.get(2)?.as_str().to_owned()))
                .unwrap_or_else(|| "tasks.md".to_owned());
            let message = format!(
                "{name}: claims findings outside the change filed as a task (make land, 405 T36)"
            );
            // onto `staging`, never the landing's HEAD (`carry_filed.rs`); at a hand-in left for its commit
            self.file_records(
                &[
                    format!("{rel}/claims-carried.jsonl"),
                    format!("{rel}/{task}"),
                ],
                &message,
            )?;
        }
        Ok(rc == 0)
    }

    // Every known drift the claims gate would refuse as unrecorded, recorded with its task and filed onto
    // `staging`. The claims gate admits a known drift once `make claims-known` has recorded it, so the landing runs that itself.
    // PROCESS: RESEARCH_CLAIMS_CHECKED.known_drift_recorded
    pub(super) fn file_known(&self) -> Result<(), String> {
        let (rc, out) = self.claims(&["known"]);
        // ...not its "no known drift is unrecorded"
        if rc == 0 && out.contains("claims-known: recorded") {
            self.say(&format!("land: {}", strip(&out)));
            let paths = self.changed_rulings()?;
            // onto `staging`, never the landing's HEAD (`carry_filed.rs`); at a hand-in left for its commit
            self.file_records(
                &paths,
                "known drifts recorded with their tasks (make land, feature 430 T06)",
            )?;
        }
        Ok(())
    }

    // The files a ruling or a known drift stands in ([`rulings`]) that differ from HEAD, relative to the root.
    fn changed_rulings(&self) -> Result<Vec<String>, String> {
        let status = ["git", "status", "--porcelain", "-uall", "--", "specs"];
        let (_, said) = self.run(&status, &[])?;
        let paths = said.lines().filter_map(|l| l.trim_start().split_once(' '));
        let paths = paths.map(|(_, path)| path.trim().to_owned());
        Ok(paths.filter(|p| rulings::is_place(p)).collect())
    }

    // PROCESS: COVERAGE_FLOOR_FULL.exempt_record
    // A stale entry of the coverage-exempt record, asked in seconds here rather than met at the end of the gate's coverage run.
    fn stale_exempt_refusal(&self) -> Result<String, String> {
        let gate = self.gate();
        let mut cmd = self.command(&[&gate, "coverage-exempt", "stale"]);
        let out = l7r_os::spawn::answered(&cmd, "")
            .map_or_else(|| cmd.stdin(std::process::Stdio::inherit()).output(), Ok)
            .map_err(|e| super::spawn_error(&gate, &e))?;
        if !out.status.success() {
            return Ok(strip(&super::decode(&out.stderr)?).to_owned());
        }
        let stdout = super::decode(&out.stdout)?;
        let stale: Vec<&str> = splitlines(&stdout)
            .into_iter()
            .map(|l| l.split('\t').next().unwrap_or_default())
            .collect();
        if stale.is_empty() {
            return Ok(String::new());
        }
        let noun = if stale.len() == 1 { "y" } else { "ies" };
        Ok(format!(
            "docs/settings/coverage-exempt.json names {} stale entr{noun} ({}) - make coverage-exempt PRUNE=1",
            stale.len(),
            stale.join(", ")
        ))
    }

    // Pass 1: every refusal the landing would meet that costs seconds to ask, all of them. The claims gate's goes to `deferred`
    // when that is given and waiting may cure it: the claims round runs beside the gate, and the landing waits for it before the
    // push. In its hand-in mode ([`Pass::HandIn`]) the pass asks what the builder can answer and not what is the lane's.
    pub fn cheap_refusals(
        &self,
        d: &Path,
        tasks: &[String],
        note: &str,
        pass: &Pass,
        deferred: Option<&mut Vec<String>>,
    ) -> Result<Vec<String>, String> {
        let (base, section) = match pass {
            Pass::Landing => (None, Section::Owed),
            Pass::HandIn { base, section } => (Some(base.clone()), *section),
        };
        let prior = self.hand_in.replace(base);
        let out = self.first_pass(&[Group::one(d, tasks)], note, section, deferred);
        let hand_in = self.hand_in.replace(prior).is_some();
        // a builder runs `make builder-done` again, never `make land` (each cure's last words)
        Ok(out?
            .into_iter()
            .map(|s| {
                if hand_in {
                    s.replace("run make land again", "run make builder-done again")
                } else {
                    s
                }
            })
            .collect())
    }

    // The first pass over the fix-up the lane makes itself, its lint head start, whose delta is the tree against `base`, the batch as
    // carried. A builder's fix-up is asked none of it at its hand-in, the batch's landing asking it. It asks only what reads the whole
    // delta: the history, the stale coverage-exempt entry, the four gates and the push's table, each told the base as a hand-in's is.
    //
    // It asks no task's rows, ledger rows or hold. A fix-up ticks nothing and writes no plan section. Its tasks are the batch's,
    // which in a batch of several features no one spec directory holds, and their rows are asked by the batch's landing. It
    // writes no record either: those are the batch's landing's. `d` is the filing feature's directory, which the push's table is
    // told as a hand-in's is.
    pub fn fixup_refusals(&self, d: &Path, base: &str) -> Result<Vec<String>, String> {
        let prior = self.hand_in.replace(Some(base.to_owned()));
        let out = self.delta_wide(d, base);
        self.hand_in.replace(prior);
        Ok(out?
            .into_iter()
            .map(|s| s.replace("run make land again", "run make builder-done again"))
            .collect())
    }

    // [`Land::fixup_refusals`]'s asks, the hand-in base set.
    fn delta_wide(&self, d: &Path, base: &str) -> Result<Vec<String>, String> {
        // PROCESS: UNRELATED_HISTORY_REFUSED.first_pass_says_it_alone
        let unrelated = self.unrelated_history()?;
        if !unrelated.is_empty() {
            return Ok(vec![unrelated]);
        }
        let mut stops: Vec<String> = Vec::new();
        let stale = self.stale_exempt_refusal()?;
        if !stale.is_empty() {
            stops.push(stale);
        }
        self.gate_refusals(Some(base), "", None, &mut stops)?;
        stops.extend(self.short_close_ok());
        let pushed = self.push_refusal(d, "")?;
        if !pushed.is_empty() {
            stops.push(pushed);
        }
        Ok(stops)
    }

    // The landing's first pass over its groups ([`super::groups`]): [`Land::cheap_refusals`]'s landing form for one feature's
    // tasks or several features'.
    pub(super) fn cheap_groups(
        &self,
        groups: &[Group],
        note: &str,
        deferred: Option<&mut Vec<String>>,
    ) -> Result<Vec<String>, String> {
        self.first_pass(groups, note, Section::Owed, deferred)
    }

    // Asked once for the landing: the history, the records, the writers, the tripwire, the gates and the push's table. Asked for
    // each group: its tasks' rows (each task named as `T=` named it), its ledger rows and its hold.
    fn first_pass(
        &self,
        groups: &[Group],
        note: &str,
        section: Section,
        deferred: Option<&mut Vec<String>>,
    ) -> Result<Vec<String>, String> {
        let base = self.hand_in.borrow().clone();
        // A tree whose history main no longer shares ([`super::parity`]) is said alone, before the pass writes anything: every
        // other answer reads a delta, which needs a merge base, and the cure is a fresh worktree. Each check here is timed by a
        // `pass:<name>` phase line ([`Land::pass_step`])
        // PROCESS: UNRELATED_HISTORY_REFUSED.first_pass_says_it_alone
        let unrelated = self.pass_step("history", || self.unrelated_history())?;
        if !unrelated.is_empty() {
            return Ok(vec![unrelated]);
        }
        // the landing tree's HEAD, read once for every task's named files ([`super::named`])
        let held = self.held()?;
        let mut stops: Vec<String> = Vec::new();
        let batch = super::groups::ticked(groups);
        for g in groups {
            let rows = || self.task_rows((g, &batch), note, section, &held);
            stops.extend(self.pass_step("task-rows", rows)?);
        }
        self.pass_step("records", || self.records_on_the_way(groups))?;
        let stale = self.pass_step("coverage-exempt", || self.stale_exempt_refusal())?;
        if !stale.is_empty() {
            stops.push(stale);
        }
        // another writer's changes, named with an open builder handoff that names the clone; asked again before the push - but
        // not at hand-in, where the tree is the builder's own
        if base.is_none() {
            let writer = self.pass_step("writer", || {
                self.writer_refusal(&super::groups::plain(groups))
            })?;
            if !writer.is_empty() {
                stops.push(writer);
            }
        }
        for g in groups {
            // one row, though several features owe it: the refusal names no feature
            let began = std::time::SystemTime::now();
            let owed = self.ledger_refusal(&g.d, &g.tasks);
            self.pass_line("ledger", began, 0);
            if !owed.is_empty() && !stops.contains(&owed) {
                stops.push(owed);
            }
        }
        // the active task holds the landing, unless each task landed is ready beside it (`ready.rs`). Each group is asked and
        // ruled by itself, and the first ruled ready is the one the push names (`groups.rs`). Not asked at hand-in, since the
        // order of landings is the lane's
        let mut first: Option<usize> = None;
        for (i, g) in groups.iter().enumerate().filter(|_| base.is_none()) {
            let held = self.pass_step("hold", || self.hold(g))?;
            if !held.is_empty() {
                stops.push(format!("held by {held}"));
            } else if first.is_none() && self.ready.borrow().contains(&g.d) {
                first = Some(i);
                self.primary.set(i);
            }
        }
        // as the push asks, every other spec directory the delta touches and the feature pointer (`parity.rs`)
        let dirs: Vec<&Path> = groups.iter().map(|g| g.d.as_path()).collect();
        stops.extend(self.pass_step("others", || self.others_in_progress(&dirs))?);
        let primary = &groups[self.primary.get()];
        let (d, ticks) = (primary.d.as_path(), primary.tasks.join(" "));
        // an open red-gate tripwire holds the gate, so it is asked here with the others, on a landing that runs one
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.red_gate_held
        if base.is_none() && !self.arbiter_ok && self.engine_delta()? {
            let (rc, out) = self.pass_step("gate-held", || {
                self.run(&[&self.gate(), "arbiter", "gate-held"], &[])
            })?;
            if rc != 0 {
                let out = strip(&out);
                stops.push(
                    out.strip_prefix("make done: refused - ")
                        .unwrap_or(out)
                        .to_owned(),
                );
            }
        }
        self.gate_refusals(base.as_deref(), &ticks, deferred, &mut stops)?;
        stops.extend(self.short_close_ok());
        let pushed = self.pass_step("push-checks", || self.push_refusal(d, &ticks))?;
        if !pushed.is_empty() {
            stops.push(pushed);
        }
        Ok(stops)
    }

    // One group's tasks' rows: each task's tick refusal, its phase checklist, its open claims and the files its words name. A
    // refusal several tasks share is said once, naming them all, each as `T=` named it ([`Group::token`]). `batch` is the
    // landing's tasks of every group, each with its feature (`groups::ticked`).
    fn task_rows(
        &self,
        (g, batch): (
            &Group,
            &[l7r_gate_reviews::reviews::closing::landing::Ticked],
        ),
        note: &str,
        section: Section,
        held: &super::named::Held,
    ) -> Result<Vec<String>, String> {
        let (d, tasks) = (g.d.as_path(), g.tasks.as_slice());
        let text = l7r_records::features::tasks::open_text(d)?;
        // the feature's whole plan, read once for all its tasks and only where one is asked of its files
        let plan = std::cell::OnceCell::new();
        let mut by_why: Vec<(String, Vec<String>)> = Vec::new();
        let mut add = |why: String, task: &str| match by_why.iter_mut().find(|(w, _)| *w == why) {
            Some((_, ts)) => ts.push(g.token(task)),
            None => by_why.push((why, vec![g.token(task)])),
        };
        // each task's tick refusals, in process: an error there is the landing's. The plan section is owed except at a build
        // half's hand-in, whose closing half writes it
        // PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing
        // none are asked of a lane batch: a landing ticks nothing, and each box's checks are asked where the hand-in ticks it.
        // Asked here they would guard no tick, and could hold a whole batch for a round arbiter's fix opened since
        let lane =
            self.hand_in.borrow().is_none() && !strip(&self.root.var("L7R_LANE_BATCH")).is_empty();
        let rows: Vec<(String, String, String)> = if lane {
            tasks
                .iter()
                .map(|t| (t.clone(), String::new(), String::new()))
                .collect()
        } else {
            let env = self.tick_env();
            l7r_gate_task_tick::tick::checks_of(
                &self.root,
                d,
                note,
                (tasks, batch),
                self.boxes,
                &env,
                section,
            )?
            .into_iter()
            .map(|c| (c.task, c.tick, c.refusal))
            .collect()
        };
        for (task, tick, refusal) in rows {
            let task = task.as_str();
            // a lane batch's task whose box is open only in the batch's snapshot, because it was filed after main: its line is
            // the snapshot's alone, so the checks below read the snapshot's tasks.md
            let snapped = if lane {
                self.snapshot_text(d, &text, task)
            } else {
                None
            };
            let read = match &snapped {
                Some(snap) => snap,
                None if !tick.is_empty() => {
                    add(tick, task);
                    continue;
                }
                None => &text,
            };
            if !refusal.is_empty() {
                add(refusal, task);
            }
            // every one of these refusals is said, not the first alone
            for why in [
                self.phase_refusal(d, read, task)?,
                self.open_claims_refusal(d, read, task)?,
                super::named::refused(
                    plan.get_or_init(|| super::named::plan_of(d)),
                    read,
                    task,
                    held,
                ),
            ] {
                if !why.is_empty() {
                    add(why, task);
                }
            }
        }
        Ok(by_why
            .into_iter()
            .map(|(why, ts)| format!("{}: {why}", ts.join(", ")))
            .collect())
    }

    // The four gates of the first pass, each refusal a stop. A claims refusal that a round in flight may answer goes to
    // `deferred` instead; at a hand-in that gives no `deferred` it is dropped, since the lane waits for it.
    fn gate_refusals(
        &self,
        base: Option<&str>,
        ticks: &str,
        mut deferred: Option<&mut Vec<String>>,
        stops: &mut Vec<String>,
    ) -> Result<(), String> {
        for &gate in GATES {
            let path = self.script(&format!("gates/{gate}"));
            let mut cmd = vec![path.as_str()];
            // the two gates that take a range are given the hand-in's: the working tree against its base
            if let Some(base) = base.filter(|_| RANGED.contains(&gate)) {
                cmd.push(base);
            }
            // every gate is told the base its own delta is read from: the hand-in's, or an empty one, so an export never narrows
            // a landing
            let pending = self.pending_message.borrow().clone();
            let told = [
                ("L7R_LAND_TICKS", ticks),
                (DELTA_BASE, base.unwrap_or("")),
                (l7r_gate_core::pending_message::VAR, pending.as_str()),
            ];
            let began = std::time::SystemTime::now();
            let (rc, out) = self.run(&cmd, &told)?;
            self.pass_line(gate, began, rc);
            if rc == 0 {
                continue;
            }
            let said = gate_said(gate, &out);
            // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.stopped_before_gate
            // a claims refusal no wait can cure is a stop now: an owed claim with no check in flight, or an introduced finding,
            // cannot be answered while the gate runs, so running the gate first would only waste it
            // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.hand_in_asks_too
            // at hand-in only an owed claim with a round in flight is the lane's to wait on; any other claims refusal is the
            // builder's
            let (to_defer, why) = if gate == CLAIMS && (deferred.is_some() || base.is_some()) {
                let flight = self.in_flight()?;
                let (wait, why) = super::claims_wait::claims_route(&out, &said, &flight);
                let lane_s = !flight.is_empty() && out.contains("owed (");
                (wait && (base.is_none() || lane_s), why)
            } else {
                (false, said)
            };
            match deferred.as_deref_mut() {
                Some(later) if to_defer => later.push(why),
                _ if to_defer => {}
                _ => stops.push(why),
            }
        }
        Ok(())
    }

    // The refusal of a `CLOSE_OK` whose reason is under the floor, as the push refuses it: such a one skips nothing, and unsaid it
    // read as taken.
    // PROCESS: FEATURE_CLOSES_WITH_REPORT.push_escape
    fn short_close_ok(&self) -> Option<String> {
        let given = self.root.var("CLOSE_OK");
        let short = !given.is_empty() && !l7r_base::escape::enough(strip(&given));
        short.then(|| "CLOSE_OK needs a REASON, not just a value: two words and eight characters, saying why this feature closes without what closing owes".to_owned())
    }

    // The push's own table, asked before the gate so that no row of it is first met after a whole gate run. It is one call of the
    // table itself, every refusing row said (`--every`), so a row added to the push is asked here too. Skipped are the rows that
    // cannot precede the gate ([`AFTER_GATE`]), the row asked above in the landing's form ([`OWN_FORM`]) and, as the push skips
    // it, the closing row under a `CLOSE_OK` that states a reason. It is told what the push is told: the tasks and the feature.
    fn push_refusal(&self, d: &Path, ticks: &str) -> Result<String, String> {
        let (gate, root) = (self.gate(), self.root.to_string_lossy().into_owned());
        let mut cmd = vec![gate.as_str()];
        cmd.extend(push_rows(&root));
        // PROCESS: FEATURE_CLOSES_WITH_REPORT.push_escape
        if l7r_base::escape::enough(strip(&self.root.var("CLOSE_OK"))) {
            cmd.extend(["--skip", "closing"]);
        }
        let base = self.hand_in.borrow().clone().unwrap_or_default();
        let told = [
            ("L7R_LAND_TICKS", ticks),
            ("SPECIFY_FEATURE", &name_of(d)),
            (DELTA_BASE, &base),
        ];
        let (rc, out) = self.run(&cmd, &told)?;
        if rc == 0 {
            return Ok(String::new());
        }
        Ok(push_row(&out))
    }

    // The records the first pass writes, filed onto `staging`, never main: the carries and the known drifts (`carry_filed.rs`),
    // and the ledger rows of tasks whose hand-in did not write its own (`rows_filed.rs`). No make-targets page, `refs.json` or
    // claims rows: a generated file that a check compares is the hand-in's, which writes it into its commit (`hand_in/page.rs`,
    // `hand_in/generated.rs`). At a hand-in the carries and the known drifts stay in the tree for its commit, and no ledger row
    // is filed.
    // PROCESS: LANDING_WRITES_NO_TRACKED_FILE.push_adds_nothing
    // PROCESS: LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging
    fn records_on_the_way(&self, groups: &[Group]) -> Result<(), String> {
        for g in groups {
            self.pass_step("records:rows", || self.file_owed_rows(&g.d, &g.tasks))?;
        }
        // a claims finding outside the change is filed, not refused: every carried one becomes an open task, as `make
        // claims-carry` makes it by hand
        let dirs: Vec<&Path> = groups.iter().map(|g| g.d.as_path()).collect();
        self.pass_step("records:carries", || self.file_batch_carries(&dirs))?;
        self.pass_step("records:known", || self.file_known())
    }

    // A phase task (`phase: <stage>` in its lines) lands only with its checklist, `phases/<stage>.md`, holding every box of the
    // template, each ticked; '' when it may land, else the file and the first box short.
    fn phase_refusal(&self, d: &Path, text: &str, task: &str) -> Result<String, String> {
        let Some(stage) = phase_of(d, text, task) else {
            return Ok(String::new());
        };
        let rel = format!("{}/phases/{stage}.md", rel_of(&self.root, d));
        let at = l7r_os::tooling_home::path(&self.root, PHASE_TEMPLATE);
        let template = py_read(&at)?;
        let boxes = boxes_in(&template);
        if !self.root.join(&rel).is_file() {
            return Ok(format!("phase {stage}: no checklist at {rel} - copy {} there and tick each box with its evidence", rel_of(&self.root, &at)));
        }
        let have = boxes_in(&py_read(&self.root.join(&rel))?);
        for (_, b) in &boxes {
            // where a box stands on two lines, the last decides
            match have.iter().rev().find(|(_, hb)| hb == b) {
                None => return Ok(format!("phase {stage}: {rel} lacks the box `{b}` - every one of the template's eight boxes is owed")),
                Some((t, _)) if t == " " => return Ok(format!("phase {stage}: {rel} has `{b}` unticked - each box is ticked, with its evidence, before the phase lands")),
                Some(_) => {}
            }
        }
        Ok(String::new())
    }

    // A phase task lands with no open claim: it is refused while `make claims-report` lists an open finding in the stage's own
    // code, that is the code its delta changes (`claims`' `seam.rs`, `split`). '' otherwise.
    // PROCESS: RESEARCH_CLAIMS_CHECKED.phase_task_clean
    fn open_claims_refusal(&self, d: &Path, text: &str, task: &str) -> Result<String, String> {
        if phase_of(d, text, task).is_none() {
            return Ok(String::new());
        }
        let changed: Vec<String> = self
            .delta_names()?
            .into_iter()
            .filter(|n| n.starts_with("rust/") || n.starts_with(l7r_text::map_data_path!("")))
            .collect();
        if changed.is_empty() {
            return Ok(String::new());
        }
        // no seam: a Rust stage reads no Python unit at run time
        let out = self.claims(&["report"]).1;
        let (own, _left) = self.inproc.scope_split(&self.root, &out, &changed, &[])?;
        if own.is_empty() {
            return Ok(String::new());
        }
        let mut shown: String = own
            .iter()
            .take(5)
            .map(|l| head(l, 140))
            .collect::<Vec<_>>()
            .join("; ");
        if own.len() > 5 {
            let _ = write!(shown, " and {} more", own.len() - 5);
        }
        Ok(format!("{task} is a Rust stage's landing with {} open claim finding(s) in its own code - close each (fix the code or the claim, then re-check it) before it lands (FR-021): {shown}", own.len()))
    }
}

// The first pass's words for the push's own table over the clone `root`: `push-checks <root> --every` less the rows it cannot ask
// or asks in its own form ([`AFTER_GATE`], [`OWN_FORM`]). The lane asks the same rows again over a candidate formed anew after a
// refusal ejected changes (`lane_snapshot`'s `run/snapshot/rows_again.rs`).
#[must_use]
pub fn push_rows(root: &str) -> Vec<&str> {
    let mut words = vec!["push-checks", root, "--every"];
    for row in AFTER_GATE.iter().chain(&OWN_FORM) {
        words.extend(["--skip", row]);
    }
    words
}

// The first pass's row of a refused [`push_rows`] that said `out`.
#[must_use]
pub fn push_row(out: &str) -> String {
    format!("push-checks: {}", every_row_said(out))
}

// A refused gate as the first pass says it.
fn gate_said(gate: &str, out: &str) -> String {
    format!("{gate}: {}", l7r_gate_cohort::push::heads(out))
}

// The landing's first-pass row of the gate script `gate` that refused saying `out`, with the claims checks `in_flight`: none for
// a claims refusal one of them may still answer, which the landing waits on. The lane asks it too, as it does [`push_rows`].
#[must_use]
pub fn gate_row(gate: &str, out: &str, in_flight: &[String]) -> Option<String> {
    let said = gate_said(gate, out);
    if gate != CLAIMS {
        return Some(said);
    }
    let (wait, why) = super::claims_wait::claims_route(out, &said, in_flight);
    (!wait).then_some(why)
}

// What `push-checks --every` said, as the first pass shows it: every refusing row's `sync-with-main:` line whole, each carrying
// that row's own first and summary lines (`cohort/src/push.rs`, `own_lines`). A tail of the whole output would cut the earliest
// rows, and would begin in the middle of a line that names a finding's path. The output before the row lines, which holds the
// passing rows' too, is said only where no row line came, because the command itself failed.
fn every_row_said(out: &str) -> String {
    let (rows, rest): (Vec<&str>, Vec<&str>) = splitlines(out)
        .into_iter()
        .partition(|l| l.starts_with("sync-with-main: "));
    if rows.is_empty() {
        return l7r_gate_cohort::push::heads(&rest.join("\n"));
    }
    rows.into_iter().map(strip).collect::<Vec<_>>().join(" | ")
}

// The stage a phase task names (`phase: <stage>` in its lines or its own file), or None. Only feature 444 has phase tasks.
fn phase_of(d: &Path, text: &str, task: &str) -> Option<String> {
    if !name_of(d).starts_with("444-") {
        return None;
    }
    let own = l7r_records::features::task_view::own_text(d, task);
    let block = task_block(text, task) + &own;
    PHASE
        .captures(&block)
        .ok()
        .flatten()
        .map(|m| m[1].to_owned())
}

// The lines of `task` in a tasks.md: its box line and what follows it, up to the next task's box.
fn task_block(text: &str, task: &str) -> String {
    let pattern = format!(
        r"(?ms)^- \[[ xX]\] {}\b.*?(?=^- \[|\z)",
        fancy_regex::escape(task)
    );
    l7r_text::regex::build(&pattern)
        .ok()
        .and_then(|r| r.find(text).ok().flatten())
        .map_or_else(String::new, |m| m.as_str().to_owned())
}

// (tick, box) of every box line.
fn boxes_in(text: &str) -> Vec<(String, String)> {
    BOX.captures_iter(text)
        .map_while(Result::ok)
        .map(|m| (m[1].to_owned(), m[2].to_owned()))
        .collect()
}

#[cfg(test)]
pub mod tests;
