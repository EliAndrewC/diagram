// What a builder-tree run reads of the world outside the repository (`Env`), and the words of the programs a handout starts: the clone's
// memory sampler and the `land` doors.

use std::path::PathBuf;

use l7r_base::builder_pool;
use l7r_gate_core::program::{answering, LAND, MEASURE};
use l7r_lane::tiers;

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of the run's world (the hand-in base's two readings, the start base, the pre-warm at a handout and at a release, the runner's brief, a close-out's), each read and tested apart"
)]
#[derive(Clone)]
pub struct Env {
    // The build cache's root (`~/.cache/l7r-cargo-target`).
    pub cache: PathBuf,
    // The pool's cap: the most builders' trees it makes, but for those that stand outside it (`over_cap`).
    pub cap: usize,
    // The builders at once the pool runs at (`builder_queue::builders`: `L7R_BUILDERS`, else the clone's recorded count, else the settled
    // one, lowered to the count the sampler stepped to), written on each line of the pool's log so a report reads the count its window
    // ran at, not the knob at report time.
    pub builders: usize,
    // The light builders at once (`builder_pool::lights`): 0 hands out no light tree.
    pub lights: usize,
    // The time, as the registry writes it.
    pub now: String,
    // The tenths of a second a command waits its turn on the registry before it says so on stderr; it then waits on until the holder
    // lets go, and takes no holder's turn (`turn.rs`).
    pub lock_tries: u32,
    // `DISCARD`: the reason a free tree's uncommitted work may go.
    pub discard: String,
    // `REASON`: why a tree is dropped.
    pub reason: String,
    // The seconds a new tree's guard build may take.
    pub guard_secs: String,
    // A warm handout starts the tree's pre-warm (`L7R_PREWARM` not `0`).
    pub prewarm: bool,
    // A release starts the freed tree's pre-warm too, while it is idle (`L7R_PREWARM_IDLE` not `0`, and `prewarm`).
    pub prewarm_idle: bool,
    // The program and arguments that start the clone's memory sampler where none runs; empty for none (`L7R_SAMPLER=0`).
    pub sampler: Vec<String>,
    // `L7R_LANE_TREE`: the lane's tree, a path or a name (`lane_path`); empty for the layout's own.
    pub lane_tree: String,
    // The program and arguments that apply a done commit onto a handed-out tree uncommitted - the gate binary's `land --carry
    // --no-commit`, given `""` and the sha, run in the tree; empty where the binary is not known.
    pub apply: Vec<String>,
    // The clone's `hand-in-base` is not `clone` (`l7r_lane::tiers::hand_in_base`; `staged` counts too): a handout is refused while the
    // clone's HEAD holds commits its hand-in's base lacks, but at `staged` with a `develop` start (`settled.rs`), and a done commit is
    // carried once `origin/main` holds it.
    pub origin: bool,
    // The hand-in base is `staged`: the clone files onto `staging` (`make file-staged`), so its commits are counted against `staging`,
    // not `origin/main`, and the brief reads `staging`'s tasks.
    pub staged: bool,
    // The start base is `develop` (`l7r_lane::tiers::start_base`): a handout with no `at=` stands at `develop`'s tip, or at `staging`'s
    // where `start.rs` gives a reason, asking nothing of main (`base.rs`).
    pub develop: bool,
    // The gate binary's `land`, whose doors a handout runs (`base.rs`, `keep.rs`); empty where the binary is not known.
    pub land: Vec<String>,
    // Why the clone's knobs hand no tree out ([`knobs`]), a line; empty where they hand one out.
    pub knobs: String,
    // The shared tools' directory (`L7R_TOOLS_DIR`, else `~/.cache/l7r-tools`; `scripts/hooks/lib/tool-source.sh`): a freed tree is
    // parked at its good build's commit where the tools are on for this clone (`park.rs`).
    pub tools: PathBuf,
    // `SCHED_OK`: the ground on which `make builder-brief` departs from the scheduling policy's pick.
    pub sched: String,
    // `BUILT_OK`: the ground on which `make builder-brief` briefs a task whose own line names standing evidence that it is already built
    // (`builder_brief/built.rs`).
    pub built: String,
    // `WAITS`: the tasks `make builder-brief` says its tasks wait on, read beside a queue entry's `waits=` where the tree starts
    // ([`l7r_queue::builder_queue::staging_start::staging_start_waiting`]): a task with no queue entry has no other place to name its
    // wait. Taken as written: the rule reads each task id in it.
    pub waits: String,
    // `REPAIR_HAND_OK`: the ground on which `make builder-brief` briefs by hand a repair the lane's runner owns.
    pub repair_hand: String,
    // The brief runs under the lane's runner (its marker `L7R_LANE_AGENT` set): the runner's own dispatch.
    pub lane_agent: bool,
    // The brief is a close-out's fix round (`builder_brief/close_out.rs`), set by the brief alone once it is checked: its handout passes
    // the builder count as the runner's does.
    pub close_out: bool,
    // The session the brief is asked from (`CLAUDE_CODE_SESSION_ID`), whose live builders a hand brief may not brief over.
    pub session: String,
    // Claude Code's config directory (`CLAUDE_CONFIG_DIR`, else `~/.claude`), where that session's agents are kept.
    pub config: PathBuf,
    // `RELEASE_OK`: the ground on which `make builder-tree-release` frees a tree whose builder reads as at work there (`occupied.rs`).
    pub release_ok: String,
    // `HOLDER_OK`: the ground on which `make builder-brief` briefs a tree a live builder of the session holds.
    pub holder_ok: String,
    // The container's cgroup directory (`/sys/fs/cgroup`), whose process slots a new tree's handout reads (`pids.rs`).
    pub cgroup: PathBuf,
    // `/proc`: the commands the process slots' refusal names, and the processes that tell whether a builder still lives.
    pub proc: PathBuf,
}

impl Env {
    #[must_use]
    pub fn live() -> Self {
        Self::at(&std::env::current_dir().unwrap_or_default())
    }

    // [`Env::live`] read from the clone at `cwd`, so a test names its own directory.
    #[must_use]
    pub fn at(cwd: &std::path::Path) -> Self {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        // a git that could not name the clone's common directory hands out no tree, saying why: read as no repository, it would
        // hand one out on the defaults
        let (origin, develop, knobs, staged) = match crate::common_text(cwd) {
            Ok(common) => {
                let (origin, develop, knobs) = knobs(&common, &var(builder_pool::HAND_IN_BASE));
                (origin, develop, knobs, staged(&common))
            }
            Err(why) => (
                true,
                false,
                format!("the clone's switches cannot be read: {why}"),
                false,
            ),
        };
        let or = |n: &str, d: &str| {
            Some(var(n))
                .filter(|v| !v.is_empty())
                .unwrap_or(d.to_owned())
        };
        Self {
            cache: PathBuf::from(or(
                "L7R_BUILDER_CACHE",
                &format!("{}/.cache/l7r-cargo-target", var("HOME")),
            )),
            // the clone's recorded count (make builders-set) plus its spare trees, the environment over both
            cap: builder_pool::cap(
                &var("L7R_BUILDER_POOL"),
                l7r_lane::tiers::builders_at(cwd),
                l7r_lane::tiers::tree_spare_at(cwd),
            ),
            builders: l7r_queue::builder_queue::builders(Some(cwd)),
            lights: builder_pool::lights(),
            now: crate::utc_text(crate::now_secs()),
            lock_tries: 100,
            discard: var("DISCARD"),
            reason: var("REASON"),
            // GUESS: a cold guard build took 19 s with every core busy; thirty minutes is past any load seen
            guard_secs: or("L7R_BUILDER_GUARD_SECS", "1800"),
            prewarm: var("L7R_PREWARM") != "0",
            prewarm_idle: var("L7R_PREWARM_IDLE") != "0",
            sampler: sampler_words(std::env::current_exe().ok(), &var("L7R_SAMPLER")),
            lane_tree: var("L7R_LANE_TREE"),
            apply: apply_words(std::env::current_exe().ok()),
            land: land_words(std::env::current_exe().ok()),
            origin,
            staged,
            develop,
            knobs,
            sched: var("SCHED_OK"),
            built: var("BUILT_OK"),
            waits: var("WAITS"),
            repair_hand: var("REPAIR_HAND_OK"),
            lane_agent: l7r_lane::lane_wake::agent::started_by(Some(&var(
                l7r_lane::lane_wake::agent::ENV,
            ))),
            session: var("CLAUDE_CODE_SESSION_ID"),
            config: PathBuf::from(or("CLAUDE_CONFIG_DIR", &format!("{}/.claude", var("HOME")))),
            holder_ok: var("HOLDER_OK"),
            close_out: false,
            release_ok: var("RELEASE_OK"),
            cgroup: PathBuf::from("/sys/fs/cgroup"),
            proc: PathBuf::from("/proc"),
            tools: PathBuf::from(or(
                "L7R_TOOLS_DIR",
                &format!("{}/.cache/l7r-tools", var("HOME")),
            )),
        }
    }
}

// What the clone's knobs say to a handout, read from the switch record of the clone whose git common directory is `common` ("" outside a
// repository: the defaults). First, [`Env::origin`]: true at every hand-in base but `clone`, and at a value the reader refuses, the
// stricter reading. Then whether the start base is `develop`. Last, why no tree is handed out, empty where one is: a `HAND_IN_BASE=`
// still given in the environment (`var`), refused naming `make tiers`, or a start base the reader refuses.
pub(super) fn knobs(common: &str, var: &str) -> (bool, bool, String) {
    if common.is_empty() {
        return (true, false, String::new());
    }
    let common = std::path::Path::new(common);
    let origin = tiers::hand_in_base(common) != Ok(builder_pool::Base::Clone);
    let start = tiers::start_base(common);
    let develop = start == Ok(tiers::Start::Develop);
    let held = tiers::env_refusal(Some(var)).or_else(|| start.err());
    (origin, develop, held.unwrap_or_default())
}

// Whether the clone whose git common directory is `common` ("" outside a repository) hands in at `staged`.
pub fn staged(common: &str) -> bool {
    !common.is_empty()
        && tiers::hand_in_base(std::path::Path::new(common)) == Ok(builder_pool::Base::Staged)
}

// The words that ask for the clone's sampler: `measure sampler start` of the program that answers it for the gate binary `exe`
// (`l7r_gate_core::program`); none where the knob (`L7R_SAMPLER`) is `0` or the binary is not known. Apart from [`Env::live`] so each
// case is a test's, whatever the environment a run of the tests has.
pub(super) fn sampler_words(exe: Option<PathBuf>, knob: &str) -> Vec<String> {
    let Some(exe) = exe.filter(|_| knob != "0") else {
        return Vec::new();
    };
    [
        &answering(&exe, MEASURE).to_string_lossy(),
        "measure",
        "sampler",
        "start",
    ]
    .map(str::to_owned)
    .to_vec()
}

// The words that run `land`'s doors for the gate binary `exe`, as [`sampler_words`] finds the program; none where it is not known.
pub(super) fn land_words(exe: Option<PathBuf>) -> Vec<String> {
    exe.map(|exe| {
        [&answering(&exe, LAND).to_string_lossy(), "land"]
            .map(str::to_owned)
            .to_vec()
    })
    .unwrap_or_default()
}

// The words that apply a done commit onto a tree uncommitted: [`land_words`] with `--carry --no-commit`; none where the binary is not
// known.
pub(super) fn apply_words(exe: Option<PathBuf>) -> Vec<String> {
    let mut words = land_words(exe);
    if !words.is_empty() {
        words.extend(["--carry", "--no-commit"].map(str::to_owned));
    }
    words
}
