// A look over a scratch clone: two crates, one on the other, a guard crate and a shared one, with the logs that builds and hand-ins leave. The
// night of 2026-12-26 is the case: a guard crate compiled with optimization and a library compiled again because the base had moved.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::held;
use karo_lane_facts::watch_filing;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::answers::is_id;
use super::figures::{
    AFTER_RED, COMPILED, EACH, IDLE, KNOWN, MOVED, NEW_TEXT, OPTIMIZED, PAPER, REDS, TOOLS, TURNS,
    TWICE, WAIT,
};
use super::minutes::{AT_WORK, BETWEEN, CHECKS_REST, CHECK_RUNS, REFUSED, REVIEW};
use super::promotion::{COMPILE, WAIT as TO_DEVELOP};
use super::settings::Settings;
use super::{
    cli, finished, git, keep, limits, line, lines, page_of, refused, rows, run, slower, turns,
    Place,
};

mod before_tests;
mod changed_tests;
mod held_off_tests;
mod minutes_tests;
mod slower_tests;
mod small_tests;
mod starts_tests;
mod stood_tests;
mod ties_tests;
mod walk_tests;
use slower_tests::{attempt, tested};

struct World {
    t: TempDir,
    place: Place,
}

const T0: &str = "2026-12-26T08:00:00Z";
const LIMITS: &[(&str, f64)] = &[
    (MOVED, 60.0),
    (KNOWN, 60.0),
    (OPTIMIZED, 30.0),
    (TWICE, 0.0),
    (IDLE, 0.0),
    (EACH, 2.0),
    (TOOLS, 0.0),
    (REDS, 0.0),
    (AFTER_RED, 10.0),
    (WAIT, 300.0),
    (TURNS, 40.0),
    (PAPER, 12.0),
    (AT_WORK[0].0, 6.0),
    (AT_WORK[1].0, 10.0),
    (AT_WORK[2].0, 16.0),
    (AT_WORK[3].0, 30.0),
    (CHECKS_REST, 1.0),
    (CHECK_RUNS, 4.0),
    (REFUSED, 1.0),
    (REVIEW, 4.0),
    (BETWEEN, 10.0),
    (turns::NAME, 2.0),
    (COMPILE, 1.4),
    (TO_DEVELOP, 15.0),
    (slower::NAME, 0.0),
    (refused::NAME, 0.0),
];

fn time(utc: &str) -> f64 {
    karo_os::iso::parse(utc).unwrap()
}

impl World {
    // Its repository is held in memory, so that no look starts a `git`: a new test's question that the git in memory does not know stops
    // that test with its words. Made by the real one, the worlds of these tests took 1,115 starts a run (2026-12-28).
    fn new(tag: &str) -> Self {
        let t = TempDir::new(tag);
        let tree = t.path().join("repo");
        std::fs::create_dir_all(&tree).unwrap();
        let common = tree.join(".git");
        let make = t.path().join("make");
        let place = Place { common, tree, make };
        let w = Self { t, place };
        held(&w.place.tree, &["-b", "develop"]);
        for words in [
            vec!["config", "user.name", "t"],
            vec!["config", "user.email", "t@t"],
        ] {
            git(&w.place.tree, &words).unwrap();
        }
        for d in ["karo-events/usage", "karo-lane"] {
            std::fs::create_dir_all(w.place.common.join(d)).unwrap();
        }
        for f in ["standalone-tasks.jsonl", "usage/usage.jsonl"] {
            std::fs::write(w.place.common.join("karo-events").join(f), "").unwrap();
        }
        std::fs::write(w.place.common.join("karo-lane/lane.jsonl"), "").unwrap();
        w.says("NUMBER 0.0 WORK 3");
        let all: Vec<Value> = LIMITS
            .iter()
            .map(|(n, l)| json!({"name": n, "says": "What it is", "needs": "none", "limit": l, "reason": "a test's"}))
            .collect();
        w.file(".settings/pace.json", &json!(all).to_string());
        for (dir, name, on) in [
            ("shared/text", "karo_text", ""),
            (
                "guard",
                "karo_guard",
                "karo_text = { path = \"../shared/text\" }\n",
            ),
            (
                "gate/low",
                "karo_low",
                "karo_text.workspace = true\nserde = \"1\"\n",
            ),
            ("gate/top", "karo_top", "karo_low = { path = \"../low\" }\n"),
        ] {
            let text = format!(
                "[package]\nname = \"{name}\"\n\n[dependencies]\n{on}\n[lints]\nworkspace = true\n"
            );
            w.file(&format!("rust/{dir}/Cargo.toml"), &text);
        }
        w.commit("the crates");
        w
    }

    // What `make` prints from here on, told in its place.
    fn says(&self, text: &str) {
        let (make, text) = (self.place.make.clone(), text.to_owned());
        let answers = move |cmd: &Command, _: &str| {
            (cmd.get_program() == make.as_os_str()).then(|| Output {
                status: ExitStatus::default(),
                stdout: text.clone().into_bytes(),
                stderr: Vec::new(),
            })
        };
        karo_os::spawn::answering(Some(Rc::new(answers)));
    }

    fn file(&self, path: &str, text: &str) {
        let at = self.place.tree.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn commit(&self, what: &str) -> String {
        git(&self.place.tree, &["add", "."]).unwrap();
        git(&self.place.tree, &["commit", "-q", "-m", what]).unwrap();
        let said = git(&self.place.tree, &["rev-parse", "--short", "HEAD"]).unwrap();
        said.trim().to_owned()
    }

    fn add(&self, log: &str, v: &Value) {
        keep_at(&self.place.common.join("karo-events").join(log), v);
    }

    // The task `id` finished at `utc` with `turns` turns.
    fn finished(&self, feature: &str, id: &str, utc: &str, turns: u32) {
        let activity = json!({"review": 3, "filing": 1, "after a refusal or a red": 2});
        // the reviewer's turns are of no builder's paperwork
        let parts = json!([{"type": "builder", "activity": activity}, {"type": "spec-fidelity", "activity": {"review": 90, "after a refusal or a red": 90}}]);
        let v =
            json!({"utc": utc, "feature": feature, "tasks": [id], "turns": turns, "parts": parts});
        self.add("usage/usage.jsonl", &v);
    }

    // A line of the step `step` in the tree `tree` from the minute `at` after seven, a minute long.
    fn line(&self, (task, tree): (&str, &str), step: &str, at: u32, more: &Value) {
        let mut v = json!({"src": "rust", "step": step, "code": 0, "task": task, "clone": format!("/x/.worktrees/{tree}"),
            "t0": format!("2026-12-26T07:{at:02}:00.000Z"), "t1": format!("2026-12-26T07:{:02}:00.000Z", at + 1)});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        self.add("standalone-tasks.jsonl", &v);
    }

    // A commit on the branch checked out, landed there at `utc`; its full hash.
    fn lands(&self, path: &str, what: &str, utc: &str) -> String {
        self.file(path, &format!("// {what}\n"));
        git(&self.place.tree, &["add", "."]).unwrap();
        let mut c = Command::new("git");
        c.arg("-C").arg(&self.place.tree);
        c.args(["commit", "-q", "-m", what])
            .env("GIT_COMMITTER_DATE", utc);
        assert!(karo_os::spawn::output(&mut c).unwrap().status.success());
        self.tip()
    }

    fn tip(&self) -> String {
        let said = git(&self.place.tree, &["rev-parse", "HEAD"]).unwrap();
        said.trim().to_owned()
    }

    // A line of the lane's log.
    fn lane(&self, utc: &str, event: &str, more: &Value) {
        let mut v = json!({"utc": utc, "event": event, "tier": "check"});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        keep_at(&self.place.common.join("karo-lane/lane.jsonl"), &v);
    }

    // The snapshot `to` moved to `develop`, which stood at `from`.
    fn moves(&self, utc: &str, from: &str, to: &str) {
        self.lane(utc, "moved", &json!({"from": from, "snapshot": to}));
    }

    // A build of promotion's from the minute `at` after seven, `mins` long.
    fn promotes(&self, at: u32, mins: u32, units: &Value) {
        let end = format!("2026-12-26T07:{:02}:00.000Z", at + mins);
        let more = json!({"units": units, "t1": end, "make": "check-tier", "run": at});
        self.line(("", "check"), "build", at, &more);
    }

    fn look(&self, utc: &str) -> Value {
        run(&self.place, time(utc)).unwrap();
        rows(&self.place.common).pop().unwrap()
    }

    fn page(&self, utc: &str) -> String {
        std::fs::read_to_string(page_of(&self.place.common, utc)).unwrap()
    }

    fn cli(&self, words: &[&str]) -> (String, i32) {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let r = cli(&words, &self.place);
        (r.stdout + &r.stderr, r.code)
    }
}

fn keep_at(at: &PathBuf, v: &Value) {
    let had = std::fs::read_to_string(at).unwrap_or_default();
    std::fs::write(at, format!("{had}{v}\n")).unwrap();
}

fn unit(name: &str, text: &str, profile: &str, secs: f64, why: &str) -> Value {
    json!({"crate": name, "kind": format!("lib-{name}"), "profile": profile, "features": [], "content": text, "secs": secs, "why": why})
}

// Three builds of `units` by another task, the first at the minute 1.
fn others(w: &World, units: &[Value]) {
    for at in 1..4 {
        w.line(("S9", "b1"), "build", at, &json!({"units": units}));
    }
}

// The night: S1 changed `low`, and paid for a moved `text` and an optimized guard crate too.
fn night(w: &World) -> String {
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.file("specs/open/S1.md", "its section\n");
    let commit = w.commit("S1: low does more");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let old = unit("karo_text", "a", "opt 0", 70.0, "none");
    w.line(("S9", "b1"), "build", 0, &json!({"units": [old]}));
    // the guard crate usually takes a third of what S1 paid; no other crate was built often enough to say
    others(w, &[unit("karo_guard", "f", "opt 2", 30.0, "none")]);
    let units = json!([
        unit("karo_text", "a", "opt 0", 70.0, "DeclaredFeaturesChanged"),
        unit("karo_guard", "g", "opt 2", 90.0, "none: same"),
        unit(
            "karo_low",
            "1",
            "opt 0",
            10.0,
            "file /x/.worktrees/b2/rust/gate/low/src/lib.rs"
        ),
        unit("karo_top", "t", "opt 0", 10.0, "dep karo_low"),
        unit("serde", "s", "opt 0", 10.0, "none"),
        json!({"crate": "cut_off"}),
    ]);
    w.line(("S1", "b2"), "build", 10, &json!({"units": units}));
    commit
}

fn figures(look: &Value) -> &Value {
    &look["tasks"][0]["figures"]
}

// Catches a crate that the change needed counted as waste, one that it did not need counted as its own, and a cause of the night not named.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_night_s_two_causes_are_named_and_the_change_s_own_crates_are_not() {
    let w = World::new("pace-night");
    let commit = night(&w);
    let look = w.look(T0);
    let task = &look["tasks"][0];
    assert_eq!(
        (&task["task"], &task["commit"], &task["crates"]),
        (&json!("standalone S1"), &json!(commit), &json!(1))
    );
    // the section is no code
    assert_eq!(task["files"], 1);
    let f = figures(&look);
    // the guard crate's text was new to all, so its 90 s were due
    assert_eq!(f[NEW_TEXT], 90.0);
    assert!(line(&look).contains("others-new-text-s 90.0"));
    // the five that were compiled to their end, the outside crate among them
    assert_eq!(f[COMPILED], 5.0);
    assert!(line(&look).contains("compiled-crates 5.0"));
    assert_eq!((&f[MOVED], &f[KNOWN]), (&json!(70.0), &json!(70.0)));
    assert_eq!((&f[OPTIMIZED], &f[EACH]), (&json!(90.0), &json!(3.0)));
    assert_eq!((&f[TURNS], &f[PAPER]), (&json!(20.0), &json!(4.0)));
    assert_eq!(
        look["past"],
        json!({MOVED: 1, KNOWN: 1, OPTIMIZED: 1, EACH: 1})
    );
    let page = w.page(T0);
    for has in [
        "## optimized-s",
        "What it is; a change needs none, its limit is 30.",
        "- karo_guard: 90 s in 1 tasks; cargo's reasons: none: same 1",
        "- karo_guard: 60 s in 1 tasks; cargo's reasons: none: same 1",
        "- standalone S1 (",
        "): 3; 1 files, 1 crates changed, 1 code lines and 0 of tests",
        "- karo_text: 70 s in 1 tasks; cargo's reasons: DeclaredFeaturesChanged 1",
        "): 70; 1 files, 1 crates changed, 1 code lines and 0 of tests",
        "the oldest first: none yet",
    ] {
        assert!(page.contains(has), "{has}\n{page}");
    }
    assert!(!page.contains("karo_low") && !page.contains("## turns\n"));
}

// Catches work done again for nothing left uncounted, and an edit's own build taken for it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn what_was_done_again_for_nothing_is_counted_and_an_edit_s_build_is_not() {
    let w = World::new("pace-again");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let own = |text: &str| json!({"units": [unit("karo_low", text, "opt 0", 5.0, "file")]});
    let s1 = ("S1", "b2");
    w.line(s1, "build", 1, &own("1"));
    // an edit, then the same text again, then a run that compiled nothing
    w.line(s1, "build", 2, &own("2"));
    w.line(s1, "build", 3, &own("2"));
    w.line(s1, "build", 4, &json!({"units": [], "code": 101}));
    w.line(s1, "test", 5, &json!({"code": 101}));
    w.line(s1, "slot-wait", 6, &json!({}));
    w.line(s1, "tool-build", 7, &json!({"rebuilt": ["karo-low"]}));
    w.line(s1, "tool-build", 8, &json!({"rebuilt": ["karo_text"]}));
    // neither the lane's tree nor another task's is its
    w.line(("S1", "check"), "test", 9, &json!({"code": 1}));
    w.line(("S2", "b2"), "test", 9, &json!({"code": 1}));
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!((of(TWICE), of(IDLE), of(TOOLS)), (1.0, 1.0, 1.0));
    assert_eq!((of(REDS), of(WAIT), of(MOVED)), (2.0, 60.0, 0.0));
}

// Catches a task of one feature given another's commit, a filing's subject, or the turns of a row that no builder made.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_is_given_its_own_commits_and_all_its_rows() {
    let w = World::new("pace-finished");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("503 T01: another feature's");
    w.file("rust/guard/src/lib.rs", "// one\n");
    w.commit("529 T01: its own");
    w.file("rust/guard/src/x.rs", "// one\n");
    let last = w.commit("529 T01 repair: its own too");
    git(&w.place.tree, &["branch", "staging"]).unwrap();
    w.finished("529-learn", "T01", "2026-12-26T07:10:00Z", 20);
    // a hand-in made again tells the whole again, and the row after it what came later
    w.finished("529-learn", "T01", "2026-12-26T07:20:00Z", 30);
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:25:00Z", "after": "2026-12-26T07:20:00Z", "feature": "529-learn", "tasks": ["T01"], "turns": 20, "parts": []}));
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:30:00Z", "feature": "x", "tasks": ["S5"], "turns": 2, "parts": []}));
    w.add(
        "usage/usage.jsonl",
        &json!({"utc": "2026-12-26T07:30:00Z", "percent": 4}),
    );
    let look = w.look(T0);
    assert_eq!(look["tasks"].as_array().unwrap().len(), 1);
    let task = &look["tasks"][0];
    assert_eq!((&task["commit"], &task["files"]), (&json!(last), &json!(2)));
    assert_eq!(figures(&look)[TURNS], 50.0);
    // it ran nothing, so it has its turns alone, and past their limit
    assert!(figures(&look)[MOVED].is_null());
    assert_eq!(look["past"], json!({TURNS: 1}));
    // the next look begins where this one ended, and with nothing past it has no page
    let next = w.look("2026-12-26T12:00:00Z");
    assert_eq!((&next["since"], &next["past"]), (&json!(T0), &json!({})));
    assert!(!page_of(&w.place.common, "2026-12-26T12:00:00Z").exists());
}

// Catches the look of 2026-12-27T22:19Z: a task's closing turns, logged after the look that counted it, taken for a finished task of their own.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn closing_turns_in_the_look_after_make_no_second_task() {
    let w = World::new("pace-closing");
    let seen = |utc: &str| {
        let look = w.look(utc);
        let tasks = look["tasks"].as_array().unwrap().len();
        (tasks, figures(&look)[TURNS].clone())
    };
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 40);
    assert_eq!(seen(T0), (1, json!(40.0)));
    let closing = json!({"utc": "2026-12-26T09:00:00Z", "after": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": ["S1"], "turns": 2, "parts": [{"type": "builder", "activity": {"hand-in": 2}}]});
    w.add("usage/usage.jsonl", &closing);
    w.finished("standalone", "S2", "2026-12-26T09:10:00Z", 50);
    assert_eq!(seen("2026-12-26T12:00:00Z"), (1, json!(50.0)));
}

// Catches the look of 2026-12-26T16:38Z: a run of many crates counted once a crate, a crate built again over a changed one below it called a repeat,
// and a tool's call that compiled nothing called a build.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_run_is_counted_once_and_a_crate_over_a_changed_one_is_due_again() {
    let w = World::new("pace-runs");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.file("rust/gate/top/src/lib.rs", "// one\n");
    w.commit("S1: low and top");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let s1 = ("S1", "b2");
    let built = |at: u32, run: u32, name: &str, text: &str| {
        let units = [unit(name, text, "opt 0", 5.0, "file")];
        w.line(s1, "build", at, &json!({"run": run, "units": units}));
    };
    built(1, 7, "karo_low", "1");
    built(2, 7, "karo_top", "1");
    // `low` is edited: `top` is due again, in the same run and on a line of its own
    built(3, 8, "karo_top", "1");
    built(4, 8, "karo_low", "2");
    built(5, 8, "karo_top", "1");
    // nothing is new: one run without an edit, two crates again from the same text
    built(6, 9, "karo_low", "2");
    built(7, 9, "karo_top", "1");
    // an edit of `low` taken back is an edit: both are due
    built(12, 12, "karo_low", "1");
    built(13, 12, "karo_top", "1");
    // two crates red in one run, and one in another
    for (at, run) in [(8, 10), (9, 10), (10, 11)] {
        w.line(s1, "test", at, &json!({"run": run, "code": 101}));
    }
    w.line(s1, "tool-build", 11, &json!({"rebuilt": []}));
    // a program that is not named as its crate is
    let program = [unit("karo_low", "2", "opt 0", 5.0, "none")];
    w.line(
        s1,
        "tool-build",
        14,
        &json!({"rebuilt": ["karo-rust"], "units": program}),
    );
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    // line 3's `top` stood on the old `low` still
    assert_eq!((of(TWICE), of(IDLE)), (3.0, 1.0));
    assert_eq!((of(REDS), of(TOOLS)), (2.0, 0.0));
}

// Catches a program built again because a crate it stands on is the task's counted as none of its own (S90 of 2026-12-26: `archive` changed, and
// five builds of the programs over it counted), one that the launcher marked needless passed over, and a build line, whose reasons are a
// list, no longer read.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_program_over_a_changed_crate_is_the_task_s_own_and_one_beside_it_is_not() {
    let w = World::new("pace-tools");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let s1 = ("S1", "b2");
    let tool = |at: u32, fields: &Value| w.line(s1, "tool-build", at, fields);
    let elsewhere = "newer: rust/guard/src/lib.rs";
    // told by a crate it lists, by the crate of a program of another name, and by the file alone
    tool(1, &json!({"rebuilt": ["karo_top"], "wide": elsewhere}));
    let program = [unit("karo_top", "1", "opt 0", 5.0, "none")];
    tool(
        2,
        &json!({"rebuilt": ["karo-rust"], "units": program, "wide": elsewhere}),
    );
    let low = "newer: rust/gate/low/src/lib.rs";
    tool(3, &json!({"rebuilt": ["karo-rust"], "wide": low}));
    // none of these is the task's: another crate's file, a crate below the changed one, a reason that names no file, and none
    tool(4, &json!({"rebuilt": ["karo_guard"], "wide": elsewhere}));
    tool(
        5,
        &json!({"rebuilt": ["karo_text"], "wide": "newer: rust/Cargo.lock"}),
    );
    tool(
        6,
        &json!({"rebuilt": ["karo-rust"], "wide": "a listed source is gone"}),
    );
    tool(7, &json!({"rebuilt": ["karo-rust"], "wide": null}));
    // the launcher had a kept build for it: the task's by its crates and counted, unless its builder gave a reason
    let marked = "own build asked (tool unchanged)";
    tool(9, &json!({"rebuilt": ["karo_top"], "kept_why": marked}));
    let reason = "own build asked (tool unchanged, built for: a timing)";
    tool(10, &json!({"rebuilt": ["karo_top"], "kept_why": reason}));
    let units = [unit("karo_low", "1", "opt 0", 5.0, "file")];
    w.line(s1, "build", 8, &json!({"units": units, "wide": ["a: b"]}));
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!(of(TOOLS), 5.0);
}

// Catches a crate the shared cache served counted as one compiled (S1506's run 1020049 of 2026-12-26: 29 served and no miss, read as 181 s), a
// run that was only served called a build, and a crate over a served one of a new text called a repeat.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_the_cache_served_is_in_no_figure_and_its_text_still_counts() {
    let w = World::new("pace-served");
    w.file("rust/gate/top/src/lib.rs", "// one\n");
    w.commit("S1: top");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let built = |at: u32, run: u32, crates: &[(&str, &str, bool)]| {
        let one = |(name, text, served): &(&str, &str, bool)| {
            let mut unit = unit(name, text, "opt 1", 5.0, "none");
            unit["served"] = json!(served);
            unit
        };
        let units: Vec<Value> = crates.iter().map(one).collect();
        let more = json!({"run": run, "units": units});
        w.line(("S1", "b2"), "build", at, &more);
    };
    // `low` usually takes less, and would raise the figure if it were in it
    let usual = [("karo_low", 1.0), ("karo_top", 2.0)];
    others(
        &w,
        &usual.map(|(c, secs)| unit(c, "z", "opt 1", secs, "none")),
    );
    built(1, 1, &[("karo_low", "1", true), ("karo_top", "1", false)]);
    // all served: no build at all
    built(2, 2, &[("karo_low", "1", true)]);
    // `low` moved below `top`, which is due again; no text of the task's own is new
    built(3, 3, &[("karo_low", "2", true), ("karo_top", "1", false)]);
    // the task's own text is new in a run all served, and compiled in the next
    built(4, 4, &[("karo_top", "2", true)]);
    built(5, 5, &[("karo_top", "2", false)]);
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!((of(MOVED), of(KNOWN), of(OPTIMIZED)), (0.0, 0.0, 15.0));
    assert_eq!((of(EACH), of(TWICE), of(IDLE)), (2.5, 0.0, 1.0));
}

// Catches a small task named for the size of the one crate it tested (S1192's one build of `claims`, 57 s, on 2026-12-26), the library's time taken
// for its tests', a task's own slow builds taken for the usual, and a crate hardly built by others judged all the same.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_is_held_against_its_own_usual_time() {
    let w = World::new("pace-usual");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    let tests = |secs: f64| {
        let mut unit = unit("karo_low", "1", "opt 0", secs, "none");
        unit["kind"] = json!("test-karo_low");
        unit
    };
    others(
        &w,
        &[unit("karo_low", "1", "opt 0", 2.0, "none"), tests(50.0)],
    );
    let task = |id: &str, tree: &str, units: &[Value]| {
        w.finished("standalone", id, "2026-12-26T07:50:00Z", 20);
        for (n, u) in (10..).zip(units) {
            w.line((id, tree), "build", n, &json!({"units": [u]}));
        }
    };
    task("S1", "b2", &[tests(60.0)]);
    // four builds of its own outnumber the three of others, and S1's
    let slow = [150.0, 150.0, 150.0, 150.0].map(tests);
    task("S2", "b3", &slow);
    task("S3", "b4", &[unit("karo_top", "1", "opt 0", 90.0, "none")]);
    let look = w.look(T0);
    let each: Vec<Value> = (0..3)
        .map(|n| look["tasks"][n]["figures"][EACH].clone())
        .collect();
    // S1's usual is the middle of 50, 50, 50 and S2's four; S2's that of 50, 50, 50 and 60
    assert_eq!(each, [json!(0.4), json!(3.0), Value::Null]);
    assert_eq!(look["past"][EACH], 1);
    // its mean is of the two that have it
    let mean = "A task, over those that have it: 1.7 now";
    assert!(w.page(T0).contains(mean) && line(&look).contains("crate-times-usual 1.7"));
}

// Catches a hand-in whose subject names no task read as no change, a filing that names it taken in its place, and the close of its feature
// taken for its own commit.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_s_commit_is_told_by_the_file_it_closed() {
    let w = World::new("pace-closed");
    let tree = &w.place.tree;
    let (open, shut) = (
        "specs/open/standalone-tasks",
        "specs/closed/standalone-tasks",
    );
    let feature = "specs/open/features/529-learn/tasks";
    w.file(&format!("{open}/S1.md"), "its section\n");
    w.file(&format!("{feature}/F529.T6.md"), "its section\n");
    w.commit("498 T45 is S1: filed");
    for (from, to) in [
        (format!("{open}/S1.md"), shut.to_owned()),
        (format!("{feature}/F529.T6.md"), format!("{feature}/closed")),
    ] {
        std::fs::create_dir_all(tree.join(&to)).unwrap();
        let name = from.rsplit('/').next().unwrap();
        std::fs::rename(tree.join(&from), tree.join(&to).join(name)).unwrap();
    }
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    let own = w.commit("the parts are gone");
    std::fs::create_dir_all(tree.join("specs/closed/features")).unwrap();
    let [open, shut] = ["open", "closed"].map(|s| format!("specs/{s}/features/529-learn"));
    std::fs::rename(tree.join(open), tree.join(shut)).unwrap();
    w.commit("the feature closes");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    w.finished("529-learn", "T6", "2026-12-26T07:50:00Z", 20);
    let look = w.look(T0);
    for task in look["tasks"].as_array().unwrap() {
        assert_eq!(
            (&task["commit"], &task["files"], &task["crates"]),
            (&json!(own), &json!(1), &json!(1))
        );
    }
}

// Catches a task lost between two looks: finished just before the first, its line made whole after it, on the next day too.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_is_counted_in_the_look_its_line_was_made_whole_in() {
    let w = World::new("pace-whole");
    let short = json!({"utc": "2026-12-25T23:55:00Z", "feature": "standalone", "tasks": ["S1"]});
    w.add("usage/usage.jsonl", &short);
    let mut whole = short;
    whole["whole"] = "2026-12-26T00:07:00Z".into();
    whole["turns"] = 20.into();
    whole["parts"] = json!([{"type": "builder", "activity": {}}]);
    w.add("usage/usage.jsonl", &whole);
    let between = |from, to| finished::between(&w.place.common, (from, to));
    assert!(between("2026-12-25T20:00:00Z", "2026-12-26T00:00:00Z").is_empty());
    let next = between("2026-12-26T00:00:00Z", "2026-12-26T04:00:00Z");
    let said: Vec<_> = next.iter().map(|d| (d.name(), &*d.utc)).collect();
    let want = ("standalone S1".to_owned(), "2026-12-25T23:55:00Z");
    assert_eq!(said, [want]);
}

// Catches a count made up for a row that does not tell a builder's turns from a reviewer's, and one row of two taken for the whole.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn paperwork_is_the_builders_own_and_untold_where_a_row_does_not_say() {
    let w = World::new("pace-paper");
    let hours = ("2026-12-26T07:00:00Z", T0);
    let of = || {
        finished::between(&w.place.common, hours)
            .pop()
            .unwrap()
            .of_builders
    };
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let later = json!({"after": T0, "utc": "2026-12-26T07:52:00Z", "feature": "standalone", "tasks": ["S1"], "turns": 3, "parts": [{"type": "builder", "activity": {"filing": 2, "after a refusal or a red": 1}}]});
    w.add("usage/usage.jsonl", &later);
    assert_eq!(of(), Some((6.0, 3.0)));
    let old = json!({"utc": "2026-12-26T07:55:00Z", "after": T0, "feature": "standalone", "tasks": ["S1"], "turns": 9, "parts": [{"type": "builder"}], "activity": {"review": {"turns": 9}}});
    w.add("usage/usage.jsonl", &old);
    assert_eq!(of(), None);
    assert!(figures(&w.look(T0))[PAPER].is_null());
}

// Catches the needless wakes and the right ones counted as one, their limit read for each alone, and a count that failed passed over in silence.
// Asserts TARGET_TIME_RATCHETED.turns_counted_in_two.
#[test]
fn the_session_s_turns_are_counted_in_two_and_held_to_one_limit() {
    let w = World::new("pace-turns");
    w.says("2026-12-26T05:00:00Z watchdog: 1 texts shown, 0 tool calls, NEEDED: a tree filled\n2026-12-26T05:10:00Z hook: 1 texts shown, 0 tool calls, NOT NEEDED: said before\n2026-12-26T05:20:00Z agent: 0 texts shown, 2 tool calls\n3 of the 3\nNUMBER 2.5 WORK 5\n");
    let look = w.look(T0);
    let t = &look["turns"];
    assert_eq!(
        (&t["right"], &t["needless"], &t["unsaid"]),
        (&json!(1), &json!(1), &json!(1))
    );
    assert_eq!(look["past"], json!({turns::NAME: 0}));
    let page = w.page(T0);
    assert!(page.contains("1 wakes were right and 1 needless; it said nothing of 1"));
    assert!(page.contains("An hour: 2.5 now") && page.contains("a tree filled"));
}

// Catches an input that is gone for good passed over in silence because no figure is past its limit, and one filed at each look.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn an_input_gone_for_three_looks_is_filed_though_nothing_is_past() {
    let w = World::new("pace-lacks");
    w.says("");
    let filed = |utc: &str| {
        let look = w.look(utc);
        assert_eq!(look["past"], json!({}));
        let all = watch_filing::waiting(&w.place.common);
        (look["lacks"].as_array().unwrap().len(), all.len())
    };
    assert_eq!(filed("2026-12-25T20:00:00Z"), (1, 0));
    assert_eq!(filed("2026-12-26T00:00:00Z"), (1, 0));
    // builders at work and none in the log of finished tasks
    w.line(("S1", "b2"), "test", 1, &json!({}));
    assert_eq!(filed(T0), (2, 1));
    let title = watch_filing::waiting(&w.place.common)[0].title.clone();
    assert!(title.starts_with("3 looks") && title.contains("screen-turns"));
    assert!(line(rows(&w.place.common).last().unwrap()).contains("without the session's turns"));
    // a finished task with no commit, and the log of builds empty when it should not be
    std::fs::write(
        w.place.common.join("karo-events/standalone-tasks.jsonl"),
        "",
    )
    .unwrap();
    w.finished("standalone", "S7", "2026-12-26T09:00:00Z", 9);
    assert_eq!(filed("2026-12-26T12:00:00Z"), (3, 1));
}

// Catches a log that cannot be read taken for a quiet night, and a quiet night for a log that is gone.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_quiet_night_files_nothing_and_a_log_gone_in_one_is_filed() {
    let w = World::new("pace-quiet");
    let looks = |day: u32| {
        let row = |h| w.look(&format!("2026-12-{day}T{h}:00:00Z"))["lacks"].clone();
        ["04", "08", "12"].map(row)
    };
    let filed = || watch_filing::waiting(&w.place.common).len();
    let quiet = looks(26);
    assert!(quiet.iter().all(|l| *l == json!([])) && filed() == 0);
    std::fs::remove_dir_all(w.place.common.join("karo-events")).unwrap();
    let gone = looks(27);
    assert!(gone.iter().all(|l| l.as_array().unwrap().len() == 2) && filed() == 2);
}

// Catches an answer that names no task taken for one, a figure left unanswered lost, and a mend that did not work passed as one that did.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_answers_are_kept_and_a_figure_without_one_is_filed() {
    let w = World::new("pace-answers");
    night(&w);
    w.look(T0);
    let log = w.t.path().join("reader.log");
    std::fs::write(&log, "Read.\n- moved-s: NOTE S1516 the base moved\n`compiled-before-s: TASK F529.T02, one cause`\noptimized-s: OUT of order\ncrate-times-usual: CHANCE no\n").unwrap();
    let (said, code) = w.cli(&["answered", T0, log.to_str().unwrap()]);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("moved-s: NOTE S1516 the base moved"));
    let filed = watch_filing::waiting(&w.place.common);
    let marks: Vec<&str> = filed.iter().map(|f| f.mark.as_str()).collect();
    assert_eq!(marks.len(), 2, "{marks:?}");
    assert!(marks.iter().any(|m| m.ends_with("optimized-s")));
    let (report, _) = w.cli(&["report"]);
    assert!(report.contains("optimized-s: no answer, left to be filed"));
    assert!(report.contains("a change needs none, its limit is 60"));
    // the next page says what was answered, and that its task is closed and the figure no lower
    w.file("specs/closed/standalone-tasks/S1516.md", "done\n");
    w.commit("S1516 closed");
    let v = json!({"units": [unit("karo_text", "a", "opt 0", 99.0, "none")], "t0": "2026-12-26T10:00:00.000Z", "t1": "2026-12-26T10:02:00.000Z"});
    w.line(("S3", "light2"), "build", 1, &v);
    w.finished("standalone", "S3", "2026-12-26T11:00:00Z", 9);
    w.look("2026-12-26T12:00:00Z");
    let page = w.page("2026-12-26T12:00:00Z");
    let was = "NOTE S1516 the base moved (that task is closed since";
    assert!(page.contains(was) && page.contains("the oldest first: 70.0"));
    assert_eq!(w.cli(&["answered", "2026-12-25T00:00:00Z", ""]).1, 1);
    assert!(is_id("S1") && !is_id("S") && !is_id("T1") && !is_id("F1.S2"));
}

// A world whose tasks S20 to S25 are closed or withdrawn, and the looks of three hours a day after another, each with a task of `turns` turns.
fn closed_tasks(w: &World) {
    let closed = "specs/closed/standalone-tasks";
    let own = |id: &str, more: &str| format!("---\nid: {id}\n{more}\n---\n\ntext\n");
    for (id, more) in [
        ("S20", "figure: turns"),
        ("S21", "figure: turns-an-hour"),
        ("S22", "figure: none: no figure counts it"),
        (
            "S23",
            "figure: turns\nverify: DONE. Withdrawn 2026-12-20: not needed",
        ),
        ("S24", "figure: wait-s"),
        ("S26", "figure: gone-s"),
    ] {
        w.file(&format!("{closed}/{id}.md"), &own(id, more));
    }
    let long = format!("{}figure: turns\n", "a line\n".repeat(50));
    w.file(&format!("{closed}/S25.md"), &own("S25", &long));
    w.file("specs/closed/features/1-a/spec.md", "figure: turns\n");
    // a feature's own, closed while the feature is open, and one still open
    let feature = "specs/open/features/529-x/tasks";
    w.file(
        &format!("{feature}/closed/F529.T02.md"),
        &own("F529.T02", "figure: turns"),
    );
    w.file(
        &format!("{feature}/F529.T03.md"),
        &own("F529.T03", "figure: turns"),
    );
    w.commit("closed");
}

// Catches a speed task that lowered nothing passed over where its figure is within its limit, one that did lower it named, one judged before its looks
// are up or a second time, and one withdrawn, open or with no figure judged at all.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_closed_speed_task_is_judged_once_a_day_after() {
    let w = World::new("pace-mends");
    let mut hour = 0;
    let mut look = |turns: Option<u32>, rate: &str| {
        w.says(&format!("NUMBER {rate} WORK 3"));
        let at = |h: u32| format!("2026-12-{:02}T{:02}:00:00Z", 1 + h / 24, h % 24);
        if let Some(turns) = turns {
            w.finished(
                "standalone",
                &format!("S{}", 100 + hour),
                &at(hour + 1),
                turns,
            );
        }
        hour += 4;
        w.look(&at(hour))
    };
    // with nothing closed there is nothing to judge
    assert!(look(Some(20), "1.0")["closed"].is_null());
    closed_tasks(&w);
    let first = look(Some(20), "1.0");
    let seen = json!({"S20": "turns", "S21": "turns-an-hour", "S24": "wait-s", "S26": "gone-s", "F529.T02": "turns"});
    assert_eq!(first["closed"], seen);
    // one whose figure there is no more is named at once, and a reader started on a look with nothing past a limit
    assert_eq!(first["past"], json!({"S26": 0}));
    let page = w.page(first["utc"].as_str().unwrap());
    assert!(page.contains("## S26\n\nS26 was to lower gone-s and is closed, and no look can say"));
    // the turns of a task stay, those an hour fall, and a look that finished nothing judges none by a task's figure
    for _ in 0..5 {
        let row = look(Some(20), "0.5");
        assert!(row["closed"].is_null() && row["past"] == json!({}));
    }
    // the hour's has its six looks with that one, and fell, which is no news
    let quiet = look(None, "0.5");
    assert!(quiet["mends"].is_null() && quiet["judged"] == json!({"S21": true}));
    let named = look(Some(19), "0.5");
    let mend = |is: f64| json!({"figure": "turns", "before": 20.0, "after": is});
    let is = 119.0 / 6.0;
    assert_eq!(
        named["mends"],
        json!({"S20": mend(is), "F529.T02": mend(is)})
    );
    assert_eq!(named["past"], json!({"S20": 0, "F529.T02": 0}));
    let page = w.page(named["utc"].as_str().unwrap());
    let part = "## S20\n\nS20 was to lower turns and is closed, and the figure has not fallen: 20.0 a task up to its landing, 19.8 over the 6 looks after.";
    let both = page.contains(part) && page.contains("## F529.T02");
    assert!(both, "{page}");
    assert!(line(&named).contains("  S20 was to lower turns"));
    assert!(look(Some(20), "0.5")["mends"].is_null());
    // nothing ever waited, so one that was to lower the wait is named after a week and not before
    let mut later = (0..).map(|_| look(None, "0.5")).take(40);
    let named = later.find(|r| !r["mends"].is_null()).unwrap();
    assert_eq!(named["mends"]["S24"]["after"], Value::Null);
}

// Catches a speed task that did lower its figure named as one that did not, since the look it landed in, whose tasks had it in place, was counted
// among those before it: S2220's was, with 85 tasks at 35.9 turns against 54.3 (S2475).
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_look_a_speed_task_landed_in_is_held_to_neither_side() {
    let w = World::new("pace-mends-landing");
    w.says("NUMBER 1.0 WORK 3");
    let look = |n: u32, turns: u32| {
        let at = |h: u32| format!("2026-12-{:02}T{:02}:00:00Z", 1 + h / 24, h % 24);
        w.finished(
            "standalone",
            &format!("S{}", 100 + n),
            &at(n * 4 + 1),
            turns,
        );
        w.look(&at(n * 4 + 4))
    };
    look(0, 20);
    closed_tasks(&w);
    assert_eq!(look(1, 2)["closed"]["S20"], "turns");
    for n in 2..7 {
        assert!(look(n, 15)["judged"]["S20"].is_null());
    }
    let row = look(7, 15);
    assert_eq!(row["judged"]["S20"], true, "{row}");
    assert!(row["mends"]["S20"].is_null());
}

// Catches a task judged by the hour shown as one judged by the task, and one whose figure no look before it had taken for a mend that worked.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_figure_that_no_look_had_before_is_named_and_an_hour_s_is_said_so() {
    let row =
        |is: Value| json!({"mends": {"S1": {"figure": turns::NAME, "before": is, "after": 2.0}}});
    let said = |v: Value| super::mends::said(&row(v), "S1");
    assert!(said(json!(3.0)).contains("3.0 an hour up to its landing"));
    assert!(said(Value::Null).contains("none an hour up to its landing"));
    assert_eq!(super::mends::said(&row(Value::Null), "S2"), "");
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_with_no_answer_is_filed_and_one_answered_is_kept() {
    let w = World::new("pace-mends-answers");
    let mend = json!({"figure": "turns", "before": 20.0, "after": 21.0});
    let row = json!({"utc": T0, "past": {"S20": 0, "F529.T02": 0}, "mends": {"S20": mend, "F529.T02": mend}});
    keep(&w.place.common, &row).unwrap();
    let log = w.t.path().join("reader.log");
    std::fs::write(&log, "F529.T02: TASK S30 filed anew\n").unwrap();
    let (said, code) = w.cli(&["answered", T0, log.to_str().unwrap()]);
    let kept = said.contains("F529.T02: TASK S30 filed anew");
    assert!(code == 0 && kept, "{said}");
    let filed = watch_filing::waiting(&w.place.common);
    assert_eq!(filed.len(), 1);
    assert!(filed[0]
        .title
        .starts_with("S20 was to lower turns and is closed"));
    assert_eq!(
        filed[0].mark,
        "the look at finished tasks, S20 and what it was to lower"
    );
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_look_with_no_develop_to_read_says_so() {
    let w = World::new("pace-mends-git");
    let mut row = json!({});
    let none = w.t.path().join("none");
    let why = super::mends::judge(&none, &mut row, &[], &[]).unwrap_err();
    assert!(why.starts_with("git grep: "), "{why}");
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_chance_says_why() {
    let w = World::new("pace-chance");
    night(&w);
    w.look(T0);
    let log = w.t.path().join("reader.log");
    let said: String = [MOVED, KNOWN, OPTIMIZED, EACH]
        .map(|f| format!("{f}: CHANCE one task of forty\n"))
        .concat();
    std::fs::write(&log, said).unwrap();
    w.cli(&["answered", T0, log.to_str().unwrap()]);
    assert!(watch_filing::waiting(&w.place.common).is_empty());
}

// Catches a limit that no longer grows with the change, and a settings file with a row cut short read as if it were whole.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_limits_are_the_settings_and_a_row_cut_short_is_refused() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let all = limits::read(Settings::Tree(&root)).unwrap();
    // each figure has its limit
    for &(name, _) in LIMITS {
        assert!(all.iter().any(|l| l.name == name), "{name}");
    }
    let turns = all.iter().find(|l| l.name == TURNS).unwrap();
    assert!(turns.at(10) > turns.at(0) && turns.words().contains("a file changed"));
    let w = World::new("pace-limits");
    for (text, why) in [
        ("[{\"name\":\"x\"}]", "lacks a field"),
        ("{}", "no list"),
        ("[", "EOF"),
    ] {
        w.file(".settings/pace.json", text);
        let (said, code) = w.cli(&["report"]);
        assert!(code == 1 && said.contains(why), "{said}");
    }
    std::fs::remove_file(w.place.tree.join(".settings/pace.json")).unwrap();
    assert_eq!(w.cli(&["look"]).1, 1);
    // `develop` has the whole file still, until it is gone there too
    assert_eq!(w.cli(&["keep"]).1, 0);
    w.commit("the limits are gone");
    let (said, code) = w.cli(&["keep"]);
    assert!(code == 1 && said.contains("pace.json"), "{said}");
}

// Catches a figure's sum printed where its mean a task is meant.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_report_says_the_last_looks_and_an_unknown_word_the_usage() {
    let w = World::new("pace-report");
    let look = |n: u32| json!({"utc": format!("2026-12-{n:02}T00:00:00Z"), "since": "x", "tasks": [{"figures": {MOVED: 61.0, WAIT: 4.0}}, {"figures": {WAIT: 4.0}}], "totals": {MOVED: 61.0, WAIT: 8.0}, "past": {MOVED: 1}, "turns": {"rate": 1.0}});
    for n in 1..=13 {
        keep(&w.place.common, &look(n)).unwrap();
    }
    let (said, _) = w.cli(&["report"]);
    assert!(said.starts_with("x to 2026-12-02"), "{said}");
    assert_eq!(
        line(&look(3)),
        "x to 2026-12-03T00:00:00Z: 2 tasks; a task, moved-s 30.5 ± 30.50 (past its limit in 1)  wait-s 4.0 ± 0.00  turns-an-hour 1.0"
    );
    let (said, code) = w.cli(&["look"]);
    assert!(code == 0 && said.contains("0 tasks"), "{said}");
    assert_eq!(w.cli(&["measured"]).1, 2);
    // hours gone by are read and nothing is kept
    let before = rows(&w.place.common).len();
    let (said, code) = w.cli(&["look", "2026-12-26T04:00:00Z", T0]);
    assert!(code == 0 && said.contains("# The look of 2026-12-26T08:00:00Z"));
    // the page says how busy the machine was before it lays a time to a task
    let load = "Before a time here is laid to a task: The machine before: not on record";
    assert!(said.contains(load), "{said}");
    assert_eq!(
        (rows(&w.place.common).len(), w.cli(&["look", "x", T0]).1),
        (before, 1)
    );
    std::fs::remove_dir_all(w.place.common.join("karo-lane")).unwrap();
    assert!(keep(&w.place.common, &look(1)).is_err());
    assert!(git(&w.t.path().join("none"), &["log"]).is_err());
}

// Catches a crate that stands on the one asked for only through another, or only by its tests, left out of its count, and a word that names no
// crate answered with a count of none.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered.
#[test]
fn the_crates_built_on_one_are_counted_through_others_and_by_their_tests_too() {
    let w = World::new("pace-users");
    let tests = "[package]\nname = \"karo_tests\"\n\n[dev-dependencies]\nkaro_top = \"1\"\n";
    w.file("rust/gate/tests/Cargo.toml", tests);
    w.commit("a crate whose tests alone stand on another");
    let (said, code) = w.cli(&["crate-users", "rust/shared/text/", "karo_top", "karo_guard"]);
    let text = "karo_text: 4 of 5 crates are built on it\n";
    let rest =
        "karo_top: 1 of 5 crates are built on it\nkaro_guard: 0 of 5 crates are built on it\n";
    assert_eq!((said, code), (format!("{text}{rest}"), 0));
    let (said, code) = w.cli(&["crate-users", "serde"]);
    assert_eq!(code, 1);
    assert!(said.contains("serde is no crate of rust/"), "{said}");
    assert!(w.cli(&["crate-users"]).0.contains("name one crate or more"));
}

// Catches a longer promotion that carried more changes called worse than a short one that carried few, a filing or a change taken out again
// counted as carried, and what is past its limit named without its crates or the changes that waited.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_is_judged_by_the_changes_it_carried_and_not_by_its_length() {
    let w = World::new("pace-promotion");
    let text = unit("karo_text", "a", "opt 0", 100.0, "dep karo_os");
    // the look before: one change, four minutes
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    let base = w.tip();
    let first = w.lands("rust/guard/src/a.rs", "S1: guard", "2026-12-26T06:00:00Z");
    w.finished("standalone", "S1", "2026-12-26T05:59:00Z", 9);
    w.moves("2026-12-26T07:10:00Z", &base, &first);
    // a crate the shared cache served went no minutes
    let mut had = unit("karo_had", "a", "opt 0", 50.0, "none");
    had["served"] = json!(true);
    w.promotes(1, 4, &json!([text, had]));
    let look = w.look(T0);
    let p = &look["promotion"];
    assert_eq!((&p[COMPILE], &p[TO_DEVELOP]), (&json!(4.0), &json!(70.0)));
    assert_eq!(
        (&p["changes"], &p["tasks_an_hour"]),
        (&json!(1), &json!(0.25))
    );
    assert_eq!(look["past"], json!({COMPILE: 0, TO_DEVELOP: 0}));
    let page = w.page(T0);
    for has in [
        "1 changes reached develop in 1 moves, 1 with Rust in them, 0.2 finished tasks an hour",
        "4 min of compiling in 1 builds.",
        "- karo_text: 100 s in 1 builds; cargo's reasons: dep karo_os 1",
        "- 70 min: ",
        " S1: guard",
        "A change: 4.0 now; the looks before, the oldest first: none yet",
    ] {
        assert!(page.contains(has), "{has}\n{page}");
    }
    assert!(!page.contains("karo_had"), "{page}");
    assert!(line(&look).contains("compile-min-a-change 4.0 (past its limit)"));
    // this one compiled half as long again, for five changes; a filing, a document, and a change taken out with its revert went with them
    let at = "2026-12-26T09:00:00Z";
    for n in 2..=6 {
        w.lands(
            &format!("rust/guard/src/{n}.rs"),
            &format!("S{n}: more"),
            at,
        );
    }
    w.lands("specs/open/S9.md", "S9 filed", at);
    w.lands("docs/a.md", "S7: a page", at);
    let bad = w.lands("rust/guard/src/bad.rs", "S8: red", at);
    let back = w.lands("rust/guard/src/bad.rs", "the revert of S8", at);
    w.lane(at, "eject", &json!({"change": bad, "revert": back}));
    w.lane(at, "revert", &json!({"reverted": bad, "to": back}));
    w.lane(at, "run", &json!({"moved": false}));
    w.moves("2026-12-26T09:10:00Z", &first, &back);
    attempt(&w, "check-1", at, &[tested("guard", 1.0)]);
    let units = json!({"units": [text], "make": "check-tier", "t0": "2026-12-26T09:01:00.000Z", "t1": "2026-12-26T09:07:00.000Z"});
    w.line(("", "check"), "build", 0, &units);
    // two still wait, one landed after the look
    w.lands(
        "rust/guard/src/late.rs",
        "S10: late",
        "2026-12-26T11:30:00Z",
    );
    w.lands(
        "rust/guard/src/later.rs",
        "S11: later",
        "2026-12-26T12:30:00Z",
    );
    let look = w.look("2026-12-26T12:00:00Z");
    let p = &look["promotion"];
    assert_eq!((&p["changes"], &p["code"]), (&json!(6), &json!(5)));
    assert_eq!((&p[COMPILE], &p[TO_DEVELOP]), (&json!(1.2), &json!(10.0)));
    assert_eq!(
        (&p["waiting"], &p["waiting_longest"]),
        (&json!(1), &json!(30.0))
    );
    assert_eq!((&look["past"], &look["lacks"]), (&json!({}), &json!([])));
    // a later page sets the finished tasks an hour of the looks before beside its own
    let last = w.tip();
    w.moves("2026-12-26T14:00:00Z", &back, &last);
    w.look("2026-12-26T16:00:00Z");
    let page = w.page("2026-12-26T16:00:00Z");
    let was = "the oldest first: 0.2, 0.0. 0 changes wait";
    assert!(page.contains(was), "{page}");
}

// Catches promotion's log gone, its moves renamed or its builds no longer told apart taken for hours in which nothing was promoted, and one
// move that git has lost ending every look after it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_inputs_gone_are_said_and_a_lost_move_stops_no_look() {
    let w = World::new("pace-promotion-lacks");
    let lacks = |utc: &str| w.look(utc)["lacks"].to_string();
    assert_eq!(lacks("2026-12-26T04:00:00Z"), "[]");
    w.promotes(1, 1, &json!([]));
    assert!(lacks(T0).contains("promotion's moves"));
    w.moves("2026-12-26T09:00:00Z", "0000000", "1111111");
    let base = w.tip();
    let to = w.lands("rust/guard/src/a.rs", "S1: guard", "2026-12-26T08:50:00Z");
    w.moves("2026-12-26T09:10:00Z", &base, &to);
    let look = w.look("2026-12-26T12:00:00Z");
    assert_eq!(look["promotion"]["changes"], 1);
    assert!(look["lacks"].to_string().contains("promotion's moves"));
    let next = w.lands("rust/guard/src/b.rs", "S2: guard", "2026-12-26T12:50:00Z");
    w.moves("2026-12-26T13:00:00Z", &to, &next);
    assert!(lacks("2026-12-26T16:00:00Z").contains("promotion's builds"));
    std::fs::remove_file(w.place.common.join("karo-lane/lane.jsonl")).unwrap();
    let gone = w.look("2026-12-26T20:00:00Z");
    assert!(gone["promotion"].is_null() && gone["lacks"].to_string().contains("moves"));
}

// Catches a figure of the whole look filed as past its limit in no task.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_figure_without_an_answer_is_filed_in_words_that_hold() {
    let w = World::new("pace-promotion-filed");
    let look = json!({"utc": T0, "past": {TO_DEVELOP: 0, MOVED: 2}});
    keep(&w.place.common, &look).unwrap();
    w.cli(&["answered", T0, ""]);
    let notes = watch_filing::waiting(&w.place.common);
    let has = |s: &str| notes.iter().any(|f| f.note.starts_with(s));
    assert!(has("wait-to-develop-min past its limit at"));
    assert!(has("moved-s past its limit in 2 tasks at"));
}

// Catches a speed task that names a figure of promotion's judged by nothing for a week, and a look of one dear change weighed like one of fifty.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_figures_are_weighed_by_their_changes_and_named_a_change() {
    let look = json!({"tasks": [], "totals": {}, "promotion": {COMPILE: 2.0, "code": 3, TO_DEVELOP: 10.0, "changes": 5}});
    let of = |figure| super::mends::of(&look, figure);
    assert_eq!(
        (of(COMPILE), of(TO_DEVELOP)),
        (Some((6.0, 3.0)), Some((50.0, 5.0)))
    );
    assert_eq!(
        super::mends::of(&json!({"promotion": {"code": 0}}), COMPILE),
        None
    );
    let row = json!({"mends": {"S1": {"figure": TO_DEVELOP, "before": 20.0, "after": 19.0}}});
    assert!(super::mends::said(&row, "S1").contains("20.0 a change up to its landing"));
}

// A log of nine thousand lines of days before the window, `last`, and then a build within it: the log's path, and where `last` stands.
fn long_log(w: &World, last: &[&str]) -> (PathBuf, u64) {
    let at = w.place.common.join("karo-events/standalone-tasks.jsonl");
    let line = |t: &str| {
        let more = "x".repeat(1000);
        format!("{{\"src\":\"rust\",\"step\":\"test\",\"t0\":\"{t}\",\"t1\":\"{t}\",\"t\":\"{t}\",\"only\":\"{more}\"}}\n")
    };
    let mut text = line("2026-12-20T00:00:00.000Z").repeat(9000);
    let before = text.len() as u64;
    for t in last {
        text += &line(t);
    }
    std::fs::write(&at, text).unwrap();
    w.line(("S1", "b2"), "build", 10, &json!({"units": []}));
    (at, before)
}

// Catches a log read from its beginning for the lines at its end, and a line of the window missed.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_long_log_is_read_from_where_its_lines_are_old() {
    let w = World::new("pace-long");
    let day = "2026-12-25T08:00:00Z";
    let (at, before) = long_log(&w, &[]);
    let from = lines::start(&mut std::fs::File::open(&at).unwrap(), day).unwrap();
    assert!(from > 1 << 20 && from < before, "{from} of {before}");
    let window = (time(day), time(T0));
    let read = lines::read(&w.place.common, window);
    assert!(read.len() == 1 && read[0].is("build"));
    // an old line put in late, or a stretch whose first whole line is one, is no reason to stop there
    let late = ["2026-12-26T06:00:00.000Z", "2026-12-20T00:00:00.000Z"].repeat(4500);
    let (at, before) = long_log(&w, &late);
    let from = lines::start(&mut std::fs::File::open(&at).unwrap(), day).unwrap();
    assert!(from < before, "{from} of {before}");
    assert_eq!(lines::read(&w.place.common, window).len(), 4501);
}

// Catches git asked for the files of commits that are none of the finished tasks'.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn only_the_finished_tasks_commits_are_read() {
    let w = World::new("pace-commits");
    w.file("a", "1");
    w.commit("S2: another's");
    w.file("b", "1");
    let own = w.commit("S1: its own");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let done = finished::between(&w.place.common, ("2026-12-26T07:00:00Z", T0));
    let on = ("develop", "2000-01-01T00:00:00Z");
    let none = finished::Closings::new();
    let of = |done| finished::commits(&w.place.common, on, (done, &none));
    let subject = "S1: its own".to_owned();
    assert_eq!(of(&done), Ok(vec![(own, subject, vec!["b".to_owned()])]));
    assert_eq!(of(&[]), Ok(vec![]));
}
