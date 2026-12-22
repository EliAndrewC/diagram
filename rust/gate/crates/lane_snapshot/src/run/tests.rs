// The batch run on a scratch world (feature 461 T14): the main checkout, a bare `origin`, the coordinator's tree (the clone) and the
// lane's tree under its `.worktrees/` in the pool's registry (476 T35) and two pool trees, the landing a stand-in `make land` in the
// clone's own Makefile that pushes and, as the real one does, ticks nothing (TASK_TICK_BRANCH.landing_ticks_nothing). What the run
// decides is tested beside the code on descriptions held in memory (feature 491, plan D1, D4); here stand the tests kept end to end
// and those not yet rewritten, each with its reason in `specs/491-fast-tests/plan/map-runner-run.tsv`. `l7r_gate_lane_batch` runs these
// files too (its `whole_run`), for the run they drive is its own: so they name every crate in full, never by `crate::`.

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_base::builder_pool::{self, Tree};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put, scratch};
use serde_json::{json, Value};

use super::{resume, step, Lane};
use l7r_gate_lane_base::log::{self, Batch};
use l7r_gate_lane_base::repairs;

mod world;

use world::*;

struct World {
    dir: TempDir,
    // The coordinator's tree, on `main`: where a test writes the clone's files (specs, rulings, the switch record) and commits and
    // pushes them, as the session does in the develop branch layout (476 T35).
    clone: PathBuf,
    // The main checkout, holding the git common directory, detached once the world is made; the trees under its `.worktrees/`.
    checkout: PathBuf,
    common: PathBuf,
}

impl World {
    // The lane's tree, `<checkout>/.worktrees/land`, where the pool's registry names it (476 T35).
    fn land(&self) -> PathBuf {
        self.checkout.join(l7r_base::layout::WORKTREES).join("land")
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
        let message = format!("{feature} {task}: work");
        git(&tree, &["commit", "-qm", &message]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        // a bundle's tasks (`T01,T02`) each kept under a ref, another feature's (`462:T02`, 464 T129) under its own feature's
        for t in task.split(',') {
            let (f, t) = l7r_base::names::own(feature, t);
            git(
                &self.clone,
                &["update-ref", &format!("refs/l7r/done/{f}-{t}"), &sha],
            );
        }
        let line = json!({"utc": "2026-11-28T00:00:01Z", "event": "done", "handed_in": true, "detail": format!("{feature} {task}"), "commit": sha});
        let log = self.common.join(l7r_base::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(&log, text).unwrap();
        sha
    }

    fn lane(&self) -> Vec<Value> {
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
            &["for-each-ref", "--format=%(refname)", "refs/l7r/done/"],
        )
    }

    fn origin_holds(&self, rel: &str) -> String {
        git(&self.clone, &["fetch", "-q", "origin"]);
        git(&self.clone, &["show", &format!("origin/main:{rel}")])
    }
}

// The tests' lane environment: nothing set but the stream's reading (`stream::KNOB`, 468 T18), a day apart, so a test's gate is
// read at its end alone however slowly it runs (485 T143, repair r569). WHY: at the default 5 s a loaded batch gate's reading fell
// between a stand-in landing's gap and its Phase line, owed the fix-up early and turned three fix-up tests red (check-2896); the
// stream's own tests set their knob.
fn quiet_env(name: &str) -> Option<String> {
    (name == super::stream::KNOB).then(|| "86400".to_owned())
}

fn now() -> f64 {
    1000.0
}

// A [`Lane::moved`] of its own for a lane no test reads it of: nothing is handed a build's id (`quiet_env`), so nothing sets it.
fn unmoved() -> &'static std::cell::RefCell<Option<l7r_gate_lane_batch::built::Moved>> {
    Box::leak(Box::default())
}

fn lane_of(w: &World) -> Lane<'_> {
    Lane {
        common: &w.common,
        now: &now,
        env: &quiet_env,
        moved: unmoved(),
    }
}

fn open(w: &World) -> Batch {
    log::batches(&w.lane()).pop().filter(Batch::open).unwrap()
}

mod end_to_end;
mod fixup;
mod outrun;
mod snapshot;
mod stream;
