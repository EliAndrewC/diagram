// `l7r-gate land <feature> "<T1 [T2 ...]>"` (`make land F=<feature> T="<T1 [T2 ...]>" NOTE="<what was verified>"`, and `make
// land-batch`, the same command) lands one task or several, of one feature or of several (`make land F="461 462" T="461:T01
// 462:T01"`, [`groups`]), with one gate and one push. It ticks no task's box: a box ticks inside the hand-in that carries its
// work ([`ticks`]).
//
// The checks a landing needs take seconds and its gate takes minutes, so everything that would refuse it is asked first and said
// together. Met one at a time, each refusal would cost the session a round trip, and one met after the gate would waste the
// gate's run.
//
// The order of a landing:
// - The done commits of its tasks that HEAD lacks are carried ([`carry_done`]).
// - The first pass runs nothing long and prints every refusal together ([`cheap`]): uncommitted work ([`writers`]), each task's
//   checks, owed ledger rows, the claims gate, what holds the landing, the review and plan gates and the push's own table.
// - The second pass ([`long_runs`]) runs `make done` when the green-gate stamp does not cover this content, and `make
//   cohort-landing` when the delta carries engine code and the cohort gate would refuse. Where both are owed they run side by
//   side.
// - The claims gate is waited on ([`claims_wait`]); its round of checks runs beside the gate.
// - One `scripts/sync-with-main.sh done` pushes the work. The landing commits nothing of its own on its HEAD: what it regenerates
//   or records is filed onto `staging` ([`pool_filed`], [`carry_filed`], [`rows_filed`]).
//
// Where a check is a function of another crate, the landing calls it in its own process, through the same function its command
// runs, so its reply is the command's ([`inproc`]). `make`, `scripts/sync-with-main.sh`, the `*-gate.sh` scripts and the gate's
// other subcommands run as processes.

mod carry_done;
mod carry_filed;
mod cheap;
mod claims_wait;
mod groups;
mod inproc;
mod long_runs;
mod memory;
mod named;
mod parity;
pub mod phase;
mod pool_filed;
mod ready;
mod route;
mod rows_filed;
mod snapshot_box;
mod stop;
mod ticked;
mod ticks;
mod writers;

pub use cheap::{gate_row, push_row, push_rows, Pass};
use groups::Group;
pub use route::{HandHold, NoHold, HAND_HOLD};

use l7r_base::env::Rooted;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use l7r_base::py_text::strip;

use l7r_gate_core::Reply;
use l7r_gate_land_base::{
    branches, common_dir, io, name_of, run_target, scratch_tree, unfinished, MARK,
};
use l7r_gate_land_carry::carry;
use l7r_gate_land_filing::file_staged;

// The variable that ends a landing after its first pass ([`Land`]'s `first_pass_only`), which the lane sets.
pub const FIRST_PASS: &str = "L7R_LAND_FIRST_PASS";
// How the landing's stop on the claims round opens, in both its wordings (`claims_wait.rs`, `claims_stop_line`): the lane reads a
// stop that opens so as the fault of no change in its batch.
pub const CLAIMS_STOPPED: &str = "land: the gates are green, but the claims round ";
// How long the landing waits for the claims round after its gate, asking every `CLAIMS_POLL_S`.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits
const CLAIMS_WAIT_S: f64 = 1200.0;
const CLAIMS_POLL_S: f64 = 15.0;

// The time and a sleep, as the claims wait reads them ([`Land`]'s `clock`).
pub trait Clock {
    fn now(&self) -> std::time::Instant;
    fn sleep(&self, d: Duration);
}

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> std::time::Instant {
        std::time::Instant::now()
    }
    fn sleep(&self, d: Duration) {
        l7r_base::arena::settle();
        std::thread::sleep(d);
    }
}
// `sync-with-main.sh done`'s exit when it PUSHED but the pull merged other sessions' edits into the files the push touched.
const MERGED: i32 = 3;
// The name a run is recorded under in the usage log (`usage_log`), which `scripts/tool-registry.json` registers.
const USAGE_LOG_TOOL: &str = "land";
const USAGE: &str =
    "usage: land.py <feature> \"<T1 [T2 ...]>\" (commas or spaces)   (make land F=405 T=T12 NOTE=\"what was verified\")";

// One landing: the tree it lands, where its tools are, and what it has exported to the commands it runs.
pub struct Land {
    // The repository root, and the environment its guards read: a test's own, never the exports of the session that runs it.
    pub root: Rooted,
    // The gate tree's `scripts/` (`L7R_GATE_TREE`, which `l7r-gate.sh` sets; the root's where unset).
    pub scripts: PathBuf,
    pub make: String,
    // What the landing has exported since it started, handed to every command it runs after.
    exported: RefCell<Vec<(String, String)>>,
    // A test's capture of the two streams; `None` prints them.
    pub said: Option<RefCell<(String, String)>>,
    // The claims wait's bound and its poll.
    claims_wait: Duration,
    claims_poll: Duration,
    // The claims wait's clock: the time now, and a poll's sleep. A test hands in one that moves only when the wait sleeps, since
    // a real bound short enough for a test can run out on a busy machine before the wait's first round is done.
    pub clock: std::rc::Rc<dyn Clock>,
    // Where the container's memory is read (`/sys/fs/cgroup`, `~/.claude/memwatch`), and `/proc/meminfo`.
    cgroup: PathBuf,
    memwatch: PathBuf,
    meminfo: PathBuf,
    // The processors online, or `None` where they cannot be read.
    cpus: Option<i64>,
    // `make land ... BOXES=1` (`LAND_BOXES`): the first pass asks a physical task's tick check with `--boxes`, as `make tick
    // BOXES=1` does.
    pub boxes: bool,
    // `ARBITER_OK` set: the red-gate tripwire's hold not asked.
    arbiter_ok: bool,
    // `L7R_LAND_FIRST_PASS` set: the landing ends after its first pass - clean, exit 0 with nothing gated or pushed; refused, its
    // rows as ever. The lane asks for this before the gate of a batch whose tier review is red, and when it asks a refused set
    // again on `develop`. `make done` alone asks none of the first pass's questions, so without it a red batch's refusals would
    // first show after its one fix-up was spent.
    first_pass_only: bool,
    // What the landing asks in process ([`inproc`]).
    inproc: Box<dyn inproc::Inproc>,
    // Whether `origin` was fetched this landing. The delta is read several times a landing and only the first fetch can change
    // it: `origin/main...HEAD` diffs from the merge base, which a later push to origin cannot move, because the clone's own
    // commits are on no other session's branch.
    fetched: std::cell::Cell<bool>,
    // The make target the landing runs under, which its phase lines name ([`run_target`]).
    make_target: String,
    // The tasks being landed, the first of which each phase line carries, and the feature whose log every line is filed in - also
    // where its task was never started in this clone. In a landing of several features ([`groups`]) the feature is the first
    // group's; the tasks are its own by their plain ids, then each other group's as `T=` named them (`462:T01`).
    pub landing_tasks: RefCell<Vec<String>>,
    pub landing_feature: RefCell<String>,
    // The push went out (exit 0, or 3 with other sessions' edits merged): the `end` line's `landed`, apart from its code.
    pub pushed: std::cell::Cell<bool>,
    // When the landing's arguments were read (the `end` line's `t0`), and whether its `end` is written - at the push, or at its exit.
    pub began: std::cell::Cell<Option<std::time::SystemTime>>,
    pub ended: std::cell::Cell<bool>,
    // The spec directories of the groups the first pass ruled ready to land beside another started task ([`ready`]): the push is
    // told each.
    pub ready: RefCell<Vec<PathBuf>>,
    // The group the push names (`SPECIFY_FEATURE`, `L7R_LAND_TICKS`, and by plain ids in `L7R_LAND_READY`; [`groups`]): the first
    // one ruled ready, else the first.
    primary: std::cell::Cell<usize>,
    // The hand-in base while the first pass runs in its hand-in mode ([`Pass::HandIn`]): the delta is the working tree against
    // it, and the records the pass writes are left uncommitted in the tree. `None` outside that pass.
    pub hand_in: RefCell<Option<String>>,
    // The message the hand-in's commit will carry, told to the gates as `l7r_gate_core::pending_message::VAR`, so an `Occasion:`
    // line in `MSG` answers the review gate before the commit exists. Empty outside a hand-in's first pass.
    pub pending_message: RefCell<String>,
    // The variables no command it runs inherits ([`Land::own_tools`]); empty but there.
    pub unset: &'static [&'static str],
}

// The launcher's variables that send a call to another tree's tool build, never its own: the shared build named fresh, develop's
// tools asked by a runner, the binary there is run stale, and none built.
pub const TOOL_PINS: [&str; 5] = [
    "L7R_GATE_FRESH",
    "L7R_GATE_PRINT_FRESH",
    "L7R_GATE_TOOLS",
    "L7R_GATE_STALE_OK",
    "L7R_GATE_NO_BUILD",
];

impl Land {
    // The landing of `root`, its tools under `scripts`, as the process runs it.
    #[must_use]
    pub fn new(root: &Path, scripts: &Path) -> Self {
        Self::new_in(&Rooted::process(root), scripts)
    }

    // [`Land::new`] with the root's environment carried.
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
            arbiter_ok: !root.var("ARBITER_OK").is_empty(),
            first_pass_only: set(root, FIRST_PASS),
            inproc: Box::new(inproc::Real {
                home: root.var("HOME"),
            }),
            fetched: std::cell::Cell::new(false),
            make_target: run_target(Path::new("/proc"), std::process::id()),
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

    // This landing, its ledger's passes priced from the transcripts under `home`: a hand-in's first pass, its `HOME` its own.
    #[must_use]
    pub fn priced_from(self, home: &str) -> Self {
        let home = home.to_owned();
        Self {
            inproc: Box::new(inproc::Real { home }),
            ..self
        }
    }

    // The landing of `tree` judged by `tree`'s own `scripts/` and its own tool build, with none of [`TOOL_PINS`] inherited by
    // what it runs. The first pass over a batch's fix-up runs so: its process is started with the coordinator's tools
    // (`L7R_GATE_TREE`, `L7R_GATE_STALE_OK`), whose push table can hold a check the batch does not carry and would refuse the
    // batch by it.
    #[must_use]
    pub fn own_tools(tree: &Path) -> Self {
        Self {
            unset: &TOOL_PINS,
            ..Self::new(tree, &tree.join("scripts"))
        }
    }

    fn say(&self, line: &str) {
        if let Some(said) = &self.said {
            let _ = writeln!(said.borrow_mut().0, "{line}");
        } else {
            println!("{line}");
            let _ = std::io::stdout().flush();
        }
    }

    pub fn warn(&self, line: &str) {
        if let Some(said) = &self.said {
            let _ = writeln!(said.borrow_mut().1, "{line}");
        } else {
            eprintln!("{line}");
        }
    }

    // A tool of the gate tree's `scripts/`.
    fn script(&self, rel: &str) -> String {
        self.scripts.join(rel).to_string_lossy().into_owned()
    }

    // `scripts/gates/l7r-gate.sh`.
    pub fn gate(&self) -> String {
        self.script("gates/l7r-gate.sh")
    }

    // A command from the clone, with what the landing has exported. The landing's freed memory is given back first, since it
    // waits on each command, some of them for minutes.
    pub fn command(&self, cmd: &[&str]) -> Command {
        l7r_base::arena::settle();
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

    pub fn export(&self, key: &str, value: &str) {
        self.exported
            .borrow_mut()
            .push((key.to_owned(), value.to_owned()));
    }

    // A command from the clone: its exit code and its output, stdout then stderr. Output that is not UTF-8 is an error.
    pub fn run(&self, cmd: &[&str], env: &[(&str, &str)]) -> Result<(i32, String), String> {
        let mut c = self.command(cmd);
        c.envs(env.iter().copied());
        // git reads nothing here from the caller's stdin, which a command of another program may
        let out = match (cmd[0], l7r_base::spawn::answered(&c, "")) {
            (_, Some(given)) => Ok(given),
            ("git", None) => l7r_base::spawn::output(&mut c),
            _ => c.stdin(Stdio::inherit()).output(),
        };
        let out = out.map_err(|e| spawn_error(cmd[0], &e))?;
        Ok((
            code_of(out.status),
            decode(&out.stdout)? + &decode(&out.stderr)?,
        ))
    }

    // A command from the clone, its output passed through: its exit code.
    fn loud(&self, cmd: &[&str], env: &[(&str, &str)]) -> Result<i32, String> {
        let mut c = self.command(cmd);
        status_of(c.envs(env.iter().copied()))
            .map(code_of)
            .map_err(|e| spawn_error(cmd[0], &e))
    }

    // A make target from the clone, its output passed through.
    fn make(&self, target: &str) -> Result<i32, String> {
        self.loud(&[&self.make, "--no-print-directory", target], &[])
    }

    // What is dirty in the tree: `git status --porcelain`, stripped.
    fn dirty(&self) -> Result<String, String> {
        Ok(strip(&self.run(&["git", "status", "--porcelain"], &[])?.1).to_owned())
    }

    // Every path the delta against origin/main changes, a moved file's old one too - at hand-in, those of the working tree against the hand-in base.
    fn delta_names(&self) -> Result<Vec<String>, String> {
        if !self.fetched.replace(true) {
            self.run(&["git", "fetch", "-q", "origin"], &[])?;
        }
        let range = self
            .hand_in
            .borrow()
            .clone()
            .unwrap_or_else(|| "origin/main...HEAD".to_owned());
        let out = self
            .run(&["git", "diff", "--no-renames", "--name-only", &range], &[])?
            .1;
        Ok(l7r_base::py_text::split(&out)
            .into_iter()
            .map(str::to_owned)
            .collect())
    }

    fn engine_delta(&self) -> Result<bool, String> {
        Ok(self
            .delta_names()?
            .iter()
            .any(|n| l7r_gate_cohort::cohort::is_landing_engine(n)))
    }

    // The port switch's state (`l7r-gate cohort port`): `rust-only` where no landing cohort is owed.
    fn port(&self) -> Result<String, String> {
        Ok(strip(&self.run(&[&self.gate(), "cohort", "port"], &[])?.1).to_owned())
    }

    // `git rev-parse --absolute-git-dir`, or the git common directory by the layout resolver.
    fn git_dir(&self) -> Result<PathBuf, String> {
        let (rc, out) = self.run(&["git", "rev-parse", "--absolute-git-dir"], &[])?;
        git_dir_of(rc, &out, &self.root)
    }

    // The landing of one feature's tasks: [`Land::land_groups`] over its one group.
    #[cfg(test)]
    fn land(&self, d: &Path, tasks: &[String], note: &str) -> Result<i32, String> {
        self.land_groups(&[Group::one(d, tasks)], note)
    }

    // The landing, after its arguments: every pass and the push; the exit code. Each step writes its phase line at its end
    // ([`phase`]): `cheap`, `gate`, `claims` and `push`, one after another, the cohort's nested in the gate's. Over several
    // groups there is one gate, one claims wait and one push, and each group has its own rows, records and hold ([`groups`]).
    fn land_groups(&self, groups: &[Group], note: &str) -> Result<i32, String> {
        self.landing_tasks.replace(groups::asked(groups));
        self.landing_feature.replace(name_of(&groups[0].d));
        // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.asked_first
        // A cherry-pick that stopped lands nothing ([`unfinished`]): asked before the first pass, since a landing over one would
        // push a HEAD that lacks the pick's code
        let unfinished = unfinished::refusals(&self.root)?;
        if !unfinished.is_empty() {
            self.warn(&format!(
                "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {}",
                rows(&unfinished)
            ));
            return Ok(2);
        }
        // The tasks' done commits are carried before the first pass and the gate ([`carry_done`]), so each reads the carried HEAD
        // and no write to the clone lands inside the gate's run
        for g in groups {
            let rc = self.carry_done(&g.d, &g.tasks)?;
            if rc != 0 {
                return Ok(rc);
            }
        }
        // A task already ticked is dropped from the landing's tasks, never refused ([`ticked`]): after the carry, which takes its
        // done commit too, so its change lands with the rest. Where every task is ticked, as a hand-in ticks its own box, the
        // landing goes on with none
        // PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing
        let var = self.root.var("L7R_LANE_BATCH");
        let batch = strip(&var);
        // a box ticked at its batch's promotion is read in the batch's snapshot too, since the candidate may be built on another
        // base
        let snap = ticked::snapshot_of(&self.root, batch);
        let at = snap.as_deref().map(|s| (&*self.root, s));
        let (kept, dropped) = ticked::drop_ticked(groups, at);
        for line in &dropped {
            self.say(line);
        }
        let groups = kept.as_slice();
        if !dropped.is_empty() {
            self.landing_tasks.replace(groups::asked(groups));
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
            // the fresh block follows an engine landing, after its push, unless the delta only adds counter blocks; that is asked
            // here because the push moves the merge base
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
                // rows owed for a task whose hand-in wrote none are filed onto staging, never main
                self.file_owed_rows(&g.d, &g.tasks)?;
                // any row still owed, such as for a check made while the gate ran, is refused here, before the push's own ledger
                // check would refuse it
                let owed = self.ledger_refusal(&g.d, &g.tasks);
                if !owed.is_empty() {
                    self.warn(&format!(
                        "land: refused before the push - nothing pushed: {owed}"
                    ));
                    return Ok(2);
                }
            }
            Ok(0)
        })?;
        if rc != 0 {
            return Ok(rc);
        }
        let rc = self.phase("push", || self.push(groups))?;
        // The push is the landing: its `end` is written the moment the push went out, so no later stop - `make land-stop` in the
        // tail below - leaves a pushed landing reading unlanded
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

    // The push's tail, after the landing's `end` (the `after-push` step): the fresh block after an engine landing and the work
    // budget's view.
    fn after_push(&self, engine_landed: bool, counter_landed: bool) -> Result<(), String> {
        let line = self.fresh_block_after(engine_landed, counter_landed)?;
        if !line.is_empty() {
            self.say(&line);
        }
        if engine_landed {
            // how far each stage stands from its work budget, shown at every engine landing
            let view = l7r_gate_cohort::open_features::work_budget_view::lines(&self.root)?;
            self.say(&view.join("\n"));
        }
        Ok(())
    }

    // What the tick checks read of the process: the root's environment (a test's its own map, so no test takes a session's
    // `PLAN_REVIEW_OK`), but as the gate tree their tools run from, this landing's own (`scripts`' parent).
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

    // What an in-process step printed, written as it stands.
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

    // Does the delta against the merge base with origin/main only add counter blocks (`l7r-gate cohort counter-only`)?
    fn counter_only(&self) -> Result<bool, String> {
        Ok(self.run(&[&self.gate(), "cohort", "counter-only"], &[])?.0 == 0)
    }

    // The fresh block after the push: started after an engine landing, never after a counter-only one or a landing with no engine
    // code. The line the landing prints, "" for none.
    fn fresh_block_after(&self, engine: bool, counter: bool) -> Result<String, String> {
        if engine && counter {
            return Ok("land: the delta is counter-only (feature 446): no fresh block owed - a counter block changes no map".to_owned());
        }
        // no cohort is owed while the port switch stands at rust-only
        if engine && self.port()? == "rust-only" {
            return Ok(String::new());
        }
        if engine {
            let log = self.start_fresh_block()?;
            return Ok(format!("land: the cohort's fresh block started after the push - a rate, never a refusal; its log {}", log.display()));
        }
        Ok(String::new())
    }

    // The cohort's fresh block, started after the push because it reports a rate and refuses nothing, so no landing should wait
    // for it: `make cohort` in its own process group. A lock makes a later landing's block wait for a running one instead of
    // being skipped. The target reads neither `FRESH` nor `JOBS`. Returns the block's log.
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

// `cmd` run with its output passed through: how it ended, or how the answer given in its place did ([`l7r_base::spawn::answering`]).
fn status_of(cmd: &mut Command) -> std::io::Result<std::process::ExitStatus> {
    match l7r_base::spawn::answered(cmd, "") {
        Some(given) => Ok(given.status),
        None => cmd.status(),
    }
}

// What `git rev-parse --absolute-git-dir` said, stripped, where it answered - else the git common directory the layout resolver
// reads from the files. Never `<root>/.git`, which is a file in every worktree, and never a failed command's words taken for a
// path.
fn git_dir_of(rc: i32, said: &str, root: &Path) -> Result<PathBuf, String> {
    let out = strip(said);
    if rc == 0 && !out.is_empty() {
        return Ok(PathBuf::from(out));
    }
    l7r_base::layout::common_dir(root)
        .ok_or_else(|| format!("{} is no git tree: {out}", root.display()))
}

// Whether `key` holds more than blanks in the root's environment. `ARBITER_OK` is not read here: a blank value of it counts as
// set.
fn set(root: &Rooted, key: &str) -> bool {
    !strip(&root.var(key)).is_empty()
}

// The process's exit code, or minus the signal that ended it.
fn code_of(status: std::process::ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| -status.signal().unwrap_or(0))
}

fn decode(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec())
        .map_err(|e| format!("UnicodeDecodeError: 'utf-8' codec can't decode the output: {e}"))
}

fn spawn_error(program: &str, e: &std::io::Error) -> String {
    format!("FileNotFoundError: {e}: '{program}'")
}

// The first pass's refusals, a row each, joined for `Every refusal:`. A row's own further lines are indented deeper than the
// rows: the lane's attribution (`lane_base/src/attribute.rs`) reads each line at the rows' indent as a refusal of its own, and
// the later lines of one would name no change.
fn rows(rows: &[String]) -> String {
    rows.iter()
        .map(|r| r.replace('\n', "\n    "))
        .collect::<Vec<_>>()
        .join("\n  ")
}

fn head(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

fn rel_of(root: &Path, d: &Path) -> String {
    d.strip_prefix(root)
        .unwrap_or(d)
        .to_string_lossy()
        .into_owned()
}

// Feature directory `d`'s open tasks: its tasks.md, with its rolled-over `tasks/` parts read in their place (`l7r_records`'s
// `archive::tasks_parts`). The standalone tasks' home has no tasks.md: its tasks' files are its list.
fn tasks_read(d: &Path) -> Result<String, String> {
    let text = if l7r_records::features::lookup::is_home_dir(d) {
        String::new()
    } else {
        py_read(&d.join("tasks.md"))?
    };
    // and its tasks that are files of their own (498 T07)
    let files = l7r_records::features::task_view::of_dir(d);
    let lists = if l7r_records::features::archive::tasks_parts::listed(&text).is_empty() {
        text
    } else {
        l7r_records::features::archive::tasks_parts::full(d)
    };
    Ok(l7r_records::features::tasks::joined(
        &lists,
        &l7r_records::features::task_view::lines(&files, true),
    ))
}

// A file's text, which must be UTF-8, with every line ending as `\n`.
fn py_read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

// The run recorded in the usage log of the working directory's repository.
fn record(cwd: &Path, code: i32) {
    l7r_base::usage::record(cwd, USAGE_LOG_TOOL, "check", l7r_base::usage::exited(code));
}

fn reply(code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

// The reply of a landing that could not go on: the error after a `Traceback` line, exit 1, no run recorded.
fn raised(why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("Traceback (most recent call last):\n  l7r-gate land\n{why}\n"),
        code: 1,
    }
}

// The gate tree's `scripts/`: `L7R_GATE_TREE`'s, which `l7r-gate.sh` sets, else the root's.
fn scripts_of(root: &Path) -> PathBuf {
    std::env::var_os("L7R_GATE_TREE")
        .map_or(root.to_path_buf(), PathBuf::from)
        .join("scripts")
}

fn print_line(line: &str) {
    println!("{line}");
}

// The reply of a run: its exit code recorded, or its error said.
#[must_use]
pub fn finish(done: Result<i32, String>, cwd: &Path) -> Reply {
    match done {
        Ok(code) => {
            record(cwd, code);
            reply(code)
        }
        Err(why) => raised(&why),
    }
}

// `l7r-gate land <feature> "<T1 [T2 ...]>"` (the note from `$LAND_NOTE`) and `l7r-gate land --stop`. The landing prints as it
// goes, so the reply carries only its exit code, or its error. `cwd` is the process's working directory, where the run is
// recorded.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_held(args, cwd, &NoHold)
}

// [`cli`], a hand landing placing and lifting the lane's hold through `hold` ([`route`]): the binary's.
#[must_use]
pub fn cli_held(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Reply {
    let done = if args == ["--stop"] {
        stop::stop(
            &l7r_gate_task_base::place::repo_root(cwd),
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

// `T=`'s task ids, split on commas and whitespace: the one reading every use of the list takes, so `T="T1,T2"` is two tasks
// everywhere.
fn task_ids(t: &str) -> Vec<String> {
    l7r_base::py_text::split(&t.replace(',', " "))
        .into_iter()
        .map(str::to_owned)
        .collect()
}

// [`main_held`] with no hold to place: a test's.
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

// The landing's two doors: where a tree's scripts are, and the TERM handler's install.
type Doors<'a> = (&'a dyn Fn(&Path) -> PathBuf, &'a dyn Fn());

// The arguments, the note and the feature checked, then the landing - a hand landing's under its own hold.
pub fn main_held(
    args: &[String],
    cwd: &Path,
    note: &str,
    (scripts, catch_term): Doors<'_>,
    base: &Rooted,
    hold: &dyn HandHold,
) -> Result<i32, String> {
    let tasks = args.get(1).map_or_else(Vec::new, |t| task_ids(t));
    // An empty `T=` is a lane batch whose every hand-in completes no task: its work lands and nothing is ticked. It is taken only
    // under `L7R_LANE_BATCH` in the lane's tree (the route below); anywhere else it is the usage refusal
    // PROCESS: LANDING_ONLY_IN_LANE.tickless_in_lane_alone
    let tickless = tasks.is_empty() && !strip(&base.var("L7R_LANE_BATCH")).is_empty();
    if args.len() != 2 || (tasks.is_empty() && !tickless) {
        eprintln!("{USAGE}");
        return Ok(2);
    }
    // from here on a stopped landing stops the runs it started
    catch_term();
    // from here every exit is a landing's, refused or not, and writes an `end` line
    let began = std::time::SystemTime::now();
    let root = base.at(l7r_gate_task_base::place::repo_root(cwd));
    let refused = |code: i32| {
        let make = run_target(Path::new("/proc"), std::process::id());
        // filed in the first feature `F=` names, since it may name several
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
        let Some(d) = l7r_gate_task_base::place::spec_dir(&root, &feature)
            .filter(|d| l7r_records::features::spec_dir::has_tasks(d))
        else {
            eprintln!(
                "land: no single feature {feature} with a tasks.md under {}",
                root.display()
            );
            return refused(2);
        };
        found.push((feature, own, d));
    }
    // only the lane's tree lands ([`route`]), but by the recorded escape
    // PROCESS: LANDING_ONLY_IN_LANE.lane_tree_only
    match route::rule(&root, &found[0].0, &tasks) {
        route::Route::Lane => {}
        // PROCESS: LANDING_ONLY_IN_LANE.tickless_in_lane_alone
        route::Route::Escaped(_) if tickless => {
            eprintln!("{USAGE}");
            return refused(2);
        }
        route::Route::Escaped(line) => {
            eprintln!("{line}");
            // a hand landing holds the lane itself: placed here where no hold stands, lifted at its end, red or green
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
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
#[cfg(test)]
mod tests;
