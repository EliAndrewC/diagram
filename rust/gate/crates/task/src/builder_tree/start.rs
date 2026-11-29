//! WHERE A HANDOUT STARTS, and the take's small steps beside it (split from `builder_tree.rs`, at the file-scale bar with 461
//! T155): the clone's HEAD or, for a batch's fix-up, the commit its ref names ([`Start`], [`start_of`], [`cold_at`]); and the trees
//! whose tasks landed, freed before a handout ([`freed_landed`]).

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Tree;

use super::{git, landed, note, refused, text, Env, Pool};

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
}

/// The start `at` asks: for none, `develop`'s tip where the knob says so, else the clone's HEAD; else the commit that ref names (a
/// fix-up's batch, whatever the knob says), or the refusal where it names none.
pub(super) fn start_of(p: &Pool, at: Option<&str>, env: &Env) -> Result<Start, Reply> {
    let Some(name) = at else {
        if env.develop {
            return super::base::develop_tip(p)
                .map_err(refused)
                .map(|sha| Start {
                    sha,
                    name: "develop's tip".to_owned(),
                    builds: true,
                    develop: true,
                });
        }
        return Ok(Start {
            sha: p.head.clone(),
            name: "the clone's HEAD".to_owned(),
            builds: true,
            develop: false,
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
        name: if name.starts_with("refs/l7r/batch/") {
            format!("{name}, the batch as the lane carried it")
        } else {
            format!("{name}'s tip")
        },
        builds: false,
        develop: false,
    })
}

/// Each tree of `trees` whose every holding task has landed, freed: what is said of them.
pub(super) fn freed_landed(p: &Pool, trees: &mut [Tree], env: &Env) -> String {
    let mut notes = String::new();
    for t in trees {
        if landed(p, t) {
            let _ = writeln!(
                notes,
                "builder-tree: {} was held by {}, which has landed: free",
                t.tree.display(),
                t.holder()
            );
            note(p, env, "landed", &t.tree, &t.holder());
            notes.push_str(&super::unended_fixes(p, &t.tree));
            super::base::unbase(p, &t.feature, &t.tasks);
            t.feature.clear();
            t.tasks.clear();
            t.since.clone_from(&env.now);
        }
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
