// What the status line is compared with, read from a clone's files: the counts, the empty trees' holds, the stages' processes
// and the priorities with their moves.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::pool_hold;
use karo_text::builder_pool::Tree as Held;
use serde_json::{json, Value};

use super::super::{Shown, Tree, Waiting};
use super::{asked, explained, left_out, policy, wait, Finding, Wait};
use crate::watchdog::line::PRIORITY;

const SINCE: &str = "2026-12-22T20:00:00Z";

fn at(utc: &str) -> Option<f64> {
    Some(karo_os::iso::parse(utc).unwrap())
}

// A clone with an empty lane's directory and no process, its git common directory and its `/proc`.
struct World {
    dir: Told,
    common: PathBuf,
    proc: PathBuf,
}

// The role trees stand outside `dir`, whose own drop does not take them.
impl Drop for World {
    fn drop(&mut self) {
        for role in ["check", "land"] {
            let _ = std::fs::remove_dir_all(self.place(role));
        }
    }
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = repo(tag);
        let common = dir.path().join(".git");
        std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
        let proc = dir.path().join("proc");
        std::fs::create_dir_all(&proc).unwrap();
        Self { dir, common, proc }
    }

    // A process `pid` standing in `to`, the runner's agent for the batch `batch`.
    fn process(&self, pid: u32, to: &Path, batch: &str) {
        let p = self.proc.join(pid.to_string());
        std::fs::create_dir_all(&p).unwrap();
        std::os::unix::fs::symlink(to, p.join("cwd")).unwrap();
        std::fs::write(p.join("comm"), "claude\n").unwrap();
        std::fs::write(p.join("stat"), format!("{pid} (claude) S 1 1")).unwrap();
        std::fs::write(p.join("environ"), format!("KARO_LANE_AGENT={batch}\0")).unwrap();
    }

    fn gone(&self, pid: u32) {
        std::fs::remove_dir_all(self.proc.join(pid.to_string())).unwrap();
    }

    // Where the tree of `role` stands: beside a plain repository's directory, not in it.
    fn place(&self, role: &str) -> PathBuf {
        karo_text::layout::Layout::from_common(&self.common).role_tree(role)
    }

    // The tree of `role`, made.
    fn role(&self, role: &str) -> PathBuf {
        let tree = self.place(role);
        std::fs::create_dir_all(&tree).unwrap();
        tree
    }

    fn held(&self, rows: &[(&str, &str, &str)]) {
        let trees: Vec<Held> = rows
            .iter()
            .map(|(name, feature, task)| Held {
                tree: self.dir.path().join(name),
                feature: (*feature).to_owned(),
                tasks: vec![(*task).to_owned()],
                since: SINCE.to_owned(),
            })
            .collect();
        karo_text::builder_pool::write(&self.common, &trees).unwrap();
    }

    fn lane(&self, rows: &[Value]) {
        let text: String = rows.iter().fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        });
        std::fs::write(crate::log::path(&self.common), text).unwrap();
    }

    fn pool(&self, rows: &[Value]) {
        let text: String = rows.iter().fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        });
        std::fs::write(self.common.join(karo_text::names::POOL_LOG), text).unwrap();
    }

    fn ask(&self, shown: &Shown, briefs: &[&str], log: &[Value]) -> super::Asked {
        let briefs: Vec<String> = briefs.iter().map(|b| (*b).to_owned()).collect();
        asked(&self.common, &self.proc, shown, &briefs, log)
    }
}

// Each count then in force is its newest task's own: not an older task's, a runner's builder's, whose brief is marked `outside`, or a
// tree's made for a role; and a line written before it carried the light builders' leaves theirs unsaid.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_count_then_in_force_is_read_from_the_newest_builder_s_take() {
    let w = World::new("line-live-then");
    let count = json!({"builders": {"state": "8"}, "builders-light": {"state": "2"}});
    karo_os::testkit::knobs::write(w.dir.path(), &count.to_string());
    let line = |event: &str, tree: &str, detail: &str, n: usize| json!({"event": event, "tree": format!("/w/{tree}"), "detail": detail, "builders": n, "lights": n + 1});
    let mut old = line("take", "light1", "505 T70", 4);
    old.as_object_mut().unwrap().shift_remove("lights");
    let mut runner = line("brief", "b3", "main r9", 8);
    runner["outside"] = json!(true);
    let mut rows = vec![
        line("take", "light2", "505 T69", 3),
        old,
        line("take", "b1", "505 T71", 5),
        line("make", "b2", "505 T72", 12),
        line("brief", "b2", "505 T72", 12),
        line("take", "b3", "main r9", 8),
        runner,
        line("make", "check", "check", 8),
    ];
    let then = |rows: &[Value], builders: usize, light: usize| {
        w.pool(rows);
        let shown = Shown {
            builders,
            light,
            ..Shown::default()
        };
        let got = w.ask(&shown, &[], &[]);
        (got.count_then, got.lights_then)
    };
    assert_eq!(then(&rows, 9, 0), (Some(12), None));
    // asked only where one is past its count
    assert_eq!(then(&rows, 8, 2), (None, None));
    // the runner's builder gone, its tree is a task's again
    rows.push(line("take", "b3", "505 T73", 8));
    rows.push(line("brief", "b3", "505 T73", 8));
    rows.push(line("take", "light1", "505 T74", 6));
    assert_eq!(then(&rows, 0, 3), (Some(8), Some(7)));
}

// The recorded count, never the environment's; and the holds of the empty trees, one the orphan finding has said left to it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_counts_are_the_recorded_ones_and_an_empty_tree_carries_its_hold() {
    let w = World::new("line-live-counts");
    let count = json!({"builders": {"state": "9", "why": "w", "who": "E", "utc": SINCE}, "builders-light": {"state": "7"}});
    karo_os::testkit::knobs::write(w.dir.path(), &count.to_string());
    w.held(&[
        ("b1", "505-comments", "T80"),
        ("b2", "505-comments", "T81"),
        ("b3", "505-comments", "T82"),
    ]);
    let path = |n: &str| w.dir.path().join(n).display().to_string();
    let shown = Shown {
        empty: vec!["b1".to_owned(), "b2".to_owned()],
        ..Shown::default()
    };
    let orphan = json!({"event": "wake", "t": 1.0, "found": [{"kind": "orphan",
        "evidence": {"trees": [{"tree": path("b2"), "since": SINCE}]}}]});
    let got = w.ask(&shown, &[], &[orphan]);
    assert_eq!((got.count, got.lights), (9, 7));
    let b1 = Tree {
        path: path("b1"),
        holder: "505-comments T80".to_owned(),
        since: SINCE.to_owned(),
    };
    assert_eq!(got.empty, [b1]);
    assert_eq!((got.off, got.idle), (None, Vec::new()));
}

// Each stage shown at work with nothing alive, then with each thing that can be: a command in its tree, the runner's agent, a builder
// in the repair's tree, the session's agent.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stage_is_idle_with_no_process_and_not_with_any_one_of_its_own() {
    let w = World::new("line-live-stages");
    let shown = Shown {
        promoting: Some("checking".to_owned()),
        validating: Some("fix-up".to_owned()),
        ..Shown::default()
    };
    w.lane(&[
        json!({"utc": SINCE, "event": "batch", "batch": "lane-648", "changes": ["aaaaaaa1"]}),
        json!({"utc": SINCE, "event": "fixup", "batch": "lane-648", "repair": "r692"}),
        json!({"utc": SINCE, "event": "move", "move": "dispatch", "batch": "lane-648", "pid": 71}),
    ]);
    w.held(&[("b1", "main", "r692"), ("b2", "main", "r1")]);
    let both = [
        ("promotion", "checking".to_owned()),
        ("validation", "fix-up".to_owned()),
    ];
    assert_eq!(w.ask(&shown, &[], &[]).idle, both);
    let (check, land) = (w.role("check"), w.role("land"));
    w.process(70, &check, "");
    assert_eq!(w.ask(&shown, &[], &[]).idle, both[1..]);
    let alive = |pid: u32, to: &Path, batch: &str| {
        w.process(pid, to, batch);
        assert_eq!(w.ask(&shown, &[], &[]).idle, [], "{pid}");
        w.gone(pid);
    };
    alive(72, &land, "");
    alive(71, w.dir.path(), "lane-648");
    alive(73, &w.dir.path().join("b1"), "");
    assert_eq!(w.ask(&shown, &["review lane-648"], &[]).idle, []);
    // a builder in another repair's tree is none of this batch's
    w.process(74, &w.dir.path().join("b2"), "");
    assert_eq!(w.ask(&shown, &[], &[]).idle, both[1..]);
}

// Validation off, by the lane's hold or by its switch, is said as such and never as a stage with no process.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn validation_switched_off_is_named_by_what_switched_it() {
    let w = World::new("line-live-off");
    let shown = Shown {
        validating: Some("fix-up".to_owned()),
        ..Shown::default()
    };
    assert_eq!(w.ask(&shown, &[], &[]).idle.len(), 1);
    let hold = json!({"utc": SINCE, "reason": "until we work through it", "who": "E"});
    std::fs::write(
        karo_text::names::lane_dir(&w.common).join("hold.json"),
        hold.to_string(),
    )
    .unwrap();
    let got = w.ask(&shown, &[], &[]);
    assert_eq!(
        got.off.as_deref(),
        Some("make lane-hold, until we work through it")
    );
    assert_eq!(got.idle, []);
    let off = json!({"validation": {"state": "off", "why": "w", "who": "E", "utc": SINCE}});
    karo_os::testkit::knobs::write(w.dir.path(), &off.to_string());
    assert_eq!(
        w.ask(&shown, &[], &[]).off.as_deref(),
        Some("make tiers SET=validation=off")
    );
}

// The priorities judged and their moves, over one feature: a place for each builder, the marked ones past the places and the holds.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_priorities_judged_are_the_marked_ones_and_the_first_open_ones_as_many_as_the_builders() {
    let w = World::new("line-live-priorities");
    let root = w.dir.path();
    let count = json!({"builders": {"state": "2", "why": "w", "who": "E", "utc": SINCE}});
    karo_os::testkit::knobs::write(root, &count.to_string());
    let boxes = [
        (1, 'x'),
        (2, ' '),
        (3, 'x'),
        (4, ' '),
        (5, ' '),
        (6, ' '),
        (7, ' '),
        (8, 'x'),
        (9, ' '),
    ];
    let tasks: String = boxes.iter().fold(String::new(), |mut folded, (n, b)| {
        let _ = writeln!(folded, "- [{b}] T0{n} a task");
        folded
    });
    let feature = root.join("specs/open/features/9001-x");
    karo_gate_core::ci::fixtures::task_files(&feature, tasks);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let on = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &on]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "a hand-in"]);
    let past = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &past]);
    let done = |task: &str, commit: &str, utc: &str| json!({"utc": utc, "event": "done", "detail": format!("9001 {task}"), "commit": commit, "handed_in": true});
    w.pool(&[
        json!({"utc": "2026-12-22T21:00:00Z", "event": "brief", "detail": "9001 T02,T99"}),
        json!({"utc": "2026-12-22T21:30:00Z", "event": "count-refused", "detail": "9001 T02"}),
        done("T01", &on, "2026-12-22T21:00:00Z"),
        done("T03", &past, "2026-12-22T21:00:00Z"),
        done("T08", &past, "2026-12-22T22:00:00Z"),
    ]);
    // promotion took T03's commit up at 23:00; the line before T08's hand-in says nothing of it
    w.lane(&[
        json!({"utc": "2026-12-22T21:10:00Z", "event": "knob"}),
        json!({"utc": "2026-12-22T23:00:00Z", "event": "snapshot", "tier": "check", "id": "check-1", "changes": [past]}),
    ]);
    // T04 is worked on; T05 is held, and takes no place; T02 and T04 fill the two places, so T06 and T09 stand past them
    // T07's tree waits under its hold, so no builder works on it there
    w.held(&[
        ("b1", "9001-x", "T04"),
        ("b2", "9001-x", "T09"),
        ("b3", "9001-x", "T07"),
    ]);
    // T77's line is in a builder's tree alone: named, marked, and neither told nor given a place
    let names: Vec<String> = ["T01", "T77", "T05", "T02", "T04", "T06", "T03", "T08"]
        .iter()
        .map(|t| format!("9001 {t}"))
        .collect();
    pool_hold::run::write_priority(&w.common, &names, SINCE).unwrap();
    pool_hold::set(
        &w.common,
        &["9001 T05".to_owned(), "9001 T07".to_owned()],
        "the GM's go",
        SINCE,
    )
    .unwrap();
    pool_hold::named::set(&w.common, "9001 T07", "do this first", SINCE).unwrap();
    pool_hold::named::set(&w.common, "9001 T09", "and this", SINCE).unwrap();
    pool_hold::named::set(&w.common, "9001 T78", "filed in a tree", SINCE).unwrap();
    let shown = Shown {
        empty: vec!["b2".to_owned()],
        waiting: vec!["b3".to_owned()],
        ..Shown::default()
    };
    let row = |task: &str, moved: Option<f64>, words: Option<&str>, held: Option<&str>| Waiting {
        name: format!("9001 {task}"),
        moved,
        words: words.map(str::to_owned),
        held: held.map(str::to_owned),
    };
    let late = at("2026-12-22T23:00:00Z");
    assert_eq!(
        w.ask(&shown, &[], &[]).priorities,
        [
            row("T07", None, Some("do this first"), Some("the GM's go")),
            row("T09", None, Some("and this"), None),
            row("T02", at("2026-12-22T21:00:00Z"), None, None),
            row("T03", late, None, None),
            row("T08", late, None, None),
        ]
    );
}

// Under a run list its prioritized head is the priority; a name that is no `<feature> T<n>`, a repair's, is matched whole.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_run_list_s_head_is_the_priority_and_an_open_task_handed_in_past_the_places_is_left() {
    let w = World::new("line-live-run");
    let root = w.dir.path();
    let count = json!({"builders": {"state": "1", "why": "w", "who": "E", "utc": SINCE}});
    karo_os::testkit::knobs::write(root, &count.to_string());
    karo_gate_core::ci::fixtures::tasks(
        root,
        "specs/open/features/9001-x",
        &["T01 a", "T02 b", "T03 c"],
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &tip]);
    // T02 handed in its first half, its box open
    w.pool(&[
        json!({"utc": SINCE, "event": "done", "detail": "9001 T02", "commit": tip}),
        json!({"utc": SINCE, "event": "take", "detail": "r9"}),
    ]);
    let list = json!({"run": {"tasks": ["r9", "9001 T02", "9001 T01"], "reason": "w", "utc": SINCE, "priority": ["r9", "9001 T02"]}});
    std::fs::write(w.common.join(pool_hold::FILE), list.to_string()).unwrap();
    let got = w.ask(&Shown::default(), &[], &[]).priorities;
    let names: Vec<&str> = got.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["r9"]);
    assert_eq!(got[0].moved, at(SINCE));
}

// A priority's wait is explained by its own hand-in on the way, until that is ejected, and by a task its line waits on while a builder
// works at that one, or at one that it waits on in its turn; a task still open that its line waits on
// explains it too, though nobody works there. A task the ranking offers explains nothing.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_priority_s_wait_is_explained_by_something_in_motion_or_a_task_still_open() {
    let w = World::new("line-live-moving");
    let root = w.dir.path();
    let spec = "specs/open/features/9001-x";
    karo_gate_core::ci::fixtures::tasks(root, spec, &["T02 b", "T03 c", "T04 d", "T05 e"]);
    karo_gate_core::ci::fixtures::tasks_done(root, spec, &["T01 a"]);
    for (id, on) in [("T03", "F9001.T02"), ("T05", "F9001.T03")] {
        let own = root.join(karo_gate_core::ci::fixtures::task_file(spec, id));
        karo_records::features::task_view::set_field(&own, "waits-on", on).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let on = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &on]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "a hand-in"]);
    let past = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &past]);
    w.pool(&[
        json!({"utc": SINCE, "event": "done", "detail": "9001 T01", "commit": past, "handed_in": true}),
        json!({"utc": SINCE, "event": "take", "detail": "9001 T04"}),
    ]);
    w.held(&[("b1", "9001", "T02")]);
    // a run list puts its tasks forward, whatever their feature's place in the ranking
    let list = json!({"run": {"tasks": ["9001 T02", "9001 T03", "9001 T04", "9001 T05"], "reason": "w", "utc": SINCE, "priority": ["9001 T03", "9001 T05"]}});
    std::fs::write(w.common.join(pool_hold::FILE), list.to_string()).unwrap();
    let why = |shown: &Shown, task: &str| wait(&w.common, shown, &format!("9001 {task}"));
    let ask = |shown: &Shown, task: &str| why(shown, task) == Some(Wait::Moving);
    let working = Shown::default();
    assert!(ask(&working, "T01"));
    assert!(ask(&working, "T02"));
    let ranking = policy::ranked(&crate::git::pool_tree(&w.common), "");
    let left = left_out(&ranking, "9001 T03");
    assert!(ask(&working, "T03"), "{left:?}");
    // through T03, which nobody works at
    let left = left_out(&ranking, "9001 T05");
    assert!(ask(&working, "T05"), "{left:?}");
    let finding = |kind: &'static str, task: &str| Finding {
        kind,
        line: String::new(),
        evidence: json!({"task": task}),
    };
    let found = [
        finding(PRIORITY, "9001 T01"),
        finding(PRIORITY, "9001 T04"),
        finding("other", "9001 T02"),
    ];
    assert_eq!(
        explained(&w.common, &working, &found),
        [("9001 T01".to_owned(), Wait::Moving)]
    );
    // offered, and nobody has taken it up
    assert!(!ask(&working, "T04"));
    let empty = Shown {
        empty: vec!["b1".to_owned()],
        ..Shown::default()
    };
    // nobody works at T02, which is still open: the wait is told, and wakes no one
    let open = |t: &str| Some(Wait::Open(vec![format!("9001 {t}")]));
    assert_eq!(why(&empty, "T03"), open("T02"));
    assert_eq!(why(&empty, "T05"), open("T03"));
    // a builder that ended with a question for the session is at work no more
    let asking = Shown {
        asking: vec!["b1".to_owned()],
        ..Shown::default()
    };
    assert_eq!(why(&asking, "T03"), open("T02"));
    w.lane(&[json!({"utc": SINCE, "event": "eject", "change": past, "repair": "r1"})]);
    assert!(!ask(&working, "T01"));
    // landed, its hand-in explains nothing more
    w.lane(&[]);
    assert!(ask(&working, "T01"));
    git(root, &["update-ref", "refs/heads/develop", &past]);
    assert!(!ask(&working, "T01"));
}

// A priority built and on `develop` with its box open reads as handed in, which would keep it silent: it is told as owed its tick.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_priority_landed_with_its_box_open_is_owed_its_tick() {
    let w = World::new("line-live-tick");
    let root = w.dir.path();
    karo_gate_core::ci::fixtures::tasks(root, "specs/open/features/9001-x", &["T01 a"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let on = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &on]);
    git(root, &["update-ref", "refs/heads/staging", &on]);
    w.pool(&[json!({"utc": SINCE, "event": "done", "detail": "9001 T01", "commit": on, "handed_in": true})]);
    let why = wait(&w.common, &Shown::default(), "9001 T01");
    assert_eq!(why, Some(Wait::Tick(on)));
}

// SC-003. Would catch: the session woken over a priority, marked or listed, or an empty tree of work outside the designated set, such a
// name taking a member's place, or a member's own or a lane repair's kept quiet.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn under_designated_work_only_its_own_priorities_and_empty_trees_are_compared() {
    let w = World::new("line-live-designated");
    let root = w.dir.path();
    let count = json!({"builders": {"state": "1", "why": "w", "who": "E", "utc": SINCE}});
    karo_os::testkit::knobs::write(root, &count.to_string());
    let spec = "specs/open/features/9001-x";
    karo_gate_core::ci::fixtures::tasks(root, spec, &["T01 a", "T02 b", "T03 c", "T04 d"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &tip]);
    w.held(&[
        ("b1", "9001", "T03"),
        ("b2", "9001", "T04"),
        ("b3", "9001", "T03"),
    ]);
    // b3 is held for a lane repair, whatever task it is of
    let b3 = root.join("b3").display().to_string();
    w.pool(&[
        json!({"utc": SINCE, "event": "brief", "detail": "9001 T03", "tree": b3, "repair": "r9"}),
    ]);
    let names = ["9001 T01", "r9", "9001 T02"].map(str::to_owned);
    pool_hold::run::write_priority(&w.common, &names, SINCE).unwrap();
    pool_hold::named::set(&w.common, "9001 T03", "do this", SINCE).unwrap();
    pool_hold::named::set(&w.common, "9001 T04", "and this", SINCE).unwrap();
    let shown = Shown {
        empty: ["b1", "b2", "b3"].map(str::to_owned).to_vec(),
        ..Shown::default()
    };
    let read = || {
        let a = w.ask(&shown, &[], &[]);
        let last = |p: &String| p.rsplit('/').next().unwrap().to_owned();
        let trees: Vec<String> = a.empty.iter().map(|t| last(&t.path)).collect();
        let names: Vec<String> = a.priorities.into_iter().map(|p| p.name).collect();
        (trees, names)
    };
    let (trees, all) = read();
    assert_eq!(trees, ["b1", "b2", "b3"]);
    assert_eq!(all, ["9001 T03", "9001 T04", "9001 T01"]);
    let designate = |names: &[&str]| {
        let d = pool_hold::designated::Designated {
            names: names.iter().map(|n| (*n).to_owned()).collect(),
            utc: SINCE.to_owned(),
            changed: SINCE.to_owned(),
            ..Default::default()
        };
        pool_hold::designated::change(&w.common, |was| *was = Some(d)).unwrap();
    };
    designate(&["9001 T02", "9001 T04"]);
    let (trees, all) = read();
    assert_eq!(trees, ["b2", "b3"]);
    // r9 takes the one place, no longer behind T01, which is outside
    assert_eq!(all, ["9001 T04", "r9"]);
    // with no name and no empty tree the set is never asked
    designate(&["9001 T01"]);
    let none = w.ask(&Shown::default(), &[], &[]);
    assert!(none.empty.is_empty());
}
