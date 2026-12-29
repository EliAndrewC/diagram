// A lane with no repository, for the unit tests of the run's writers: a common directory for its log and repairs, and a lane's tree
// that holds two features' spec directories. Neither holds anything of git, so an actor's git calls fail there, and a hand-in is a
// value with a made-up commit.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::fixup::{head, one_pass, stray};
use super::{HandIn, Lane, Redden};
use crate::attribute::{self, Change, Red};
use crate::place::Place;
use crate::{log, repairs};

pub const ID: &str = "lane-1";

pub struct Bare {
    pub dir: TempDir,
    // the coordinator's tree, as the layout reads it with no registry: the common directory's parent
    pub clone: PathBuf,
    pub common: PathBuf,
    pub tree: PathBuf,
}

#[must_use]
pub fn bare(tag: &str) -> Bare {
    let dir = TempDir::new(tag);
    let clone = dir.path().join("repo");
    let common = clone.join(".git");
    let tree = dir.path().join("land");
    for d in [
        common.clone(),
        tree.join("specs/open/features").join("461-x"),
        tree.join("specs/open/features").join("462-y"),
        clone.join("specs/open/features").join("461-x"),
    ] {
        std::fs::create_dir_all(d).unwrap();
    }
    // a `git` asked of a directory here is told that it is in no repository, with none started: without it the run's unit tests
    // started one for each such question
    // PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
    karo_gate_core::ci::fixtures::held(&dir.path().join(".held"), &[]);
    Bare {
        dir,
        clone,
        common,
        tree,
    }
}

// A commit's name made of `c`.
#[must_use]
pub fn sha(c: &str) -> String {
    c.repeat(40)
}

// The hand-in of `feature`'s `tasks` at the commit `c` repeated.
#[must_use]
pub fn hand_in(feature: &str, tasks: &[&str], c: &str) -> HandIn {
    HandIn {
        feature: feature.to_owned(),
        tasks: strings(tasks),
        commit: sha(c),
        at: "2026-11-28T00:00:01Z".to_owned(),
        repair_of: None,
        build_half: false,
    }
}

// Hand-ins T01, T02, ... of 461, one a letter of `of`, their commits that letter's.
#[must_use]
pub fn hand_ins(of: &str) -> Vec<HandIn> {
    let one = |(i, c): (usize, char)| hand_in("461", &[&format!("T{:02}", i + 1)], &c.to_string());
    of.chars().enumerate().map(one).collect()
}

impl Bare {
    // Its lane, the clock at 1000 s.
    #[must_use]
    pub fn lane(&self) -> Lane<'_> {
        lane_at(&self.common, &|| 1000.0)
    }

    #[must_use]
    pub fn lines(&self) -> Vec<Value> {
        log::read(&self.common).to_vec()
    }

    #[must_use]
    pub fn events(&self) -> Vec<String> {
        let name = |x: &Value| x["event"].as_str().unwrap().to_owned();
        self.lines().iter().map(name).collect()
    }

    pub fn append(&self, event: &str, fields: &Value) {
        log::append(&self.common, "2026-11-28T00:00:02Z", event, fields).unwrap();
    }

    // The repair entries, their stamps dropped.
    #[must_use]
    pub fn entries(&self) -> Vec<Value> {
        let mut all = repairs::read(&self.common).clone();
        for e in &mut all {
            e.as_object_mut().unwrap().remove("utc");
        }
        all
    }

    // `h` on the pool's log, as `make builder-done` keeps it, its base holding the commits `built_on`.
    pub fn handed_in(&self, h: &HandIn, built_on: &[&str]) {
        let detail = format!("{} {}", h.feature, h.tasks.join(","));
        let line = json!({"utc": h.at, "event": "done", "handed_in": true, "detail": detail, "commit": h.commit, "built_on": built_on});
        let at = self.common.join(karo_text::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&at).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(at, text).unwrap();
    }
}

// The fix-up's test helpers, which stand here so that the snapshot crate's tests read them too.

fn no_env(_: &str) -> Option<String> {
    None
}

// A lane whose common directory is `common`, its clock at `now`.
pub fn lane_at<'a>(common: &'a Path, now: &'a dyn Fn() -> f64) -> Lane<'a> {
    Lane {
        common,
        now,
        env: &no_env,
        moved: Box::leak(Box::default()),
    }
}

// [`lane_at`] with its clock at 0: no test of these reads it, so it is no closure of the crate's own, which would stand uncalled.
#[must_use]
pub fn lane(common: &Path) -> Lane<'_> {
    lane_at(common, &f64::default)
}

#[must_use]
pub fn strings(of: &[&str]) -> Vec<String> {
    of.iter().map(|s| (*s).to_owned()).collect()
}

// A red Phase line of `step` over the crate `dir`, as the checks write it.
#[must_use]
pub fn phase(step: &str, dir: &str) -> Value {
    json!({"ev": "Phase", "src": "rust", "step": step, "t0": "2", "t1": "3", "code": 101, "clone": "/nonexistent", "crates": [dir]})
}

// The reds of an attempt whose Phase lines are `events` and output `text`, as the landing's reader reads them.
#[must_use]
pub fn reds(events: &[Value], text: &str) -> Vec<Red> {
    let place = Place {
        tree: "/nonexistent".into(),
        canon: "/nonexistent".into(),
        clones: BTreeMap::new(),
    };
    attribute::reds(events, ("1", "9"), &place, text)
}

// The changes T01, T02, ... each writing its file of `files`.
#[must_use]
pub fn changes(files: &[&str]) -> Vec<Change> {
    let one = |(i, f): (usize, &&str)| Change {
        files: strings(&[f]),
        tasks: vec![format!("T{:02}", i + 1)],
    };
    files.iter().enumerate().map(one).collect()
}

// The red attempt `reds` makes over `changes`, as `attempt.rs`'s `reds_of` builds it.
#[must_use]
pub fn redden(reds: &[Red], changes: &[Change]) -> Redden {
    Redden {
        n: 1,
        attempt: "/a/lane-9-1.log".to_owned(),
        units: reds.iter().map(|r| r.unit.clone()).collect(),
        reds: reds.to_vec(),
        one_pass: one_pass(reds),
        verdict: attribute::attribute(reds, changes),
        review: Vec::new(),
        own: Vec::new(),
        stray: stray(reds, changes),
        lint: head::of(reds),
    }
}

#[must_use]
pub fn gap(file: &str) -> String {
    format!("{file} - lines no test reaches: 3\n")
}

// A first pass refused with the one row `row`.
#[must_use]
pub fn row(row: &str) -> String {
    format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {row}\n")
}

// What the lane's log under `common` holds of `event`.
#[must_use]
pub fn of(common: &Path, event: &str) -> Vec<Value> {
    let own = |x: &Value| x["event"] == event;
    log::read(common)
        .iter()
        .filter(|x| own(x))
        .cloned()
        .collect()
}

// A stand-in runner of either tier on `common`, detached in a session of its own: its lock taken, its pid written, then asleep.
pub fn fake(common: &Path, lock: &str) {
    let script = common.join(format!("fake-{lock}"));
    karo_gate_core::write_executable(
        &script,
        &format!(
            "#!/bin/sh\nexec 9<>\"{d}/karo-lane/{lock}\"\nflock -w 1 9 || exit 0\necho $$ > \"{d}/karo-lane/{lock}\"\nexec sleep 30\n",
            d = common.display()
        ),
    );
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::process::Command::new("setsid")
        .arg("-f")
        .arg(&script)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    let path = common.join(log::DIR).join(lock);
    assert!(crate::locks::within(5.0, || {
        karo_lane_facts::runner::holder_at(&path).is_some()
    }));
}
