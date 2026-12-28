// The day's question asked, and the clone the two other askings' tests stand in too, each driven through its passes as the watchdog would: an agent's start and end are
// written into the asking's file by the test.

use std::cell::RefCell;

use l7r_lane_facts::watch_filing::waiting;
use l7r_os::tempdir::TempDir;

use super::super::kept::{read, write};
use super::super::take::guarded;
use super::super::tests::{held_world, records, trigger, world, HOUR, T0};
use super::*;
use crate::checks::tests::{git, put};

// The clone at `hours` past the promotion that `world` makes, each `make` target asked noted in `made`.
pub(super) struct Clone {
    pub(super) dir: TempDir,
    made: RefCell<Vec<String>>,
}

impl Clone {
    pub(super) fn new(tag: &str) -> Self {
        Self {
            dir: world(tag, &[trigger("T1"), trigger("T2")]),
            made: RefCell::default(),
        }
    }

    // [`Clone::new`], its repository held in memory.
    pub(super) fn held(tag: &str) -> Self {
        Self {
            dir: held_world(tag, &[trigger("T1"), trigger("T2")]),
            made: RefCell::default(),
        }
    }

    // A plain directory in the clone's place, for what reads and files with no question of git.
    pub(super) fn plain(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        Self {
            dir,
            made: RefCell::default(),
        }
    }

    pub(super) fn common(&self) -> std::path::PathBuf {
        self.dir.path().join(".git")
    }

    // One pass of `what`, a target whose words hold "broken" giving nothing.
    pub(super) fn pass<T>(&self, hours: f64, what: &dyn Fn(&World) -> T) -> T {
        let common = self.common();
        let run = |target: &str| {
            self.made.borrow_mut().push(target.to_owned());
            let broken = target.contains("broken") || target.contains("0000000");
            (!broken).then(|| format!("MODE 4 on {target}\nN 7\n"))
        };
        let file = |sha: &str| {
            git(&self.dir, &["update-ref", "refs/heads/staging", sha]);
            Ok(())
        };
        what(&World {
            tree: self.dir.path(),
            common: &common,
            now: T0 + hours * HOUR,
            before: None,
            run: &run,
            file: &file,
        })
    }

    pub(super) fn step(&self, hours: f64) -> Result<String, String> {
        self.pass(hours, &step)
    }

    // The agent of the asking `name` ends at `hours`, `said` its last message.
    pub(super) fn end(&self, name: &str, hours: f64, said: &str) {
        let log = self.dir.path().join(".git/agent-out");
        std::fs::write(&log, said).unwrap();
        let v = read(&self.common(), name);
        assert_eq!(v["state"], ASKED, "{v}");
        let t = T0 + hours * HOUR;
        let more = [
            ("log", json!(log.to_string_lossy())),
            ("began", json!(t)),
            ("why", json!("")),
        ];
        write(&self.common(), name, &moved(&v, ENDED, t, &more)).unwrap();
    }

    // The answers of the fix `commit`, kept at `T0`, with `verdict`.
    pub(super) fn fix(&self, commit: &str, verdict: &Value) {
        let row = json!({"commit": commit, "subject": "a fix", "kept": "2026-12-01T00:00:00Z", "rule": "changes SOME_RULE.one", "verdict": verdict});
        let dir = self.common().join("l7r-hand-fixes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{commit}.json")), row.to_string()).unwrap();
    }

    pub(super) fn filed(&self) -> Vec<Filing> {
        waiting(&self.common())
    }

    pub(super) fn head(&self) -> String {
        git(&self.dir, &["rev-parse", "HEAD"]).trim().to_owned()
    }
}

// The clone with a look taken at each of its two changes.
fn looked(tag: &str) -> Clone {
    let c = Clone::new(tag);
    c.pass(3.0, &super::super::take::take).unwrap();
    assert_eq!(records(&c.dir).len(), 2);
    c
}

// Would catch a second question on one day, a fault named with no number filed, a number on the right side filed, and a change asked about
// twice.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily.
#[test]
fn the_day_s_question_files_only_what_its_command_shows() {
    let c = looked("asking-day");
    assert!(c
        .step(3.1)
        .unwrap()
        .contains("2 change(s) to be asked about"));
    let page = std::fs::read_to_string(l7r_text::names::lane_dir(&c.common()).join("looks-day.md"))
        .unwrap();
    for part in [
        "### T1, `SOME_RULE.one`, look 1",
        "MODE 4 on process-rule RULES=SOME_RULE.one",
        "| works | `make count SINCE=2026-12-01T00:00:00Z` | above 3.0 | 5 | 7.0 | damage |",
        "a person: the session reads the log",
        "`screen-turns`",
        "no task's file is of it",
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    assert_eq!(c.step(3.2).unwrap(), "");
    let fault = json!({"task": "T1", "rule": "SOME_RULE.one", "asks": "who is\nharmed", "command": ["git", "log", "--format=%s", "HEAD"], "above": 1});
    let none = json!({"task": "T2", "rule": "SOME_RULE.one", "nothing": "all is counted"});
    c.end(DAY, 4.0, &format!("Here it is.\n{fault}\n{none}\n"));
    let kept_state = read(&c.common(), DAY);
    let said = c.step(4.1).unwrap();
    assert!(said.contains("1 thing(s) named that nobody measured, 1 past the line"),);
    let f = c
        .filed()
        .into_iter()
        .find(|f| f.mark.starts_with("unmeasured"))
        .unwrap();
    assert_eq!(
        (f.rule.as_str(), f.place()),
        ("changes SOME_RULE.one", "no")
    );
    assert!(f
        .note
        .contains("who is harmed; `git log --format=%s HEAD` gives 2.0, above 1 the line"),);
    // cut short before its end was written, the pass is done over and keeps and files nothing twice
    let n = c.filed().len();
    write(&c.common(), DAY, &kept_state).unwrap();
    c.step(4.2).unwrap();
    assert_eq!(c.filed().len(), n);
    let kept =
        std::fs::read_to_string(l7r_text::names::lane_dir(&c.common()).join(ANSWERS)).unwrap();
    assert_eq!(
        rows(&kept)
            .map(|r| words(&r, "stands").to_owned())
            .collect::<Vec<_>>(),
        ["missed", "nothing"]
    );
    // the next day there is nothing new to ask about, and after the second look there is
    assert_eq!(c.step(25.0).unwrap(), "");
    c.pass(72.0, &super::super::take::take).unwrap();
    assert!(c.step(72.1).unwrap().contains("2 change(s)"));
    let count = super::super::take::counted(c.dir.path()).stdout;
    assert!(count.contains("ASKED 2 NAMED 1 FAULTS 1 FAILED 0 UNJUDGED 0"),);
}

// Would catch a day with two agents, one that died asked again the same day, its changes lost, and two dead days that nobody hears of.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily.
#[test]
fn a_day_with_no_answer_is_the_next_day_s_and_two_are_filed() {
    let c = looked("asking-silent");
    let failed = |c: &Clone| c.filed().iter().any(|f| f.key.starts_with("day question"));
    c.step(3.1).unwrap();
    // it began only the next day, which is then that day's one
    c.end(DAY, 24.5, "no line of the form\n");
    assert!(c.step(24.6).unwrap().contains("had no answer"));
    assert!(!failed(&c));
    assert_eq!(c.step(47.0).unwrap(), "");
    assert!(c
        .step(48.1)
        .unwrap()
        .contains("2 change(s) to be asked about"));
    c.end(DAY, 48.2, "");
    c.step(48.3).unwrap();
    assert!(failed(&c));
    assert_eq!(read(&c.common(), DAY)["failures"], 2);
}

// Would catch a command that writes or starts something run, a number read that is none, and an answer with two lines or none judged.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily.
#[test]
fn only_a_reading_command_is_run() {
    let c = Clone::new("asking-commands");
    let change =
        json!({"task": "T1", "rule": "SOME_RULE.one", "look": 1, "start": "2026-12-01T00:00:00Z"});
    let row = |command: Value, more: Value| {
        let mut a = json!({"asks": "it", "command": command, "above": 5});
        for (k, v) in more.as_object().unwrap() {
            a[k] = v.clone();
        }
        c.pass(3.0, &|w| answered(w, "2026-12-01", &change, Some(&a)))
            .unwrap()
    };
    let n = || json!({"figure": "N ([0-9]+)"});
    let turns = row(
        json!(["make", "screen-turns", "SINCE={start}", "UNTIL={now}"]),
        n(),
    );
    assert_eq!(
        (&turns["ran"], &turns["stands"]),
        (
            &json!("make screen-turns SINCE=2026-12-01T00:00:00Z UNTIL=2026-12-01T03:00:00Z"),
            &json!("missed")
        )
    );
    assert_eq!(
        c.made.borrow().last().unwrap(),
        "screen-turns SINCE=2026-12-01T00:00:00Z UNTIL=2026-12-01T03:00:00Z"
    );
    // `git grep` that finds nothing counts none, and one that fails counts nothing
    assert_eq!(
        row(json!(["git", "grep", "nowhere at all", "HEAD"]), json!({}))["stands"],
        "good"
    );
    let made = c.made.borrow().len();
    for command in [
        json!(["git", "grep", "x", "no-such-ref"]),
        json!(["git", "push"]),
        json!(["git", "log", "--output=x"]),
        json!(["git", "log", "--outp", "x"]),
        json!(["git", "grep", "-nOless", "a"]),
        json!(["git", "grep", "--open-files-in-pager=sh", "a"]),
        json!(["git", "show", "--ext-diff"]),
        json!(["make", "land"]),
        json!(["make", "screen-turns", "land"]),
        json!(["make", "screen-turns", "SINCE=$(id)"]),
        json!(["make", "screen-turns", "since=1"]),
        json!(["make", "screen-turns", "=1"]),
        json!(["rm", "-r"]),
        json!(["git"]),
        json!([]),
        json!(["git", 1]),
        json!("git log"),
    ] {
        let got = row(command.clone(), json!({}));
        assert_eq!(got["stands"], "unread", "{command}");
    }
    assert_eq!(
        row(json!(["make", "screen-turns"]), json!({"below": 1}))["stands"],
        "unread"
    );
    assert_eq!(c.made.borrow().len(), made);
    assert_eq!(
        row(json!(["make", "screen-turns", "SINCE=broken"]), n())["stands"],
        "unread"
    );
    assert_eq!(
        c.pass(3.0, &|w| answered(w, "d", &change, None)).unwrap()["stands"],
        "unanswered"
    );
    assert!(c
        .filed()
        .iter()
        .all(|f| f.mark.starts_with("unmeasured T1")));
}

// Would catch a task's title left off the page, and an older look shown in place of the newest.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily.
#[test]
fn the_page_names_the_task_and_the_newest_look() {
    let c = looked("asking-page");
    put(
        &c.dir,
        "specs/open/T1.md",
        "---\nid: T1\ntitle: a thing mended\n---\n",
    );
    git(&c.dir, &["read-tree", "staging"]);
    git(&c.dir, &["add", "specs"]);
    let tree = git(&c.dir, &["write-tree"]);
    let made = git(
        &c.dir,
        &["commit-tree", tree.trim(), "-p", "staging", "-m", "filed"],
    );
    git(&c.dir, &["update-ref", "refs/heads/staging", made.trim()]);
    c.pass(72.0, &super::super::take::take).unwrap();
    let looks = c.pass(73.0, &|w| page::since(w, ""));
    assert_eq!(
        looks.iter().map(|r| r["look"].as_u64()).collect::<Vec<_>>(),
        [Some(2), Some(2)]
    );
    // the record holds the rule bare, and the agent is asked by its full name
    assert!(looks.iter().all(|r| r["rule"] == "SOME_RULE.one"));
    let none = |_: &str| None;
    let common = c.common();
    let text = c.pass(73.0, &|w| {
        page::text(
            &World {
                tree: w.tree,
                common: &common,
                now: w.now,
                before: None,
                run: &none,
                file: w.file,
            },
            &[
                json!({"task": "T1", "rule": "SOME_RULE.one"}),
                json!({"task": "builders 12"}),
            ],
        )
    });
    assert!(text.contains("The task: a thing mended (specs/open/T1.md)"),);
    assert!(text.contains("NOT READ") && text.contains("no task's file is of it"));
}

// Would catch a look lost because an asking failed, and a failed asking stamped as a good end.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily.
#[test]
fn an_asking_that_fails_leaves_the_looks_taken_and_is_no_good_end() {
    let c = Clone::new("asking-beside");
    let lane = l7r_text::names::lane_dir(&c.common());
    // no file can take the page's place
    std::fs::create_dir_all(lane.join("looks-day.md")).unwrap();
    let done = c.pass(3.0, &guarded);
    assert_eq!(done.code, 1, "{}", done.stderr);
    assert!(done.stderr.contains("looks-day.md"));
    assert_eq!(records(&c.dir).len(), 2);
    assert!(!lane.join("looks.json").exists());
    std::fs::remove_dir(lane.join("looks-day.md")).unwrap();
    assert!(c
        .pass(3.1, &guarded)
        .stdout
        .contains("2 change(s) to be asked about"));
    assert!(lane.join("looks.json").exists());
}
