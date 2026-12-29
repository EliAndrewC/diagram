// A session's own builder, ended with its tree still held, leaves the tree held idle; one still at work, woken again or
// of an earlier hold does not.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use super::*;
use karo_os::tempdir::TempDir;

// The rule over a whole log, its lines on the hold's tree picked as the caller picks them.
fn ended(pool: &[Value], t: &Tree) -> Option<String> {
    let tree = t.tree.display().to_string();
    let on: Vec<&Value> = pool.iter().filter(|l| l["tree"] == tree.as_str()).collect();
    super::ended(&on, t)
}

const SINCE: &str = "2026-12-21T12:24:05Z";
const STARTED: &str = "2026-12-21T12:25:00.500Z";

fn hold(tree: &Path, since: &str) -> Tree {
    Tree {
        tree: tree.to_path_buf(),
        feature: "501".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: since.to_owned(),
    }
}

fn epoch(utc: &str) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs_f64(karo_os::iso::parse(utc).unwrap())
}

// A clone's common directory with b7 held for 501 T01 and its builder's transcript, last moved as it stopped at 12:50:00Z.
struct World {
    _dir: TempDir,
    common: PathBuf,
    b7: PathBuf,
    own: PathBuf,
}

const STOPPED: &str = "2026-12-21T12:50:00Z";

impl World {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(&format!("handout-hand-{tag}"));
        let common = dir.path().join(".git");
        let b7 = dir.path().join(".worktrees/b7");
        let own = dir.path().join("agent-a1.jsonl");
        std::fs::create_dir_all(&common).unwrap();
        let w = World {
            _dir: dir,
            common,
            b7,
            own,
        };
        w.held(SINCE);
        w.prompt(&format!(
            "BUILDER-BRIEF 501 T01 KIND=fix JOBS=1 TREE={}",
            w.b7.display()
        ));
        w.touch(STOPPED);
        w
    }

    fn held(&self, since: &str) {
        karo_text::builder_pool::write(&self.common, &[hold(&self.b7, since)]).unwrap();
    }

    fn prompt(&self, text: &str) {
        let row = json!({"type": "user", "timestamp": STARTED, "message": {"content": text}});
        std::fs::write(&self.own, format!("{row}\n")).unwrap();
    }

    fn touch(&self, utc: &str) {
        let f = std::fs::File::options().append(true).open(&self.own);
        f.unwrap().set_modified(epoch(utc)).unwrap();
    }

    fn stop(&self) {
        let at = epoch(STOPPED).duration_since(UNIX_EPOCH).unwrap();
        record(&self.common, &self.own, at.as_secs());
    }

    fn log(&self) -> Vec<Value> {
        karo_lane::lane_log::lines_of(&self.common.join(karo_text::names::POOL_LOG))
    }

    // The lane's log with the lines `lines`, each a move.
    fn lane(&self, lines: &[Value]) {
        let log = karo_text::names::lane_dir(&self.common).join(karo_text::names::LANE_LOG);
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        let text: Vec<String> = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&log, text.concat()).unwrap();
    }

    fn brief(&self, utc: &str) {
        let line = json!({"utc": utc, "event": "brief", "tree": self.b7, "detail": "501 T01"});
        let log = self.common.join(karo_text::names::POOL_LOG);
        let was = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{was}{line}\n")).unwrap();
    }
}

// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn a_hand_builder_s_end_leaves_its_held_tree_idle_until_it_goes_on_or_is_briefed_again() {
    let w = World::new("idle");
    let trees = karo_text::builder_pool::read(&w.common);
    let proc = w.common.join("proc");
    let idle = || super::super::said(&super::super::held_idle_in(&w.common, &proc, &trees));
    w.brief("2026-12-21T12:24:05Z");
    // at work, no end recorded: counted
    assert_eq!(idle(), "");
    w.stop();
    let ended = "b7 (501 T01, its builder ended 2026-12-21T12:50:00Z)";
    assert_eq!(idle(), ended);
    // the count and the room for a new tree read it alike: b7 is no place of a count of one, and a second tree may be made
    let count = |n| {
        let read = karo_lane::lane_wake::Reading::new(w.common.clone());
        let room = crate::builder_queue::fix_room(&read, &trees, n);
        (crate::builder_queue::held_at(&read, &trees, n), room)
    };
    assert_eq!(count(1), (None, true));
    assert_eq!(count(0), (Some(0), false));
    // its transcript moves on, as a message wakes it: at work again
    w.touch("2026-12-21T12:55:00Z");
    assert_eq!(idle(), "");
    assert_eq!(count(1), (Some(1), false));
    // the transcript gone with its session: the end stands
    std::fs::remove_file(&w.own).unwrap();
    assert_eq!(idle(), ended);
    // its task briefed again: counted
    w.brief("2026-12-21T14:00:00Z");
    assert_eq!(idle(), "");
}

// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn an_end_that_is_not_the_hold_s_own_is_neither_written_nor_read() {
    let w = World::new("own");
    // b7 handed in and taken for the next task before its first builder stopped: nothing written
    w.held("2026-12-21T12:49:30Z");
    w.stop();
    assert!(w.log().is_empty());
    // an agent with no brief's marker writes nothing
    w.held(SINCE);
    w.prompt("Judge the plan of 501 T01");
    w.stop();
    assert!(w.log().is_empty());
    // one written, then the tree taken again: the later hold is not idle, nor a free tree, nor another
    let w = World::new("later");
    w.stop();
    let log = w.log();
    assert_eq!(log.len(), 1);
    assert_eq!(ended(&log, &hold(&w.b7, SINCE)).as_deref(), Some(STOPPED));
    assert_eq!(ended(&log, &hold(&w.b7, "2026-12-21T13:00:00Z")), None);
    assert_eq!(ended(&log, &hold(Path::new("/p/b8"), SINCE)), None);
    let mut free = hold(&w.b7, SINCE);
    free.tasks.clear();
    assert_eq!(ended(&log, &free), None);
    // the same task re-briefed into the tree after this builder began: the end is not the new builder's
    w.brief("2026-12-21T12:40:00Z");
    assert_eq!(ended(&w.log(), &hold(&w.b7, SINCE)), None);
}

// Catches a stopped builder's place given to a new task before the lane's runner briefs it again there, which makes one builder more than
// the count: 491 T40 stopped at 09:16:15Z on 2026-12-24, 491 T48 was given a tree at 09:16:48 and T40 was briefed again at 09:16:58. The
// dispatch's line is stamped with its sweep's start, some seconds before the tree was taken.
// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn a_run_list_builder_that_stopped_keeps_its_place_until_the_runner_has_read_its_end() {
    let w = World::new("run-list");
    let trees = karo_text::builder_pool::read(&w.common);
    let count = || {
        let read = karo_lane::lane_wake::Reading::new(w.common.clone());
        crate::builder_queue::held_at(&read, &trees, 1)
    };
    let sent = |task: &str| {
        json!({"utc": "2026-12-21T12:23:51Z", "event": "move", "move": super::super::DISPATCHED,
            "task": task, "agent_log": "/l/a.log", "builder": w.b7})
    };
    w.brief(SINCE);
    w.stop();
    w.lane(&[sent("501 T01")]);
    assert_eq!(count(), Some(1));
    // the runner has read its end and briefed nobody: no builder is to come, so the place is free
    let read = json!({"utc": "2026-12-21T12:51:00Z", "event": "move", "move": super::super::ENDED, "agent_log": "/l/a.log"});
    w.lane(&[sent("501 T01"), read]);
    assert_eq!(count(), None);
    // an earlier task's dispatch into the tree says nothing of this hold
    w.lane(&[sent("501 T011")]);
    assert_eq!(count(), None);
}
