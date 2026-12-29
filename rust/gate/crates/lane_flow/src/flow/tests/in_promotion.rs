// Where hand-ins land on `staging`, promotion's runner starts the pool's builders beside its checks, from the ranking itself with no run
// list standing, and validation's starts none: validation can be held or switched off for days, and the trees would stand empty with it.
// The programs are stand-ins: a brief that prints the block of the task it is asked for, and a builder that sleeps.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::record::repo::utc_now;
use karo_lane::{tiers::set, tiers::By, tiers::BUILDER_COUNT, tiers::RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::{World, SPEC, STAGING};
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::empty::PLACES;
use crate::dispatch::run::{
    dispatch_all, handouts, handouts_until, pick, with_beside_as, DISPATCHED, REFUSED,
};
use crate::dispatch::PROGRAM;
use crate::log;
use crate::supervised::Which;

// A [`World`] with the runner to start the builders, T01's tree and a second one, both free, and the stand-ins.
struct Promoting {
    w: World,
    second: PathBuf,
}

impl Promoting {
    fn new(tag: &str) -> Self {
        let w = World::new(tag);
        let second = w.root.parent().unwrap().join("t02");
        std::fs::create_dir_all(&second).unwrap();
        // T01 and T02 are briefed; `refuse-<task>` in the root names one whose brief is refused, `held-<task>` is the registry its brief
        // puts in place, its tree taken, and `after-<task>` holds the file its block waits for, within 20 s
        let script = format!(
            "#!/bin/sh\nfor t in T01 T02; do\ncase \"$2\" in *\"T=$t \"*)\n[ -e '{0}/refuse-'$t ] && {{ echo 'builder-brief: refused - its opening check'; exit 2; }}\n: > '{0}/begun-'$t\n[ -e '{0}/held-'$t ] && mv '{0}/held-'$t '{3}'\nif [ -e '{0}/after-'$t ]; then i=0; while [ ! -e \"{0}/$(cat '{0}/after-'$t)\" ]; do i=$((i+1)); [ $i -gt 1000 ] && exit 2; sleep 0.02; done; fi\n[ $t = T01 ] && d='{1}' || d='{2}'\necho \"BUILDER-BRIEF 900 $t KIND=fix JOBS=1 TREE=$d\"; exit 0;;\nesac; done\nexit 1\n",
            w.root.display(),
            w.tree.display(),
            second.display(),
            w.common.join(builder_pool::FILE).display()
        );
        karo_gate_core::write_executable(&w.root.join("shell"), &script);
        karo_gate_core::write_executable(&w.root.join("claude"), "#!/bin/sh\nsleep 30\n");
        // the flow's feature is a Draft, of which the ranking offers no task: here it is open, in the coordinator's tree, where the
        // ranking reads it, as at `staging`'s tip
        let open = super::SPEC_MD.replace("**Status**: Draft", "**Status**: In progress");
        put(&w.coordinator, &format!("{SPEC}/spec.md"), &open);
        git(&w.coordinator, &["commit", "-qam", "900: its spec open"]);
        let to = git(&w.coordinator, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &to]);
        let p = Self { w, second };
        p.knob(RUN_DISPATCH, "runner");
        p.trees(&[("", ""), ("", "")]);
        p
    }

    fn knob(&self, knob: &str, to: &str) {
        let by = By {
            why: "511 T23",
            who: "test",
            utc: "2026-12-23T12:00:00Z",
        };
        set(
            &karo_lane_facts::knobs::clone_of(&self.w.common),
            knob,
            to,
            by,
        )
        .unwrap();
    }

    // The two trees held by `held`, each a task and since when, free where empty.
    fn trees(&self, held: &[(&str, &str)]) {
        let mut all = builder_pool::read_all(&self.w.common);
        all.retain(|t| t.tree != self.w.tree && t.tree != self.second);
        for (tree, (task, since)) in [&self.w.tree, &self.second].into_iter().zip(held) {
            let tasks: Vec<String> = task.split_whitespace().map(str::to_owned).collect();
            let feature = if tasks.is_empty() { "" } else { super::FEATURE };
            all.push(Tree {
                tree: tree.clone(),
                feature: feature.to_owned(),
                tasks,
                since: (*since).to_owned(),
            });
        }
        builder_pool::write(&self.w.common, &all).unwrap();
    }

    fn env(&self, k: &str) -> Option<String> {
        let at = |name: &str| Some(self.w.root.join(name).to_string_lossy().into_owned());
        match k {
            PROGRAM => at("claude"),
            SHELL => at("shell"),
            _ => None,
        }
    }

    // The tasks of the runner's moves named `m`, in order.
    fn moved(&self, m: &str) -> Vec<String> {
        let lines = log::read(&self.w.common);
        let named = lines.iter().filter(|l| l["move"] == m);
        named
            .map(|l| l["task"].as_str().unwrap().to_owned())
            .collect()
    }

    fn handouts(&self) {
        let _ = handouts(&self.w.common, &|k| self.env(k), &utc_now());
    }

    // The runner `which` at a step of its own until `done` holds, for at most `s` seconds: whether it held.
    fn beside(&self, which: Which, s: u64, done: impl Fn() -> bool) -> bool {
        with_beside_as(&self.w.common, which, &|k: &str| self.env(k), 0.05, || {
            karo_base::poll::until(Duration::from_secs(s), Duration::from_millis(20), done)
        })
    }

    // The pool's log: a hand's brief of `task` in `tree` at `utc`, and its builder's end where `ended`.
    fn hand(&self, briefs: &[(&Path, &str, &str, bool)]) {
        let mut text = String::new();
        for (tree, task, utc, ended) in briefs {
            let brief = json!({"utc": utc, "event": "brief", "tree": tree, "detail": format!("900 {task}"), "kind": "fix", "hand": true});
            text.push_str(&format!("{brief}\n"));
            if *ended {
                let end = json!({"utc": "2026-12-22T03:18:00Z", "event": "builder-ended", "tree": tree, "started": utc, "transcript": "/no/such.jsonl"});
                text.push_str(&format!("{end}\n"));
            }
        }
        std::fs::write(self.w.common.join(karo_text::names::POOL_LOG), text).unwrap();
    }
}

impl Drop for Promoting {
    fn drop(&mut self) {
        for d in log::read(&self.w.common)
            .iter()
            .filter(|l| l["move"] == DISPATCHED)
        {
            if let Some(pid) = d["pid"]
                .as_u64()
                .and_then(|p| u32::try_from(p).ok())
                .filter(|p| *p > 1)
            {
                let group = karo_os::signal::Target::Group(pid);
                karo_os::signal::send(group, karo_os::signal::SIGKILL);
            }
        }
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn at_staged_the_check_runner_s_threads_start_a_builder_while_its_step_runs() {
    let p = Promoting::new("flow-promo-starts");
    // a hold on validation, which stops this runner's work in nothing
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-12-23T05:00:00Z".to_owned(),
        reason: "validation held".to_owned(),
        who: "test".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&p.w.common, &hold).unwrap();
    assert!(p.beside(Which::Check, 60, || p.moved(DISPATCHED).len() == 2));
    // one builder a task, though both trees read as free all the while and the sweep ran on
    assert_eq!(p.moved(DISPATCHED), ["900 T01", "900 T02"]);
    p.handouts();
    assert_eq!(p.moved(DISPATCHED).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn with_no_run_list_the_ranking_s_first_pick_is_briefed() {
    let p = Promoting::new("flow-promo-first");
    let first = || pick(&p.w.common, &[], false).map(|(n, _)| n);
    assert_eq!(first().as_deref(), Some("900 T01"));
    karo_lane::pool_hold::run::write_priority(&p.w.common, &["900 T02".to_owned()], "t").unwrap();
    assert_eq!(first().as_deref(), Some("900 T02"));
    p.handouts();
    assert_eq!(p.moved(DISPATCHED)[0], "900 T02");
}

// Catches the runner starting work outside what `make designate` names, though it is prioritized and two trees stand free, and that left
// unstarted once the designation is over.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn only_designated_work_is_started_while_a_designation_stands() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let p = Promoting::new("flow-promo-designated");
    p.knob(BUILDER_COUNT, "2");
    karo_lane::pool_hold::run::write_priority(&p.w.common, &["900 T01".to_owned()], "t").unwrap();
    let d = Designated {
        names: vec!["900 T02".to_owned()],
        ..Designated::default()
    };
    change(&p.w.common, |was| *was = Some(d)).unwrap();
    p.handouts();
    let started = p.moved(DISPATCHED);
    assert!(!started.is_empty() && started.iter().all(|t| t == "900 T02"));
    change(&p.w.common, |was| *was = None).unwrap();
    p.handouts();
    assert!(p.moved(DISPATCHED).contains(&"900 T01".to_owned()));
}

// Catches a designated task too large for a brief passed over by the runner's sweep with nobody told, or said again at the next.
// Asserts POOL_TREES_KEPT_BUSY.oversized_set_aside.
#[test]
fn a_designated_task_too_large_for_a_brief_is_said_once_by_the_sweeps() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let p = Promoting::new("flow-promo-designated-sized");
    let at = &p.w.coordinator;
    let large = "T03 [measure] which, what, how, whether, which, what, how";
    karo_gate_core::ci::fixtures::tasks(at, SPEC, &[large]);
    git(at, &["add", "-A"]);
    git(at, &["commit", "-qm", "900: a task too large"]);
    let to = git(at, &["rev-parse", "HEAD"]);
    // on `develop` as well: a task it lacks is passed over for that, before its size is asked
    for branch in [STAGING, "refs/heads/develop"] {
        git(&p.w.root, &["update-ref", branch, &to]);
    }
    let d = Designated {
        names: vec!["900 T03".to_owned()],
        ..Designated::default()
    };
    change(&p.w.common, |was| *was = Some(d)).unwrap();
    p.handouts();
    p.handouts();
    assert_eq!(p.moved("run-sized"), ["900 T03"]);
    assert!(p.moved(DISPATCHED).is_empty());
}

// Catches designated work with fewer tasks to start than builders passed over by the sweeps with nobody told, or said again at the next.
// Asserts POOL_TREES_KEPT_BUSY.designated_short_said.
#[test]
fn designated_work_running_short_is_said_once_by_the_sweeps() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let p = Promoting::new("flow-promo-designated-short");
    p.knob(BUILDER_COUNT, "2");
    let d = Designated {
        names: vec!["900 T02".to_owned()],
        ..Designated::default()
    };
    change(&p.w.common, |was| *was = Some(d)).unwrap();
    p.handouts();
    p.handouts();
    let moves = log::read(&p.w.common);
    let short = moves.iter().filter(|l| l["move"] == "run-short");
    assert_eq!(short.count(), 1);
}

// Catches a slow brief holding the start behind it: T01's block waits for T02's brief to begin, which it does once T01 holds its tree.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_brief_under_way_holds_no_other_start() {
    let p = Promoting::new("flow-promo-several");
    p.knob(BUILDER_COUNT, "2");
    let since = "2026-12-25T05:00:00Z";
    let registry = p.w.common.join(builder_pool::FILE);
    p.trees(&[("T01", since), ("T02", since)]);
    std::fs::copy(&registry, p.w.root.join("held-T02")).unwrap();
    p.trees(&[("T01", since), ("", "")]);
    std::fs::copy(&registry, p.w.root.join("held-T01")).unwrap();
    p.trees(&[("", ""), ("", "")]);
    std::fs::write(p.w.root.join("after-T01"), "begun-T02").unwrap();
    p.handouts();
    let mut started = p.moved(DISPATCHED);
    started.sort_unstable();
    assert_eq!(started, ["900 T01", "900 T02"]);
    assert!(p.moved(REFUSED).is_empty());
}

// Catches a sweep that ranks the open tasks again for each tree it fills: T01's brief takes its tree, and T02 is still picked from the
// ranking T01 was. The next pick, outside the sweep, ranks afresh (S1751).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_fills_both_trees_from_one_ranking() {
    use karo_queue::builder_queue::policy::kept::made;
    let p = Promoting::new("flow-promo-one-ranking");
    p.knob(BUILDER_COUNT, "2");
    let since = "2026-12-25T05:00:00Z";
    p.trees(&[("T01", since), ("", "")]);
    let registry = p.w.common.join(builder_pool::FILE);
    std::fs::copy(&registry, p.w.root.join("held-T01")).unwrap();
    p.trees(&[("", ""), ("", "")]);
    let (before, now) = (made(), utc_now());
    let next = |back: &[String]| pick(&p.w.common, back, false);
    let _ = dispatch_all(&p.w.common, &|k| p.env(k), (&now, 60.0), &next, 2);
    let mut started = p.moved(DISPATCHED);
    started.sort();
    assert_eq!(started, ["900 T01", "900 T02"]);
    assert_eq!(made() - before, 1);
    let _ = next(&["900 T02".to_owned()]);
    assert_eq!(made() - before, 2);
}

// Catches a raised count that fills no place while every tree is held, and a place left empty with nothing said (S1815).
// Asserts POOL_TREES_KEPT_BUSY.idle_pick, POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_raised_count_is_filled_with_every_tree_held_and_a_place_left_says_why() {
    let p = Promoting::new("flow-promo-raised");
    let since = "2026-12-26T02:00:00Z";
    let registry = p.w.common.join(builder_pool::FILE);
    // T01's brief makes its tree: the registry it puts in place holds both
    p.trees(&[("T01", since), ("T07", since)]);
    std::fs::copy(&registry, p.w.root.join("held-T01")).unwrap();
    let mut trees = builder_pool::read_all(&p.w.common);
    trees.retain(|t| t.tree != p.w.tree);
    builder_pool::write(&p.w.common, &trees).unwrap();
    let left = || -> Vec<Value> {
        let lines = log::read(&p.w.common);
        let named = lines.iter().filter(|l| l["move"] == PLACES);
        named.cloned().collect()
    };
    p.knob(BUILDER_COUNT, "1");
    p.handouts();
    assert!(p.moved(DISPATCHED).is_empty() && left().is_empty());
    p.knob(BUILDER_COUNT, "2");
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T01"]);
    assert!(left().is_empty(), "{:?}", left());
    // the count raised again, the next brief refused: one place empty, and why
    std::fs::write(p.w.root.join("refuse-T02"), "").unwrap();
    p.knob(BUILDER_COUNT, "3");
    p.handouts();
    let said = left();
    assert_eq!((said.len(), &said[0]["empty"]), (1, &json!(1)));
    let why = said[0]["why"].as_str().unwrap();
    assert!(
        why.starts_with("900 T02 started no builder: refused: "),
        "{why}"
    );
}

// Catches a landing or a research start asked on the thread that picks, which held every free place for some 20 s a pass (S2641).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_pass_starts_builders_and_leaves_the_landing_to_a_thread_of_its_own() {
    use crate::dispatch::run::LISTED;
    let p = Promoting::new("flow-promo-tells");
    let since = "2026-12-26T02:00:00Z";
    let registry = p.w.common.join(builder_pool::FILE);
    p.trees(&[("T01", since), ("T07", since)]);
    std::fs::copy(&registry, p.w.root.join("held-T01")).unwrap();
    p.trees(&[("", ""), ("T07", since)]);
    let listed = [("900 T01".to_owned(), None)];
    karo_lane::pool_hold::run::set(&p.w.common, &listed, ("the flow", since), (false, 2, 10))
        .unwrap();
    let said = || log::read(&p.w.common).iter().any(|l| l["move"] == LISTED);
    let _ = handouts_until(&p.w.common, &|k: &str| p.env(k), &utc_now(), &|| false);
    assert_eq!(p.moved(DISPATCHED), ["900 T01"]);
    assert!(!said());
    assert!(p.beside(Which::Check, 60, said));
}

// Catches a runner that fills every free tree before it can go on as its new build, promotion waiting the while.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_told_to_stop_begins_no_further_brief() {
    let p = Promoting::new("flow-promo-stopping");
    let sweep = |stopping: &dyn Fn() -> bool| {
        let _ = handouts_until(&p.w.common, &|k: &str| p.env(k), &utc_now(), stopping);
    };
    sweep(&|| true);
    assert!(p.moved(DISPATCHED).is_empty());
    sweep(&|| !p.moved(DISPATCHED).is_empty());
    assert_eq!(p.moved(DISPATCHED), ["900 T01"]);
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T01", "900 T02"]);
}

// A pick whose brief is refused ends its sweep; the next one passes it over.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_pick_held_back_lets_the_next_be_taken() {
    let p = Promoting::new("flow-promo-refused");
    std::fs::write(p.w.root.join("refuse-T01"), "").unwrap();
    p.handouts();
    assert_eq!((p.moved(REFUSED).len(), p.moved(DISPATCHED).len()), (1, 0));
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T02"]);
    assert_eq!(p.moved(REFUSED), ["900 T01"]);
}

// Validation's runner: no builder of the pool's, whatever is free, while its own batch's fix-up is still looked after.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn at_staged_validation_s_runner_starts_none_and_still_restarts_its_fix_up() {
    let p = Promoting::new("flow-promo-lane");
    let put = |event: &str, v: Value| {
        log::append(&p.w.common, "2026-12-23T00:00:00Z", event, &v).unwrap()
    };
    put("batch", json!({"batch": "lane-9", "changes": ["a"]}));
    let base = p.w.tip(super::STAGING);
    put(
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r644", "base": base, "ref": "refs/karo/batch/lane-9"}),
    );
    let gone = 4_294_967_000_u64;
    put(
        "owed",
        json!({"batch": "lane-9", "repair": "r644", "line": "lane-9 red", "moved": true, "pid": gone, "agent_log": "/a/9.log", "builder": "/pool/t9"}),
    );
    let woke = || {
        let lines = log::read(&p.w.common);
        let own = lines
            .iter()
            .any(|l| l["event"] == "owed" && l["moved"].is_null() && l["repair"] == "r644");
        own
    };
    // promotion's leaves validation's fix-up alone; validation's own runner looks after it, and starts nothing else
    p.trees(&[
        ("T01", "2026-12-23T00:00:00Z"),
        ("T02", "2026-12-23T00:00:00Z"),
    ]);
    assert!(!p.beside(Which::Check, 1, woke));
    p.trees(&[("", ""), ("", "")]);
    assert!(p.beside(Which::Lane, 60, woke));
    assert!(!p.beside(Which::Lane, 1, || !p.moved(DISPATCHED).is_empty()));
}

// Catches a builder past the recorded count: a stopped builder's tree is held idle, outside the handout's count, so a new task would take
// its place while its own waits to be briefed again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn no_builder_is_started_past_the_recorded_count_nor_two_stopped_ones_in_one_place() {
    let p = Promoting::new("flow-promo-count");
    let since = "2026-12-22T01:00:00Z";
    p.trees(&[("T01", since), ("", "")]);
    p.hand(&[(&p.w.tree, "T01", since, true)]);
    let picked = || pick(&p.w.common, &[], false).map(|(n, _)| n);
    p.knob(BUILDER_COUNT, "1");
    assert_eq!(picked(), None, "T01's place is its own");
    p.knob(BUILDER_COUNT, "2");
    assert_eq!(picked().as_deref(), Some("900 T02"));
    // both stopped, one place: the first alone is briefed again, and the second only with a place of its own
    p.knob(BUILDER_COUNT, "1");
    p.trees(&[("T01", since), ("T02", "2026-12-22T02:00:00Z")]);
    p.hand(&[
        (&p.w.tree, "T01", since, true),
        (&p.second, "T02", "2026-12-22T02:00:00Z", true),
    ]);
    p.handouts();
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T01"]);
    p.knob(BUILDER_COUNT, "2");
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T01", "900 T02"]);
}

// Catches a task started twice while a launcher beside the runner starts builders by hand: it briefs, waits, and only then starts its
// builder, whose tree has no process in it meanwhile. And catches a documentation builder's tree, stopped,
// that nothing briefs again: its scripts' memory is capped by the launch (`dispatch::capped`), so it is the runner's as any other.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_just_briefed_by_hand_is_left_alone_and_a_stopped_light_tree_is_briefed_again() {
    let p = Promoting::new("flow-promo-apart");
    let now = utc_now();
    p.trees(&[("T01", &now), ("", "")]);
    p.hand(&[(&p.w.tree, "T01", &now, false)]);
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T02"]);
    // T01 stopped long since, in a light tree
    let p = Promoting::new("flow-promo-light");
    let since = "2026-12-22T01:00:00Z";
    p.trees(&[("T01", since), ("T02", since)]);
    let light = p.w.root.parent().unwrap().join("light1");
    std::fs::create_dir_all(&light).unwrap();
    let mut all = builder_pool::read_all(&p.w.common);
    for t in all.iter_mut().filter(|t| t.tree == p.w.tree) {
        t.tree.clone_from(&light);
    }
    builder_pool::write(&p.w.common, &all).unwrap();
    p.hand(&[
        (&light, "T01", since, true),
        (&p.second, "T02", since, true),
    ]);
    let proc = Path::new("/proc");
    let at = std::time::SystemTime::now();
    let stopped = karo_queue::handout::idle::stopped::stopped(&p.w.common, proc, at);
    assert_eq!(stopped.len(), 2, "both stopped");
    p.handouts();
    assert_eq!(p.moved(DISPATCHED), ["900 T01", "900 T02"]);
}
