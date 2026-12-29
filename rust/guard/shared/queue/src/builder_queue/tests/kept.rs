// The idle rule's ranking kept from one asking to the next while nothing it reads changes: kept, served again, and made again on a
// change to each of its inputs.

use super::*;

// Every file and directory under `root` dated an hour back, so none reads as written in the instant a print was taken.
pub(super) fn age(root: &Path) {
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let mut todo = vec![root.to_path_buf()];
    while let Some(p) = todo.pop() {
        if p.is_dir() {
            todo.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
        }
        std::fs::File::open(&p).unwrap().set_modified(then).unwrap();
    }
}

// A ranking read once is kept, and the next asking over the same inputs gives the same verdict.
#[test]
fn a_ranking_is_kept_across_stops_while_nothing_it_reads_changes() {
    let (_dir, clone) = world("kept", OPEN, POOL);
    age(&clone);
    let first = idle(&clone, 3);
    assert!(matches!(first, Verdict::Idle(_)));
    assert!(clone
        .join(".git/karo-cache/pool-idle-ranking.json")
        .is_file());
    assert_eq!(idle(&clone, 3), first);
}

// The epoch seconds now.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

// The kept ranking is served while its print reads the same, and a change to an input ranks afresh: the count of rankings
// made moves only then.
#[test]
fn a_kept_ranking_is_served_until_an_input_changes() {
    let (_dir, clone) = world("kept-served", OPEN, POOL);
    age(&clone);
    let made = policy::kept::made();
    let first = idle(&clone, 3);
    assert_eq!(policy::kept::made(), made + 1);
    assert_eq!(idle(&clone, 3), first);
    assert_eq!(policy::kept::made(), made + 1, "served kept");
    put(
        &clone.join("specs/open/features/451-x/spec.md"),
        &format!("{OPEN_SPEC}- amended.\n"),
    );
    let _ = idle(&clone, 3);
    assert_eq!(policy::kept::made(), made + 2, "a spec changed");
    // a kept file that does not parse is ranked over
    put(
        &clone.join(".git").join(policy::kept::FILE),
        "{not a print\n{}\n",
    );
    assert_eq!(idle(&clone, 3), first.clone());
    assert_eq!(policy::kept::made(), made + 3);
}

// A ranking is not kept where a printed file was written within the racy bound.
#[test]
fn a_ranking_over_a_file_just_written_is_not_kept() {
    let (_dir, clone) = world("kept-racy", OPEN, POOL);
    let file = clone.join(".git").join(policy::kept::FILE);
    let _ = idle(&clone, 3);
    assert!(!file.exists(), "every file was written just now");
    age(&clone);
    let _ = idle(&clone, 3);
    assert!(file.is_file());
}

// A task waiting a day after a landing leaves the ranking kept: till the day ends, or till the feature's event log says another landing.
// The log's other lines, one a tool call, move nothing.
// Would catch: one open task with such a wait having every reader rank afresh for as long as it stands open.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_ranking_that_read_an_event_log_is_kept_till_a_landing_or_the_day_s_end() {
    let (_dir, clone) = world("kept-lands", OPEN, POOL);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 (waits: a full day after T4 lands) the day\n- [x] T4 landed\n",
    );
    let common = clone.join(".git");
    let log = common.join("karo-events/451-x.jsonl");
    let land = |at: u64| {
        let at = karo_os::iso::utc(at);
        format!("{{\"src\":\"land\",\"step\":\"end\",\"landed\":true,\"t1\":\"{at}\",\"tasks\":[\"T4\"]}}\n")
    };
    let add = |line: &str| {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        put(&log, &(text + line));
    };
    // two days on, the wait over
    add(&land(now() - 2 * 86_400));
    age(&clone);
    let ranked = || {
        let logs = karo_lane::lane_wake::Reading::new(common.clone());
        let before = policy::kept::made();
        let _ = policy::kept::ranked(&clone, &logs);
        policy::kept::made() - before
    };
    assert_eq!((ranked(), ranked()), (1, 0), "kept though it read the log");
    add("{\"src\":\"tool\"}\n");
    assert_eq!(ranked(), 0, "a tool call's line");
    let at = now() - 60;
    add(&land(at));
    assert_eq!((ranked(), ranked()), (1, 0), "a landing");
    let print = std::fs::read_to_string(common.join(policy::kept::FILE)).unwrap();
    let print: serde_json::Value = serde_json::from_str(print.lines().next().unwrap()).unwrap();
    assert_eq!(print["lapses"].as_u64(), Some(at + 86_400), "the day's end");
}

// A ranking that names one piece of work passed over, `name`.
fn found(name: &str) -> policy::Ranking {
    policy::Ranking {
        passed: vec![policy::Passed {
            name: name.to_owned(),
            why: String::new(),
        }],
        ..policy::Ranking::default()
    }
}

// A lane's runner keeps its ranking in memory: served while nothing changes and made again on a change, the file the guards share
// neither written nor read.
#[test]
fn a_runner_keeps_its_ranking_in_memory_and_leaves_the_file_alone() {
    let (_dir, clone) = world("kept-held", OPEN, POOL);
    age(&clone);
    let file = clone.join(".git").join(policy::kept::FILE);
    let ranked = || {
        let before = policy::kept::made();
        let r = policy::kept::ranked_by_as(&clone, true, || found("one"));
        assert_eq!(r.passed[0].name, "one");
        policy::kept::made() - before
    };
    assert_eq!((ranked(), ranked()), (1, 0));
    assert!(!file.exists());
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/451-x"), "- [ ] T4 new\n");
    assert_eq!(ranked(), 1, "a task file changed");
}

// The runner's walk is given again while the ranking's print and the walk's own ground read the same, and made again when either
// moves; one that read no kept ranking is never kept.
// Would catch: a builder's end, a held-back task or a new hand-in met by the last poll's answer.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_runner_s_walk_is_kept_while_its_ranking_and_its_ground_stand() {
    let (_dir, clone) = world("kept-walk", OPEN, POOL);
    age(&clone);
    let walks = std::cell::Cell::new(0);
    let walk = |ground: &str, ranks: bool| {
        let before = walks.get();
        let v = policy::kept::verdict(&clone, ground, || {
            walks.set(walks.get() + 1);
            if ranks {
                let _ = policy::kept::ranked_by_as(&clone, true, policy::Ranking::default);
            }
            Some(Verdict::Quiet)
        });
        assert_eq!(v, Some(Verdict::Quiet));
        walks.get() - before
    };
    assert_eq!((walk("a", false), walk("a", false)), (1, 1), "no ranking");
    assert_eq!((walk("a", true), walk("a", true)), (1, 0), "kept");
    assert_eq!((walk("b", true), walk("b", true)), (1, 0), "its ground");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/451-x"), "- [ ] T4 new\n");
    assert_eq!((walk("b", true), walk("b", true)), (1, 1), "just written");
    age(&clone);
    assert_eq!(
        (walk("b", true), walk("b", true)),
        (1, 0),
        "a task file changed"
    );
    // a walk that ends before it ranks leaves the last one's answer
    assert_eq!((walk("c", false), walk("c", false)), (1, 1));
}

// A feature with no event log yet: the first landing, which makes the log, ranks afresh.
// Would catch: a task waiting a day after a landing handed out on that landing's heels, its first log unseen by the kept ranking.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_first_event_log_moves_a_ranking_that_found_none() {
    let (_dir, clone) = world("kept-first-land", OPEN, POOL);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 (waits: a full day after T4 lands) the day\n- [x] T4 landed\n",
    );
    let common = clone.join(".git");
    age(&clone);
    let ranked = || {
        let logs = karo_lane::lane_wake::Reading::new(common.clone());
        let before = policy::kept::made();
        let _ = policy::kept::ranked(&clone, &logs);
        policy::kept::made() - before
    };
    assert_eq!((ranked(), ranked()), (1, 0), "kept with no log");
    let at = karo_os::iso::utc(now() - 60);
    put(
        &common.join("karo-events/451-x.jsonl"),
        &format!("{{\"src\":\"land\",\"step\":\"end\",\"landed\":true,\"t1\":\"{at}\",\"tasks\":[\"T4\"]}}\n"),
    );
    assert_eq!(ranked(), 1, "the first landing");
}

// What a runner keeps lapses a minute after its ranking was made, though no input moved: a ranking and a walk built on a `git` read that
// failed, empty, are made again. The walk is dated by its ranking, never from its own making; and one that ends before it ranks, as with
// no tree free, makes no ranking for the lapse.
// Would catch: trees idle on one failed read till something else moved.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_runner_s_kept_answer_lapses_though_nothing_moved() {
    let (_dir, clone) = world("kept-lapse", OPEN, POOL);
    age(&clone);
    let walks = std::cell::Cell::new(0);
    let rank = |name: &str| {
        let r = policy::kept::ranked_by_as(&clone, true, || found(name));
        r.passed[0].name.clone()
    };
    let walk = |name: &str| {
        let made = || {
            let _ = rank(name);
            Some(Verdict::Quiet)
        };
        let before = walks.get();
        let v = policy::kept::verdict(&clone, "a", || {
            walks.set(before + 1);
            made()
        });
        assert_eq!(v, Some(Verdict::Quiet));
        walks.get() - before
    };
    assert_eq!(rank("failed"), "failed");
    policy::kept::date_back(policy::kept::HELD_SECS - 10);
    assert_eq!(rank("read"), "failed", "within the minute");
    assert_eq!(walk("read"), 1);
    // ten seconds after the walk, a minute after its ranking
    policy::kept::date_back(10);
    let made = policy::kept::made();
    let no_room = policy::kept::verdict(&clone, "a", || None);
    assert_eq!(
        (no_room, policy::kept::made()),
        (None, made),
        "no tree free"
    );
    assert_eq!(walk("read"), 1, "the walk lapsed, its ranking with it");
    assert_eq!(
        (rank("later"), walk("later")),
        ("read".to_owned(), 0),
        "kept again"
    );
    policy::kept::date_back(policy::kept::HELD_SECS);
    assert_eq!(rank("later"), "later", "the ranking lapsed");
}

// A repair's brief under way moves the print, since no log says it ended.
#[test]
fn a_brief_under_way_moves_the_print() {
    let (_dir, clone) = world("kept-briefing", OPEN, POOL);
    let common = clone.join(".git");
    let at = karo_lane::lane_wake::briefing::path(&common, "r7");
    put(&at, "x");
    age(&clone);
    let print = policy::kept::Print::take(&clone, &common, now());
    assert!(print.still(&clone, &common, now()));
    let held = karo_os::tool::flock_within(&at, 1.0).unwrap().unwrap();
    assert!(!print.still(&clone, &common, now()));
    assert!(karo_os::tool::flock(&held, "-u"));
    drop(held);
}

// The print's world - an open task, a plan part, a crate, a setting, a reviewer note, the Makefile and every common
// file, committed once; the temp dir, the clone and its common directory.
fn print_world() -> (TempDir, PathBuf, PathBuf) {
    let (dir, clone) = world("kept-print", OPEN, POOL);
    let common = clone.join(".git");
    put(
        &clone.join("specs/open/features/451-x/plan/01-t1.md"),
        "part\n",
    );
    put(
        &clone.join("rust/guard/Cargo.toml"),
        "[package]\nname = \"g\"\n",
    );
    put(&clone.join("rust/guard/src/lib.rs"), "\n");
    karo_os::testkit::knobs::write(&clone, "{}\n");
    put(&clone.join("docs/process/reviewer-notes/a.md"), "note\n");
    // a folder in a flat directory is printed, not walked
    put(
        &clone.join("docs/process/reviewer-notes/old/b.md"),
        "note\n",
    );
    put(&clone.join("Makefile"), "all:\n");
    for &f in policy::kept::COMMON {
        put(&common.join(f), "x\n");
    }
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    (dir, clone, common)
}

// Every file a test's print holds stands in the test's own world, or nowhere.
// Would catch: a file of the machine's own under the print, the build of the real tools say, whose write beside a run leaves every ranking
// of these tests unkept (S2712).
#[test]
fn a_test_s_print_holds_no_file_of_the_machine_s() {
    let (_dir, clone, common) = print_world();
    let print = policy::kept::Print::take(&clone, &common, now());
    let print = serde_json::to_value(&print).unwrap();
    let paths = print["paths"].as_array().unwrap();
    assert!(paths.iter().any(|p| !p[1].is_null()));
    let outside: Vec<_> = paths
        .iter()
        .filter(|p| !p[1].is_null() && !Path::new(p[0].as_str().unwrap()).starts_with(&clone))
        .collect();
    assert!(outside.is_empty(), "{outside:?}");
}

// The print of every input the ranking reads moves with a change to any of them - a spec file, an entry made in a
// feature or in its plan parts, a new feature, a crate's directory or `Cargo.toml`, a settings file, a reviewer note, the
// Makefile, each of the common directory's files, a ref moved or made, a runner's lock, a pass lapsing, the clone asked.
#[test]
fn a_change_to_any_input_moves_the_print() {
    let (_dir, clone, common) = print_world();
    let t = now();
    let moved = |what: &str, change: &dyn Fn()| {
        age(&clone);
        let print = policy::kept::Print::take(&clone, &common, t);
        assert!(print.still(&clone, &common, t), "{what}: unchanged");
        change();
        assert!(!print.still(&clone, &common, t), "{what}: moved");
    };
    moved("a task's file, its size kept", &|| {
        let feature = clone.join("specs/open/features/451-x");
        let p = karo_os::testkit::tasks::path(&feature, "T3", true);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("title: open\n"), "{text}");
        put(&p, &text.replace("title: open\n", "title: OPEN\n"));
    });
    moved("a spec", &|| {
        put(&clone.join("specs/open/features/451-x/spec.md"), "s\n");
    });
    moved("a file made in a feature", &|| {
        put(&clone.join("specs/open/features/451-x/plan.md"), "s\n");
    });
    moved("a plan part", &|| {
        put(
            &clone.join("specs/open/features/451-x/plan/01-t1.md"),
            "part two\n",
        );
    });
    moved("a plan part made", &|| {
        put(
            &clone.join("specs/open/features/451-x/plan/02-t2.md"),
            "p\n",
        );
    });
    moved("a feature made", &|| {
        karo_os::testkit::tasks::put(&clone.join("specs/open/features/452-y"), "- [ ] T1 new\n");
    });
    // a feature under `specs/open/features/`, two levels deeper: its files and its plan parts are printed the same
    let new = clone.join("specs/open/features/453-z");
    moved("a feature made in the new layout", &|| {
        put(&new.join("plan/01-t1.md"), "part\n");
    });
    moved("a moved feature's plan part", &|| {
        put(&new.join("plan/01-t1.md"), "part two\n");
    });
    moved("a source made", &|| {
        put(&clone.join("rust/guard/src/new.rs"), "\n");
    });
    moved("a crate made", &|| {
        put(&clone.join("rust/guard/src/inner/lib.rs"), "\n");
    });
    moved("a Cargo.toml", &|| {
        put(
            &clone.join("rust/guard/Cargo.toml"),
            "[package]\nname = \"h\"\n",
        );
    });
    moved("a setting", &|| {
        karo_os::testkit::knobs::write(&clone, "{\"a\": 1}\n");
    });
    moved("a reviewer note", &|| {
        put(&clone.join("docs/process/reviewer-notes/b.md"), "n\n");
    });
    moved("the Makefile", &|| put(&clone.join("Makefile"), "all: x\n"));
    for &f in policy::kept::COMMON {
        moved(f, &|| put(&common.join(f), "x y\n"));
    }
    moved("a ref moved", &|| {
        git(&clone, &["commit", "-q", "--allow-empty", "-m", "two"]);
    });
    moved("a ref made", &|| {
        git(&clone, &["branch", "task/451-T3"]);
    });
    // a runner's lock held, then let go
    age(&clone);
    let print = policy::kept::Print::take(&clone, &common, t);
    // a supervisor's lock too: a runner it is restarting is read as one living
    for lock in [
        karo_lane_facts::runner::RUNNER_LOCK,
        karo_lane::lane_wake::CHECK_LOCK,
        "supervise-lane.lock",
        "supervise-check.lock",
    ] {
        let held = karo_os::tool::flock_within(&common.join("karo-lane").join(lock), 1.0)
            .unwrap()
            .unwrap();
        assert!(!print.still(&clone, &common, t), "{lock} held");
        // let go by `flock -u`, not the close: a child another test's thread forks holds a copy of the descriptor until its exec, and the
        // next print would read the lock as held
        assert!(karo_os::tool::flock(&held, "-u"));
        drop(held);
    }
    // a pass lapsing: the clock is read only through the passes' bound
    put(
        &common.join(crate::sched_pass::FILE),
        &format!(
            "{{\"passes\": [{{\"name\": \"451 T3\", \"line\": \"a b\", \"utc\": \"{}\", \"state\": \"s\"}}]}}\n",
            karo_os::iso::utc(t)
        ),
    );
    age(&clone);
    let print = policy::kept::Print::take(&clone, &common, t);
    assert!(print.still(&clone, &common, t + 60));
    assert!(
        !print.still(&clone, &common, t + crate::sched_pass::LAPSE_SECS + 1),
        "a pass lapsed"
    );
    assert!(
        !print.still(&clone.join("other"), &common, t),
        "another clone"
    );
    // a file written in the racy bound is not kept; aged, it is
    assert!(!print.racy(t));
    put(&clone.join("Makefile"), "all: y\n");
    assert!(policy::kept::Print::take(&clone, &common, now()).racy(now()));
}

// A ranking that read a hold lapsing by the clock (a task held off as too early, `policy::early`) is kept till that time
// and ranked afresh past it, though no file it reads has changed.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_ranking_holding_a_task_off_till_a_time_is_kept_only_till_then() {
    let (_dir, clone) = world("kept-lapses", OPEN, POOL);
    age(&clone);
    let file = clone.join(".git").join(policy::kept::FILE);
    let (then, soon) = (now(), now() + 3);
    let made = policy::kept::made();
    let rank = || {
        policy::kept::lapses_at(soon + 60);
        policy::kept::lapses_at(soon);
        policy::Ranking::default()
    };
    let _ = policy::kept::ranked_at(&clone, false, then, rank);
    assert!(file.is_file());
    let _ = policy::kept::ranked_at(&clone, false, soon - 1, rank);
    assert_eq!(policy::kept::made(), made + 1);
    let _ = policy::kept::ranked_at(&clone, false, soon, rank);
    assert_eq!(policy::kept::made(), made + 2);
}

// A hold until a time, and a task line's own, each end the kept ranking when they come, though no file it reads changes.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_ranking_under_a_hold_or_a_line_until_a_time_is_kept_only_till_then() {
    let (_dir, clone) = world("kept-until", OPEN, POOL);
    let common = clone.join(".git");
    let file = common.join(policy::kept::FILE);
    let lapses = || {
        age(&clone);
        let _ = std::fs::remove_file(&file);
        let logs = karo_lane::lane_wake::Reading::new(common.clone());
        let _ = policy::kept::ranked(&clone, &logs);
        let print = std::fs::read_to_string(&file).unwrap();
        let print: serde_json::Value = serde_json::from_str(print.lines().next().unwrap()).unwrap();
        print["lapses"].as_u64()
    };
    assert_eq!(lapses(), None);
    let (held, lined) = (32_472_144_000, 32_472_144_060);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 (waits: 2999-01-01T00:01Z) the cap\n",
    );
    assert_eq!(lapses(), Some(lined));
    let names = ["451 T3".to_owned()];
    karo_lane::pool_hold::set_until(&common, &names, ("the days", "t"), Some(held)).unwrap();
    assert_eq!(lapses(), Some(held));
}
