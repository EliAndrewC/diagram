//! PROCESS: `ROUND_ARBITER_RULES_AT_TRIPWIRE`
//!
//! Pass 1: every refusal the landing would meet that costs seconds to ask, all of them (`land.py`'s `cheap_refusals` and what it calls) -
//! and the records the landing writes for itself on the way: the ledger rows, the make-targets page, the claims' moved rows, the carries,
//! the known drifts (its own escape records are written to the run records' store, outside the tree, 462 T595).

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_task::tick::Section;
use l7r_shared::py_text::strip;
use l7r_shared::speckit::splitlines;

use super::{head, name_of, py_read, rel_of, Group, Land};
use crate::Reply;

const PHASE_TEMPLATE: &str = ".specify/templates/phase-checklist.md";
static PHASE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*phase:\s*([a-z_]+)\s*$"));
static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[([ xX])\] (\d\. \*\*[^*]+\*\*)"));
static FILED_INTO: LazyLock<Regex> = LazyLock::new(|| re(r"filed into (\S+) T\d+"));

fn re(pattern: &str) -> Regex {
    l7r_shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

/// A reply as `run` read a command's: its code, its stdout then its stderr.
fn said(r: Reply) -> (i32, String) {
    (r.code, r.stdout + &r.stderr)
}

/// The gates the first pass asks, in its order: the push's own, the record gate among them since 451 T307 part 2 (the push ran
/// `entry-gate.sh` beside the claims gate and the first pass never asked it).
const GATES: [&str; 4] = [
    "claims-gate.sh",
    "review-gate.sh",
    "plan-gate.sh",
    "entry-gate.sh",
];

/// The gates of [`GATES`] that take a range as their first argument (`origin/main...HEAD` unset), given the hand-in base at hand-in.
const RANGED: [&str; 2] = ["review-gate.sh", "plan-gate.sh"];
/// The variable the checks that read their own delta take the hand-in base in (461 T34): `push-checks`, `entry-gate.sh`'s
/// `record-owed` and the claims gate, each through `l7r_gate_core::delta_base`.
const DELTA_BASE: &str = l7r_gate_core::delta_base::VAR;

/// The first pass's two modes (461 T06, D4): the landing's, and the hand-in's in a builder's tree, whose delta is the working tree
/// against `base` (the hand-in base: the clone's HEAD in phase 1, `origin/main` from phase 2, D3), whose records are written into the
/// tree uncommitted, and which asks what the builder can answer - each task's tick check, the phase checklist, open claims, the named
/// files, the stale coverage-exempt entry, the ledger rows owed, the four gates and the push's table - and not what is the lane's:
/// another writer's changes, the mark's hold, the red-gate tripwire (the gate's stamp rows are the landing's skip in both). No
/// coverage runs in either (FR-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pass {
    /// `make land`'s first pass.
    Landing,
    /// The hand-in's, over a tree applied onto `base` and not yet committed.
    HandIn {
        /// The commit the work was applied onto.
        base: String,
        /// Whether the tasks' plan sections are owed here: `Closing` for a build half's (461 T44, T75).
        section: Section,
    },
}

/// The rows of the push's table (`cohort`'s `push::CHECKS`) the first pass cannot ask before its gate: the green-gate stamp, which
/// the gate itself writes (and the landing's second pass reads, `long_runs`).
pub(super) const AFTER_GATE: [&str; 2] = ["gate-stamp selftest", "gate-stamp"];
/// ...and the row it asks in its own form, naming the tasks it lands as the push will find them ticked (`--landing --tasks`).
pub(super) const OWN_FORM: [&str; 1] = ["ledger-owed"];

impl Land {
    /// `l7r-gate claims --root <root> --delta-base=<base> <args>`, in process (`ask:449-T83-scope`): the hand-in's base, else none
    /// given empty (461 T38) - this process never sees the `L7R_DELTA_BASE` the gates are handed, so the carry, the known drifts and the
    /// report read it from here, and an export of it never narrows a landing's own.
    pub(super) fn claims(&self, args: &[&str]) -> (i32, String) {
        let root = self.root.to_string_lossy().into_owned();
        let base = self.hand_in.borrow().clone().unwrap_or_default();
        let mut all = vec!["--root".to_owned(), root, format!("--delta-base={base}")];
        all.extend(args.iter().map(|a| (*a).to_owned()));
        said(self.inproc.claims(&all))
    }

    /// `l7r-gate reviews ledger-owed <args>`, in process (`ask:449-T83-scope`), run from the root as the command was.
    fn ledger(&self, args: &[&str]) -> (i32, String) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        said(self.inproc.ledger(&args, &self.root))
    }

    /// The ledger rows the push would name as owed, written and committed: the plan reviews' (385 T72) and every other pass traced to
    /// this feature - its claims round's above all (405 T39, D13). Asked in the first pass, and again after the claims wait (405 T52,
    /// D27: T49's claims round ran beside the gate, after the first pass, and its row was written by hand).
    pub(super) fn write_ledger(&self, d: &Path, tasks: &[String]) -> Result<(), String> {
        let ledger = self.root.join(l7r_shared::ledger::folder::DIR);
        let ledger = ledger.to_string_lossy();
        // its own tasks' plan reviews are this landing's to write, open as they still are before the tick; every other open task's
        // is left to that task's landing (451 T231, `reviews`' `ledger_passes/left.rs`)
        let (feature, ticks) = (name_of(d), tasks.join(" "));
        self.ledger(&[
            "--write-plan-reviews",
            "--ledger",
            &ledger,
            "--landing",
            &feature,
            "--tasks",
            &ticks,
        ]);
        let at = format!(
            "specs/{}/ (the records its checks wrote; make land)",
            name_of(d)
        );
        // ...and of the passes traced to the feature, its own tasks' and no other open task's (451 T305, `left.rs`)
        self.ledger(&[
            "--write",
            &at,
            "--ledger",
            &ledger,
            "--landing",
            &feature,
            "--tasks",
            &ticks,
        ]);
        if !self.dirty(&[l7r_shared::ledger::folder::DIR])?.is_empty() {
            // a month file the write started (484 T04) is untracked: added, so the pathspec commit takes it
            self.record_commit(&["git", "add", "--", l7r_shared::ledger::folder::DIR])?;
            self.record_commit(&[
                "git",
                "commit",
                "-q",
                "-m",
                "the review passes' ledger rows, written at landing (make land)",
                "--",
                l7r_shared::ledger::folder::DIR,
            ])?;
        }
        Ok(())
    }

    /// The ledger rows the landing still owes after its write, as the push's ledger row asks: '' where none, else the refusal naming
    /// `make ledger-owed WRITE=`. Asked in the first pass and again after the claims wait's write (451 T413). The landing owes the rows
    /// of its own tasks' passes and every pass no other landing writes; another open task's plan review is left to that task's landing
    /// (451 T147, `reviews`' `ledger_passes/left.rs`), as the push's `--refuse` leaves it once the landing's tasks are ticked.
    /// A lane batch's ask (`L7R_LANE_BATCH`, in the lane's tree) counts only its own tasks' passes and leaves the coordinating
    /// session's to the session's own push (461 T122, `left/lane.rs`); the variable reaches the ask in process.
    /// A hand-in's ask (the root the pool tree the registry holds for `tasks`) counts only those tasks' passes the same way (461 T124,
    /// `left/hand_in.rs`): no variable, the registry alone.
    pub(super) fn ledger_refusal(&self, d: &Path, tasks: &[String]) -> String {
        let ledger = self.root.join(l7r_shared::ledger::folder::DIR);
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

    /// Every carried claims finding filed as an open task of the feature and committed (405 T36, D10) - asked in the first pass and
    /// again in the claims wait, where a round beside the gate meets new carries (405 T77).
    pub(super) fn file_carries(&self, d: &Path) -> Result<(), String> {
        let name = name_of(d);
        let num = name.split('-').next().unwrap_or_default();
        let (rc, out) = self.claims(&["carry", "--feature", num]);
        if rc == 0 && out.contains("filed into") {
            self.say(&format!("land: {}", strip(&out)));
            // ...into the claims feature when this delta holds no engine code (the GM, 2026-10-26; `claims_carry.target`)
            let rel = FILED_INTO
                .captures(&out)
                .ok()
                .flatten()
                .map_or_else(|| rel_of(&self.root, d), |m| format!("specs/{}", &m[1]));
            self.run(
                &[
                    "git",
                    "add",
                    "--",
                    &format!("{rel}/tasks.md"),
                    &format!("{rel}/claims-carried.jsonl"),
                ],
                &[],
            )?;
            let message = format!(
                "{name}: claims findings outside the change filed as a task (make land, 405 T36)"
            );
            self.record_commit(&["git", "commit", "-q", "-m", &message])?;
        }
        Ok(())
    }

    /// Every known drift the claims gate would refuse unrecorded, recorded for the GM in its task's feature and committed (feature 430
    /// T06, D6): the claims gate admits a known drift once `make claims-known` has recorded it, and the landing runs it.
    pub(super) fn file_known(&self) -> Result<(), String> {
        let (rc, out) = self.claims(&["known"]);
        // ...not its "no known drift is unrecorded"
        if rc == 0 && out.contains("claims-known: recorded") {
            self.say(&format!("land: {}", strip(&out)));
            let mut cmd: Vec<String> = vec!["git".into(), "add".into(), "--".into()];
            cmd.extend(self.each_spec("gm-review.jsonl"));
            cmd.extend(self.each_spec("tasks.md"));
            let cmd: Vec<&str> = cmd.iter().map(String::as_str).collect();
            self.run(&cmd, &[])?;
            self.record_commit(&[
                "git",
                "commit",
                "-q",
                "-m",
                "known drifts recorded for the GM's review (make land, feature 430 T06)",
            ])?;
        }
        Ok(())
    }

    /// `sorted((root / "specs").glob("*/<file>"))`, relative to the root.
    pub(super) fn each_spec(&self, file: &str) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(self.root.join("specs"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path().join(file))
            .filter(|p| p.exists())
            .map(|p| rel_of(&self.root, &p))
            .collect();
        out.sort();
        out
    }

    /// A stale entry of the coverage-exempt record (feature 448 D4), asked in seconds here rather than at the gate's floor.
    fn stale_exempt_refusal(&self) -> Result<String, String> {
        let gate = self.gate();
        let out = self
            .command(&[&gate, "coverage-exempt", "stale"])
            .stdin(std::process::Stdio::inherit())
            .output()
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

    /// Pass 1: every refusal the landing would meet that costs seconds to ask, all of them - but the claims gate's, which goes to
    /// `deferred` when given (405 T50, D23: the claims round runs beside the gate, and the landing waits for it before the push).
    /// In its hand-in mode ([`Pass::HandIn`], 461 T06) it asks what the builder can answer and not what is the lane's (D4).
    pub(super) fn cheap_refusals(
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

    /// THE FIRST PASS OF A BATCH'S FIX-UP (461 T155; FR-002: every hand-in asks the first pass before it commits), over the fix-up's
    /// own delta - the tree against `base`, the batch as carried: THE DELTA-WIDE PART ONLY, the history, the stale coverage-exempt
    /// entry, the four gates and the push's table, each told the base as a hand-in's is. No task's rows, ledger rows or hold: a
    /// fix-up ticks nothing and writes no plan section, its tasks are the BATCH's - in a batch of several features `<feature>:<task>`
    /// tokens no one spec directory holds - and their rows were asked at each one's own hand-in and are asked again by the batch's
    /// landing. No record is written on the way (the ledger, the make-targets page, the claims' carries): they are the batch's
    /// landing's. `d` is the filing feature's directory, which the push's table is told as a hand-in's is.
    pub(super) fn fixup_refusals(&self, d: &Path, base: &str) -> Result<Vec<String>, String> {
        let prior = self.hand_in.replace(Some(base.to_owned()));
        let out = self.delta_wide(d, base);
        self.hand_in.replace(prior);
        Ok(out?
            .into_iter()
            .map(|s| s.replace("run make land again", "run make builder-done again"))
            .collect())
    }

    /// [`Land::fixup_refusals`]'s asks, the hand-in base set.
    fn delta_wide(&self, d: &Path, base: &str) -> Result<Vec<String>, String> {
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
        let pushed = self.push_refusal(d, "")?;
        if !pushed.is_empty() {
            stops.push(pushed);
        }
        Ok(stops)
    }

    /// The landing's first pass over its groups (461 T101, [`super::groups`]): [`Land::cheap_refusals`]'s landing form for several
    /// features' tasks, or one's.
    pub(super) fn cheap_groups(
        &self,
        groups: &[Group],
        note: &str,
        deferred: Option<&mut Vec<String>>,
    ) -> Result<Vec<String>, String> {
        self.first_pass(groups, note, Section::Owed, deferred)
    }

    /// Once for the landing: the history, the records, the writers, the tripwire, the gates and the push's table. For each group:
    /// its tasks' rows (each task named as `T=` named it), its ledger rows and its hold.
    fn first_pass(
        &self,
        groups: &[Group],
        note: &str,
        section: Section,
        deferred: Option<&mut Vec<String>>,
    ) -> Result<Vec<String>, String> {
        let base = self.hand_in.borrow().clone();
        // A CLONE ON A HISTORY MAIN NO LONGER SHARES (the push's `refuse_unrelated_history`, 451 T413, [`super::parity`]): said alone,
        // before the pass commits anything - every other answer reads a delta that has no merge base, and the cure is a fresh worktree (476 T98)
        // (each check below timed as a hand-in's `pass:<name>` Phase line, 462 T586: [`Land::pass_step`], `phase.rs`)
        let unrelated = self.pass_step("history", || self.unrelated_history())?;
        if !unrelated.is_empty() {
            return Ok(vec![unrelated]);
        }
        // the landing tree's HEAD, read once for every task's named files (451 T294, [`super::named`])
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
        // ANOTHER WRITER'S CHANGES, NAMED (451 T242), with an open builder handoff naming the clone; asked again before the ticks -
        // but not at hand-in, where the tree is the builder's own (461 D4's right column, as the mark's hold and the tripwire below)
        if base.is_none() {
            let writer = self.writer_refusal(&super::groups::plain(groups))?;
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
        // the mark's task holds, unless each task landed is ready beside it (451 T101, `ready.rs`); at hand-in the lane's ordering -
        // each group asked and ruled by itself, the first ruled ready the one the push names (461 T101, `groups.rs`)
        let mut first: Option<usize> = None;
        for (i, g) in groups.iter().enumerate().filter(|_| base.is_none()) {
            let held = self.hold(g)?;
            if !held.is_empty() {
                stops.push(format!("held by {held}"));
            } else if first.is_none() && self.ready.borrow().contains(&g.d) {
                first = Some(i);
                self.primary.set(i);
            }
        }
        // ...and, as the push asks, every other spec directory the delta touches and the feature pointer (451 T413, `parity.rs`)
        let dirs: Vec<&Path> = groups.iter().map(|g| g.d.as_path()).collect();
        stops.extend(self.pass_step("others", || self.others_in_progress(&dirs))?);
        let primary = &groups[self.primary.get()];
        let (d, ticks) = (primary.d.as_path(), primary.tasks.join(" "));
        // A RED-GATE TRIPWIRE HOLDS THE LANDING'S GATE (feature 405 T44, D18): asked here with the others, on a landing that runs one
        if base.is_none() && !self.arbiter_ok && self.engine_delta()? {
            let (rc, out) = self.run(&[&self.gate(), "arbiter", "gate-held"], &[])?;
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
        let pushed = self.pass_step("push-checks", || self.push_refusal(d, &ticks))?;
        if !pushed.is_empty() {
            stops.push(pushed);
        }
        Ok(stops)
    }

    /// One group's tasks' rows: each task's tick refusal, its phase checklist, its open claims and the files its words name, a
    /// refusal several tasks share said once, naming them all - each as `T=` named it ([`Group::token`]). `batch` is the landing's
    /// tasks of every group, qualified (468 T167, `groups::ticked`).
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
        let text = super::tasks_read(d)?;
        // one refusal shared by several tasks (an hour's step-back) is printed once, naming them all
        let mut by_why: Vec<(String, Vec<String>)> = Vec::new();
        let mut add = |why: String, task: &str| match by_why.iter_mut().find(|(w, _)| *w == why) {
            Some((_, ts)) => ts.push(g.token(task)),
            None => by_why.push((why, vec![g.token(task)])),
        };
        // each task's tick refusal and `refusal(..., landed=False)`, in process (feature 449 T131, where this ran `tick-task.py
        // --land-check` by path): a raise there is the landing's, as the import's was; the plan section owed but at a build half's or a
        // measurement's hand-in (461 T44)
        let env = self.tick_env();
        let landing = (tasks, batch);
        for checked in
            l7r_gate_task::tick::checks_of(&self.root, d, note, landing, self.boxes, &env, section)?
        {
            if checked.box_open {
                self.box_open
                    .borrow_mut()
                    .push(super::box_key(d, &checked.task));
            }
            let task = checked.task.as_str();
            // 477 T187: no box here, but open in the lane batch's snapshot - filed after main - lands unticked; its line is the
            // snapshot's alone, so the checks below read the snapshot's tasks.md (477 T192: a `continue` here skipped them all)
            let snapped = self.snapshot_box(d, task, &checked.tick);
            let read = match &snapped {
                Some((snap, text)) => {
                    self.say(&format!("land: {}'s box is open in lane batch {}'s snapshot {}, not in this tree's {}/tasks.md (filed after main) - landed unticked: a box ticks when it reaches develop (477 T198), so its promotion's tick is owed to the session (make tick F= T= NOTE=) (477 T187)", g.token(task), self.root.var("L7R_LANE_BATCH"), super::head(snap, 10), super::rel_of(&self.root, d)));
                    self.off_tree.borrow_mut().push(super::box_key(d, task));
                    // 477 T200: `checks_of` asked it no tick refusal (its tick refused here), so it is asked of the snapshot's line
                    let mut ask = l7r_gate_task::tick::pass_ask(
                        (&self.root, d, task, note),
                        &env,
                        landing,
                        section,
                    );
                    ask.tasks_text = Some(text.clone());
                    let off = l7r_gate_task::tick::refusal::refusal(&ask, false, self.boxes)?.0;
                    if !off.is_empty() {
                        add(off, task);
                    }
                    text
                }
                None if !checked.tick.is_empty() => {
                    add(checked.tick, task);
                    continue;
                }
                None => &text,
            };
            if !checked.refusal.is_empty() {
                add(checked.refusal, task);
            }
            // each said, as T20 D2 has it - and a file its own words name that HEAD lacks, its code not carried (451 T294)
            for why in [
                self.phase_refusal(d, read, task)?,
                self.open_claims_refusal(d, read, task)?,
                super::named::refused(d, read, task, held),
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

    /// The four gates of the first pass, each refusal a stop - but the claims gate's that a round in flight may answer, which goes to
    /// `deferred` (and at hand-in, with none given, is the lane's and quiet).
    fn gate_refusals(
        &self,
        base: Option<&str>,
        ticks: &str,
        mut deferred: Option<&mut Vec<String>>,
        stops: &mut Vec<String>,
    ) -> Result<(), String> {
        for gate in GATES {
            let path = self.script(&format!("gates/{gate}"));
            let mut cmd = vec![path.as_str()];
            // the two gates that take a range read the hand-in's: the working tree against its base (461 D4)
            if let Some(base) = base.filter(|_| RANGED.contains(&gate)) {
                cmd.push(base);
            }
            // ...and every gate the base its own delta is read from: the hand-in's, else none, so an export never narrows a landing (461 T34)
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
            let said = format!("{gate}: {}", l7r_gate_cohort::push::heads(&out));
            // ...BUT A CLAIMS REFUSAL NO WAIT CAN CURE IS A STOP NOW (feature 440 T01, the GM 2026-10-27): an owed claim with no check
            // in flight, or an introduced finding, cannot be answered while the gate runs - feature 438's landing ran its whole gate
            // (about 19 min) and then refused on a claim never dispatched
            // ...and at hand-in only an owed claim with a round in flight is the lane's to wait on (D4): said to `deferred` if given,
            // else quiet; any other claims refusal is the builder's
            let (to_defer, why) =
                if gate == "claims-gate.sh" && (deferred.is_some() || base.is_some()) {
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

    /// THE PUSH'S OWN TABLE, ASKED BEFORE THE GATE (451 T307 part 2). WHY: the push ran `l7r-gate push-checks` after the landing's
    /// gate, and the first pass asked two of its 26 rows (the ledger's and the make-targets page's), so a file past the line bar, a
    /// research pointer, a spec-lint finding or an unresolved conflict was a refusal met after a whole gate run. One call of the same
    /// table, every refusing row said (`--every`), so a row added to the push is asked here by construction; skipped are the rows
    /// that cannot precede the gate ([`AFTER_GATE`]), the row asked above in the landing's form ([`OWN_FORM`]) and, as the push
    /// skips it, the closing row under a `CLOSE_OK` that states a reason. Run with what the push is told: the tasks and the feature.
    fn push_refusal(&self, d: &Path, ticks: &str) -> Result<String, String> {
        let (gate, root) = (self.gate(), self.root.to_string_lossy().into_owned());
        let mut cmd = vec![gate.as_str(), "push-checks", root.as_str(), "--every"];
        for row in AFTER_GATE.iter().chain(&OWN_FORM) {
            cmd.extend(["--skip", row]);
        }
        if l7r_shared::escape::enough(strip(&self.root.var("CLOSE_OK"))) {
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
        Ok(format!("push-checks: {}", every_row_said(&out)))
    }

    /// The records the first pass writes and commits for itself: the ledger, the make-targets page, the claims' moved rows, the
    /// carries and the known drifts.
    fn records_on_the_way(&self, groups: &[Group]) -> Result<(), String> {
        for g in groups {
            self.write_ledger(&g.d, &g.tasks)?;
        }
        // ...and the make-targets page, regenerated where the Makefile moved (feature 405 T46, D19): the push's `make-docs` check
        // refused T43's landing after its hooks-test, for a page `make docs` writes in a second
        // asked in process (feature 449 T135, where it ran `scripts/make-docs.py`): a failed write is passed over as the command's
        // exit was, and the commit below then finds nothing to take
        if l7r_gate_cohort::make_docs::check(&self.root).code != 0 {
            let _ = l7r_gate_cohort::make_docs::write(&self.root);
            self.record_commit(&[
                "git",
                "commit",
                "-q",
                "-m",
                "docs/generated/make-targets.html regenerated at landing (make land, 405 T46)",
                "--",
                "docs/generated/make-targets.html",
            ])?;
        }
        // ...and each ident's refs.json the batch moved, regenerated and committed so main's copy is current (483 T32): at landing
        // alone, as `record_commit` commits - at hand-in each branch's own regeneration met the others' at the take (483 T09)
        if self.hand_in.borrow().is_none() {
            super::process_refs::refreshed(&self.root, "origin/main", "at landing (make land)")?;
        }
        // A MOVED UNIT KEEPS ITS CLAIMS' ROWS (405 T58): a file split into a package at the 1,000-line bar re-keys them, owing nothing;
        // and a PORTED one (feature 449 T166, Q10): the rows carried onto the port the map names, the deferred list re-keyed with them
        self.claims(&["rekey"]);
        // both files asked of one `git status`, each moved where a line names it, as its own status would have listed it (feature 449
        // T167: a git process fewer a landing)
        let paths = [
            "docs/generated/claims-index.json",
            "docs/settings/claims-deferred.json",
        ];
        // unstripped, so each line keeps its two status columns
        let status = self
            .run(
                &["git", "status", "--porcelain", "--", paths[0], paths[1]],
                &[],
            )?
            .1;
        let moved: Vec<&str> = paths
            .into_iter()
            .filter(|path| {
                status.lines().any(|line| {
                    line.get(3..)
                        .is_some_and(|named| named.split(" -> ").any(|p| p == *path))
                })
            })
            .collect();
        if !moved.is_empty() {
            let mut cmd = vec![
                "git",
                "commit",
                "-q",
                "-m",
                "claim rows carried to the files their units moved to, or to their ports (make land, 405 T58, 449 T166)",
                "--",
            ];
            cmd.extend(moved);
            self.record_commit(&cmd)?;
        }
        // A FINDING OUTSIDE THE CHANGE IS FILED, NOT REFUSED (feature 405 T36, D10): the carry files every carried claims finding as an
        // open task of this feature - what `make claims-carry` does by hand - and the box lands with the work
        for g in groups {
            self.file_carries(&g.d)?;
        }
        self.file_known()
    }

    /// A feature-444 phase task (`phase: <stage>` in its lines) lands only with its checklist, `phases/<stage>.md`, holding every box
    /// of the template, each ticked (feature 443 FR-010, plan D12); '' when it may land, else the file and the first box short.
    fn phase_refusal(&self, d: &Path, text: &str, task: &str) -> Result<String, String> {
        let Some(stage) = phase_of(d, text, task) else {
            return Ok(String::new());
        };
        let rel = format!("{}/phases/{stage}.md", rel_of(&self.root, d));
        let template = py_read(&self.root.join(PHASE_TEMPLATE))?;
        let boxes = boxes_in(&template);
        if !self.root.join(&rel).is_file() {
            return Ok(format!("phase {stage}: no checklist at {rel} - copy {PHASE_TEMPLATE} there and tick each box with its evidence"));
        }
        let have = boxes_in(&py_read(&self.root.join(&rel))?);
        for (_, b) in &boxes {
            // `dict((b, t) for t, b in ...)`: the last of a box's lines decides
            match have.iter().rev().find(|(_, hb)| hb == b) {
                None => return Ok(format!("phase {stage}: {rel} lacks the box `{b}` - every one of the template's eight boxes is owed")),
                Some((t, _)) if t == " " => return Ok(format!("phase {stage}: {rel} has `{b}` unticked - each box is ticked, with its evidence, before the phase lands")),
                Some(_) => {}
            }
        }
        Ok(String::new())
    }

    /// A RUST STAGE LANDS WITH NO OPEN CLAIM (feature 444 FR-021, amendment 6, the GM 2026-10-31: "every Rust stage end its initial
    /// implementation with zero open claims"): a phase task's landing is refused while `make claims-report` lists an open finding in the
    /// stage's own code - its Rust the delta changes, a Python unit the delta adds or changes, a Python unit its seam reads at run time
    /// (`claims_scope`, FR-021 as amended 2026-11-01). '' otherwise. (`land.py`'s `file_left` branch, which filed the other findings to
    /// the open-claims feature, had no caller that set it, so it is not ported.)
    fn open_claims_refusal(&self, d: &Path, text: &str, task: &str) -> Result<String, String> {
        if phase_of(d, text, task).is_none() {
            return Ok(String::new());
        }
        let changed: Vec<String> = self
            .delta_names()?
            .into_iter()
            .filter(|n| n.starts_with("rust/") || n.starts_with("l7r/"))
            .collect();
        if changed.is_empty() {
            return Ok(String::new());
        }
        // no seam: it was the `l7r/**/*.py` files defining `stage_<phase>`, and feature 449 T247 found none left (T158 deleted the
        // engine's Python), so its walk was deleted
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

/// What `push-checks --every` said, as the first pass shows it: EVERY refusing row's `sync-with-main:` line whole (451 T307 part 2: one
/// tail of the whole output, as a gate's refusal was shown until 468 T08, cut the earliest rows' lines where several refused - the very list `--every`
/// exists to give), each carrying that row's own first and summary lines (`cohort/src/push.rs`, `own_lines`; 464 T152, 462 T631). The
/// rows' output before them is said only where no row line came - the command itself failed - by its heads (`push::heads`, 468 T08). WHY (462
/// T631): that tail was of every row's output together, the passing rows' too, so it began mid-line (lane-63's " that measured it, ...",
/// spec-lint's finding with its path cut away) and repeated what the row lines now carry whole.
fn every_row_said(out: &str) -> String {
    let (rows, rest): (Vec<&str>, Vec<&str>) = splitlines(out)
        .into_iter()
        .partition(|l| l.starts_with("sync-with-main: "));
    if rows.is_empty() {
        return l7r_gate_cohort::push::heads(&rest.join("\n"));
    }
    rows.into_iter().map(strip).collect::<Vec<_>>().join(" | ")
}

/// The stage a feature-444 phase task names (`phase: <stage>` in its lines), or None.
fn phase_of(d: &Path, text: &str, task: &str) -> Option<String> {
    if !name_of(d).starts_with("444-") {
        return None;
    }
    let block = task_block(text, task);
    PHASE
        .captures(&block)
        .ok()
        .flatten()
        .map(|m| m[1].to_owned())
}

/// The lines of `task` in a tasks.md: its box line and what follows it, up to the next task's box.
fn task_block(text: &str, task: &str) -> String {
    let pattern = format!(
        r"(?ms)^- \[[ xX]\] {}\b.*?(?=^- \[|\z)",
        fancy_regex::escape(task)
    );
    l7r_shared::regex::build(&pattern)
        .ok()
        .and_then(|r| r.find(text).ok().flatten())
        .map_or_else(String::new, |m| m.as_str().to_owned())
}

/// `_BOX.findall`: (tick, box) of every box line.
fn boxes_in(text: &str) -> Vec<(String, String)> {
    BOX.captures_iter(text)
        .map_while(Result::ok)
        .map(|m| (m[1].to_owned(), m[2].to_owned()))
        .collect()
}

#[cfg(test)]
mod tests;
