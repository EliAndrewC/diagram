// What a start decides: the lane's tree brought to `origin/main` or left, the tool built before the detached spawn, the refusal of a
// build that failed, and the start under a tree another holds. The programs it asks are answered in the test and its runner is this
// process ([`super::stand_in`]); the same roads run on real `git`, a real launcher and a real `exec` in [`e2e`].

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_gate_core::Reply;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::stand_in::{answer, holding, ok, on_clock, Answered, Said, Up};
use super::{start_by, Doors};
use crate::locks::LAUNCHER;
use crate::log;

mod e2e;

const HEAD: &str = "aaaaaaaaaaaa1111";
const MAIN: &str = "bbbbbbbbbbbb2222";

// The lane's tree as `git` tells it: whether a pick stands in it, whether its HEAD is off `origin/main` and an ancestor of it, and
// whether a tracked file is changed there.
#[derive(Clone, Copy, Default)]
struct Tree {
    picking: bool,
    off: bool,
    ancestor: bool,
    changed: bool,
}

impl Tree {
    fn says(self, words: &[&str]) -> Said {
        let is = |yes: bool| (i32::from(!yes), String::new(), String::new());
        match words {
            ["fetch", ..] => ok(""),
            ["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"] => is(self.picking),
            ["rev-parse", "HEAD"] => ok(format!("{}\n", if self.off { HEAD } else { MAIN })),
            ["rev-parse", "refs/remotes/origin/main"] => ok(format!("{MAIN}\n")),
            ["status", ..] => ok(if self.changed { " M a.txt\n" } else { "" }),
            ["merge-base", "--is-ancestor", HEAD, MAIN] => is(self.ancestor),
            asked => panic!("not described: git {asked:?}"),
        }
    }
}

// What the launcher's build says: fresh, or cargo's refusal.
const FAILS: &str = "error[E0425]: cannot find value `x`\n";

// The common directory with the lane's tree in the pool's registry, and all that a start asked of the machine, in order.
struct World {
    _answered: Answered,
    _dir: TempDir,
    common: PathBuf,
    land: PathBuf,
    asked: Rc<RefCell<Vec<String>>>,
    up: Up,
    // what `builder-tree lane` refuses with
    unbrought: Option<&'static str>,
}

fn world(tag: &str, tree: Tree, builds: bool) -> World {
    let dir = TempDir::new(tag);
    let (common, land) = (dir.join("repo/.git"), dir.join("land"));
    std::fs::create_dir_all(&common).unwrap();
    let held = karo_text::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::LANE.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let asked = Rc::new(RefCell::new(Vec::new()));
    let said = Rc::clone(&asked);
    let answered = answer(move |program, words| match program {
        "git" => Some(tree.says(words)),
        p if p.ends_with(LAUNCHER) => {
            said.borrow_mut().push("built".to_owned());
            Some(if builds {
                ok(p)
            } else {
                (1, String::new(), FAILS.to_owned())
            })
        }
        _ => None,
    });
    let up = Up::new(super::lock_path(&common));
    World {
        _answered: answered,
        _dir: dir,
        common,
        land,
        asked,
        up,
        unbrought: None,
    }
}

impl World {
    fn log(&self, lines: &[(&str, serde_json::Value)]) {
        for (event, fields) in lines {
            log::append(&self.common, "2026-11-28T01:00:00Z", event, fields).unwrap();
        }
    }

    // The start through the launcher of the lane's tree, its runner looked for once.
    fn start(&mut self) -> Reply {
        let (asked, up) = (&self.asked, &mut self.up);
        let doors = Doors {
            launcher: "setsid",
            spawn: &mut |c| {
                asked.borrow_mut().push("spawned".to_owned());
                up.spawn(c);
                Ok(())
            },
            bring: &|_| {
                asked.borrow_mut().push("brought".to_owned());
                Reply {
                    stdout: String::new(),
                    stderr: self.unbrought.unwrap_or_default().to_owned(),
                    code: i32::from(self.unbrought.is_some()),
                }
            },
        };
        start_by(&self.common, &self.land.join(LAUNCHER), doors, 0.0)
    }

    fn asked(&self) -> Vec<String> {
        self.asked.take()
    }
}

// The start's own line of a runner that this process stands in for.
fn started() -> String {
    format!("lane: the runner started (pid {})\n", std::process::id())
}

fn carry(code: i32) -> [(&'static str, serde_json::Value); 2] {
    [
        ("batch", json!({"batch": "lane-1", "changes": ["c"]})),
        ("carry", json!({"batch": "lane-1", "code": code})),
    ]
}

// Catches a build left to the detached launcher, where one longer than the start's wait reads as "holds no lock".
#[test]
fn a_stale_launcher_is_built_before_the_spawn_so_a_long_build_is_no_failed_start() {
    let mut w = world("lane-start-build", Tree::default(), true);
    let done = w.start();
    assert_eq!((done.stdout, done.code), (started(), 0));
    assert_eq!(done.stderr, "");
    // The tree stands at `origin/main`: nothing brings it, and nothing is said of it.
    assert_eq!(w.asked(), ["built", "spawned"]);
    let (words, unbuilt) = w.up.spawned.pop().unwrap();
    assert_eq!((words[0].as_str(), unbuilt), ("setsid", false));
    assert_eq!(words[1..], super::argv(&w.land.join(LAUNCHER), &w.common));
}

#[test]
fn a_build_that_fails_or_a_launcher_that_cannot_run_starts_nothing_and_says_why() {
    let mut w = world("lane-start-build-fails", Tree::default(), false);
    let failed = w.start();
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("could not be built (exit 1)"));
    assert!(failed.stderr.contains(FAILS));
    // The build's words are kept, and the refusal names the file.
    let kept = w.common.join("karo-lane").join(crate::built::BUILD_LOG);
    let named = format!("lane: the build's words are kept in {}\n", kept.display());
    assert!(failed.stderr.ends_with(&named));
    assert!(std::fs::read_to_string(&kept).unwrap().contains(FAILS));
    assert_eq!(w.asked(), ["built"]);
    let gone = w.common.join("nowhere/karo-gate.sh");
    drop(w._answered);
    let missing = super::start(&w.common, &gone, "setsid", 0.0);
    assert_eq!(missing.code, 1);
    let named = format!("lane: {}: ", gone.display());
    assert!(missing.stderr.starts_with(&named));
    assert!(!super::lock_path(&w.common).exists());
}

// A batch whose carry ended 0 is no stopped carry: the pick in the tree is somebody's own work, and the start leaves it. So is a
// pick with no batch open.
#[test]
fn a_pick_in_progress_with_no_stopped_carry_open_is_left_as_it_is_and_the_build_says_why() {
    let tree = Tree {
        picking: true,
        changed: true,
        off: true,
        ..Tree::default()
    };
    let mut w = world("lane-start-pick-not-the-lane-s", tree, false);
    assert_eq!(w.start().code, 1);
    w.log(&carry(0));
    let left = w.start();
    assert_eq!((left.code, left.stdout.as_str()), (1, ""));
    assert!(left.stderr.contains("could not be built (exit 1)"));
    assert_eq!(w.asked(), ["built", "built"]);
}

// A commit on the lane's tree that `origin/main` lacks, with no batch open, is somebody's own work; so is a change to a tracked file
// of a tree that is behind.
#[test]
fn a_lane_tree_off_origin_main_is_left_as_it_is() {
    let off = Tree {
        off: true,
        ..Tree::default()
    };
    let changed = Tree {
        ancestor: true,
        changed: true,
        ..off
    };
    for tree in [off, changed] {
        let mut w = world("lane-start-tree-ahead", tree, true);
        w.up.comes = false;
        let left = w.start();
        assert_eq!((left.code, left.stdout.as_str()), (1, ""));
        assert!(left.stderr.contains("holds no lock after"));
        assert_eq!(w.asked(), ["built", "spawned"]);
    }
}

#[test]
fn a_reset_that_fails_starts_nothing_and_says_both_why() {
    let tree = Tree {
        picking: true,
        ..Tree::default()
    };
    let mut w = world("lane-start-reset-fails", tree, false);
    w.log(&carry(2));
    w.unbrought = Some("builder-tree lane: no origin\n");
    let failed = w.start();
    assert_eq!((failed.code, failed.stdout.as_str()), (1, ""));
    assert!(failed.stderr.starts_with("builder-tree lane: no origin\n"));
    assert!(failed.stderr.contains("could not be built (exit 1)"));
    assert_eq!(w.asked(), ["brought", "built"]);
}

// A runner killed after its batch's carry leaves the lane's tree clean at the carried commit, off `origin/main` and with no pick in
// progress. That is neither a stopped carry nor a tree left behind, yet the start must bring it to `origin/main` before the build,
// so that it spawns the tool of the tree on which the resume will run.
#[test]
fn an_open_batch_s_finished_carry_off_origin_main_is_brought_to_it_before_the_build() {
    let tree = Tree {
        off: true,
        ..Tree::default()
    };
    let mut w = world("lane-start-open-carry", tree, true);
    w.log(&carry(0));
    w.log(&[("stop", json!({"pid": 1, "why": "make lane-stop NOW=1"}))]);
    let done = w.start();
    assert_eq!(done.stderr, "");
    assert_eq!(
        done.stdout,
        format!(
            "lane: the lane's tree {} was at {}, open batch lane-1's carry, off origin/main: brought to origin/main before the build, as the runner's resume brings it, so the runner starts on that tree's tool (461 T153)\n{}",
            w.land.display(),
            &HEAD[..10],
            started()
        )
    );
    assert_eq!(w.asked(), ["brought", "built", "spawned"]);
}

// While a landing by hand holds the lock of the lane's tree, a start neither resets nor builds that tree, and tells the launcher it
// spawns to build nothing either: a stale tool would be built outside the tree's lock, and the start would say "holds no lock" of a
// runner that comes up later. A tree with no tool built starts no runner, and the refusal says why and names the holder.
#[test]
fn a_start_under_a_held_lane_tree_spawns_the_launcher_unbuilt() {
    // Behind `origin/main`, so a start would bring it forward if the tree were free.
    let tree = Tree {
        off: true,
        ancestor: true,
        ..Tree::default()
    };
    let mut w = world("lane-start-held-unbuilt", tree, true);
    let _held = crate::tree_lock::take(&w.common, "a hand landing of 461 T115 (pid 1)")
        .unwrap()
        .unwrap();
    let left = "lane: the lane's tree is held by a hand landing of 461 T115 (pid 1): its reset and build are left to the runner, which waits for it (461 T113)\n";
    let done = w.start();
    assert_eq!((done.stderr.as_str(), done.code), ("", 0));
    assert_eq!(done.stdout, left.to_owned() + &started());
    assert_eq!(w.asked(), ["spawned"]);
    assert!(w.up.spawned.pop().unwrap().1);
    w.up.end();
    w.up.comes = false;
    let failed = w.start();
    assert_eq!((failed.stdout.as_str(), failed.code), (left, 1));
    assert!(failed.stderr.ends_with("lane: the lane's tree was held by a hand landing of 461 T115 (pid 1), so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n"), "{}", failed.stderr);
}

#[test]
fn a_tree_lock_that_cannot_be_opened_starts_nothing_and_names_it() {
    let mut w = world("lane-start-tree-lock-error", Tree::default(), true);
    std::fs::create_dir(crate::tree_lock::path(&w.common)).unwrap();
    let failed = w.start();
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains(crate::tree_lock::LOCK));
    assert!(w.asked().is_empty());
}

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

#[test]
fn a_runner_is_compared_with_its_tree_s_tool_by_the_build_s_id_once_the_build_is_waited_for() {
    use super::Moved;
    use crate::built::tool_moved;
    let dir = TempDir::new("lane-tool-moved");
    let (common, land) = (dir.join("repo/.git"), dir.join("land"));
    let launcher = land.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    // No program: where it is started and not answered, the start is refused.
    std::fs::write(&launcher, "").unwrap();
    std::fs::create_dir_all(&common).unwrap();
    let tool = common.join("tool").display().to_string();
    let builds = answer(move |_, _| Some(ok(format!("{tool}\n"))));
    let stamp = common.join("tool.build.json");
    // The launcher wrote no id: there is nothing to compare.
    assert_eq!(tool_moved(&common, &land, Some(OWN)), Ok(None));
    // The tree's tool is this runner's build.
    std::fs::write(&stamp, format!("{OWN}\n")).unwrap();
    assert_eq!(tool_moved(&common, &land, Some(OWN)), Ok(None));
    // It moved: the answer is the launcher to go on through, and why.
    std::fs::write(&stamp, r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#).unwrap();
    let why = "the lane's tree's tool moved under this runner (its build is of aaaaaaaaaa, the tree's tool now of bbbbbbbbbb): the runner goes on as the tree's, the same pid (461 T153)".to_owned();
    let moved = Moved {
        launcher: launcher.clone(),
        why,
    };
    assert_eq!(tool_moved(&common, &land, Some(OWN)), Ok(Some(moved)));
    drop(builds);
    // A runner handed no id, or a tree with no launcher, is never compared and builds nothing: here a build would fail.
    let fails = answer(|_, _| Some((1, String::new(), FAILS.to_owned())));
    assert_eq!(tool_moved(&common, &land, None), Ok(None));
    assert_eq!(tool_moved(&common, &land, Some(" ")), Ok(None));
    assert_eq!(tool_moved(&common, &common, Some(OWN)), Ok(None));
    // A build that fails is refused, its words kept in the file the refusal names.
    let kept = common.join("karo-lane").join(crate::built::BUILD_LOG);
    let refused = tool_moved(&common, &land, Some(OWN)).unwrap_err();
    assert_eq!(
        refused,
        format!("lane: the lane's tree's tool did not build (exit 1), so the runner serves no batch as the build before it - its words: {}; fix what they name, then make lane-start (461 T153)", kept.display())
    );
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), FAILS);
    drop(fails);
    // A launcher that cannot run at all.
    let refused = tool_moved(&common, &land, Some(OWN)).unwrap_err();
    assert!(refused.contains("did not build (exit -1)"));
    assert!(std::fs::read_to_string(&kept)
        .unwrap()
        .starts_with(&format!("{}: ", launcher.display())));
}

// An `exec` that fails, as one whose launcher is gone does.
fn refused(_: &Path, _: &Path, _: i32) -> std::io::Error {
    std::io::Error::other("no such launcher")
}

// A runner's end where its loop ended with `done` and its tree's tool had moved for the reason `moved`, its `exec` refused.
fn ended(common: &Path, done: &str) -> Reply {
    let lock = holding(&super::lock_path(common));
    let moved = super::Moved {
        launcher: PathBuf::from("/land/karo-gate.sh"),
        why: "it moved".to_owned(),
    };
    super::ended(common, (lock, 7), Some(moved), Ok(done.to_owned()), refused)
}

#[test]
fn an_exec_that_fails_ends_the_runner_with_a_second_stop_line_saying_so_its_lock_let_go() {
    let dir = TempDir::new("lane-work-moved-exec-fails");
    let done = ended(&dir, "it moved");
    let said = "lane: /land/karo-gate.sh: no such launcher";
    assert_eq!((done.stderr, done.code), (format!("{said}\n"), 1));
    let last = log::read(&dir).to_vec().pop().unwrap();
    assert_eq!(last["event"], "stop");
    assert_eq!(last["why"], json!(format!("error: {said}")));
    assert!(!super::held(&dir));
    // The real `exec` of a launcher that is gone is tested in `exec_tests`, in a child process.
}

// A stop asked while the runner built its tree's tool ends it there, without starting that build for nothing. The loop's side, the
// request read in place of the move, is `a_runner_whose_tree_s_tool_moved_ends_with_that_stop_line_after_a_step_or_a_resume`.
#[test]
fn a_stop_request_left_while_the_runner_found_its_tool_moved_ends_it_before_the_exec() {
    let dir = TempDir::new("lane-work-moved-stop");
    let done = ended(&dir, "make lane-stop");
    let said = "lane: the runner stopped (make lane-stop)\n";
    assert_eq!((done.stdout.as_str(), done.code), (said, 0));
    assert!(log::read(&dir).to_vec().is_empty());
    assert!(!super::held(&dir));
}

// The lock handed down is adopted only where the descriptor named is open in this process, is the lock's own file and holds the
// lock.
#[test]
fn a_runner_adopts_the_lock_handed_down_and_takes_its_own_for_any_other_value() {
    use std::os::fd::{AsRawFd as _, IntoRawFd as _};
    let dir = karo_gate_core::ci::fixtures::repo("lane-adopt");
    let common = dir.path().join(".git");
    let path = super::lock_path(&common);
    let named = |fd: String| {
        move |k: &str| match k {
            "KARO_LANE_LOCK_FD" => Some(fd.clone()),
            _ => Some("0".to_owned()),
        }
    };
    let works = |fd: String| {
        on_clock(&|_| {}, |clock| {
            super::work_cli_with(&common, &named(fd), refused, clock).stdout
        })
    };
    // The lock is held by this process's descriptor, as the image before the `exec` leaves it.
    let fd = holding(&path).into_raw_fd();
    assert_eq!(works(fd.to_string()), "lane: the runner stopped (idle)\n");
    assert!(!super::held(&common));
    // No number, a standard stream, a descriptor not open, one of another file, one of the lock's file but not locked: each time
    // the runner takes the lock itself.
    let other = std::fs::File::open(common.join("HEAD")).unwrap();
    let unlocked = std::fs::File::open(&path).unwrap();
    for fd in [
        "x".to_owned(),
        "1".to_owned(),
        "9999".to_owned(),
        other.as_raw_fd().to_string(),
        unlocked.as_raw_fd().to_string(),
    ] {
        assert!(super::adopt(&common, &named(fd.clone())).is_none(), "{fd}");
    }
    assert_eq!(works("x".to_owned()), "lane: the runner stopped (idle)\n");
    assert!(!super::held(&common));
}
