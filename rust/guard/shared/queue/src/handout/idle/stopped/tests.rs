// A task whose builder stopped in its held tree is named to be briefed again, oldest hold first, up to the restart limit.

use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use super::*;
use karo_os::tempdir::TempDir;
use serde_json::json;

// Would catch: a stopped task outside the designated work briefed again while it stands, or never again once it is over.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_run_list_builder_put_off_by_designated_work_is_named_once_that_is_over() {
    let mut w = World::new("put-off");
    w.hold("b1", "T36", "2026-12-22T01:00:00Z");
    w.line(
        json!({"event": "brief", "kind": "fix"}),
        "b1",
        "2026-12-22T01:00:00Z",
    );
    w.start("b1", "2026-12-22T01:00:05Z", "/a.log");
    assert!(w.names().is_empty());
    let lane = karo_text::names::lane_dir(w.common()).join(karo_text::names::LANE_LOG);
    let was = std::fs::read_to_string(&lane).unwrap();
    let end = json!({"utc": "2026-12-22T02:00:00Z", "event": "move", "move": "run-ended", "task": "491 T36", PUT_OFF: true});
    std::fs::write(&lane, format!("{was}{end}\n")).unwrap();
    assert_eq!(w.names().len(), 1);
}

const NOW: &str = "2026-12-22T03:58:00Z";

fn secs(utc: &str) -> f64 {
    karo_os::iso::parse(utc).unwrap()
}

// A git common directory with a pool, its log and a fake `/proc`.
struct World {
    dir: TempDir,
    trees: Vec<Tree>,
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(&format!("stopped-{tag}"));
        std::fs::create_dir_all(dir.path().join("proc")).unwrap();
        World {
            dir,
            trees: Vec::new(),
        }
    }

    fn common(&self) -> &Path {
        self.dir.path()
    }

    fn tree(&self, name: &str) -> PathBuf {
        self.dir.path().join(".worktrees").join(name)
    }

    fn hold(&mut self, name: &str, task: &str, since: &str) {
        self.trees.push(Tree {
            tree: self.tree(name),
            feature: "491".to_owned(),
            tasks: vec![task.to_owned()],
            since: since.to_owned(),
        });
        karo_text::builder_pool::write(self.common(), &self.trees).unwrap();
    }

    fn line(&self, mut line: Value, name: &str, utc: &str) {
        line["utc"] = json!(utc);
        line["tree"] = json!(self.tree(name));
        let log = self.common().join(karo_text::names::POOL_LOG);
        let was = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{was}{line}\n")).unwrap();
    }

    fn brief(&self, name: &str, utc: &str) {
        self.line(
            json!({"event": "brief", "kind": "fix", "hand": true}),
            name,
            utc,
        );
    }

    fn end(&self, name: &str, started: &str, utc: &str) {
        let gone = self.dir.path().join("gone.jsonl");
        self.line(
            json!({"event": super::super::hand::EVENT, "started": started, "transcript": gone}),
            name,
            utc,
        );
    }

    // A run-list builder launched in the tree `name` at `utc`, its start on the lane's log under its sweep's time, from before the brief.
    fn start(&self, name: &str, utc: &str, log: &str) {
        self.launch(name, utc, log);
        let line = json!({"utc": "2026-12-22T00:59:00Z", "event": "move", "move": "run-dispatch", "builder": self.tree(name), "agent_log": log});
        let lane = karo_text::names::lane_dir(self.common()).join(karo_text::names::LANE_LOG);
        std::fs::write(lane, format!("{line}\n")).unwrap();
    }

    fn launch(&self, name: &str, utc: &str, log: &str) {
        let record = karo_lane_facts::launched::path(self.common());
        std::fs::create_dir_all(record.parent().unwrap()).unwrap();
        let line = json!({"utc": utc, "tree": self.tree(name), "agent_log": log});
        std::fs::write(record, format!("{line}\n")).unwrap();
    }

    fn claude_in(&self, name: &str) {
        self.process_in(name, "claude\0-p\0");
    }

    fn process_in(&self, name: &str, argv: &str) {
        let p = self.dir.path().join("proc/42");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("cmdline"), argv).unwrap();
        std::os::unix::fs::symlink(self.tree(name), p.join("cwd")).unwrap();
    }

    fn at(&self, now: &str) -> Vec<Stopped> {
        let now = UNIX_EPOCH + Duration::from_secs_f64(secs(now));
        stopped(self.common(), &self.dir.path().join("proc"), now)
    }

    fn names(&self) -> Vec<String> {
        self.at(NOW).iter().map(Stopped::name).collect()
    }
}

// Two tasks stopped in their held trees: 491 T35 at 03:18 and T36 at 03:31Z.
fn night(tag: &str) -> World {
    let mut w = World::new(tag);
    w.hold("b2", "T36", "2026-12-22T01:30:00Z");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    w.brief("b2", "2026-12-22T01:30:01Z");
    w.brief("b1", "2026-12-22T01:00:01Z");
    w.end("b1", "2026-12-22T01:00:30Z", "2026-12-22T03:18:00Z");
    w.end("b2", "2026-12-22T01:30:30Z", "2026-12-22T03:31:00Z");
    w
}

// Catches a fresh builder sent into a tree whose hand-in, asked by the builder that ended, is still under way.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_tree_still_handing_in_is_not_stopped_until_that_ends() {
    let w = night("hand-in");
    w.process_in("b1", "make\0builder-done\0T=T35\0");
    assert_eq!(w.names(), ["491 T36"]);
    std::fs::remove_dir_all(w.dir.path().join("proc/42")).unwrap();
    assert_eq!(w.names(), ["491 T35", "491 T36"]);
}

// Catches a stopped builder's tree left to stand until someone looks.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_task_whose_builder_ended_is_named_with_its_brief_oldest_hold_first() {
    let w = night("ends");
    let found = w.at(NOW);
    assert_eq!(w.names(), ["491 T35", "491 T36"]);
    assert_eq!(
        found[0].said("builder-next"),
        "builder-next: FIRST, ahead of any new pick - 491 T35 holds b1 with no builder in it (its builder ended 2026-12-22T03:18:00Z): brief it again there (resume 1 of 2)\n  make builder-brief T=T35 F=491 KIND=fix\n"
    );
    // a builder in its tree again: only the other
    w.claude_in("b1");
    assert_eq!(w.names(), ["491 T36"]);
}

// Catches a brief again offered while the one before is being started, and an empty pool or a hold with no brief read as stopped.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_builder_being_started_is_waited_for_and_one_that_died_is_named() {
    let mut w = night("again");
    assert_eq!(w.names().len(), 2);
    w.brief("b1", "2026-12-22T03:57:00Z");
    assert_eq!(w.names(), ["491 T36"]);
    // no builder five minutes on: it died, or never started
    let found = w.at("2026-12-22T04:02:00Z");
    assert_eq!(
        (found[0].name(), found[0].briefs),
        ("491 T35".to_owned(), 2)
    );
    let said = found[0].said("builder-next");
    assert!(said.contains("(its builder died without a stop)"), "{said}");
    assert!(said.contains("(resume 2 of 2)"), "{said}");
    w.hold("b3", "T44", "2026-12-22T01:00:00Z");
    assert_eq!(w.names(), ["491 T36"]);
    assert!(World::new("none").names().is_empty());
}

// Catches a limit passed in silence: the third brief again is the session's to judge, its text holding no command to run.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn past_the_restart_limit_it_is_the_session_s() {
    let w = night("over");
    w.brief("b1", "2026-12-22T03:30:00Z");
    w.brief("b1", "2026-12-22T03:40:00Z");
    let found = w.at(NOW);
    assert!(found[0].over() && !found[1].over());
    let said = found[0].said("builder-next");
    let judged = "briefed again 2 times already, so it is yours to judge";
    assert!(said.contains(judged), "{said}");
    assert!(!said.contains("make builder-brief"), "{said}");
}

// Catches the runner's own run-list builder briefed twice, once here and once by its resume.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_run_list_builder_is_the_runner_s_and_its_repair_builder_is_not() {
    let mut w = World::new("whose");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    w.line(
        json!({"event": "brief", "kind": "fix"}),
        "b1",
        "2026-12-22T01:00:01Z",
    );
    w.start("b1", "2026-12-22T01:00:02Z", "a.log");
    assert!(w.names().is_empty());
    w.hold("b2", "T19", "2026-12-22T01:00:00Z");
    w.line(
        json!({"event": "brief", "kind": "fixup", "repair": "r692", "runner": true, "args": "CRATE=\"rust/x\""}),
        "b2",
        "2026-12-22T01:00:01Z",
    );
    let found = w.at(NOW);
    assert_eq!(w.names(), ["491 T19 (repair r692)"]);
    assert_eq!(found[0].short(), "repair r692");
    assert_eq!(
        found[0].command(),
        "make builder-brief T=T19 F=491 KIND=fixup REPAIR=r692 CRATE=\"rust/x\""
    );
}

// Catches a repair offered for good under the tasks its tree was first held for, once a later ejection joined it: `make builder-brief`
// refuses it as not the entry's (r740, 2026-12-27, 29 refusals).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_joined_since_its_brief_is_named_by_its_entry() {
    let mut w = World::new("joined");
    w.hold("b2", "T19", "2026-12-22T01:00:00Z");
    w.line(
        json!({"event": "brief", "kind": "fix", "repair": "r740", "runner": true}),
        "b2",
        "2026-12-22T01:00:01Z",
    );
    let file = karo_text::names::lane_dir(w.common()).join(repairs::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let eject = json!({"utc": "2026-12-22T00:59:00Z", "event": "eject", "batch": "check-9", "change": "8".repeat(40), "repair": "r740", "why": "red"});
    std::fs::write(
        file.with_file_name(karo_text::names::LANE_LOG),
        format!("{eject}\n"),
    )
    .unwrap();
    let entry = |tasks: &[&str]| {
        let e = json!({"utc": "2026-12-22T00:59:00Z", "repair": "r740", "feature": "491-x", "tasks": tasks, "kind": "fix", "ejected": ["8".repeat(40)], "batch": "check-9", "why": "red", "units": ["hooks-changed"], "attempt": "/l/a.log"});
        std::fs::write(&file, format!("{e}\n")).unwrap();
    };
    entry(&["T19"]);
    let found = w.at(NOW);
    assert_eq!(found[0].joined, None);
    assert_eq!(found[0].name(), "491 T19 (repair r740)");
    entry(&["T19", "T20"]);
    let found = w.at(NOW);
    assert_eq!(found[0].name(), "491 T19,T20 (repair r740)");
    let filed = repairs::open(w.common());
    assert_eq!(found[0].command(), filed[0].command());
    assert!(found[0].command().contains("T=T19,T20 F=491 KIND=fix"));
}

// Catches a tree held empty for good: its runner killed after the brief took it and before its builder's start was logged, which leaves
// `resume` no dispatch to know the builder by.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_run_list_brief_cut_off_before_its_builder_s_start_is_named_once_the_grace_is_over() {
    let mut w = World::new("cut-off");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    let brief = json!({"event": "brief", "kind": "fix"});
    w.line(brief.clone(), "b1", "2026-12-22T01:00:01Z");
    assert!(w.at("2026-12-22T01:05:00Z").is_empty(), "within the grace");
    let found = w.at("2026-12-22T01:05:01Z");
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].command(),
        "make builder-brief T=T35 F=491 KIND=fix"
    );
    // launched, its start not logged: its end would be read by no one
    w.launch("b1", "2026-12-22T01:00:02Z", "a.log");
    assert_eq!(w.names().len(), 1);
    // its start logged: the runner's to read
    w.start("b1", "2026-12-22T01:00:02Z", "a.log");
    assert!(w.names().is_empty());
    // the next brief of it cut off: the start before that brief is not its own
    w.line(brief, "b1", "2026-12-22T02:00:01Z");
    assert_eq!(w.at(NOW)[0].briefs, 2);
}

// Catches a tree standing empty through the grace though the runner that briefed it is gone (528 T69 in light8, 2026-12-25), and one
// whose runner still lives, or whose builder's start is logged, briefed a second time.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_brief_whose_runner_is_gone_waits_out_no_grace() {
    let mut w = World::new("runner-gone");
    let (briefed, soon) = ("2026-12-22T01:00:01Z", "2026-12-22T01:00:07Z");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    w.line(json!({"event": "brief", "kind": "fix"}), "b1", briefed);
    let lock = briefing::task_path(w.common(), "491", "T35");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, format!("77 {}", briefing::BRIEFS)).unwrap();
    let runner = w.dir.path().join("proc/77");
    std::fs::create_dir_all(&runner).unwrap();
    assert!(w.at(soon).is_empty(), "its runner lives");
    std::fs::remove_dir(&runner).unwrap();
    assert_eq!(w.at(soon).len(), 1);
    assert_eq!(briefed_of(&w), 1);
    w.start("b1", "2026-12-22T01:00:02Z", "a.log");
    assert!(w.at(soon).is_empty(), "started");
    // the path that filed a repair says it by its turn's mark; a hand's brief of the repair says nothing of its session
    let mut r = World::new("filer-gone");
    r.hold("b2", "T19", "2026-12-22T01:00:00Z");
    let brief = |by: &str| {
        let mut line = json!({"event": "brief", "kind": "fixup", "repair": "r692"});
        line[by] = json!(true);
        r.line(line, "b2", briefed);
    };
    brief("runner");
    let turn = briefing::path(r.common(), "r692");
    std::fs::create_dir_all(turn.parent().unwrap()).unwrap();
    assert!(r.at(soon).is_empty());
    std::fs::write(&turn, briefing::MARK).unwrap();
    assert_eq!(r.at(soon).len(), 1);
    brief("hand");
    assert!(r.at(soon).is_empty());
}

fn briefed_of(w: &World) -> usize {
    super::briefed(w.common(), &w.trees[0])
}

// Catches a held tree with no builder left out of what the wait reads because its restart is not this module's to make: a run-list
// builder's, whose start is logged, and one whose hand-in was refused.
#[test]
fn a_tree_whose_restart_is_another_s_stands_all_the_same() {
    let mut w = World::new("standing");
    let since = "2026-12-22T01:00:00Z";
    let brief = json!({"event": "brief", "kind": "fix"});
    w.hold("b1", "T35", since);
    w.line(brief, "b1", "2026-12-22T01:00:01Z");
    w.start("b1", "2026-12-22T01:00:02Z", "a.log");
    w.hold("b2", "T36", since);
    w.brief("b2", "2026-12-22T01:00:01Z");
    let reports = w.common().join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    std::fs::write(reports.join("491-T36.md"), "STATE: 491 T36; refused: x\n").unwrap();
    assert!(w.names().is_empty());
    let now = UNIX_EPOCH + Duration::from_secs_f64(secs(NOW));
    let found = standing(w.common(), &w.dir.path().join("proc"), now);
    let names: Vec<String> = found.iter().map(Stopped::name).collect();
    assert_eq!(names, ["491 T35", "491 T36"]);
}

// Catches a refused hand-in, the session's to answer, briefed round again, and a held task briefed over its hold.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refused_hand_in_and_a_held_task_are_left_to_the_session() {
    let w = night("refused");
    let reports = w.common().join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    std::fs::write(
        reports.join("491-T35.md"),
        "STATE: hand-in refused, claims owed\n",
    )
    .unwrap();
    assert_eq!(w.names(), ["491 T36"]);
    // an edit refused is no hand-in's
    let edit = "STATE: 491 T36; NOT met: red, the edit refused past the context cap\n";
    std::fs::write(reports.join("491-T36.md"), edit).unwrap();
    assert_eq!(w.names(), ["491 T36"]);
    // a report from before this brief is another builder's
    let f = std::fs::File::options()
        .append(true)
        .open(reports.join("491-T35.md"));
    f.unwrap().set_modified(UNIX_EPOCH).unwrap();
    assert_eq!(w.names().len(), 2);
    let hold =
        |n: &str| karo_lane::pool_hold::set(w.common(), &[n.to_owned()], "waits on the GM", NOW);
    hold("491 T36").unwrap();
    assert_eq!(w.names(), ["491 T35"]);
    // a repair is held by its id
    let mut r = World::new("held-repair");
    r.hold("b2", "T19", "2026-12-22T01:00:00Z");
    r.line(
        json!({"event": "brief", "kind": "fixup", "repair": "r692", "hand": true}),
        "b2",
        "2026-12-22T01:00:01Z",
    );
    assert_eq!(r.names().len(), 1);
    karo_lane::pool_hold::set(r.common(), &["r692".to_owned()], "its batch waits", NOW).unwrap();
    assert!(r.names().is_empty());
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_report_is_named_for_its_repair_where_its_task_is_not_that_repair() {
    assert_eq!(report_name("486", "T12", "r526"), "486-T12-r526");
    assert_eq!(report_name("486", "T12", ""), "486-T12");
    assert_eq!(report_name("main", "r5", "r5"), "main-r5");
}

// Catches built work left in its tree for good once what its builder waited for has come: the runner's own end leaves it to the hold, and
// the ranking offers no task that holds a tree.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_run_list_builder_that_waited_is_named_once_its_wait_is_over() {
    let mut w = World::new("waited");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    // briefed three times, past the limit of failed tries
    for m in 1..=3 {
        let utc = format!("2026-12-22T01:0{m}:00Z");
        w.line(json!({"event": "brief", "kind": "fix"}), "b1", &utc);
    }
    w.start("b1", "2026-12-22T01:03:02Z", "a.log");
    let lane = karo_text::names::lane_dir(w.common()).join(karo_text::names::LANE_LOG);
    let started = std::fs::read_to_string(&lane).unwrap();
    let hold = |utc: &str, until: &str| {
        let m = json!({"utc": utc, "event": "move", "move": early::EARLY, "task": "491 T35", "built": true, "until": until});
        std::fs::write(&lane, format!("{started}{m}\n")).unwrap();
    };
    hold("2026-12-22T02:00:00Z", "2999-01-01T00:00:00Z");
    assert!(w.names().is_empty(), "it waits still");
    hold("2026-12-22T02:00:00Z", "2026-12-22T03:00:00Z");
    let found = w.at(NOW);
    assert_eq!(w.names(), ["491 T35"]);
    assert!(!found[0].over());
    let said = found[0].said("builder-next");
    let come = "brief it again there (what it waited for has come)";
    assert!(said.contains(come), "{said}");
    // a hold from before its last brief is an earlier builder's
    hold("2026-12-22T01:02:30Z", "2026-12-22T01:02:40Z");
    assert!(w.names().is_empty());
}

// Would catch: S1911 of 2026-12-26, its refused hand-in answered, left in its tree until someone put it on the list again; and one briefed
// while the answer is still being written, or over a hold or its report's own wait.
// Asserts POOL_TREES_KEPT_BUSY.answered_taken_up.
#[test]
fn a_refused_hand_in_the_session_answered_is_named_once_nothing_holds_it() {
    let mut w = World::new("answered");
    w.hold("b1", "T35", "2026-12-22T01:00:00Z");
    // past the limit of failed tries, by a builder of the run list
    for m in 1..=3 {
        let utc = format!("2026-12-22T01:0{m}:00Z");
        w.line(json!({"event": "brief", "kind": "fix"}), "b1", &utc);
    }
    w.start("b1", "2026-12-22T01:03:02Z", "a.log");
    let lane = karo_text::names::lane_dir(w.common()).join(karo_text::names::LANE_LOG);
    let run = json!({"utc": "2026-12-22T01:03:01Z", "event": "move", "move": "run-dispatch", "task": "491 T35", "builder": w.tree("b1"), "agent_log": "a.log"});
    let end = json!({"utc": "2026-12-22T02:00:00Z", "event": "move", "move": "run-ended", "task": "491 T35", "agent_log": "a.log"});
    let log = |more: &str| std::fs::write(&lane, format!("{run}\n{end}\n{more}")).unwrap();
    log("");
    let put = |rel: &str, text: &str, utc: &str| {
        let p = w.common().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs_f64(secs(utc)))
            .unwrap();
    };
    let state = "STATE: NOT met: the hand-in is refused\n";
    put("karo-reports/491-T35.md", state, "2026-12-22T01:59:00Z");
    assert!(w.names().is_empty(), "nobody answered");
    let notes = "karo-handoffs/491-T35-notes.md";
    put(notes, "clear it", "2026-12-22T03:57:00Z");
    assert!(w.names().is_empty(), "it may still be being written");
    put(notes, "clear it", "2026-12-22T03:00:00Z");
    let found = w.at(NOW);
    assert_eq!(w.names(), ["491 T35"]);
    assert!(!found[0].over());
    // its report's own wait, then a hold, stand before the answer
    let m = json!({"utc": "2026-12-22T02:00:00Z", "event": "move", "move": early::EARLY, "task": "491 T35", "until": "2999-01-01T00:00:00Z"});
    log(&format!("{m}\n"));
    assert!(w.names().is_empty());
    log("");
    let on = ["tools:b5cd556fc4".to_owned()];
    let name = ["491 T35".to_owned()];
    karo_lane::pool_hold::set_as(w.common(), &name, ("its tools", NOW), (None, &on)).unwrap();
    assert!(w.names().is_empty());
}
