// The batch run on a scratch world: the main checkout, a bare `origin`, the coordinator's tree (the clone) and the lane's tree
// under its `.worktrees/` in the pool's registry and two pool trees, the landing a stand-in `make land` in the clone's own Makefile
// that pushes and, as the real one does, ticks nothing (TASK_TICK_BRANCH.landing_ticks_nothing). What the run decides is tested
// beside the code on descriptions held in memory; here stand the tests that need a repository. `karo_gate_lane_batch` runs these
// files too (its `whole_run`), for the run they drive is its own: so they name every crate in full, never by `crate::`.

use std::fmt::Write as _;
use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::{resume, step, Lane};
use karo_gate_lane_base::log::{self, Batch};
use karo_gate_lane_base::repairs;

pub(super) mod world;

use world::*;

pub(super) struct World {
    dir: TempDir,
    // The coordinator's tree, on `main`: where a test writes the clone's files (specs, rulings, the switch record) and commits and
    // pushes them, as the session does in the develop branch layout.
    pub(super) clone: PathBuf,
    // The main checkout, holding the git common directory, detached once the world is made; the trees under its `.worktrees/`.
    checkout: PathBuf,
    pub(super) common: PathBuf,
    // what the world's git is answered by, put back by its drop
    _ground: Box<dyn std::any::Any>,
}

impl World {
    // The lane's tree, `<checkout>/.worktrees/land`, where the pool's registry names it.
    fn land(&self) -> PathBuf {
        self.checkout
            .join(karo_text::layout::WORKTREES)
            .join("land")
    }

    // A builder's hand-in of `task` from a pool tree of its own on `origin/main`: `file` written, committed, kept under its done ref
    // and on the pool's log as `make builder-done` keeps it.
    fn hand_in(&self, feature: &str, task: &str, file: &str, text: &str) -> String {
        let tree = self.dir.path().join(format!("b-{task}-{file}"));
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                "origin/main",
            ],
        );
        put(&tree, file, text);
        git(&tree, &["add", "-A"]);
        let message = format!("{feature} {task}: work on {file}");
        git(&tree, &["commit", "-qm", &message]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        // a bundle's tasks (`T01,T02`) each kept under a ref, another feature's (`462:T02`) under its own feature's
        for t in task.split(',') {
            let (f, t) = karo_text::names::own(feature, t);
            git(
                &self.clone,
                &["update-ref", &format!("refs/karo/done/{f}-{t}"), &sha],
            );
        }
        let line = json!({"utc": "2026-11-28T00:00:01Z", "event": "done", "handed_in": true, "detail": format!("{feature} {task}"), "commit": sha});
        let log = self.common.join(karo_text::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(&log, text).unwrap();
        sha
    }

    pub(super) fn lane(&self) -> Vec<Value> {
        log::read(&self.common).to_vec()
    }

    fn events(&self) -> Vec<String> {
        self.lane()
            .iter()
            .map(|l| l["event"].as_str().unwrap().to_owned())
            .collect()
    }

    fn refs(&self) -> String {
        git(
            &self.clone,
            &["for-each-ref", "--format=%(refname)", "refs/karo/done/"],
        )
    }

    fn origin_holds(&self, rel: &str) -> String {
        git(&self.clone, &["fetch", "-q", "origin"]);
        git(&self.clone, &["show", &format!("origin/main:{rel}")])
    }
}

// The tests' lane environment: nothing set but the stream's reading (`stream::KNOB`), a day apart, so a test's gate is read at its
// end alone however slowly it runs. At the default of 5 seconds, a reading on a loaded machine can fall between a stand-in
// landing's gap and its Phase line, which owes the fix-up early and turns the test red. The stream's own tests set their knob.
fn quiet_env(name: &str) -> Option<String> {
    (name == super::stream::KNOB).then(|| "86400".to_owned())
}

fn now() -> f64 {
    1000.0
}

// A [`Lane::moved`] of its own for a lane no test reads it of: nothing is handed a build's id (`quiet_env`), so nothing sets it.
fn unmoved() -> &'static std::cell::RefCell<Option<karo_gate_lane_batch::built::Moved>> {
    Box::leak(Box::default())
}

pub(super) fn lane_of(w: &World) -> Lane<'_> {
    Lane {
        common: &w.common,
        now: &now,
        env: &quiet_env,
        moved: unmoved(),
    }
}

pub(super) fn open(w: &World) -> Batch {
    log::batches(&w.lane()).pop().filter(Batch::open).unwrap()
}

mod e2e;
mod snapshot;
