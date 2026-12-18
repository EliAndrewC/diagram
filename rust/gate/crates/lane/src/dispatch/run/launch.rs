// A LAUNCH THAT STARTED NO BUILDER (477 T613): the run list's dispatch ([`super::next`], [`super::resume`]) runs `make
// builder-brief`, which takes a pool tree for the task, and then launches its builder there (`super::super::alone::start`). Where
// the launch failed - the start itself, or a live builder the runner launched still working the tree - the tree stayed held by
// the task with no process in it and no report, and the walk passed the task over as in flight: 485 T147 held b1 from 08:25:58Z
// on 2026-12-16 (its launch refused for 477 T586's builder, handed in but still running there) until the watchdog named it and
// the session briefed it by hand. Now the dispatch's refusal names its STEP ([`BRIEF`] or [`LAUNCH`]), the launch is TRIED ONCE
// MORE, and a launch that still starts nothing FREES THE TREE its brief took, by `make builder-tree-release`'s own command
// ([`release`]), so the next sweep picks the task again; its lane line says so. A tree the task held before the brief (a fix-up
// or a hand brief of it, 477 T556's r530) and a resume's (it holds the task's work, 477 T522) are kept, and said kept.
//
// AND ONE A LIVE BUILDER WORKS UNDER THIS VERY HOLD (489 T60, [`own_hold`]): another path took the tree for the same task while this
// brief ran, so the hold is that builder's - on 2026-12-18 at 15:10:33Z r621's second dispatch, refused for the first's builder
// (launched 15:10:33Z, the hold taken 15:10:18Z), freed b2 under it; its first edit was refused and the tree stood open to another
// handout until it was held again by hand. A builder launched BEFORE the hold began is an earlier holder's, lingering past its
// hand-in (485 T147's b1, above), and its tree is released as before.
//
// LABELS: the one retry at once, with no wait, is the task's own (the GM's words through 477 T613); the release's `RELEASE_OK`
// ground is a DECISION (unmeasured): the builder `make builder-tree-release` reads as at work there is another task's, whose own
// hold its hand-in already gave up; "taken by this brief" is read as no hold on that tree before the brief, a DECISION.

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_shared::lane_wake::agent;

use super::super::alone::Unstarted;
use super::super::builder::SHELL;

// The step a run-list dispatch stopped at: its brief refused.
pub const BRIEF: &str = "brief";
// The step a run-list dispatch stopped at: its brief took a tree, its builder's launch started nothing, twice.
pub const LAUNCH: &str = "launch";
// How many times a launch is tried before its tree is released: 477 T613's "retries it once".
// PROCESS: NONE
pub const TRIES: u32 = 2;
// The ground the release gives for freeing a tree a builder may still stand in (`RELEASE_OK`).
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
    // A refused brief's, its words `why`.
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

// Whether the launch `u` into `tree` was refused for a live builder that works there under the hold standing now in `common`'s pool:
// launched no earlier than that hold began (both `utc` stamps of one form). A tree no task holds has no hold to keep.
#[must_use]
pub fn own_hold(common: &Path, tree: &Path, u: &Unstarted) -> bool {
    let Unstarted::Worked(_, at) = u else {
        return false;
    };
    l7r_shared::builder_pool::read(common)
        .iter()
        .any(|t| t.tree == tree && !t.free() && *at >= t.since)
}

// Why the tree a launch that started nothing ran in is kept, where it is: a resume's (`resume`) holds its task's work, one its task
// held before the brief (`before`) is another launch's or a hand brief's, and one a live builder works under this hold (`own`,
// [`own_hold`]) is that builder's; none where this brief took it.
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
    l7r_shared::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .map(|t| t.tree)
        .collect()
}

// THE LAUNCH'S END (the module's doc): the two failed launches `(first, second)` into `tree`, which the brief's block `block` named;
// the tree released where `ours` (taken by this brief, not a resume) by [`release`], else kept, and said.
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
        None => match release(common, env, &hand) {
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

// The tasks (comma-joined) and feature holding `tree` in `common`'s pool, else the block's marker's.
fn holder(common: &Path, block: &str, tree: &Path) -> (String, String) {
    l7r_shared::builder_pool::read(common)
        .into_iter()
        .find(|t| t.tree == tree && !t.tasks.is_empty())
        .map(|t| (t.tasks.join(","), t.feature))
        .or_else(|| l7r_shared::builder_brief::parse(block).map(|m| (m.task, m.feature)))
        .unwrap_or_default()
}

// `hand` (`make builder-tree-release T= F=`) run with [`GROUND`] as its `RELEASE_OK` under the shell (`env`'s [`SHELL`], else `sh`)
// in the coordinator's tree of `common`, as the brief was run (`super::super::builder::brief_as`).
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
        .arg(format!("{hand} RELEASE_OK=\"{GROUND}\""))
        .current_dir(l7r_shared::layout::Layout::from_common(common).coordinator())
        .stdin(Stdio::null())
        .env_remove(agent::ENV)
        .process_group(0);
    for k in crate::runner::run::STRIPPED {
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
