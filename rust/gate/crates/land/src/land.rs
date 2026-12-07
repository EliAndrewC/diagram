//! `l7r-gate land <feature> "<T1 [T2 ...]>"` (`make land F=<feature> T="<T1 [T2 ...]>" NOTE="<what was verified>"`) - one command lands
//! one task or several and ticks them, of one feature or of several (`make land F="461 462" T="461:T01 462:T01"`, 461 T101, [`groups`]:
//! one gate and one push, each feature's rows, hold and ticks its own) (feature 405 T33, D5; it grew from 385 T117's `land-batch`, which `make land-batch` still names).
//! Ported from `scripts/land.py` by feature 449 T121 (`ask:449-T83-scope`, T83's fifth slice), every refusal, check and line as the Python
//! had them; `land.py` landed its own deletion, the commit that put this behind `make land`.
//!
//! WHY (the GM 2026-10-20, after 405's first claim: "It sounds like the landing being the biggest cost is something that we need to do
//! something about"). T12's fix took 5 minutes and its landing 15: six refusals met one at a time, each a session round trip, and `make
//! done` and `make cohort-landing` each started by hand only after a refusal named it - while the checks themselves take seconds
//! (`specs/405-engine-findings-from-385/landing-analysis.md`).
//!
//! First the done commits of the tasks it lands that HEAD lacks are carried ([`carry_done`], 451 T397), before the first pass. Its tree is
//! clean or refused (the first pass's uncommitted-work refusal, [`writers`]): the dirty-clone route, `land-alone.sh`, retired with 461 T30.
//! Pass 1 runs nothing long and prints EVERY refusal together ([`cheap`]): each task's tick refusals but "not landed yet", uncommitted
//! work, owed ledger rows, the claims gate, what holds the landing (with the tasks named, `L7R_LAND_TICKS`), the review gate and the plan
//! gate. Pass 2 ([`long_runs`]): `make done` when the green-gate stamp does not cover this content; `make cohort-landing` when the delta
//! carries engine code and the cohort gate would refuse - BESIDE the gate when both are owed (405 T48, D21); what those runs regenerate
//! under `pool/` is committed; then the claims gate, waited on ([`claims_wait`]) - its round runs beside the gate (405 T50); then each
//! tick, committed, and ONE `scripts/sync-with-main.sh done` with `L7R_LAND_TICKS` set carries work and ticks (405 T51). A failed landing
//! ticks nothing (a failed push reverts its ticks), and leaves no tick staged: another writer's changes in the clone are refused in the
//! first pass and again before the ticks, and a tick whose commit fails is put back ([`writers`], 451 T242).
//!
//! What the port asks in process, by the ruling: the review ledger's owed rows (`reviews ledger-owed`, T117), the holding box
//! (`speckit-todo --holding`, T118) and the claims (`claims carry|known|rekey|report`, the scope split and the claims in flight, T82),
//! each through the same function its command runs, so its reply and its usage line are the command's; and the tick, the first pass's
//! check of every task and each task's tick at the end (`l7r_gate_task::tick`, feature 449 T131, `ask:449-phase3-remainder`, where this
//! ran `scripts/tick-task.py` by path). The make-targets page's check and write are asked in process too (`l7r_gate_cohort::make_docs`, feature 449 T135). What stays a process, as `land.py` ran it: `make`, `scripts/sync-with-main.sh`, the three `*-gate.sh`, and the gate's
//! other subcommands through `l7r-gate.sh` (the stamp, `coverage-exempt stale`, `arbiter gate-held`, `cohort counter-only|port|check|
//! rust-owed`); `python3 -m ruff`, which committed the gate's own lint, left with ruff (feature 449 T158, its step deleted by T247). `codeid.py` is no longer started: the engine paths are the cohort's one copy of `codeid.ENGINE`
//! ([`l7r_gate_cohort::cohort::is_landing_engine`]).

pub mod backup;
pub mod branches;
mod carry;
mod carry_done;
mod cheap;
mod claims_wait;
pub mod closing_report;
pub mod eject_revert;
pub mod ended_fixup;
pub mod fast_track;
pub mod file_staged;
pub mod folded;
mod groups;
mod hand_in;
pub use hand_in::completed as hand_in_completed;
pub use hand_in::followed_base as hand_in_followed_base;
pub use hand_in::lane_pass as hand_in_lane_pass;
pub use hand_in::lane_started as hand_in_lane_started;
mod inproc;
mod keep;
pub mod lay;
mod long_runs;
mod memory;
mod named;
mod parity;
mod phase;
pub mod pull_archive;
mod ready;
mod route;
mod stop;
pub mod take_main;
pub mod taken_ids;
mod ticked;
mod ticks;
pub mod unfinished;
mod writers;

pub use carry::{tasks_md, tasks_union};
pub use cheap::Pass;
use groups::Group;
pub use route::{HandHold, NoHold, HAND_HOLD};

use l7r_shared::env::Rooted;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use l7r_shared::py_text::strip;

use crate::Reply;
use l7r_gate_reviews::reviews::closing::landing;

/// The variable that ends a landing after its first pass (464 T67, [`Land`]'s `first_pass_only`): the lane's gated attempt sets it.
pub const FIRST_PASS: &str = "L7R_LAND_FIRST_PASS";
/// How long the landing waits for the claims round after its gate, asking every `CLAIMS_POLL_S` (405 T50, D23).
const CLAIMS_WAIT_S: f64 = 1200.0;
const CLAIMS_POLL_S: f64 = 15.0;

/// The time and a sleep, as the claims wait reads them ([`Land`]'s `clock`).
pub(crate) trait Clock {
    fn now(&self) -> std::time::Instant;
    fn sleep(&self, d: Duration);
}

/// The real clock.
struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> std::time::Instant {
        std::time::Instant::now()
    }
    fn sleep(&self, d: Duration) {
        std::thread::sleep(d);
    }
}
/// `sync-with-main.sh done`'s exit when it PUSHED but the pull merged other sessions' edits into the files the push touched.
const MERGED: i32 = 3;
/// The name a run is recorded under in the usage log (`usage_log.exited("land", ...)` in `land.py`; feature 406), which
/// `scripts/tool-registry.json` registers.
const USAGE_LOG_TOOL: &str = "land";
const USAGE: &str =
    "usage: land.py <feature> \"<T1 [T2 ...]>\" (commas or spaces)   (make land F=405 T=T12 NOTE=\"what was verified\")";

/// One landing: the tree it lands, where its tools are, and what it has exported to the commands it runs.
pub struct Land {
    /// The repository root, and the environment its guard reads see (feature 451 T38: a test's own, never a session's exports).
    root: Rooted,
    /// The gate tree's `scripts/` (`L7R_GATE_TREE`, which `l7r-gate.sh` sets; the root's where unset): `land.py`'s own `HERE`.
    scripts: PathBuf,
    /// `make`.
    make: String,
    /// What the landing has put in its environment since it started (`os.environ[...] = ...` in the Python), handed to every
    /// command it runs after.
    exported: RefCell<Vec<(String, String)>>,
    /// A test's capture of the two streams; `None` prints them, each line flushed as `print(..., flush=True)` did.
    said: Option<RefCell<(String, String)>>,
    /// The claims wait's bound and its poll.
    claims_wait: Duration,
    claims_poll: Duration,
    /// The claims wait's clock: the time now, and a poll's sleep. Real but in a test of the wait running out, whose clock moves only when
    /// it sleeps (feature 449 T160: its bound was a real 400 ms, which a busy host's first round outran - three of 17 runs at a load of
    /// 28-37 failed before the wait had said it was waiting).
    clock: std::rc::Rc<dyn Clock>,
    /// Where the container's memory is read (`/sys/fs/cgroup`, `~/.claude/memwatch`), and `/proc/meminfo`.
    cgroup: PathBuf,
    memwatch: PathBuf,
    meminfo: PathBuf,
    /// The processors online (`os.cpu_count()`), or `None` where they cannot be read.
    cpus: Option<i64>,
    /// `make land ... BOXES=1` (`LAND_BOXES`): the landing ticks a physical task's research boxes, as `make tick BOXES=1` does (410 T01
    /// was refused with a pointer to BOXES=1, which `make land` did not pass on).
    boxes: bool,
    /// The tasks with a research box still open, each keyed by its feature ([`box_key`]: two features of one landing may each hold a
    /// `T01`, 461 T101), as the first pass's tick check read them (`box_open`): the tick's `--boxes` choice under
    /// `BOXES=1`, `land.py`'s `_box_flag`, made here in the land (feature 449 T121, its plan review: the choice is the land's, the reading
    /// of the boxes the tick's one `boxes_refusal`, in process since T131).
    box_open: RefCell<Vec<String>>,
    /// `ARBITER_OK` set: the red-gate tripwire's hold not asked.
    arbiter_ok: bool,
    /// `L7R_LAND_FIRST_PASS` set (464 T67): the landing ends after its first pass - clean, exit 0 with nothing gated, ticked or
    /// pushed; refused, its rows as ever. WHY: the lane's snapshot batch gates a candidate whose tier review is red with `make done`
    /// alone, so the first pass's refusals (an open arbiter fix, a `Built here` host, an audit entry) were first met at the attempt
    /// after its one fix-up, spent (batch lane-24, attempts 2 and 3, 2026-11-29); the lane asks this beside that gate.
    first_pass_only: bool,
    /// What the landing asks in process ([`inproc`]).
    inproc: Box<dyn inproc::Inproc>,
    /// `origin` fetched once this landing: the delta is read up to six times a landing, each read a fetch of ~10 ms, and only the first
    /// can move it - `origin/main...HEAD` diffs from the merge base, which a later push to origin cannot move, as the clone's own commits
    /// are on no other session's branch (feature 449 T167: a clean landing's test spent a quarter of its time in five repeated fetches).
    fetched: std::cell::Cell<bool>,
    /// The make target the landing runs under, which its phase lines name (feature 451 T06, [`phase::run_target`]).
    make_target: String,
    /// The tasks being landed, which each phase line carries the first of, and the feature landed (`d`'s name), whose log every line
    /// is filed in (feature 451 T06: a task never started in the clone is still its feature's). In a landing of several features
    /// (461 T101, [`groups`]) the feature is the first group's - the filing feature, whose log the lane's attribution reads - and the
    /// tasks are its own by their plain ids, then each other group's as `T=` named them (`462:T01`).
    landing_tasks: RefCell<Vec<String>>,
    landing_feature: RefCell<String>,
    /// The push went out (exit 0, or 3 with other sessions' edits merged): the `end` line's `landed`, its code apart (feature 451 T06).
    pushed: std::cell::Cell<bool>,
    /// When the landing's arguments were read (the `end` line's `t0`), and whether its `end` is written - at the push, or at its exit.
    began: std::cell::Cell<Option<std::time::SystemTime>>,
    ended: std::cell::Cell<bool>,
    /// The spec directories of the groups the first pass ruled ready beside the mark's task (451 T101, [`ready`]; a landing of one
    /// feature has one): the push is told each.
    ready: RefCell<Vec<PathBuf>>,
    /// The group the push names (`SPECIFY_FEATURE`, `L7R_LAND_TICKS`, and by plain ids in `L7R_LAND_READY`; [`groups`]): the first
    /// one ruled ready, else the first.
    primary: std::cell::Cell<usize>,
    /// The hand-in base while the first pass runs in its hand-in mode ([`Pass::HandIn`], 461 T06): the delta is the working tree
    /// against it, and the records the pass writes are left uncommitted in the tree. `None` outside that pass.
    hand_in: RefCell<Option<String>>,
    /// The message the hand-in's commit will carry, told to the gates as `l7r_gate_core::pending_message::VAR` (461 T194: a commit
    /// `Occasion:` line in `MSG` answers the review gate before the commit exists). Empty outside a hand-in's first pass.
    pending_message: RefCell<String>,
    /// The variables no command it runs inherits ([`Land::own_tools`]); empty but there.
    unset: &'static [&'static str],
}

/// The launcher's variables that send a call to another tree's tool build, never its own (477 T85): the shared build named fresh,
/// develop's tools asked by a runner, the binary there is run stale, and none built.
pub(crate) const TOOL_PINS: [&str; 5] = [
    "L7R_GATE_FRESH",
    "L7R_GATE_PRINT_FRESH",
    "L7R_GATE_TOOLS",
    "L7R_GATE_STALE_OK",
    "L7R_GATE_NO_BUILD",
];

impl Land {
    /// The landing of `root`, its tools under `scripts`, as the process runs it.
    #[must_use]
    pub fn new(root: &Path, scripts: &Path) -> Self {
        Self::new_in(&Rooted::process(root), scripts)
    }

    /// [`Land::new`] with the root's environment carried (feature 451 T38).
    #[must_use]
    pub fn new_in(root: &Rooted, scripts: &Path) -> Self {
        Self {
            root: root.clone(),
            scripts: scripts.to_path_buf(),
            make: "make".to_owned(),
            exported: RefCell::new(Vec::new()),
            said: None,
            claims_wait: Duration::from_secs_f64(CLAIMS_WAIT_S),
            claims_poll: Duration::from_secs_f64(CLAIMS_POLL_S),
            clock: std::rc::Rc::new(RealClock),
            cgroup: PathBuf::from("/sys/fs/cgroup"),
            memwatch: PathBuf::from(root.var("HOME")).join(".claude/memwatch"),
            meminfo: PathBuf::from("/proc/meminfo"),
            cpus: memory::cpus_online(Path::new("/sys/devices/system/cpu/online")),
            boxes: set(root, "LAND_BOXES"),
            box_open: RefCell::new(Vec::new()),
            arbiter_ok: !root.var("ARBITER_OK").is_empty(),
            first_pass_only: set(root, FIRST_PASS),
            inproc: Box::new(inproc::Real),
            fetched: std::cell::Cell::new(false),
            make_target: phase::run_target(Path::new("/proc"), std::process::id()),
            landing_tasks: RefCell::new(Vec::new()),
            landing_feature: RefCell::new(String::new()),
            pushed: std::cell::Cell::new(false),
            began: std::cell::Cell::new(None),
            ended: std::cell::Cell::new(false),
            ready: RefCell::new(Vec::new()),
            primary: std::cell::Cell::new(0),
            hand_in: RefCell::new(None),
            pending_message: RefCell::new(String::new()),
            unset: &[],
        }
    }

    /// THE TREE'S OWN TOOLS (477 T85): the landing of `tree` judged by `tree`'s own `scripts/` and its own tool build, none of
    /// [`TOOL_PINS`] inherited by what it runs. A batch's fix-up's first pass runs here: the hand-in process is the coordinator's
    /// (`L7R_GATE_TREE`, its launcher's `L7R_GATE_STALE_OK`), whose push table judged the batch by checks the batch does not carry -
    /// lane-265's fix-up r324 was refused by develop's `check-measurement-doc`, 241 problems, a check ejected from that batch.
    #[must_use]
    pub fn own_tools(tree: &Path) -> Self {
        Self {
            unset: &TOOL_PINS,
            ..Self::new(tree, &tree.join("scripts"))
        }
    }

    /// A line on stdout.
    fn say(&self, line: &str) {
        if let Some(said) = &self.said {
            let _ = writeln!(said.borrow_mut().0, "{line}");
        } else {
            println!("{line}");
            let _ = std::io::stdout().flush();
        }
    }

    /// A line on stderr.
    fn warn(&self, line: &str) {
        if let Some(said) = &self.said {
            let _ = writeln!(said.borrow_mut().1, "{line}");
        } else {
            eprintln!("{line}");
        }
    }

    /// A tool of the gate tree's `scripts/`.
    fn script(&self, rel: &str) -> String {
        self.scripts.join(rel).to_string_lossy().into_owned()
    }

    /// `scripts/gates/l7r-gate.sh`.
    fn gate(&self) -> String {
        self.script("gates/l7r-gate.sh")
    }

    /// A command from the clone, with what the landing has exported.
    fn command(&self, cmd: &[&str]) -> Command {
        let mut c = Command::new(cmd[0]);
        c.args(&cmd[1..]).current_dir(&self.root);
        for k in self.unset {
            c.env_remove(k);
        }
        for (k, v) in self.exported.borrow().iter() {
            c.env(k, v);
        }
        c
    }

    /// `export K=V` for every command from here on.
    fn export(&self, key: &str, value: &str) {
        self.exported
            .borrow_mut()
            .push((key.to_owned(), value.to_owned()));
    }

    /// `run(root, cmd, env)`: a command from the clone, its exit code and its output (stdout then stderr), each decoded as text strictly,
    /// as `subprocess.run(..., text=True)` raised on bytes it could not decode.
    fn run(&self, cmd: &[&str], env: &[(&str, &str)]) -> Result<(i32, String), String> {
        let out = self
            .command(cmd)
            .envs(env.iter().copied())
            .stdin(Stdio::inherit())
            .output()
            .map_err(|e| spawn_error(cmd[0], &e))?;
        Ok((
            code_of(out.status),
            decode(&out.stdout)? + &decode(&out.stderr)?,
        ))
    }

    /// `run(root, cmd, quiet=False)` and `subprocess.run(cmd, cwd=root)`: its output passed through, its exit code.
    fn loud(&self, cmd: &[&str], env: &[(&str, &str)]) -> Result<i32, String> {
        let status = self
            .command(cmd)
            .envs(env.iter().copied())
            .status()
            .map_err(|e| spawn_error(cmd[0], &e))?;
        Ok(code_of(status))
    }

    /// A make target from the clone, its output passed through.
    fn make(&self, target: &str) -> Result<i32, String> {
        self.loud(&[&self.make, "--no-print-directory", target], &[])
    }

    /// `git status --porcelain -- <paths>`, stripped: what is dirty there.
    fn dirty(&self, paths: &[&str]) -> Result<String, String> {
        let mut cmd = vec!["git", "status", "--porcelain"];
        if !paths.is_empty() {
            cmd.push("--");
            cmd.extend(paths);
        }
        Ok(strip(&self.run(&cmd, &[])?.1).to_owned())
    }

    /// Every path the delta against origin/main changes - at hand-in, the working tree against the hand-in base (461 T06, D4).
    fn delta_names(&self) -> Result<Vec<String>, String> {
        if !self.fetched.replace(true) {
            self.run(&["git", "fetch", "-q", "origin"], &[])?;
        }
        let range = self
            .hand_in
            .borrow()
            .clone()
            .unwrap_or_else(|| "origin/main...HEAD".to_owned());
        let out = self.run(&["git", "diff", "--name-only", &range], &[])?.1;
        Ok(l7r_shared::py_text::split(&out)
            .into_iter()
            .map(str::to_owned)
            .collect())
    }

    /// Does the delta against origin/main carry engine code (`codeid.ENGINE`)?
    fn engine_delta(&self) -> Result<bool, String> {
        Ok(self
            .delta_names()?
            .iter()
            .any(|n| l7r_gate_cohort::cohort::is_landing_engine(n)))
    }

    /// The port switch's state (`l7r-gate cohort port`, feature 444 FR-023).
    fn port(&self) -> Result<String, String> {
        Ok(strip(&self.run(&[&self.gate(), "cohort", "port"], &[])?.1).to_owned())
    }

    /// `git rev-parse --absolute-git-dir`, or the git common directory by the layout resolver (463 T047).
    fn git_dir(&self) -> Result<PathBuf, String> {
        let (rc, out) = self.run(&["git", "rev-parse", "--absolute-git-dir"], &[])?;
        git_dir_of(rc, &out, &self.root)
    }

    /// A record the landing writes for itself, committed - but at hand-in left in the tree uncommitted, so the hand-in's own commit
    /// takes it with the work and HEAD stays the base (461 T06, D4): the first pass's commits there would conclude the applied work.
    fn record_commit(&self, cmd: &[&str]) -> Result<(), String> {
        if self.hand_in.borrow().is_none() {
            self.run(cmd, &[])?;
        }
        Ok(())
    }

    /// The landing of one feature's tasks: [`Land::land_groups`] over its one group.
    #[cfg(test)]
    fn land(&self, d: &Path, tasks: &[String], note: &str) -> Result<i32, String> {
        self.land_groups(&[Group::one(d, tasks)], note)
    }

    /// The landing, after its arguments: every pass, the ticks and the push; the exit code. Each step writes its phase line at its end
    /// (feature 451 T06, [`phase`]): `cheap`, `gate`, `claims` and `push`, one after another, the cohort's nested in the gate's.
    /// `groups` is one feature's tasks, or several features' (461 T101, [`groups`]): one gate, one claims wait and one push whatever
    /// their number, and for each group its own rows, records, hold and ticks.
    fn land_groups(&self, groups: &[Group], note: &str) -> Result<i32, String> {
        self.landing_tasks.replace(groups::asked(groups));
        self.landing_feature.replace(name_of(&groups[0].d));
        // AN UNFINISHED CARRY-OVER LANDS NOTHING (451 T292, [`unfinished`]): asked before the first pass, whose own commits would conclude
        // a stopped pick (T270's landing, then sent alone from a dirty clone, pushed its HEAD without its staged code)
        let unfinished = unfinished::refusals(&self.root)?;
        if !unfinished.is_empty() {
            self.warn(&format!(
                "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {}",
                rows(&unfinished)
            ));
            return Ok(2);
        }
        // THE TASKS' DONE COMMITS CARRIED FIRST (451 T397, [`carry_done`]): before the first pass and the gate,
        // so each reads the carried HEAD and no write to the clone lands inside the gate's run
        for g in groups {
            let rc = self.carry_done(&g.d, &g.tasks)?;
            if rc != 0 {
                return Ok(rc);
            }
        }
        // A TASK ALREADY TICKED IS DROPPED FROM THE TICK, NEVER REFUSED (461 T254, [`ticked`]): after the carry, which takes its done
        // commit too, so its change lands with the rest
        let (kept, dropped) = ticked::drop_ticked(groups);
        for line in &dropped {
            self.say(line);
        }
        let groups = kept.as_slice();
        if !dropped.is_empty() {
            self.landing_tasks.replace(groups::asked(groups));
        }
        // A CLOSING TICK'S FEATURE REPORT WRITTEN AND COMMITTED FIRST (468 T148, [`closing_report`]): where a group's tasks are its
        // feature's last open boxes and it has no report.md, so the first pass's closing check does not hold the batch for it
        for g in groups {
            let said =
                closing_report::committed(&self.root, &g.d, &g.tasks, &closing_report::write);
            if !said.is_empty() {
                self.say(&said);
            }
        }
        let mut claims: Vec<String> = Vec::new();
        let mut stops: Vec<String> = Vec::new();
        self.phase("cheap", || {
            stops = self.cheap_groups(groups, note, Some(&mut claims))?;
            Ok(if stops.is_empty() { 0 } else { 2 })
        })?;
        if !stops.is_empty() {
            let every: Vec<String> = stops.into_iter().chain(claims).collect();
            self.warn(&format!(
                "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {}",
                rows(&every)
            ));
            return Ok(2);
        }
        if self.first_pass_only {
            self.say(&format!(
                "land: the first pass is clean - {FIRST_PASS}=1 asks no more: nothing gated, ticked or pushed"
            ));
            return Ok(0);
        }
        if let Some(first) = claims.first() {
            self.say(&format!(
                "land: the claims round is owed ({}) - the gate runs beside it; the push waits for it",
                head(first, 160)
            ));
        }
        let (mut engine_landed, mut counter_landed) = (false, false);
        let rc = self.phase("gate", || {
            // the fresh block follows an engine landing, after its push (D5) - unless it only adds counter blocks (feature 446,
            // FR-002), asked before the push moves the merge base
            engine_landed = self.engine_delta()?;
            counter_landed = engine_landed && self.counter_only()?;
            self.long_runs()
        })?;
        if rc != 0 {
            return Ok(rc);
        }
        let rc = self.phase("claims", || {
            let dirs: Vec<&Path> = groups.iter().map(|g| g.d.as_path()).collect();
            let why = self.wait_for_claims(&groups[self.primary.get()].tasks, &dirs)?;
            if !why.is_empty() {
                self.warn(&claims_wait::claims_stop_line(&why));
                return Ok(2);
            }
            for g in groups {
                // the passes the claims round made beside the gate (405 T52, D27)
                self.write_ledger(&g.d, &g.tasks)?;
                // ...AND A PASS THAT WRITE COULD NOT TAKE IS REFUSED HERE, BEFORE THE TICKS (451 T413): the push's ledger row met it
                // after the gate, on a check dispatched while the gate ran and traced to no task this landing lands
                let owed = self.ledger_refusal(&g.d, &g.tasks);
                if !owed.is_empty() {
                    self.warn(&format!(
                        "land: refused before the ticks - nothing ticked, nothing pushed: {owed}"
                    ));
                    return Ok(2);
                }
            }
            Ok(0)
        })?;
        if rc != 0 {
            return Ok(rc);
        }
        let rc = self.phase("push", || self.tick_and_push(groups, note))?;
        // THE PUSH IS THE LANDING (T06's plan review, T06-stop-after-push): its `end` written the moment the push went out, so no
        // later stop - `make land-stop` in the tail below - leaves a pushed landing reading unlanded
        if self.pushed.get() {
            self.end_now(rc);
        }
        if rc != 0 {
            return Ok(rc);
        }
        self.phase("after-push", || {
            self.after_push(engine_landed, counter_landed).map(|()| 0)
        })
    }

    /// The push's tail, after the landing's `end` (feature 451 T06's `after-push` step): the fresh block after an engine landing and
    /// the work budget's view.
    fn after_push(&self, engine_landed: bool, counter_landed: bool) -> Result<(), String> {
        let line = self.fresh_block_after(engine_landed, counter_landed)?;
        if !line.is_empty() {
            self.say(&line);
        }
        if engine_landed {
            // the distance from the goal, at every engine landing (443 FR-007, plan D8)
            let view = l7r_gate_cohort::speckit_todo::work_budget_view::lines(&self.root)?;
            self.say(&view.join("\n"));
        }
        Ok(())
    }

    /// One task ticked, in process (`l7r_gate_task::tick::tick`, feature 449 T131, where `land.py` and then this land ran `tick-task.py`
    /// by path), its output passed through; its exit code. Under `BOXES=1`, `--boxes` where the first pass found the task's research box
    /// open ([`Land::box_open`]), as `land.py`'s `_box_flag` chose (410 T01 was refused with a pointer to BOXES=1, which `make land` did not
    /// pass on). A raise in the tick (exit 1) ends the landing there, as the import's raise ended `land.py`, nothing put back. The tick is
    /// `--landing`'s: the landed check left out, the task one this landing names.
    fn tick(
        &self,
        (g, batch): (&Group, &[landing::Ticked]),
        task: &str,
        note: &str,
    ) -> Result<i32, String> {
        let d = g.d.as_path();
        let key = box_key(d, task);
        let boxes = self.boxes && self.box_open.borrow().contains(&key);
        let env = self.tick_env();
        let mut ask = l7r_gate_task::tick::Ask::with_env(&self.root, d, task, note, &env);
        // the landing's tasks of this feature, as the first pass told `tick::checks` them: a task built inside another (451 T307
        // part 2) ticks first in `T="B A"` with its host still open in this landing
        ask.landing.clone_from(&g.tasks);
        // ...and every group's, qualified: a fix pending on another group's task for this one's ruling holds none of its ticks (468 T167)
        ask.batch = batch.to_vec();
        let said = l7r_gate_task::tick::tick(&ask, boxes, true);
        self.pass_through(&said);
        match said.code {
            1 => Err(format!("the tick raised on {task} (above)")),
            rc => Ok(rc),
        }
    }

    /// What the tick reads of the process: the root's environment (a real run's the process's, a test's its own map, so no test takes a
    /// session's `PLAN_REVIEW_OK`, 451 T94), but the gate tree its tools are run from, which is this landing's own (`scripts`' parent),
    /// as `tick-task.py` run by path from there had it.
    fn tick_env(&self) -> impl Fn(&str) -> Option<String> + '_ {
        move |k: &str| {
            if k == "L7R_GATE_TREE" {
                return Some(
                    self.scripts
                        .parent()
                        .unwrap_or(&self.scripts)
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            self.root.opt(k)
        }
    }

    /// What an in-process step printed, written as it stands.
    fn pass_through(&self, said: &Reply) {
        if let Some(cap) = &self.said {
            let mut cap = cap.borrow_mut();
            cap.0 += &said.stdout;
            cap.1 += &said.stderr;
        } else {
            print!("{}", said.stdout);
            let _ = std::io::stdout().flush();
            eprint!("{}", said.stderr);
        }
    }

    /// Put a failed push's ticks back with a new commit (nothing rewritten), and say what happened. A push whose pull stopped on a merge
    /// conflict leaves the merge in progress, and git refuses the revert then (2026-10-25, 422 T02: the message said "its ticks reverted"
    /// while the tick commit stood, and the retry found T02 already ticked) - so the revert's own exit code decides the message.
    fn revert_ticks(&self, tick_sha: &str) -> Result<String, String> {
        let (rc, out) = self.run(&["git", "revert", "--no-edit", tick_sha], &[])?;
        Ok(reverted(rc, &out, tick_sha))
    }

    /// Does the delta against the merge base with origin/main only add counter blocks (`l7r-gate cohort counter-only`, feature 446)?
    fn counter_only(&self) -> Result<bool, String> {
        Ok(self.run(&[&self.gate(), "cohort", "counter-only"], &[])?.0 == 0)
    }

    /// The fresh block after the push (feature 415 T03): started after an engine landing, never after a counter-only one (feature 446,
    /// FR-002) or a landing with no engine code; the line the landing prints, "" for none.
    fn fresh_block_after(&self, engine: bool, counter: bool) -> Result<String, String> {
        if engine && counter {
            return Ok("land: the delta is counter-only (feature 446): no fresh block owed - a counter block changes no map".to_owned());
        }
        // no Python cohort to roll since the hamlet engine's deletion (feature 444 T41)
        if engine && self.port()? == "rust-only" {
            return Ok(String::new());
        }
        if engine {
            let log = self.start_fresh_block()?;
            return Ok(format!("land: the cohort's fresh block started after the push - a rate, never a refusal; its log {}", log.display()));
        }
        Ok(String::new())
    }

    /// THE COHORT'S FRESH BLOCK, AFTER THE PUSH (feature 415 T03, D5; the GM 2026-10-24 - a rate, never a refusal, and T26's landing
    /// waited 1.4 min for it past the gate): `make cohort N=0 FRESH=48` in its own process group under a lock, so a later landing's
    /// block WAITS for a running one, never skipped; its record is committed by the cohort and goes out with the next push. Its log.
    fn start_fresh_block(&self) -> Result<PathBuf, String> {
        let gd = self.git_dir()?;
        let log = gd.join("land-fresh.log");
        let jobs = format!("JOBS={}", (self.cpus.unwrap_or(4) / 2).max(2));
        let sink = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&log)
            .map_err(io)?;
        let lock = gd.join("land-fresh.lock").to_string_lossy().into_owned();
        let err = sink.try_clone().map_err(io)?;
        let cmd = [
            "flock",
            &lock,
            &self.make,
            "--no-print-directory",
            "cohort",
            "N=0",
            "FRESH=48",
            &jobs,
        ];
        std::os::unix::process::CommandExt::process_group(&mut self.command(&cmd), 0)
            .stdout(sink)
            .stderr(err)
            .spawn()
            .map_err(io)?;
        Ok(log)
    }
}

/// A task's key among the open research boxes: its feature's directory name and its id.
fn box_key(d: &Path, task: &str) -> String {
    format!("{} {task}", name_of(d))
}

/// What `git rev-parse --absolute-git-dir` said (stdout and stderr), stripped, where it answered - else the git common directory the
/// layout resolver reads from the files (463 T047): never `<root>/.git`, a FILE in every worktree and every tree of the develop branch
/// layout, and never a failed ask's words taken for a path.
fn git_dir_of(rc: i32, said: &str, root: &Path) -> Result<PathBuf, String> {
    let out = strip(said);
    if rc == 0 && !out.is_empty() {
        return Ok(PathBuf::from(out));
    }
    l7r_shared::layout::common_dir(root)
        .ok_or_else(|| format!("{} is no git tree: {out}", root.display()))
}

/// What the revert of a failed push's ticks says, by its exit code and output.
fn reverted(rc: i32, out: &str, tick_sha: &str) -> String {
    if rc == 0 {
        return "its ticks reverted, nothing landed; fix it and run make land again".to_owned();
    }
    let out = strip(out);
    let why = if out.is_empty() {
        format!("git revert exited {rc}")
    } else {
        l7r_shared::speckit::splitlines(out)[0].to_owned()
    };
    let short = head(tick_sha, 9);
    format!("its ticks could NOT be reverted ({why}): the tick commit {short} stands in the clone. Resolve what the push left (a merge in progress: fix the conflicts and commit), then push it with scripts/sync-with-main.sh done - the tick goes with it - or drop it with git revert --no-edit {short}")
}

/// A variable of the root's environment set to something but blanks (`LAND_BOXES`, as `_boxes()` read it; 451 T94: never the
/// process's in a test); `ARBITER_OK` was read with no strip, so a blank value counts there.
fn set(root: &Rooted, key: &str) -> bool {
    !strip(&root.var(key)).is_empty()
}

/// The exit code `subprocess` reports: the process's own, or minus the signal that ended it.
fn code_of(status: std::process::ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| -status.signal().unwrap_or(0))
}

/// Bytes as `text=True` reads them: UTF-8, strictly.
fn decode(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec())
        .map_err(|e| format!("UnicodeDecodeError: 'utf-8' codec can't decode the output: {e}"))
}

/// An I/O failure's text: what a raise said (the landing's own file and process errors, none of which a caller reads but as its
/// failure).
fn io<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// What `subprocess` raised on a program it could not start.
fn spawn_error(program: &str, e: &std::io::Error) -> String {
    format!("FileNotFoundError: {e}: '{program}'")
}

/// The first pass's refusals, a row each, joined for `Every refusal:` - each row's own further lines indented four spaces deeper than
/// the rows, so a reader tells a row from the lines of the one above it (461 T76): the lane's attribution reads a row a refusal
/// (`lane/src/attribute.rs`), and a tick's refusal over five lines, every line two spaces in, read as five rows, four naming no change
/// (batch 462-2's first pass, 2026-11-28), so the runner stopped with the batch open where the refusal named T278.
fn rows(rows: &[String]) -> String {
    rows.iter()
        .map(|r| r.replace('\n', "\n    "))
        .collect::<Vec<_>>()
        .join("\n  ")
}

/// The first `n` characters (Python's `s[:n]`).
fn head(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

/// A directory's last component, as `Path.name`.
fn name_of(d: &Path) -> String {
    d.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `d.relative_to(root)`, as text.
fn rel_of(root: &Path, d: &Path) -> String {
    d.strip_prefix(root)
        .unwrap_or(d)
        .to_string_lossy()
        .into_owned()
}

/// A file as `read_text(encoding="utf-8")` reads it: strictly UTF-8, its newlines universal.
fn py_read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// The run recorded in the working directory's repository (`usage_log.exited("land", code)`), by the one writer (feature 449 T129).
fn record(cwd: &Path, code: i32) {
    l7r_shared::usage::record(
        cwd,
        USAGE_LOG_TOOL,
        "check",
        l7r_shared::usage::exited(code),
    );
}

fn reply(code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

/// A raise: what `land.py` printed before it, its message after a `Traceback` line, exit 1, no run recorded.
fn raised(why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("Traceback (most recent call last):\n  l7r-gate land\n{why}\n"),
        code: 1,
    }
}

/// The gate tree's `scripts/`: `L7R_GATE_TREE`'s, which `l7r-gate.sh` sets, else the root's.
fn scripts_of(root: &Path) -> PathBuf {
    std::env::var_os("L7R_GATE_TREE")
        .map_or(root.to_path_buf(), PathBuf::from)
        .join("scripts")
}

/// A line on stdout, as `print` wrote it.
fn print_line(line: &str) {
    println!("{line}");
}

/// The reply of a run: its exit code recorded, or a raise's place.
fn finish(done: Result<i32, String>, cwd: &Path) -> Reply {
    match done {
        Ok(code) => {
            record(cwd, code);
            reply(code)
        }
        Err(why) => raised(&why),
    }
}

/// `l7r-gate land <feature> "<T1 [T2 ...]>"` (the note from `$LAND_NOTE`) and `l7r-gate land --stop`: the landing prints as it goes,
/// so the reply carries only its exit code - or, on a raise, the traceback's place.
/// Run from `cwd`, the process's working directory, where the run is recorded.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_held(args, cwd, &NoHold)
}

/// [`cli`], a hand landing placing and lifting the lane's hold through `hold` (461 T160, [`route`]'s doc): the binary's.
#[must_use]
pub fn cli_held(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Reply {
    // what stands unfinished in a tree, asked by the push's scripts, and a builder's commit carried into this one (451 T292): neither
    // is a landing, so neither is recorded as one
    match args.first().map(String::as_str) {
        Some("--unfinished") if args.len() <= 2 => {
            let tree = args.get(1).map_or(cwd, |t| Path::new(t));
            return unfinished::cli(&l7r_gate_task::tick::repo_root(tree));
        }
        Some("--carry") => return carry::cli(&args[1..], &l7r_gate_task::tick::repo_root(cwd)),
        Some("--hand-in") => return hand_in::cli(&args[1..], cwd, hold),
        // git's union driver for the pulls of main (461 T187): the review ledger by row, every other union file git's union
        Some("--merge-union") => return carry::ledger::driver(&args[1..]),
        // git's tasks driver for the pulls of main (461 T240): a tasks.md by the carry's rules
        Some("--merge-tasks") => return carry::pull_tasks::driver(&args[1..]),
        // after a pull of main merged (468 T74): each plan.md's stale stub of a task a side closed, dropped and committed
        Some("--pull-stubs") if args.len() == 2 => {
            return carry::pull_stubs::cli(&l7r_gate_task::tick::repo_root(cwd), &args[1])
        }
        // a merge of main git stopped on a feature's archive, finished by the archive's rule (464 T133)
        Some("--merge-archive") if args.len() == 1 => {
            return pull_archive::cli(&l7r_gate_task::tick::repo_root(cwd))
        }
        // the two branches made, and main taken into `staging` (461 T131): neither is a landing
        Some("--tiers-init") if args.len() == 1 => return branches::init_cli(cwd),
        // the coordinator's filing onto `staging` under the tiers (464 T61), or the pages tree's at its queue's end (477 T88): no landing
        Some(verb @ ("--file-staged" | "--file-pages")) if args.len() == 1 => {
            return file_staged::cli(verb, &l7r_gate_task::tick::repo_root(cwd))
        }
        // the clone's sync merge filed onto `staging` from a handout's held tree (464 T130): no landing
        Some("--file-onto-staging") if args.len() == 2 => {
            return file_staged::file_from(&l7r_gate_task::tick::repo_root(cwd), &args[1])
        }
        Some("--take-main") if args.len() == 1 => {
            return take_main::cli(
                &l7r_gate_task::tick::repo_root(cwd),
                &l7r_gate_core::record::repo::utc_now(),
            )
        }
        // a builder's own base at start-base develop (461 T134): origin/main merged onto develop's tip, no branch moved
        // a staged integrate repair's handout (464 T03): main merged, or a change reverted, uncommitted, its conflict kept
        Some("--keep") if args.len() == 3 => {
            return keep::cli(&l7r_gate_task::tick::repo_root(cwd), &args[1], &args[2])
        }
        Some("--merge-main") if args.len() == 2 => {
            return take_main::base::cli(&l7r_gate_task::tick::repo_root(cwd), &args[1])
        }
        _ => {}
    }
    let done = if args == ["--stop"] {
        stop::stop(
            &l7r_gate_task::tick::repo_root(cwd),
            Path::new("/proc"),
            &mut print_line,
            hold,
        )
    } else {
        main_held(
            args,
            cwd,
            &std::env::var("LAND_NOTE").unwrap_or_default(),
            (&scripts_of, &stop::catch_term),
            &Rooted::process(cwd),
            hold,
        )
    };
    finish(done, cwd)
}

/// `T=`'s task ids, split on commas and whitespace (feature 451 T18, D16: `T="T1,T2"` was one unknown task `T1,T2`), the one reading
/// every use of the list takes - the ticks, the `end` line's `tasks` and `L7R_LAND_TICKS`.
fn task_ids(t: &str) -> Vec<String> {
    l7r_shared::py_text::split(&t.replace(',', " "))
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// [`main_held`] with no hold to place: a test's.
#[cfg(test)]
fn main(
    args: &[String],
    cwd: &Path,
    note: &str,
    scripts: &dyn Fn(&Path) -> PathBuf,
    catch_term: &dyn Fn(),
    base: &Rooted,
) -> Result<i32, String> {
    main_held(args, cwd, note, (scripts, catch_term), base, &NoHold)
}

/// The landing's two doors: where a tree's scripts are, and the TERM handler's install.
type Doors<'a> = (&'a dyn Fn(&Path) -> PathBuf, &'a dyn Fn());

/// `main`: the arguments, the note and the feature checked, then the landing - a hand landing's under its own hold (461 T160).
fn main_held(
    args: &[String],
    cwd: &Path,
    note: &str,
    (scripts, catch_term): Doors<'_>,
    base: &Rooted,
    hold: &dyn HandHold,
) -> Result<i32, String> {
    let tasks = args.get(1).map_or_else(Vec::new, |t| task_ids(t));
    // A TICKLESS LANDING (461 T262): an empty `T=` is a lane batch's whose every hand-in completes nothing - its work lands, nothing
    // is ticked - taken under `L7R_LANE_BATCH` in the lane's tree alone (the route below); anywhere else, the usage refusal
    let tickless = tasks.is_empty() && !strip(&base.var("L7R_LANE_BATCH")).is_empty();
    if args.len() != 2 || (tasks.is_empty() && !tickless) {
        eprintln!("{USAGE}");
        return Ok(2);
    }
    // A STOPPED LANDING STOPS ITS RUNS (405 T79), from here on, as `land.py` installed its handler past the usage check
    catch_term();
    // THE LANDING'S `end` LINE (feature 451 T06): from here every exit is a landing's, refused or not, and writes one
    let began = std::time::SystemTime::now();
    let root = base.at(l7r_gate_task::tick::repo_root(cwd));
    let refused = |code: i32| {
        let make = phase::run_target(Path::new("/proc"), std::process::id());
        // filed in the first feature `F=` names (461 T101: `F=` may name several)
        let filing = task_ids(&args[0]).into_iter().next().unwrap_or_default();
        phase::end(&root, &filing, &tasks, began, &Ok(code), &make);
        Ok(code)
    };
    let note = strip(note).to_owned();
    if note.is_empty() {
        eprintln!("land: refused - NOTE= is empty; say what was verified, as make tick asks");
        return refused(2);
    }
    let parsed = match groups::parse(&args[0], &tasks) {
        Ok(parsed) => parsed,
        Err(why) => {
            eprintln!("{why}");
            return refused(2);
        }
    };
    let mut found = Vec::new();
    for (feature, own) in parsed {
        let Some(d) =
            l7r_gate_task::tick::spec_dir(&root, &feature).filter(|d| d.join("tasks.md").is_file())
        else {
            eprintln!(
                "land: no single specs/{feature}* directory with a tasks.md under {}",
                root.display()
            );
            return refused(2);
        };
        found.push((feature, own, d));
    }
    // THE ONE ROUTE (461 T29, [`route`]): only the lane's tree lands, but by the recorded escape
    match route::rule(&root, &found[0].0, &tasks) {
        route::Route::Lane => {}
        route::Route::Escaped(_) if tickless => {
            eprintln!("{USAGE}");
            return refused(2);
        }
        route::Route::Escaped(line) => {
            eprintln!("{line}");
            // A HAND LANDING HOLDS THE LANE ITSELF (461 T160): placed here where none stands, lifted at its end, red or green
            hold.place(&format!(
                "{}{} {}",
                route::HAND_HOLD,
                found[0].0,
                tasks.join(" ")
            ));
            let done =
                Land::new_in(&root, &scripts(&root)).landing_of(&groups::of(found), &note, began);
            hold.lift();
            return done;
        }
        route::Route::Refused(why) => {
            eprintln!("{why}");
            return refused(2);
        }
    }
    Land::new_in(&root, &scripts(&root)).landing_of(&groups::of(found), &note, began)
}

#[cfg(test)]
mod take_tip;
#[cfg(test)]
mod tests;
