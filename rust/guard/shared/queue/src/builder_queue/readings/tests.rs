// The set-down's readings over a fixture clone in the develop branch layout: the performance tag, the class walk of every active
// feature, the waits a pick skips and the one pick the Stop names and `make task-start` asks. The Stop's own tests are the set-down
// guard's.

use std::path::{Path, PathBuf};

use super::{performance, policy_pick, waits_on, Lands, OpenTask};

const TASKS: &str = "- [x] T01 done\n- [ ] T02 the next thing\n- [ ] T03 later\n- [ ] GM review (make gm-reviewed F=385)\n";
// T03's start stands before T02's, so 385-x's last start, which orders it among the started features, is the one at 23:00
const START: &str = "{\"feature\": \"385-x\", \"task\": \"T03\", \"utc\": \"2026-10-18T22:00:00Z\"}\n{\"feature\": \"385-x\", \"task\": \"T02\", \"utc\": \"2026-10-18T23:00:00Z\"}\n";

// The git common directory of the coordinator's tree `c` that [`world`] builds: its checkout's `.git`.
fn common(c: &Path) -> PathBuf {
    c.parent().unwrap().parent().unwrap().join(".git")
}

// The develop branch layout with a started feature: the checkout `m` (a real repository, one empty commit), the coordinator's tree
// `m/.worktrees/coordinator` linked to it and named in the registry, answered as `c`, its feature's specs there and its task starts
// in the checkout's `.git` ([`common`]).
fn world(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("queue-readings-{tag}"));
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    let m = d.join("m");
    let c = m.join(".worktrees/coordinator");
    let git = |args: &[&str]| crate::testkit::git(Path::new("/"), args);
    let at = m.to_string_lossy().into_owned();
    git(&["init", "-q", &at]);
    git(&[
        "-C",
        &at,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "x",
    ]);
    git(&[
        "-C",
        &at,
        "worktree",
        "add",
        "-q",
        "--detach",
        &c.to_string_lossy(),
    ]);
    let entry = karo_text::builder_pool::Tree {
        tree: c.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common(&c), &[entry]).unwrap();
    std::fs::create_dir_all(c.join("specs/open/features/385-x")).unwrap();
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), TASKS);
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    std::fs::write(
        c.join("specs/open/features/385-x/spec.md"),
        "# F\n\n**Status**: Implemented\n",
    )
    .unwrap();
    (keep, c)
}

// A second feature started in the clone: its tasks, its start, its status.
fn second(c: &Path, tasks: &str, utc: &str, status: &str) {
    std::fs::create_dir_all(c.join("specs/open/features/386-y")).unwrap();
    karo_os::testkit::tasks::put(&c.join("specs/open/features/386-y"), tasks);
    std::fs::write(
        c.join("specs/open/features/386-y/spec.md"),
        format!("# F\n\n**Status**: {status}\n"),
    )
    .unwrap();
    let starts =
        format!("{{\"feature\": \"386-y\", \"task\": \"T01\", \"utc\": \"{utc}\"}}\n{START}");
    std::fs::write(common(c).join("task-starts.jsonl"), starts).unwrap();
}

// The scheduling policy's class pick ([`policy_pick`]) for the clone `c`, `prefer` the feature the turn worked, as an open task.
fn next(c: &Path, prefer: &str) -> Option<OpenTask> {
    policy_pick(&common(c), prefer).unwrap().map(|p| OpenTask {
        feature: p.feature,
        id: p.tasks.join(","),
        title: p.title,
    })
}

fn landed(tasks: &str, t1: &str, ok: bool) -> String {
    format!(
        r#"{{"ev":"Phase","src":"land","step":"end","t1":"{t1}","code":0,"make":"land",{tasks},"landed":{ok}}}"#
    )
}

// A line that quotes `[perf]` in its prose too: a performance task by its tag alone.
const T28: &str = "[perf] Performance work goes first (FR-013, the GM 2026-11-20): a [perf] tag or PERF=1 marks a task";

#[test]
fn performance_work_is_its_tag_after_the_id_or_the_checklist_perf_1_writes() {
    assert!(performance("T28", T28, ""));
    assert!(performance("T03", "[P] [US1] [perf] x", ""));
    assert!(performance("T03", "[perf]", ""));
    // a tag quoted in prose, a word that only starts with it, or a tag after the title's first words is no mark
    assert!(!performance("T05", "a [perf] tag quoted in the title", ""));
    assert!(!performance("T05", "[perf-ish] x", ""));
    assert!(!performance("T05", "[P] x [perf]", ""));
    // a moved task's leading `(<feature> T<n>)` stands before its tags
    assert!(performance(
        "T509",
        "(451 T509) [perf] [benefit: 0.1 min/day, GUESS] x",
        ""
    ));
    assert!(performance(
        "T22",
        "(451 T22) [perf] (waits: a day) The close",
        ""
    ));
    assert!(performance("T09", "(451 T9) [bugfix] [perf] x", ""));
    assert!(performance("S968", "(moved from 477 T632) [perf] x", ""));
    // only that one form: other prose in parentheses, or the tag after the title's first words, is still no mark
    assert!(!performance("T05", "(waits: T02) [perf] x", ""));
    assert!(!performance("T05", "(451 T509) x [perf]", ""));
    assert!(!performance("T05", "(451 T509)[perf] x", ""));
    // `make task-add ... PERF=1`'s mark: the section's checklist heading, its own id's alone
    let plan = "### T07 (why)\n\n### T07 Performance checklist (docs/process/performance-checklist.md - prompts)\n";
    assert!(performance("T07", "the title", plan));
    assert!(!performance("T70", "the title", plan));
    assert!(!performance("T0", "the title", plan));
}

// Every open performance task of every active feature is listed, the waiting ones too, a held feature and a parked stage's task
// left out, the preferred feature first; PERF=1's heading read from the plan's headings alone.
#[test]
fn every_open_performance_task_of_every_active_feature_is_listed() {
    let (_dir, c) = world("perf-all");
    let git = common(&c);
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), "- [ ] T02 [perf] (waits: a full day after T03 lands) the close\n- [ ] T03 later\n- [ ] T05 [perf] phase: homesteads, parked\n- [ ] T06 the checklist one\n");
    std::fs::write(
        c.join("specs/open/features/385-x/plan.md"),
        "## a\ntext ### T03 Performance checklist\n",
    )
    .unwrap();
    let t06 = karo_os::testkit::tasks::path(&c.join("specs/open/features/385-x"), "T06", true);
    let own = std::fs::read_to_string(&t06).unwrap();
    std::fs::write(&t06, own + "\n### T06 Performance checklist (prompts)\n").unwrap();
    let parks = "printf 'phase: homesteads\\tthe stage homesteads is parked\\n'";
    crate::testkit::parks(&c, parks);
    second(
        &c,
        "- [ ] T04 [perf] split the suite\n",
        "2026-10-18T22:00:00Z",
        "Draft",
    );
    let ids = |prefer: &str| -> Vec<String> {
        super::open_performance(&c, &git, prefer)
            .unwrap()
            .iter()
            .map(|t| format!("{} {}", t.feature, t.id))
            .collect()
    };
    // the latest start first (385-x at 23:00), its waiting T02 listed; 386-y's after
    assert_eq!(ids(""), vec!["385-x T02", "385-x T06", "386-y T04"]);
    assert_eq!(ids("386-y"), vec!["386-y T04", "385-x T02", "385-x T06"]);
    // a held feature offers none unless preferred
    let hold = r#"{"trigger": "ask:set-down-386-talk", "ruling": "continue", "what": "386 starts no new task.", "utc": "2026-11-23T14:42:15Z"}"#;
    std::fs::write(
        c.join("specs/open/features/386-y/arbiter.jsonl"),
        format!("{hold}\n"),
    )
    .unwrap();
    assert_eq!(ids(""), vec!["385-x T02", "385-x T06"]);
    assert_eq!(ids("386-y"), vec!["386-y T04", "385-x T02", "385-x T06"]);
    // no plan.md: the heading in T06's own file is read all the same
    std::fs::remove_file(c.join("specs/open/features/385-x/plan.md")).unwrap();
    assert_eq!(ids(""), vec!["385-x T02", "385-x T06"]);
    // a feature with no open box
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), "- [x] T01 done\n");
    assert!(ids("").is_empty());
    assert!(ids("999-gone").is_empty());
    std::fs::write(git.join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(super::open_performance(&c, &git, "").is_err());
}

// ONE RULE, task-start's too: `make task-start`'s performance-first pick ([`policy_pick`]) skips a performance task that waits - on
// a landing (one task, or a range with one open) or on an open task (`after T<n>`) - so the start of other work needs no
// `PERF_LATER_OK` for it. A bare date is no wait, since a typed date would be an escape with no reason recorded; nor is a clause
// that does not parse, so that it fails toward a start the session sees named.
#[test]
fn task_start_s_performance_picker_skips_a_waiting_task() {
    let (_dir, c) = world("perf-waits");
    karo_text::env::set("KARO_EVENTS_DIR", c.join("events"));
    karo_text::env::unset("KARO_WAITS_NOW");
    let write =
        |tasks: &str| karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), tasks);
    let picked = || next(&c, "385-x").map(|t| t.id);
    let tasks = |second: &str| {
        format!("- [{second}] T02 the next thing\n- [ ] T04 [perf] (waits: T02 lands) the second's follow-up\n- [ ] T05 [P] [perf] (waits: T01-T03 land) a range with one open\n- [ ] T06 [perf] a faster gate after T02\n- [ ] T08 [perf] a faster check\n")
    };
    write(&tasks(" "));
    assert_eq!(picked().as_deref(), Some("T08"));
    // the second landed: the first task that waited on it is named
    write(&tasks("x"));
    assert_eq!(picked().as_deref(), Some("T04"));
    write("- [ ] T02 the next thing\n- [ ] T05 [perf] (waits: 2999-01-01) a bare date\n");
    assert_eq!(picked().as_deref(), Some("T05"));
    // Nor is a UTC time on a performance task, for the same reason, while any other task waits until it
    write("- [ ] T02 the next thing\n- [ ] T05 [perf] (waits: 2999-01-01T00:00Z) a time\n");
    assert_eq!(picked().as_deref(), Some("T05"));
    let timed = |time: &str| {
        let title = format!("(waits: {time}) the cap");
        let boxes = [("T02".to_owned(), title.clone())];
        waits_on(&c, "385-x", &boxes, ("T02", &title), &mut Lands::new()).unwrap()
    };
    assert_eq!(
        timed("2999-01-01T00:00Z").as_deref(),
        Some("the time its line gives, 2999-01-01T00:00:00Z")
    );
    assert_eq!(timed("2026-01-01T00:00Z"), None);
    write("- [ ] T02 the next thing\n- [ ] T05 [perf] (waits: when the GM says) an unread wait\n");
    assert_eq!(picked().as_deref(), Some("T05"));
    // a task ticked with no land line landed long ago; no log at all reads as none
    write(
        "- [x] T01 done\n- [ ] T04 [perf] (waits: a full day after T01 lands) the measured day\n",
    );
    assert_eq!(picked().as_deref(), Some("T04"));
    // a full-day wait reads the log, and a log that is not text counts as no wait, the task named
    std::fs::create_dir_all(c.join("events")).unwrap();
    std::fs::write(c.join("events/385-x.jsonl"), b"\xff\xfe\n").unwrap();
    assert_eq!(picked().as_deref(), Some("T04"));
    karo_text::env::unset("KARO_EVENTS_DIR");
}

// ONE PICK, task-start's too. What the Stop names, `make task-start` takes ([`super::policy_departure`] names no departure for the
// pick itself, nor for work of its class and form); a start of no class is a departure naming that pick; and with no class work
// that can start there is none to depart from.
#[test]
fn the_stop_s_pick_is_a_start_the_policy_takes_and_a_classless_start_departs_from_it() {
    let (_dir, c) = world("sched-one");
    let git = common(&c);
    let boxes = "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n- [ ] T04 [bugfix] another\n";
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), boxes);
    let ask = |ids: &[&str]| -> Vec<String> { ids.iter().map(|t| (*t).to_owned()).collect() };
    let p = policy_pick(&git, "385-x").unwrap().unwrap();
    assert_eq!(
        (p.key.as_str(), p.tasks.join(",")),
        ("385", "T03".to_owned())
    );
    let departs = |a: &[String]| super::policy_departure(&git, "385-x", a).unwrap();
    assert_eq!(departs(&ask(&["T03"])), None);
    assert_eq!(departs(&ask(&["T04"])), None);
    // a bundle is asked by each member: one of no class beside a class task departs
    assert_eq!(departs(&ask(&["T02", "T04"])), Some(p.clone()));
    assert_eq!(departs(&ask(&["T02"])), Some(p));
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T02 the next thing\n",
    );
    assert_eq!(departs(&ask(&["T02"])), None);
}

// The landings are read once a ranking - two class tasks waiting a day on one landing are both skipped by one read.
#[test]
fn the_policy_pick_reads_a_feature_s_landings_once_for_every_wait() {
    let (_dir, c) = world("sched-lands");
    let events = c.join("events");
    std::fs::create_dir_all(&events).unwrap();
    karo_text::env::set("KARO_EVENTS_DIR", &events);
    karo_text::env::set("KARO_WAITS_NOW", "2026-11-21T20:00:00Z");
    let land = landed(r#""tasks":["T01"]"#, "2026-11-21T10:00:00Z", true);
    std::fs::write(events.join("385-x.jsonl"), format!("{land}\n")).unwrap();
    let day = "(waits: a full day after T01 lands)";
    let boxes = format!(
        "- [x] T01 done\n- [ ] T04 [perf] {day} a\n- [ ] T05 [perf] {day} b\n- [ ] T06 [perf] c\n"
    );
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), boxes);
    assert_eq!(next(&c, "385-x").map(|t| t.id).as_deref(), Some("T06"));
    karo_text::env::unset("KARO_WAITS_NOW");
    karo_text::env::unset("KARO_EVENTS_DIR");
}

// The policy's pick reads the coordinator's tree, never the common directory's parent: the checkout's `.git` registry names the
// coordinator's tree under its `.worktrees/`, and the tasks there are ranked, not the checkout's.
#[test]
fn the_policy_pick_reads_the_coordinator_s_tree() {
    let (_dir, c) = world("layout");
    let boxes = "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n";
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), boxes);
    // the main checkout's own specs/ is main's, with nothing open
    let m = c.parent().unwrap().parent().unwrap();
    std::fs::create_dir_all(m.join("specs/open/features/385-x")).unwrap();
    karo_os::testkit::tasks::put(
        &m.join("specs/open/features/385-x"),
        "- [x] T02 the next thing\n",
    );
    let common = common(&c);
    let pick = policy_pick(&common, "385-x").unwrap().unwrap();
    assert_eq!(
        (pick.tasks.join(","), pick.title),
        (
            "T03".to_owned(),
            "[bugfix] [touches: none] the wrong count".to_owned()
        )
    );
    let departs = super::policy_departure(&common, "385-x", &["T02".to_owned()]).unwrap();
    assert_eq!(departs.map(|p| p.tasks.join(",")).as_deref(), Some("T03"));
}

// A landing is read by its time - a batch's for each of its tasks, a lone task's by its `task` - and a line with no time a reader
// can place, or one that did not land, is none.
#[test]
fn a_feature_s_landings_are_its_tasks_latest_and_a_line_with_no_time_is_none() {
    let dir = karo_os::tempdir::TempDir::new("landings");
    karo_text::env::set("KARO_EVENTS_DIR", dir.join("events"));
    let log = karo_text::layout::log_path(&dir, "385-x");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let lines = [
        landed(r#""tasks":["T02","T03"]"#, "2026-11-21T08:00:00Z", true),
        landed(r#""task":"T02""#, "2026-11-22T08:00:00Z", true),
        landed(r#""task":"T04""#, "no time", true),
        landed(r#""task":"T05""#, "2026-11-22T08:00:00Z", false),
    ];
    std::fs::write(&log, lines.join("\n")).unwrap();
    let got = super::landings(&dir, "385-x").unwrap();
    let mut tasks: Vec<&str> = got.keys().map(String::as_str).collect();
    tasks.sort_unstable();
    assert_eq!(tasks, ["T02", "T03"]);
    assert_eq!(got["T02"] - got["T03"], super::DAY_MICROS);
    // a log that cannot be opened is an error, never no landing
    let shut = std::os::unix::fs::PermissionsExt::from_mode(0o000);
    std::fs::set_permissions(&log, shut).unwrap();
    assert!(super::landings(&dir, "385-x")
        .unwrap_err()
        .contains("385-x"));
}

// The newest of a feature's set-down rulings is the one that holds it: a later `restart` lifts an earlier `continue`.
// Asserts SESSION_SET_DOWN_CHECKED.held_unnamed.
#[test]
fn a_feature_s_newest_set_down_ruling_is_the_one_that_holds_it() {
    let dir = karo_os::tempdir::TempDir::new("newest-ruling");
    let log = dir.join("specs/open/features/386-y/arbiter.jsonl");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let row = |ruling: &str, day: u32| {
        format!(
            r#"{{"trigger":"ask:set-down-386-talk","ruling":"{ruling}","utc":"2026-11-{day}T00:00:00Z"}}"#
        )
    };
    let held = |rows: &[String]| {
        std::fs::write(&log, rows.join("\n")).unwrap();
        super::holds::newest(&dir, "386-y").is_some()
    };
    assert!(held(&[row("restart", 20), row("continue", 23)]));
    assert!(!held(&[row("continue", 20), row("restart", 23)]));
    assert!(held(&[row("continue", 23), row("restart", 20)]));
}

// A task's file may wait on another feature's task, on a feature or on a standalone task; one found nowhere still holds it.
// Asserts SESSION_SET_DOWN_CHECKED.waiting_unnamed.
#[test]
fn a_wait_outside_the_feature_holds_a_task_until_it_is_met() {
    let (_dir, c) = world("outside-waits");
    let put = |rel: &str, text: &str| {
        let p = c.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    put(
        "specs/open/features/900-other/spec.md",
        "# X\n\n**Status**: Open\n",
    );
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/900-other"),
        "- [ ] T01 open\n- [x] T02 done\n",
    );
    put(
        "specs/open/features/901-shut/spec.md",
        "# X\n\n**Status**: Done\n",
    );
    let on = |word: &str| {
        let title = format!("[touches: none] [waits-on: {word}] a task");
        let boxes = [("T07".to_owned(), title.clone())];
        super::waits_on(
            &c,
            "385-x",
            &boxes,
            ("T07", &title),
            &mut super::Lands::default(),
        )
        .unwrap()
    };
    for open in ["F900.T01", "F900", "S118", "F902"] {
        assert_eq!(on(open).as_deref(), Some(open));
    }
    assert_eq!(on("F900.T02, S118").as_deref(), Some("S118"));
    for met in ["F900.T02", "F901"] {
        assert_eq!(on(met), None, "{met}");
    }
}

// Would catch: a feature's task files read again by each class walk of one ranking, or its boxes kept past the ranking.
#[test]
fn a_features_open_boxes_are_read_once_a_ranking() {
    let d = karo_os::tempdir::TempDir::new("queue-readings-boxes");
    let feature = d.join("specs/open/features/385-x");
    std::fs::create_dir_all(&feature).unwrap();
    let write = |text: &str| karo_os::testkit::tasks::put(&feature, text);
    let open = || {
        super::active(d.path(), &[], "385-x", "", false)
            .unwrap()
            .len()
    };
    write(TASKS);
    assert_eq!(open(), 2);
    {
        let _ranking = crate::builder_queue::memo::Scope::begin();
        assert_eq!(open(), 2);
        write("- [ ] T02 the next thing\n");
        assert_eq!(open(), 2);
    }
    assert_eq!(open(), 1);
}
