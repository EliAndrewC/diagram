// Several starts of one sweep under way at once, on real threads and real shells: a described process table belongs to one thread
// (`dispatch::stand`). Each brief waits for a file another start makes, so that a sweep that ran them one after another fails its
// brief at the wait's bound; none rests on how long a step takes.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use karo_lane::tiers::{set, START_ROOM_MIB};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::super::tests::{moves_named, run_list, BY};
use super::super::{CGROUP, DISPATCHED, REFUSED};
use super::{dispatch_all, holds, Under};
use crate::dispatch::PROGRAM;

const NOW: (&str, f64) = ("2026-12-25T05:00:00Z", 60.0);
const REFUSES: &str = "echo 'builder-brief: refused - its opening check'; exit 2";

// The trees of a scratch pool: more than the four starts a sweep once allowed.
// PROCESS: NONE - a test's fixture
const TREES: usize = 5;

// A scratch clone whose run list is T1 to T5, a pool tree for each, and the names picked so far.
struct Pool {
    dir: TempDir,
    common: PathBuf,
    picked: Mutex<Vec<String>>,
}

impl Pool {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        let common = dir.path().join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let listed = ["477 T1", "477 T2", "477 T3", "477 T4", "477 T5"];
        run_list(&common, &listed, "2026-12-25T04:00:00Z");
        for n in 1..=TREES {
            std::fs::create_dir_all(dir.path().join(format!("t{n}"))).unwrap();
        }
        let p = Self {
            dir,
            common,
            picked: Mutex::new(Vec::new()),
        };
        // `held-<n>` is the registry with the first `n` trees held, which the brief of T<n> puts in place
        for n in (0..=TREES).rev() {
            p.hold(n);
            let was = p.common.join(builder_pool::FILE);
            std::fs::copy(was, p.dir.path().join(format!("held-{n}"))).unwrap();
        }
        p
    }

    fn hold(&self, held: usize) {
        let trees: Vec<Tree> = (1..=TREES)
            .map(|n| Tree {
                tree: self.dir.path().join(format!("t{n}")),
                feature: if n <= held { "477" } else { "" }.to_owned(),
                tasks: (n <= held).then(|| format!("T{n}")).into_iter().collect(),
                since: String::new(),
            })
            .collect();
        builder_pool::write(&self.common, &trees).unwrap();
    }

    // The words of a brief that takes T<n>'s tree after a moment.
    fn takes(&self, n: usize) -> String {
        let d = self.dir.path().display();
        let at = self.common.join(builder_pool::FILE);
        let at = at.display();
        format!("sleep 0.1; cp {d}/held-{n} {d}/next-{n}; mv {d}/next-{n} {at}; ")
    }

    // The words of a brief that go on once the file `name` is made, and refuse where it is not within 20 s.
    fn waits(&self, name: &str) -> String {
        let f = self.dir.path().join(name);
        let f = f.display();
        format!("i=0; while [ ! -e {f} ]; do i=$((i+1)); [ $i -gt 1000 ] && {{ echo 'refused: {name} never came'; exit 2; }}; sleep 0.02; done; ")
    }

    fn makes(&self, name: &str) -> String {
        format!(": > {}; ", self.dir.path().join(name).display())
    }

    // The words of T<n>'s block.
    fn block(&self, n: usize) -> String {
        let tree = self.dir.path().join(format!("t{n}"));
        let tree = tree.display();
        format!("echo 'BUILDER-BRIEF 477 T{n} KIND=fix JOBS=1 TREE={tree}'")
    }

    fn env(k: &str) -> Option<String> {
        (k == PROGRAM).then(|| "true".to_owned())
    }

    // The first of `briefs` neither held back nor picked before; its name recorded.
    fn pick(&self, briefs: &[String], back: &[String]) -> Option<(String, String)> {
        let mut picked = self.picked.lock().unwrap();
        let named = (1..)
            .zip(briefs)
            .map(|(n, b)| (format!("477 T{n}"), b.clone()));
        let got = named
            .into_iter()
            .find(|(n, _)| !back.contains(n) && !picked.contains(n))?;
        picked.push(got.0.clone());
        Some(got)
    }

    fn holder_of(&self, n: usize) -> String {
        builder_pool::read(&self.common)[n - 1].holder()
    }
}

fn tasks(made: &[Value]) -> Vec<&str> {
    made.iter().filter_map(|l| l["task"].as_str()).collect()
}

// Catches starts made one after another, a slow brief holding the ones behind it, and a pick walked before the last one's tree is taken.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn two_briefs_are_under_way_at_once_the_second_picked_once_the_first_holds_its_tree() {
    let p = Pool::new("s1550-two");
    let briefs = [
        format!("{}{}{}", p.takes(1), p.waits("second-begun"), p.block(1)),
        format!("{}{}{}", p.makes("second-begun"), p.takes(2), p.block(2)),
    ];
    let seen = Mutex::new(Vec::new());
    let pick = |back: &[String]| {
        seen.lock().unwrap().push((back.to_vec(), p.holder_of(1)));
        p.pick(&briefs, back)
    };
    let made = dispatch_all(&p.common, &Pool::env, NOW, &pick, 2);
    assert_eq!(made.len(), 2, "{made:?}");
    assert!(made.iter().all(|l| l["move"] == DISPATCHED));
    let seen = seen.into_inner().unwrap();
    assert_eq!(seen[0], (Vec::new(), "free".to_owned()));
    assert_eq!(seen[1], (vec!["477 T1".to_owned()], "477 T1".to_owned()));
    assert_eq!(moves_named(&p.common, DISPATCHED).len(), 2);
}

// Catches a number that bounds the starts under way: each of the first four goes on only once the fifth has begun.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn every_free_tree_s_start_is_under_way_at_once() {
    let p = Pool::new("s2222-all");
    let briefs: Vec<String> = (1..=TREES)
        .map(|n| {
            let last = if n == TREES {
                p.makes("last-begun")
            } else {
                String::new()
            };
            format!(
                "{}{last}{}{}",
                p.takes(n),
                p.waits("last-begun"),
                p.block(n)
            )
        })
        .collect();
    let most = AtomicUsize::new(0);
    let pick = |back: &[String]| {
        most.fetch_max(back.len(), SeqCst);
        p.pick(&briefs, back)
    };
    let made = dispatch_all(&p.common, &Pool::env, NOW, &pick, TREES);
    assert_eq!(made.len(), TREES, "{made:?}");
    assert!(made.iter().all(|l| l["move"] == DISPATCHED), "{made:?}");
    assert_eq!(most.load(SeqCst), TREES - 1);
}

// Catches a start that has ended still counted among those under way, for which the next pick's room in memory is asked.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_starts_that_ended_are_no_longer_under_way_at_the_next_pick() {
    let named = |n: &str| n.to_owned();
    let mut under = Under {
        names: vec![named("477 T1"), named("477 T2"), named("477 T3")],
        made: Vec::new(),
        refused: None,
    };
    let (ended, ends) = std::sync::mpsc::channel();
    for name in ["477 T1", "477 T3"] {
        let line = json!({"move": DISPATCHED, "task": name});
        ended.send((named(name), Ok(vec![line]))).unwrap();
    }
    under.settle_ended(&ends);
    assert_eq!(under.names, ["477 T2"]);
    assert_eq!(tasks(&under.made), ["477 T1", "477 T3"]);
    assert_eq!(under.refused, None);
}

// Catches a refusal of one task alone that uses up the pass, so that the tasks behind it wait for the next one (S1612: a withdrawn task's
// refusal was the only move of seven passes).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_of_the_task_alone_lets_the_next_pick_start() {
    for (tag, said) in [
        ("closed", "477 T1 is ticked: its work has landed"),
        ("standing", "a measurement brief measures at most 3"),
    ] {
        let p = Pool::new(&format!("s1612-{tag}"));
        let briefs = [
            format!("echo 'builder-brief: refused - {said}'; exit 2"),
            format!("{}{}", p.takes(2), p.block(2)),
        ];
        let pick = |back: &[String]| p.pick(&briefs, back);
        // the task behind it, whatever its kind, starts in the same pass
        assert!(tasks(&dispatch_all(&p.common, &Pool::env, NOW, &pick, 2)).contains(&"477 T2"));
        assert_eq!(moves_named(&p.common, REFUSED)[0]["task"], "477 T1");
        assert_eq!(moves_named(&p.common, DISPATCHED)[0]["task"], "477 T2");
    }
}

// Catches a refusal that drops the start still under way beside it, or that lets another begin.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_ends_the_picks_and_the_start_under_way_is_finished() {
    let p = Pool::new("s1550-refused");
    let briefs = [
        format!("{}{}{}", p.takes(1), p.waits("refused"), p.block(1)),
        format!("{}{REFUSES}", p.makes("refused")),
        format!("{}{}", p.takes(3), p.block(3)),
    ];
    let pick = |back: &[String]| p.pick(&briefs, back);
    let made = dispatch_all(&p.common, &Pool::env, NOW, &pick, 5);
    let mut named = tasks(&made);
    named.sort_unstable();
    assert_eq!(named, ["477 T1", "477 T2"]);
    assert_eq!(moves_named(&p.common, DISPATCHED)[0]["task"], "477 T1");
    assert_eq!(moves_named(&p.common, REFUSED)[0]["task"], "477 T2");
}

// Catches a start whose thread panics leaving the sweep waiting for its end for good: the panic goes on in the sweep, which says it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_start_that_panics_ends_the_sweep_in_its_panic() {
    let p = Pool::new("s1550-panic");
    let briefs = [p.block(1)];
    let env = |k: &str| -> Option<String> {
        assert_ne!(k, PROGRAM, "the start's own");
        None
    };
    let pick = |back: &[String]| p.pick(&briefs, back);
    let swept = std::panic::AssertUnwindSafe(|| dispatch_all(&p.common, &env, NOW, &pick, 5));
    let words = std::panic::catch_unwind(swept).unwrap_err();
    let words = words.downcast_ref::<String>().unwrap();
    assert!(words.contains("the start's own"), "{words}");
}

// Catches room asked for one builder while others under way have not grown yet: 9,240 MiB free hold one start of 5,000 and not two.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn room_is_asked_for_every_start_under_way() {
    let p = Pool::new("s1550-room");
    set(p.dir.path(), START_ROOM_MIB, "5000", BY).unwrap();
    let cg = p.dir.path().join("cg");
    std::fs::create_dir_all(&cg).unwrap();
    let put = |name: &str, text: String| std::fs::write(cg.join(name), text).unwrap();
    put("memory.max", format!("{}\n", 10_u64 << 30));
    put("memory.stat", format!("anon {}\n", 1000_u64 << 20));
    put(
        "memory.pressure",
        "full avg10=0.00 avg60=0.00 avg300=0.00 total=1\n".to_owned(),
    );
    let briefs = [
        format!("{}{}{}", p.takes(1), p.waits("asked-again"), p.block(1)),
        format!("{}{}", p.takes(2), p.block(2)),
    ];
    // the second asking of the room lets the first start go on
    let asked = AtomicUsize::new(0);
    let env = |k: &str| {
        if k == CGROUP {
            if asked.fetch_add(1, SeqCst) == 1 {
                std::fs::write(p.dir.path().join("asked-again"), "").unwrap();
            }
            return Some(cg.to_string_lossy().into_owned());
        }
        Pool::env(k)
    };
    let pick = |back: &[String]| p.pick(&briefs, back);
    let made = dispatch_all(&p.common, &env, NOW, &pick, 2);
    assert_eq!(tasks(&made), ["477 T1"]);
    assert_eq!(made[0]["move"], DISPATCHED);
    assert_eq!(*p.picked.lock().unwrap(), ["477 T1"]);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_s_pick_holds_its_tree_by_its_task() {
    let p = Pool::new("s1550-holds");
    p.hold(1);
    assert!(holds(&p.common, "477 T1"));
    assert!(holds(&p.common, "477 T1 (repair r492)"));
    assert!(!holds(&p.common, "477 T2"));
    assert_eq!(json!(p.holder_of(2)), "free");
}
