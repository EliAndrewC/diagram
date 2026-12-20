// 494 T49: a run-list builder the session stops (`make run-stop`) goes from its launch to its process ended, its task held, its clean
// tree's release asked, and its end read by the next sweep as the session's stop: no one woken, no resume, no restart review.

use std::path::{Path, PathBuf};

use l7r_gate_core::record::repo::utc_now;
use l7r_lane::lane_wake::launched;
use l7r_lane::pool_hold;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};
use serde_json::Value;

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::{next, sweep, DISPATCHED, ENDED};
use crate::dispatch::PROGRAM;
use crate::log;

// A world whose runner started 900 T01's builder, a stand-in program, the shell beside it answering a tree's release.
struct Flow {
    w: World,
    stub: PathBuf,
    shell: PathBuf,
    // Each release asked, a line each.
    ran: PathBuf,
    pid: u32,
}

impl Flow {
    // The launch, the stand-in builder running `script`.
    fn new(tag: &str, script: &str) -> Self {
        let w = World::new(tag);
        let now = utc_now();
        let by = By {
            why: "the flow of 494 T49",
            who: "test",
            utc: &now,
        };
        set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
        let listed = [("900 T01".to_owned(), None)];
        pool_hold::run::set(&w.common, &listed, ("the flow", &now), (false, 2, 10)).unwrap();
        let (stub, shell) = (w.root.join("claude-stand-in"), w.root.join("shell"));
        let ran = w.root.join("ran");
        l7r_gate_core::write_executable(&stub, script);
        // a shell that answers the release itself and keeps its command
        let script = format!(
            "#!/bin/sh\ncase \"$2\" in make\\ builder-tree-release*) echo \"$2\" >> '{}'; exit 0;; esac\nexec sh -c \"$2\"\n",
            ran.display()
        );
        l7r_gate_core::write_executable(&shell, &script);
        let mut f = Self {
            w,
            stub,
            shell,
            ran,
            pid: 0,
        };
        let cmd = format!("printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={}\\nREPORT to <git common dir>/l7r-reports/900-T01.md\\n'", f.w.tree.display());
        let pick = Some(("900 T01".to_owned(), cmd));
        let made = next(&f.w.common, &|k: &str| f.env(k), &now, pick);
        f.pid = u32::try_from(made.last().unwrap()["pid"].as_u64().unwrap()).unwrap();
        f
    }

    fn env(&self, k: &str) -> Option<String> {
        match k {
            PROGRAM => Some(self.stub.to_string_lossy().into_owned()),
            SHELL => Some(self.shell.to_string_lossy().into_owned()),
            "T" => Some("T01".to_owned()),
            "F" => Some("900".to_owned()),
            "REASON" => Some("the GM set it aside".to_owned()),
            _ => None,
        }
    }

    fn swept(&self) {
        let env = |k: &str| self.env(k);
        let _ = sweep(&self.w.common, &env, &utc_now(), Path::new("/proc"));
    }

    fn moved(&self, m: &str) -> Vec<Value> {
        let lines = log::read(&self.w.common).to_vec();
        lines.into_iter().filter(|l| l["move"] == m).collect()
    }

    fn released(&self) -> String {
        std::fs::read_to_string(&self.ran).unwrap_or_default()
    }
}

const RELEASE: &str = "make builder-tree-release T=T01 F=900\n";

#[test]
fn a_run_list_builder_is_stopped_held_and_never_briefed_again() {
    let f = Flow::new("flow-run-stop", "#!/bin/sh\nexec sleep 30\n");
    let w = &f.w;
    let args = ["run-stop".to_owned()];
    let r = crate::lane::cli(&args, &w.coordinator, Path::new("/no/exe"), &|k: &str| {
        f.env(k)
    });
    let live = launched::working(&launched::path(&w.common), Path::new("/proc"), &w.tree);
    // the test's own started builder's group (fix.md, 468 T190), whatever the asserts say
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(f.pid),
        l7r_base::signal::SIGKILL,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(live.is_none(), "{live:?}");
    assert_eq!(f.released(), RELEASE);
    // the tree still its task's here (the stand-in freed nothing): the stop and the hold alone keep it from a resume
    f.swept();
    assert_eq!(f.moved(DISPATCHED).len(), 1);
    assert!(f.moved("restart-review").is_empty());
    assert_eq!(f.moved(ENDED)[0]["stopped"], "the GM set it aside");
    let woke = l7r_lane::lane_wake::take_unread_split(&w.common);
    assert!(woke.iter().all(|(_, info)| *info), "{woke:?}");
    assert_eq!(pool_hold::read(&w.common)[0].name, "900 T01");
}

// 494 T76: a task held while its builder works (`make pool-hold`, its reply naming the stop) is not briefed again when that builder
// ends by itself, and its clean tree's release is asked.
#[test]
fn a_builder_s_end_under_a_hold_frees_its_clean_tree_and_starts_none() {
    let f = Flow::new("flow-held-end", "#!/bin/sh\nexit 0\n");
    let w = &f.w;
    let why = "handed out too early";
    let r = l7r_gate_task_brief::pool_hold::run(&w.coordinator, "900 T01", why, false, &utc_now());
    let stop = "make run-stop T=T01 F=900 REASON=";
    assert!(r.code == 0 && r.stdout.contains(stop), "{r:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while f.moved(ENDED).is_empty() && std::time::Instant::now() < until {
        f.swept();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(f.released(), RELEASE);
    assert_eq!(f.moved(DISPATCHED).len(), 1);
    let woke = l7r_lane::lane_wake::take_unread_split(&w.common);
    let said = "900 T01 is held (make pool-hold: handed out too early)";
    let ours = |l: &str| l.contains(said) && l.contains("its tree freed");
    assert!(woke.iter().any(|(l, _)| ours(l)), "{woke:?}");
}
