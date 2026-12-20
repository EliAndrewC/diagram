// The batch run on a scratch world (feature 461 T14): the main checkout, a bare `origin`, the coordinator's tree (the clone) and the
// lane's tree under its `.worktrees/` in the pool's registry (476 T35) and two pool trees, the landing a stand-in `make land` in the
// clone's own Makefile that pushes and, as the real one does, ticks nothing (TASK_TICK_BRANCH.landing_ticks_nothing). What the run
// decides is tested beside the code on descriptions held in memory (feature 491, plan D1, D4); here stand the tests kept end to end
// and those not yet rewritten, each with its reason in `specs/491-fast-tests/plan/map-runner-run.tsv`.

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_base::builder_pool::{self, Tree};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put, scratch};
use serde_json::{json, Value};

use super::{resume, step, Lane};
use crate::log::{self, Batch};
use crate::repairs;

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
fn unmoved() -> &'static std::cell::RefCell<Option<crate::built::Moved>> {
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

// WHERE THE GATE'S OWN WRITER FILES A CHECK'S LINE IN THE LANE'S TREE (461 T15's closing half): a `Phase` line written through
// `append_row_with` with no task and no feature of its own, under the runner's `SPECIFY_FEATURE` and with a stale `feature.json`
// naming another feature, lands in the log the attribution reads - the registry's lane tree is no pool tree, so no holder files it.
#[test]
fn a_check_s_phase_line_in_the_lane_s_tree_is_filed_where_the_attribution_reads_it() {
    use l7r_base::layout::log_path_in;
    use l7r_queue::guards::event_log_hooks::{append_row_with, now_stamp, phase_row};
    let w = world("lane-run-filed");
    let land = w.land();
    put(&land, "specs/999-other/tasks.md", "- [ ] T01 x\n");
    put(
        &land,
        ".specify/feature.json",
        r#"{"feature_directory": "specs/999-other"}"#,
    );
    let env = |k: &str| (k == "SPECIFY_FEATURE").then(|| "461-x".to_owned());
    let t0 = now_stamp(std::time::SystemTime::now());
    let began = std::time::SystemTime::now();
    let mut row = phase_row(
        "rust",
        "test",
        (began, std::time::SystemTime::now()),
        101,
        "done",
        &land,
    );
    row.insert("crates".into(), json!(["lib/two"]));
    let filed = append_row_with(&land, None, row, &env).unwrap();
    let read = log_path_in(&land, "461-x", &env);
    assert_eq!(filed, read);
    let t1 = now_stamp(std::time::SystemTime::now() + std::time::Duration::from_millis(5));
    let events = log::lines_of(&read);
    let place = crate::place::Place::read(&land, &events);
    let units: Vec<String> = crate::attribute::reds(&events, (&t0, &t1), &place, "")
        .into_iter()
        .map(|r| r.unit)
        .collect();
    assert_eq!(units, ["lib/two test"]);
}

// A stand-in for the lane tree's `scripts/gates/l7r-gate.sh`, committed into the world so the reset keeps it: it "builds" where the
// tree's HEAD is not the one it last built at (a line in `<common>/builds`), or fails as cargo does where `<common>/build-fails`
// exists - its marks in the git common directory, which the reset's `clean` does not reach.
const LAUNCHER: &str = "#!/bin/sh\n\
t=$(cd \"$(dirname \"$0\")/../..\" && pwd)\n\
c=$(git -C \"$t\" rev-parse --path-format=absolute --git-common-dir)\n\
[ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
h=$(git -C \"$t\" rev-parse HEAD)\n\
[ \"$(cat \"$c/built\" 2>/dev/null)\" = \"$h\" ] || { echo \"$h\" > \"$c/built\"; echo \"built $h\" >> \"$c/builds\"; }\n\
echo \"$0\"\n";

impl World {
    // `origin/main` moved by a commit of `file` that no batch carries, as another landing moves it.
    fn origin_moves(&self, file: &str) -> String {
        git(&self.clone, &["fetch", "-q", "origin"]);
        git(&self.clone, &["checkout", "-q", "--detach", "origin/main"]);
        put(&self.clone, file, "moved\n");
        git(&self.clone, &["add", "-A"]);
        git(&self.clone, &["commit", "-qm", "landed elsewhere"]);
        git(&self.clone, &["push", "-q", "origin", "HEAD:main"]);
        git(&self.clone, &["rev-parse", "HEAD"])
    }

    fn builds(&self) -> Vec<String> {
        std::fs::read_to_string(self.common.join("builds"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

#[test]
fn a_reset_with_nothing_to_carry_leaves_the_lane_tree_s_launcher_built_so_the_next_start_builds_nothing(
) {
    let w = world("lane-run-prebuild");
    let script = w.clone.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, LAUNCHER);
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // a batch whose change origin/main already holds, after a landing elsewhere moved it: the reset moves the tree, nothing is carried
    let moved = w.origin_moves("rust/x.rs");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-2", "changes": [one]}),
    )
    .unwrap();
    resume(&l, &open(&w), &[one.clone()]).unwrap();
    assert_eq!(&w.events()[6..], ["batch", "landed", "owed"]);
    assert_eq!(w.builds().last().cloned(), Some(format!("built {moved}")));
    // the next start's own build (461 T51) finds the launcher fresh: no build in a hand-in's foreground
    let tree = builder_pool::read_all(&w.common)[0].tree.clone();
    let before = w.builds().len();
    assert_eq!(
        crate::built::prebuild(&tree.join("scripts/gates/l7r-gate.sh")),
        Ok(())
    );
    assert_eq!(w.builds().len(), before);
    // a build that fails at the reset stops no batch: the carry's own launcher, or the next start, says why
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    w.origin_moves("rust/y.rs");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": [one]}),
    )
    .unwrap();
    resume(&l, &open(&w), &[one]).unwrap();
    assert_eq!(&w.events()[9..], ["batch", "landed", "owed"]);
    assert_eq!(w.builds().len(), before);
}

mod end_to_end;
mod fixup;
mod outrun;
mod snapshot;
mod stream;
mod switch;
