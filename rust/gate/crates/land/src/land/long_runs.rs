//! Pass 2: the long runs, each only where its record does not cover this content (`land.py`'s `long_runs` and what it calls). The
//! changed modules' coverage check that once ran beside the gate is gone since the Python tests were deleted (feature 449 FR-001b:
//! `land.py`'s `start_cover` answered None and nothing else reached its branches), so its paths are not ported.

use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::LazyLock;
use std::time::SystemTime;

use fancy_regex::Regex;
use l7r_shared::py_text::strip;
use l7r_shared::speckit::splitlines;

use super::{stop, Land};

/// The gate the green-gate stamp names for each stale area: "(make done again)", "(make hooks-test again)", "(make page-check again)".
static NAMED_GATE: LazyLock<Regex> = LazyLock::new(|| re(r"\(make ([\w-]+) again\)"));
/// The paths that decide how a landing and its gate run (the round arbiter's `tooling_fix` on red-gate@2026-10-24T19:17:09Z, feature 415:
/// T03 put `cover_changed.py` beside the gate on the direct route, untested beside a real gate, and two red gates followed). A delta
/// touching one whose green-gate stamp still passes runs the TOOLING TESTS, not `make done` (the round arbiter's process-fault on
/// ask:430-machinery-gate, 2026-10-26): the done recipe's reuse branch ignores scripts/, tests/ and the Makefile by the GM's 2026-08-25
/// rule ("I thought we were omitting make done results for changes to the hooks or scripts or makefile changes"), so the `make done`
/// this used to add always short-circuited. `land.py`'s list, with the landing's own code at its new home: the commit deleting
/// `scripts/land.py` put it in `rust/gate/crates/land/`, which a delta changes as it changed the Python (feature 449 T121); the
/// suite's conftest and scope helper left the list with pytest (T213).
static GATE_MACHINERY: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(rust/gate/crates/land/.*|scripts/gates/.*|Makefile)$"));

fn re(pattern: &str) -> Regex {
    l7r_shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

/// The delta's paths that decide how a landing and its gate run.
fn gate_machinery(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|n| GATE_MACHINERY.is_match(n).unwrap_or(false))
        .cloned()
        .collect()
}

impl Land {
    /// Pass 2's runs, each only where its record does not cover this content; 0 when the push may go. The green-gate stamp names the
    /// gate each stale area owes (make done, make hooks-test, make page-check) and each named one runs - T30-T35's own landing owed
    /// hooks-test alone, which a `make done` would not have stamped.
    pub(super) fn long_runs(&self) -> Result<i32, String> {
        let gate = self.gate();
        let stamp = [gate.as_str(), "stamp", "--check", "origin/main"];
        let (rc, out) = self.run(&stamp, &[])?;
        let names = self.delta_names()?;
        let machinery = gate_machinery(&names);
        if !machinery.is_empty() && rc == 0 {
            let why = self.machinery_tests(&machinery)?;
            if !why.is_empty() {
                self.warn(&why);
                return Ok(1);
            }
        }
        if rc != 0 && self.named_gates(&out)? != 0 {
            return Ok(1);
        }
        if rc != 0 {
            let (rc, out) = self.run(&stamp, &[])?;
            if rc != 0 {
                self.warn(&format!("land: the gates it named are green, but the green-gate stamp still refuses - nothing landed:\n{out}"));
                return Ok(1);
            }
        }
        if self.engine_delta()?
            && self.port()? != "rust-only"
            && self.run(&[&gate, "cohort", "check"], &[])?.0 != 0
        {
            self.say("land: no landing cohort on this engine - make cohort-landing");
            if self.phase("cohort", || self.make("cohort-landing"))? != 0 {
                self.warn("land: the landing cohort refused - nothing landed (above)");
                return Ok(1);
            }
            self.commit_regenerated("cohort")?;
        }
        let why = self.budget_run()?;
        if !why.is_empty() {
            self.warn(&why);
            return Ok(1);
        }
        Ok(0)
    }

    /// Each gate the stamp names, the landing cohort beside `make done` where it is owed; 1 when one is red. What they regenerated and
    /// recorded is committed after.
    fn named_gates(&self, stamp_said: &str) -> Result<i32, String> {
        let mut targets: Vec<String> = Vec::new();
        for m in NAMED_GATE.captures_iter(stamp_said).map_while(Result::ok) {
            if !targets.iter().any(|t| t == &m[1]) {
                targets.push(m[1].to_owned());
            }
        }
        if targets.is_empty() {
            targets.push("done".to_owned());
        }
        // THE COHORT BESIDE THE GATE (405 T48, D21): they share no work - the gate rolls the five pool maps, the cohort its seeds and rows
        // - and T19's landing spent 4.4 of its 7 minutes on the cohort after a green gate; none while the port switch stands at rust-only
        // (feature 444 FR-023): no landing waits on the Python stages' rolls
        let mut cohort = None;
        let mut began = SystemTime::now();
        if targets.iter().any(|t| t == "done")
            && self.engine_delta()?
            && self.port()? != "rust-only"
            && self.run(&[&self.gate(), "cohort", "check"], &[])?.0 != 0
        {
            began = SystemTime::now();
            cohort = Some(self.start_cohort()?);
        }
        let ran = self.gates_and_cohort(&targets, &mut cohort);
        // the cohort's line, waited on or stopped (feature 451 T06): from its start beside the gate to its end
        if let Some(code) = stop_cohort(cohort.as_mut().map(|(c, _)| c)) {
            self.phase_line("cohort", began, code);
        }
        if ran? != 0 {
            return Ok(1);
        }
        // the gate's and the cohort's run records are written to the run records' store, outside the tree: nothing to commit
        // (462 T595)
        self.commit_regenerated("gate")?;
        Ok(0)
    }

    /// The named gates in turn, then the cohort beside them waited on; 1 at the first red one.
    fn gates_and_cohort(
        &self,
        targets: &[String],
        cohort: &mut Option<(Child, PathBuf)>,
    ) -> Result<i32, String> {
        for target in targets {
            self.say(&format!(
                "land: the green-gate stamp does not cover this content - make {target}"
            ));
            if self.run_gate(target)? != 0 {
                self.warn(&format!(
                    "land: make {target} is red - nothing landed; fix it and run make land again"
                ));
                return Ok(1);
            }
        }
        if let Some((child, log)) = cohort.as_mut() {
            self.say("land: the gate is green - waiting for the landing cohort beside it");
            let status = child.wait().map_err(super::io)?;
            let text =
                String::from_utf8_lossy(&std::fs::read(&*log).unwrap_or_default()).into_owned();
            let shown: Vec<&str> = splitlines(&text)
                .into_iter()
                .filter(|l| {
                    l.contains("passed the whole gate")
                        || l.contains("fresh block")
                        || l.to_uppercase().contains("REGRESS")
                })
                .collect();
            self.say(&shown.join("\n"));
            if !status.success() {
                self.warn(&format!(
                    "land: the landing cohort refused - nothing landed ({})",
                    log.display()
                ));
                return Ok(1);
            }
        }
        Ok(0)
    }

    /// `make <target>` in its own process group, held so a stopped landing stops it ([`stop`]): its exit code. With no `FULL_FRACTION`
    /// cutoff: a landing runs what its change reaches, however much (feature 415 T05, D8) - a make variable the test recipe hands to the
    /// planner's call alone, never an environment the gate's tests inherit (the round arbiter on red-gate@2026-10-24T19:05: an exported
    /// `INCR_NO_CUTOFF` reached three planner tests and turned them red).
    fn run_gate(&self, target: &str) -> Result<i32, String> {
        // THE LANDING THE GATE RUNS FOR (461 T84): a second red names it, so its ruling is filed in this feature and its part B owed
        // by these tasks - `tree`'s `state::GATE_FEATURE` and `GATE_TASKS`, named here in its words (red-gate@2026-11-28T03:47:58Z,
        // 461's landing, was filed under the clone's `.specify/feature.json`, 462)
        let mut child = self
            .command(&[&self.make, "--no-print-directory", target, "NO_CUTOFF=1"])
            .env("L7R_GATE_FEATURE", self.landing_feature.borrow().as_str())
            .env("L7R_GATE_TASKS", self.landing_tasks.borrow().join(" "))
            // THE LANDING TIER LINTS ITS OWN CRATES (462 T609, the knob of 462 T581): `make static`'s `LINT_OWN`, read by make from
            // the environment so the gate's command line stands, lints only the crates whose own files changed since main. WHY: each
            // red landing lint of 2026-11-29 (lane-11, -12, -13, -26: 4 runs, 24 red crate lines) had its error in a changed crate, the
            // dependents' reds repeating it (clippy -p lints the workspace members a crate builds on), so the changed crate's own lint
            // catches it once; what it costs: a lint a dependency's change raises in a dependent's unchanged code goes unlinted here
            .env("LINT_OWN", super::branches::MAIN)
            .process_group(0)
            .spawn()
            .map_err(|e| super::spawn_error(&self.make, &e))?;
        stop::hold(child.id());
        let status = child.wait();
        stop::release(child.id());
        Ok(super::code_of(status.map_err(super::io)?))
    }

    /// `make cohort-landing` in its own process group, beside the gate (405 T48, D21): its rolls are no gate's, its reference check leaves the gate's `roll-cache-class` alone, its output to a log under the git dir.
    fn start_cohort(&self) -> Result<(Child, PathBuf), String> {
        let (jobs, avail) = self.cohort_jobs()?;
        let log = self.git_dir()?.join("land-cohort.log");
        self.say(&format!("land: make cohort-landing JOBS={jobs} beside the gate ({avail} MB free to the container; its log {})", log.display()));
        let sink = std::fs::File::create(&log).map_err(super::io)?;
        let err = sink.try_clone().map_err(super::io)?;
        let jobs = format!("JOBS={jobs}");
        // the process's environment, then what the landing exported (the roll census's variables it once dropped went with
        // `_census.py`, their one reader, feature 449 T222)
        let mut cmd = Command::new(&self.make);
        cmd.args(["--no-print-directory", "cohort-landing", &jobs])
            .current_dir(&self.root)
            .envs(self.exported.borrow().iter().cloned());
        let child = cmd
            .env("L7R_REF_NO_CLASS", "1")
            .stdout(sink)
            .stderr(err)
            .process_group(0)
            .spawn()
            .map_err(|e| super::spawn_error(&self.make, &e))?;
        stop::hold(child.id());
        Ok((child, log))
    }

    /// A gate-machinery delta whose stamp passes: `make hooks-test` where the hooks stamp is stale; why nothing lands, or ''.
    fn machinery_tests(&self, machinery: &[String]) -> Result<String, String> {
        let first: Vec<&str> = machinery.iter().take(3).map(String::as_str).collect();
        self.say(&format!("land: the delta changes how a landing or its gate runs ({}) - the gate's reuse stands (the GM's 2026-08-25 rule: scripts/ and the Makefile owe no make done), so the guard suites run instead (ask:430-machinery-gate)", first.join(", ")));
        if self
            .run(&[&self.gate(), "stamp", "--fresh", "hooks"], &[])?
            .0
            != 0
            && self.loud(&[&self.make, "--no-print-directory", "hooks-test"], &[])? != 0
        {
            return Ok(
                "land: make hooks-test is red - nothing landed; fix it and run make land again"
                    .to_owned(),
            );
        }
        Ok(String::new())
    }

    /// What a gate run regenerated under `pool/` (T12: Kuwabata's manifest), committed so the push carries it.
    fn commit_regenerated(&self, why: &str) -> Result<(), String> {
        if !self.dirty(&["pool/"])?.is_empty() {
            self.run(&["git", "add", "--", "pool/"], &[])?;
            let message = format!("regenerated by the landing's {why} (make land)");
            self.run(&["git", "commit", "-q", "-m", &message], &[])?;
        }
        Ok(())
    }

    /// THE WORK-BUDGET REVIEW THE PUSH WILL RUN, ASKED HERE FIRST (feature 444 T20, D1): on an engine delta the push's `make
    /// work-budget-review` holds every accepted stage to its figure, so a landing over one stops here rather than at the push. The
    /// review counts for itself, kept by what each count reads (feature 449 T224), so there is no missing run to make: where
    /// T20 ran `make work-budget` and committed it, a refusal now is a stage over its figure, which only the GM's words raise.
    fn budget_run(&self) -> Result<String, String> {
        if !self.engine_delta()? {
            return Ok(String::new());
        }
        let (rc, out) = self.run(
            &[
                &self.make,
                "--no-print-directory",
                "work-budget-review",
                "ROUTE=GATED",
            ],
            &[],
        )?;
        if rc == 0 {
            return Ok(String::new());
        }
        Ok(format!(
            "land: the work-budget review refuses this engine - nothing landed:\n{}",
            strip(&out)
        ))
    }
}

/// The cohort's whole process group ended - a red gate voids what it would record, and no exit leaves it running; its exit code (a
/// stopped one's minus the signal), None where none ran.
fn stop_cohort(cohort: Option<&mut Child>) -> Option<i32> {
    let child = cohort?;
    let running = matches!(child.try_wait(), Ok(None));
    if running {
        stop::kill_group(child.id());
    }
    // a child already waited on answers its status again
    let status = child.wait();
    // a member the first TERM missed, ended once its leader is gone (477 T239): dash blocks every signal across its fork, so a TERM
    // landing there is pending on the shell alone and the forked child runs on in the group (check-2037's `sleep 20`, 1 in
    // 120,000 group TERMs measured); sent only where the first was, so a cohort that ended of itself, its pid free, is sent nothing
    if running {
        end_group(child.id());
    }
    stop::release(child.id());
    Some(status.map_or(1, super::code_of))
}

/// How many times [`end_group`] sends TERM to a group with a member left, [`GROUP_PAUSE`] apart, before it sends KILL
/// (`docs/process/audits/cohort-group-term-tries.md`).
/// PROCESS: GUESS
const GROUP_TRIES: u32 = 100;
/// The pause between [`end_group`]'s TERMs (a GUESS knob, the same entry).
/// PROCESS: GUESS
const GROUP_PAUSE: std::time::Duration = std::time::Duration::from_millis(10);

/// The cohort's group, its leader waited on, sent TERM until no member is left, then KILL (477 T241, repair r413): one TERM after
/// the wait could land on a member still between its fork and its exec, the shell's TRAP still its handler, and be swallowed as
/// the first was (check-2048: 45 of 400 runs of the test under a loaded machine left the member running). A member that is
/// gone, or a zombie its reaper has taken, ends the loop at its first ESRCH; one that ignores TERM is sent KILL after
/// [`GROUP_TRIES`] pauses (1 s). A stopped landing's held groups are ended so too (`stop.rs`'s `stop_groups`, 477 T266).
pub(super) fn end_group(pgid: u32) {
    for _ in 0..GROUP_TRIES {
        if !stop::kill_group(pgid) {
            return;
        }
        std::thread::sleep(GROUP_PAUSE);
    }
    l7r_shared::signal::send(
        l7r_shared::signal::Target::Group(pgid),
        l7r_shared::signal::SIGKILL,
    );
}

#[cfg(test)]
mod tests;
