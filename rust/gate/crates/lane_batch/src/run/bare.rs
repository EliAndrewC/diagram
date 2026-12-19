// A LANE WITH NO REPOSITORY, for the unit tests of the run's writers (491 T08, plan D4): a common directory for its log and repairs and a
// lane's tree holding two features' spec directories, nothing of git in either - an actor's git calls fail there, and a hand-in is a
// value with a made-up commit.

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::fixup::tests::{lane_at, strings};
use super::{HandIn, Lane};
use crate::{log, repairs};

pub(super) const ID: &str = "lane-1";

pub(super) struct Bare {
    pub dir: TempDir,
    // the coordinator's tree, as the layout reads it with no registry: the common directory's parent
    pub clone: PathBuf,
    pub common: PathBuf,
    pub tree: PathBuf,
}

pub(super) fn bare(tag: &str) -> Bare {
    let dir = TempDir::new(tag);
    let clone = dir.path().join("repo");
    let common = clone.join(".git");
    let tree = dir.path().join("land");
    for d in [
        common.clone(),
        tree.join("specs/461-x"),
        tree.join("specs/462-y"),
        clone.join("specs/461-x"),
    ] {
        std::fs::create_dir_all(d).unwrap();
    }
    Bare {
        dir,
        clone,
        common,
        tree,
    }
}

// A commit's name made of `c`.
pub(super) fn sha(c: &str) -> String {
    c.repeat(40)
}

// The hand-in of `feature`'s `tasks` at the commit `c` repeated.
pub(super) fn hand_in(feature: &str, tasks: &[&str], c: &str) -> HandIn {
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
pub(super) fn hand_ins(of: &str) -> Vec<HandIn> {
    let one = |(i, c): (usize, char)| hand_in("461", &[&format!("T{:02}", i + 1)], &c.to_string());
    of.chars().enumerate().map(one).collect()
}

impl Bare {
    // Its lane, the clock at 1000 s.
    pub(super) fn lane(&self) -> Lane<'_> {
        lane_at(&self.common, &|| 1000.0)
    }

    pub(super) fn lines(&self) -> Vec<Value> {
        log::read(&self.common).to_vec()
    }

    pub(super) fn events(&self) -> Vec<String> {
        let name = |x: &Value| x["event"].as_str().unwrap().to_owned();
        self.lines().iter().map(name).collect()
    }

    pub(super) fn append(&self, event: &str, fields: &Value) {
        log::append(&self.common, "2026-11-28T00:00:02Z", event, fields).unwrap();
    }

    // The repair entries, their stamps dropped.
    pub(super) fn entries(&self) -> Vec<Value> {
        let mut all = repairs::read(&self.common).clone();
        for e in &mut all {
            e.as_object_mut().unwrap().remove("utc");
        }
        all
    }

    // `h` on the pool's log, as `make builder-done` keeps it, its base holding the commits `built_on`.
    pub(super) fn handed_in(&self, h: &HandIn, built_on: &[&str]) {
        let detail = format!("{} {}", h.feature, h.tasks.join(","));
        let line = json!({"utc": h.at, "event": "done", "handed_in": true, "detail": detail, "commit": h.commit, "built_on": built_on});
        let at = self.common.join(l7r_base::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&at).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(at, text).unwrap();
    }
}
