// `make builders-start` on a scratch clone with three pool trees: a stand-in shell answers each brief, taking the tree of the
// task's number, and refuses the tasks numbered 9.

use std::path::PathBuf;

use karo_lane::tiers::{set, RUN_DISPATCH};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::super::tests::{moves_named, BY};
use super::super::DISPATCHED;
use super::{cli, NAMED};
use crate::dispatch::account::FIELD;
use crate::dispatch::builder::SHELL;
use crate::dispatch::PROGRAM;

// a start on an account of its own
mod account;

const NOW: &str = "2026-12-27T20:00:00Z";

struct Clone {
    dir: TempDir,
    common: PathBuf,
}

impl Clone {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        let at = dir.path().display().to_string();
        let common = dir.path().join(".git");
        std::fs::create_dir_all(&common).unwrap();
        set(dir.path(), RUN_DISPATCH, "runner", BY).unwrap();
        for held in 0..=3 {
            let trees: Vec<Tree> = (1..=3)
                .map(|n| Tree {
                    tree: dir.path().join(format!("t{n}")),
                    feature: if n <= held { "standalone" } else { "" }.to_owned(),
                    tasks: (n <= held).then(|| format!("S{n}")).into_iter().collect(),
                    since: String::new(),
                })
                .collect();
            builder_pool::write(&common, &trees).unwrap();
            let pool = common.join(builder_pool::FILE);
            std::fs::copy(&pool, dir.path().join(format!("held-{held}"))).unwrap();
            std::fs::create_dir_all(dir.path().join(format!("t{held}"))).unwrap();
        }
        let c = Self { dir, common };
        c.pool(0);
        let pool = c.common.join(builder_pool::FILE).display().to_string();
        let script = format!(
            "#!/bin/sh\necho \"$2\" >> {at}/asked\nn=${{2#*T=S}}; n=${{n%% *}}\n[ $n = 9 ] && {{ echo 'builder-brief: refused - its files are held'; exit 2; }}\ncp {at}/held-$n {at}/next-$n; mv {at}/next-$n {pool}\necho \"BUILDER-BRIEF standalone S$n KIND=fix JOBS=1 TREE={at}/t$n\"\n"
        );
        karo_gate_core::write_executable(&c.dir.path().join("shell"), &script);
        c
    }

    fn pool(&self, held: usize) {
        let from = self.dir.path().join(format!("held-{held}"));
        std::fs::copy(from, self.common.join(builder_pool::FILE)).unwrap();
    }

    fn ask(&self, words: &[(&str, &str)]) -> karo_gate_core::Reply {
        let reason = [("REASON", "the GM asked for these")];
        self.ask_bare(&[words, &reason].concat())
    }

    fn ask_bare(&self, words: &[(&str, &str)]) -> karo_gate_core::Reply {
        let at = |f: &str| Some(self.dir.path().join(f).display().to_string());
        let env = |k: &str| match k {
            PROGRAM => Some("true".to_owned()),
            SHELL => at("shell"),
            "HOME" => at(""),
            // the look for a room in memory is another module's: none is named here
            _ => words
                .iter()
                .find(|(w, _)| *w == k)
                .map(|(_, v)| (*v).to_owned()),
        };
        cli(&self.common, &env, NOW)
    }

    fn asked(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("asked")).unwrap_or_default()
    }
}

// Catches a refused task that keeps those named after it from starting, and one that is not said.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn each_task_named_is_started_and_one_refused_is_said_and_stops_no_other() {
    let c = Clone::new("s2203-named");
    let r = c.ask(&[("TASKS", "standalone S1 S9 S2 S3"), ("KIND", "measurement")]);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let lines: Vec<&str> = r.stdout.lines().collect();
    assert_eq!(lines.len(), 4, "{}", r.stdout);
    assert!(lines[0].starts_with("standalone S1: started in "));
    assert!(lines[1].starts_with("standalone S9: not started - "));
    assert!(lines[1].contains("its files are held"), "{}", lines[1]);
    assert!(lines[2].starts_with("standalone S2: started in "));
    assert!(lines[3].starts_with("standalone S3: started in "));
    let asked = c.asked();
    let first = asked.lines().next();
    let brief = "make builder-brief T=S1 F=standalone KIND=measurement";
    assert_eq!(first, Some(brief));
    assert_eq!(asked.lines().count(), 4, "{asked}");
    // the runner follows them by its own dispatch lines, which name no account where none was given
    let made = moves_named(&c.common, DISPATCHED);
    assert_eq!(made.len(), 3);
    assert!(made.iter().all(|m| m[FIELD].is_null()));
    let asked = moves_named(&c.common, NAMED);
    assert_eq!(asked[0]["reason"], "the GM asked for these");
    assert_eq!(asked[0]["tasks"].as_array().unwrap().len(), 4);
}

// Catches a bound on the starts under way: five briefs, more than the runner's four, none going on till the last has begun.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn as_many_go_on_at_once_as_are_named() {
    let c = Clone::new("s2203-bound");
    let at = c.dir.path().display();
    let pool = c.common.join(builder_pool::FILE).display().to_string();
    let tree = |n| json!({"tree": format!("{at}/t{n}"), "feature": "standalone", "tasks": [format!("S{n}")], "since": ""});
    for n in 1..=5 {
        std::fs::create_dir_all(c.dir.path().join(format!("t{n}"))).unwrap();
        let held = json!({"trees": (1..=n).map(tree).collect::<Vec<_>>()});
        std::fs::write(c.dir.path().join(format!("held-{n}")), held.to_string()).unwrap();
    }
    let script = format!(
        "#!/bin/sh\nn=${{2#*T=S}}; n=${{n%% *}}\ncp {at}/held-$n {at}/next; mv {at}/next {pool}\n: > {at}/begun-$n\ni=0; while [ ! -e {at}/begun-5 ]; do i=$((i+1)); [ $i -gt 1000 ] && {{ echo 'refused: the fifth never began'; exit 2; }}; sleep 0.02; done\necho \"BUILDER-BRIEF standalone S$n KIND=fix JOBS=1 TREE={at}/t$n\"\n"
    );
    karo_gate_core::write_executable(&c.dir.path().join("shell"), &script);
    let r = c.ask(&[("TASKS", "standalone S1 S2 S3 S4 S5")]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

// Catches a wrong ask that starts something, or is not told how it is asked.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn a_wrong_ask_starts_nothing_and_says_the_form() {
    let c = Clone::new("s2203-wrong");
    for (words, why) in [
        (&[][..], "no task named"),
        (&[("TASKS", "S1x y")][..], ""),
        (
            &[("TASKS", "standalone S1"), ("KIND", "all")][..],
            "KIND=all",
        ),
        (
            &[
                ("TASKS", "standalone S1"),
                (karo_lane_facts::agent::ENV, "run-1"),
            ][..],
            "the coordinating session alone",
        ),
    ] {
        let r = c.ask(words);
        assert_eq!(r.code, 2, "{words:?}: {}", r.stdout);
        assert!(r.stderr.contains(why), "{}", r.stderr);
        assert!(r.stderr.contains("make builders-start TASKS="));
    }
    let r = c.ask_bare(&[("TASKS", "standalone S1"), ("REASON", "now")]);
    assert!(r.stderr.contains("REASON= says"), "{}", r.stderr);
    assert!(moves_named(&c.common, NAMED).is_empty());
    set(c.dir.path(), RUN_DISPATCH, "session", BY).unwrap();
    let r = c.ask(&[("TASKS", "standalone S1")]);
    assert!(r.stderr.contains("no runner would follow"), "{}", r.stderr);
    assert_eq!(c.asked(), "");
}

// Catches a line written piece by piece, which another written at the same moment runs into: seen on the live log on 2026-12-24 and
// 25, and in 4 of 24 lines when twelve briefs were made at once (2026-12-27, S2203).
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn lines_logged_at_the_same_moment_each_stay_whole() {
    let dir = karo_os::tempdir::TempDir::new("s2203-lines");
    let line = json!({"utc": "u", "event": "brief", "tree": "/t", "detail": "standalone S1", "hand": true});
    let gate = std::sync::Barrier::new(8);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                gate.wait();
                (0..100).for_each(|_| karo_gate_task_tree::builder_tree::log_in(dir.path(), &line));
            });
        }
    });
    let log = std::fs::read_to_string(dir.path().join(karo_text::names::POOL_LOG)).unwrap();
    assert_eq!(log.lines().count(), 800);
    let whole = |l: &str| serde_json::from_str::<serde_json::Value>(l).is_ok_and(|l| l == line);
    assert!(log.lines().all(whole));
}
