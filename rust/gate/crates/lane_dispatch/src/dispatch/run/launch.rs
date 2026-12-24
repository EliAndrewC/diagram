// A LAUNCH THAT STARTED NO BUILDER: the run list's dispatch ([`super::next`], [`super::resume`]) runs `make builder-brief`, which
// takes a pool tree for the task, and then launches the builder there (`super::super::alone::start`). The launch can fail: the
// start itself, or a live builder the runner launched is still working the tree. Left alone, the tree would stay held with no
// process in it and no report, and the walk would pass the task over as in flight until someone noticed.
//
// So the refusal names the step it stopped at ([`BRIEF`] or [`LAUNCH`]), a failed launch is tried once more, and one that still
// starts nothing frees the tree its brief took, by `make builder-tree-release` ([`release`]), so that the next sweep picks the
// task again. The lane's line says what was done. Three trees are kept, and said to be kept ([`kept`]):
//
// - One the task held before the brief, which is another launch's or a hand brief's.
// - A resume's, which holds the task's work.
// - One a live builder works under this very hold ([`own_hold`]): another path took the tree for the same task while this brief
//   ran, and freeing it would take the tree from under that builder. A builder launched before the hold began is an earlier
//   holder's, lingering past its hand-in, and does not keep the tree.
//
// That a launch is tried again once and at once is a decision that no measurement backs. So is freeing a tree in which `make
// builder-tree-release` still reads a builder at work (`RELEASE_OK`): that builder is another task's, whose own hold ended at its
// hand-in. A tree counts as taken by this brief where nothing held it before.

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_gate_task_base::run_held;
use l7r_lane::lane_wake::agent;

use super::super::alone::Unstarted;
use super::super::builder::SHELL;

// The step a run-list dispatch stopped at: its brief refused.
pub const BRIEF: &str = "brief";
// The step a run-list dispatch stopped at: its brief took a tree, its builder's launch started nothing, twice.
pub const LAUNCH: &str = "launch";
// How many times a launch is tried before its tree is released.
// PROCESS: NONE
pub const TRIES: u32 = 2;
// The reason given for freeing a tree a builder may still stand in (`RELEASE_OK`).
pub const GROUND: &str = "the lane runner's launch into it started no builder, twice (477 T613)";

// Why a run-list dispatch started no builder: the step, its words, and the tree it released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlaunched {
    // [`BRIEF`] or [`LAUNCH`].
    pub step: &'static str,
    // What it said, the release's outcome after a launch's.
    pub why: String,
    // The tree released, where one was.
    pub released: Option<PathBuf>,
}

impl Unlaunched {
    // A refused brief, `why` its words.
    #[must_use]
    pub fn brief(why: String) -> Self {
        Self {
            step: BRIEF,
            why,
            released: None,
        }
    }
}

// The words of one failed launch into `tree`.
#[must_use]
pub fn said(tree: &Path, u: &Unstarted) -> String {
    match u {
        Unstarted::Worked(w, _) => format!("refused: {w}"),
        Unstarted::Failed(why) => format!(
            "its brief took the pool tree {} but the builder did not start ({why})",
            tree.display()
        ),
    }
}

// Whether the launch `u` into `tree` was refused for a live builder that works there under the hold standing now in `common`'s
// pool: one launched no earlier than that hold began (both `utc` stamps have one form). A tree no task holds has no hold to keep.
#[must_use]
pub fn own_hold(common: &Path, tree: &Path, u: &Unstarted) -> bool {
    let Unstarted::Worked(_, at) = u else {
        return false;
    };
    l7r_base::builder_pool::read(common)
        .iter()
        .any(|t| t.tree == tree && !t.free() && *at >= t.since)
}

// Why the tree is kept after a launch that started nothing: `resume`, it holds its task's work; `before`, its task held it before
// the brief; `own`, a live builder works it under this hold ([`own_hold`]). None where this brief took it, so it is released.
#[must_use]
pub fn kept(resume: bool, before: bool, own: bool) -> Option<&'static str> {
    match (resume, before, own) {
        (true, _, _) => Some("a resume's tree holds its task's work"),
        (false, true, _) => Some("its task held it before this brief"),
        (false, false, true) => Some("the live builder there works under this hold"),
        (false, false, false) => None,
    }
}

// The trees `common`'s pool holds for some task now.
#[must_use]
pub fn held(common: &Path) -> Vec<PathBuf> {
    l7r_base::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .map(|t| t.tree)
        .collect()
}

// The end of the two failed launches `(first, second)` into `tree`, which the brief's block `block` named: the tree released by
// [`release`], or kept for the reason `kept` gives, and which of the two said.
#[must_use]
pub fn unlaunched(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (block, tree): (&str, &Path),
    (first, second): (&Unstarted, &Unstarted),
    kept: Option<&str>,
) -> Unlaunched {
    let (a, b) = (said(tree, first), said(tree, second));
    let mut words = vec![a, b];
    words.dedup();
    let tried = format!(
        "{} (the launch tried {TRIES} times)",
        words.join("; tried again: ")
    );
    let (tasks, feature) = holder(common, block, tree);
    let hand = format!("make builder-tree-release T={tasks} F={feature}");
    let (outcome, released) = match kept {
        Some(why) => (format!("the pool tree {} kept: {why}", tree.display()), None),
        None => match release(common, env, &format!("{hand} RELEASE_OK=\"{GROUND}\"")) {
            Ok(()) => (
                format!("the pool tree {} released ({hand}), so the task is picked again", tree.display()),
                Some(tree.to_path_buf()),
            ),
            Err(no) => (
                format!("the pool tree {} still held - its release refused: {no}; free it by hand: {hand} RELEASE_OK=\"<why>\"", tree.display()),
                None,
            ),
        },
    };
    Unlaunched {
        step: LAUNCH,
        why: format!("{tried}; {outcome}"),
        released,
    }
}

// The tasks (comma-joined) and feature holding `tree` in `common`'s pool; where none holds it, those the block's marker names.
fn holder(common: &Path, block: &str, tree: &Path) -> (String, String) {
    l7r_base::builder_pool::read(common)
        .into_iter()
        .find(|t| t.tree == tree && !t.tasks.is_empty())
        .map(|t| (t.tasks.join(","), t.feature))
        .or_else(|| l7r_lane::builder_brief::parse(block).map(|m| (m.task, m.feature)))
        .unwrap_or_default()
}

// Runs `hand` (`make builder-tree-release T= F=`, with a `RELEASE_OK` where one is given) under the shell (`env`'s [`SHELL`],
// else `sh`) in the coordinator's tree of `common`, as the brief was run (`super::super::builder::brief_as`).
//
// # Errors
//
// Its last line of output or error, where it refused or did not start.
pub fn release(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    hand: &str,
) -> Result<(), String> {
    let shell = env(SHELL).unwrap_or_else(|| "sh".to_owned());
    let mut c = Command::new(shell);
    c.arg("-c")
        .arg(hand)
        .current_dir(l7r_base::layout::Layout::from_common(common).coordinator())
        .stdin(Stdio::null())
        .env_remove(agent::ENV)
        .process_group(0);
    for k in crate::ask::STRIPPED {
        c.env_remove(k);
    }
    let out = l7r_gate_core::spawn::output(&mut c).map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let all = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Err(all
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .next_back()
        .unwrap_or("no output")
        .to_owned())
}

// The seconds a look waits for a task's briefing lock, from the runner's environment; unset, `run_held::BRIEFING_WAIT_S`.
pub(super) const BRIEFING_KNOB: &str = "LANE_BRIEFING_WAIT_S";

// The briefing lock of the task `name` (`run_held`), taken by this process for `command` within [`BRIEFING_KNOB`]'s wait.
pub(super) fn briefing(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    name: &str,
    command: &str,
) -> run_held::Briefing {
    let wait = crate::locks::knob(env, BRIEFING_KNOB, run_held::BRIEFING_WAIT_S)
        .unwrap_or(run_held::BRIEFING_WAIT_S);
    run_held::briefing_within(common, name, (std::process::id(), command), wait)
}
