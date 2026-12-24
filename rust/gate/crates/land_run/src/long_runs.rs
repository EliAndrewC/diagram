// Pass 2: the long runs, each only where its record does not cover this content.

use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::LazyLock;
use std::time::SystemTime;

use fancy_regex::Regex;
use l7r_base::py_text::strip;
use l7r_records::features::splitlines;

use super::{stop, Land};

// The gate the green-gate stamp names for each stale area: "(make done again)", "(make hooks-test again)", "(make page-check again)".
static NAMED_GATE: LazyLock<Regex> = LazyLock::new(|| re(r"\(make ([\w-]+) again\)"));
// The paths that decide how a landing and its gate run. `make done` reuses its last result when only scripts/, tests/ or the
// Makefile changed, so on a delta that touches one of these paths while its green-gate stamp still passes, `make done` would run
// nothing. Such a landing runs the guard suites instead ([`Land::machinery_tests`]).
static GATE_MACHINERY: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(rust/gate/crates/land(_[a-z_]+)?/.*|scripts/gates/.*|Makefile)$"));

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The delta's paths that decide how a landing and its gate run.
fn gate_machinery(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|n| GATE_MACHINERY.is_match(n).unwrap_or(false))
        .cloned()
        .collect()
}

impl Land {
    // PROCESS: PUSH_NEEDS_GREEN_GATE.landing_runs_named
    // Pass 2's runs, each only where its record does not cover this content; 0 when the push may go. The green-gate stamp names
    // the gate each stale area owes (make done, make hooks-test, make page-check), and each named one runs: a delta can owe `make
    // hooks-test` or `make page-check` alone, with no whole gate.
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
            self.file_regenerated("cohort")?;
        }
        let why = self.budget_run()?;
        if !why.is_empty() {
            self.warn(&why);
            return Ok(1);
        }
        Ok(0)
    }

    // Each gate the stamp names, the landing cohort beside `make done` where it is owed; 1 when one is red. What they regenerated
    // under `pool/` is filed onto `staging` after (`pool_filed.rs`).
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
        // The cohort runs beside the gate because they share no work. None is owed while the port switch stands at rust-only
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
        // the cohort's phase line, whether it was waited on or stopped: from its start beside the gate to its end
        if let Some(code) = stop_cohort(cohort.as_mut().map(|(c, _)| c)) {
            self.phase_line("cohort", began, code);
        }
        if ran? != 0 {
            return Ok(1);
        }
        // the gate's and the cohort's run records are written to the run records' store, outside the tree: nothing of them to
        // commit
        self.file_regenerated("gate")?;
        Ok(0)
    }

    // The named gates in turn, then the cohort beside them waited on; 1 at the first red one.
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

    // `make <target>` in its own process group, held so that a stopped landing stops it ([`stop`]): its exit code. No recipe reads the
    // `NO_CUTOFF=1` it is given.
    fn run_gate(&self, target: &str) -> Result<i32, String> {
        // the landing the gate runs for: a second red names it, so the ruling on it is filed in this feature and its fix is owed
        // by these tasks, not by whichever feature the clone's `.tooling/feature.json` names (`tree`'s `state::GATE_FEATURE` and
        // `GATE_TASKS`)
        let mut cmd = self.command(&[&self.make, "--no-print-directory", target, "NO_CUTOFF=1"]);
        cmd.env("L7R_GATE_FEATURE", self.landing_feature.borrow().as_str())
            .env("L7R_GATE_TASKS", self.landing_tasks.borrow().join(" "))
            // `make static` lints only the crates whose own files changed since main. Linting a crate also lints the workspace
            // crates it builds on, so one error in a changed crate would be reported again by every crate that depends on it. The
            // cost: a lint that a dependency's change raises in a dependent's unchanged code goes unlinted here
            .env("LINT_OWN", super::branches::MAIN)
            .process_group(0);
        if let Some(given) = l7r_base::spawn::answered(&cmd, "") {
            return Ok(super::code_of(given.status));
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| super::spawn_error(&self.make, &e))?;
        stop::hold(child.id());
        let status = child.wait();
        stop::release(child.id());
        Ok(super::code_of(status.map_err(super::io)?))
    }

    // `make cohort-landing` in its own process group, beside the gate, its output to a log under the git dir. Nothing reads the
    // `L7R_REF_NO_CLASS` it is given.
    fn start_cohort(&self) -> Result<(Child, PathBuf), String> {
        let (jobs, avail) = self.cohort_jobs()?;
        let log = self.git_dir()?.join("land-cohort.log");
        self.say(&format!("land: make cohort-landing JOBS={jobs} beside the gate ({avail} MB free to the container; its log {})", log.display()));
        let sink = std::fs::File::create(&log).map_err(super::io)?;
        let err = sink.try_clone().map_err(super::io)?;
        let jobs = format!("JOBS={jobs}");
        // the process's environment, then what the landing exported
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

    // PROCESS: PUSH_NEEDS_GREEN_GATE.hooks_test_skipped
    // A gate-machinery delta whose stamp passes ([`GATE_MACHINERY`]): `make hooks-test` where the hooks stamp is stale; why
    // nothing lands, or ''.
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

    // The work-budget review the push will run, asked here first: on an engine delta the push's `make work-budget-review` holds
    // every accepted stage to its figure, so a landing over one stops here rather than at the push. The review does its own
    // counting, so there is no missing run to make here: a refusal is a stage over its figure, which only the GM's words raise.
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
            // a review skipped while the map work is off is said, with the switch it names
            if out.contains("map-work off:") {
                self.say(strip(&out));
            }
            return Ok(String::new());
        }
        Ok(format!(
            "land: the work-budget review refuses this engine - nothing landed:\n{}",
            strip(&out)
        ))
    }
}

// The cohort's whole process group ended - a red gate voids what it would record, and no exit leaves it running; its exit code (a
// stopped one's minus the signal), None where none ran.
fn stop_cohort(cohort: Option<&mut Child>) -> Option<i32> {
    let child = cohort?;
    let running = matches!(child.try_wait(), Ok(None));
    if running {
        stop::kill_group(child.id());
    }
    // a child already waited on answers its status again
    let status = child.wait();
    // a member the first TERM missed is ended once its leader is gone: dash blocks every signal across its fork, so a TERM that
    // lands there reaches the shell alone and the forked child runs on in the group. Sent only where the first was, since the pid
    // of a cohort that ended of itself is free for another process
    if running {
        end_group(child.id(), GROUP_TRIES);
    }
    stop::release(child.id());
    Some(status.map_or(1, super::code_of))
}

// How many times [`end_group`] sends TERM to a group with a member left, [`GROUP_PAUSE`] apart, before it sends KILL
// (`docs/process/audits/cohort-group-term-tries.md`).
// PROCESS: GUESS
pub(super) const GROUP_TRIES: u32 = 100;
// The pause between [`end_group`]'s TERMs (a knob, the same audit entry).
// PROCESS: GUESS
const GROUP_PAUSE: std::time::Duration = std::time::Duration::from_millis(10);

// The cohort's group, its leader waited on, sent TERM until no member is left, then KILL. One TERM is not enough: it can land on
// a member still between its fork and its exec, which holds the shell's TRAP as its handler and swallows it. A member that is
// gone, or a zombie its reaper has taken, ends the loop at the first send that finds no process; one that ignores TERM is sent
// KILL after `tries` pauses ([`GROUP_TRIES`]: 1 s). A stopped landing's held groups are ended so too (`stop.rs`'s `stop_groups`).
pub(super) fn end_group(pgid: u32, tries: u32) {
    for _ in 0..tries {
        if !stop::kill_group(pgid) {
            return;
        }
        std::thread::sleep(GROUP_PAUSE);
    }
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(pgid),
        l7r_base::signal::SIGKILL,
    );
}

#[cfg(test)]
pub mod tests;
