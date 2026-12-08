//! WHERE A HANDOUT STARTS, and the take's small steps beside it (split from `builder_tree.rs`, at the file-scale bar with 461
//! T155): the clone's HEAD or, for a batch's fix-up, the commit its ref names ([`Start`], [`start_of`], [`cold_at`]); and the trees
//! whose tasks landed, named and left held at a handout ([`landed_held`], 468 T172).
//!
//! AT `staging`'S TIP (468 T49, 470 T34): at start-base `develop`, a `[blocking]` task, or one whose line names a commit or a task's
//! done commit `staging` holds and `develop` lacks, starts at `staging`'s tip ([`staging_start_waiting`]), main taken in first
//! as at `develop` (`base.rs`). The rule is the shared crate's (`l7r_shared::builder_queue::staging_start`, moved there by 468
//! T186), so the ranking passes over a task whose line `develop` lacks only where its tree would start at `develop`.

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Tree;

use super::{git, landed, refused, text, Env, Pool};

/// Where a handout starts: the clone's HEAD, `develop`'s tip at `start-base` = `develop` (461 T134), or for a batch's fix-up the
/// commit its ref names (461 T155).
pub(super) struct Start {
    /// The commit.
    pub sha: String,
    /// As a line names it: `the clone's HEAD`, or the ref with what it is.
    pub name: String,
    /// The handout builds on its tasks' done commits not yet carried ([`crate::builder_done::build_on`]): never at a batch's ref.
    pub builds: bool,
    /// At `develop`'s tip, main taken into `staging` and the tree's own base made there once held (`base.rs`).
    pub develop: bool,
    /// At `staging`'s tip in its place, and why ([`staging_start_waiting`], 468 T49): main taken in first, the tree brought to
    /// the tip that then stands (`base.rs`).
    pub staging: Option<String>,
}

/// The refs a batch's fix-up is handed out at (461 T155).
pub(super) const BATCH: &str = "refs/l7r/batch/";

/// `staging`'s branch.
pub(super) const STAGING: &str = "refs/heads/staging";

/// Why a handout of `tasks` starts at `staging`'s tip (the module's doc): the shared rule the ranking asks too (468 T186), with
/// a brief's `WAITS=` beside a queue entry's `waits=` (477 T169).
pub(crate) use l7r_shared::builder_queue::staging_start::staging_start_waiting;

/// The start `at` asks for `tasks` of `feature`: for none, `develop`'s tip where the knob says so - `staging`'s where
/// [`staging_start_waiting`] gives a reason (the brief's `WAITS=` read too) - else the clone's HEAD; else the commit that ref names
/// (a fix-up's batch, whatever the knob says), or the refusal where it names none.
pub(super) fn start_of(
    p: &Pool,
    at: Option<&str>,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Result<Start, Reply> {
    let Some(name) = at else {
        if env.develop {
            let sha = super::base::develop_tip(p).map_err(refused)?;
            let Some(why) = staging_start_waiting(&p.clone, feature, tasks, &env.waits) else {
                return Ok(Start {
                    sha,
                    name: "develop's tip".to_owned(),
                    builds: true,
                    develop: true,
                    staging: None,
                });
            };
            return Ok(Start {
                sha: super::base::staging_tip(p).map_err(refused)?,
                name: "staging's tip".to_owned(),
                builds: true,
                develop: true,
                staging: Some(why),
            });
        }
        return Ok(Start {
            sha: p.head.clone(),
            name: "the clone's HEAD".to_owned(),
            builds: true,
            develop: false,
            staging: None,
        });
    };
    let commit = format!("{name}^{{commit}}");
    let (code, out) = git(&p.clone, &["rev-parse", "-q", "--verify", &commit]);
    if code != Some(0) {
        return Err(refused(format!("builder-tree: refused - no tree handed out: {name} names no commit in {} - the batch it kept has ended or was never kept (make lane says where the lane stands)\n", p.clone.display())));
    }
    Ok(Start {
        sha: text(&out),
        // a fix-up's batch, or (464 T03) `staging`, where a staged integrate repair's handout stands
        name: if name.starts_with(BATCH) {
            format!("{name}, the batch as the lane carried it")
        } else {
            format!("{name}'s tip")
        },
        builds: false,
        develop: false,
        staging: None,
    })
}

/// Each tree of `trees` whose every holding task has landed (ticked), named with its release and LEFT HELD (468 T172): a ticked
/// task's builder may still be working - a repair or `ALREADY_BUILT` builder whose task the lane, a hand or a moot tick ticked
/// under it - and its `make builder-done` needs the tree, so only that or `make builder-tree-release` frees it (`pushed.rs`).
pub(super) fn landed_held(p: &Pool, trees: &[Tree]) -> String {
    let mut notes = String::new();
    for t in trees.iter().filter(|t| landed(p, t)) {
        let _ = writeln!(
            notes,
            "builder-tree: {} is held by {}, whose tasks are all ticked: left held - its builder's make builder-done frees it, or make builder-tree-release T={} F={} once that builder has ended",
            t.tree.display(),
            t.holder(),
            t.tasks.join(","),
            t.feature
        );
    }
    notes
}

/// A cold handout of a batch's fix-up (461 T155): the new tree, made at the clone's HEAD, brought to the batch's commit.
pub(super) fn cold_at(mut cold: Reply, start: &Start) -> Reply {
    if cold.code == 0 {
        let tree = PathBuf::from(cold.stdout.trim());
        git(&tree, &["checkout", "-q", "-f", "--detach", &start.sha]);
        let _ = writeln!(
            cold.stderr,
            "builder-tree: it stands at {} ({})",
            start.name,
            start.sha.get(..10).unwrap_or(&start.sha)
        );
    }
    cold
}
