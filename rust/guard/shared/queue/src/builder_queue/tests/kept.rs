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
    let (_dir, clone) = world(
        "kept",
        "T1 fix files=a\nT3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    age(&clone);
    let first = idle(&clone, 3);
    assert!(matches!(first, Verdict::Idle(_)));
    assert!(clone
        .join(".git/l7r-cache/pool-idle-ranking.json")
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
    let (_dir, clone) = world(
        "kept-served",
        "T3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    age(&clone);
    let made = policy::kept::made();
    let first = idle(&clone, 3);
    assert_eq!(policy::kept::made(), made + 1);
    assert_eq!(idle(&clone, 3), first);
    assert_eq!(policy::kept::made(), made + 1, "served kept");
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix jobs=1 crates=rust/guard files=a\nT1 fix files=b\n",
    );
    let _ = idle(&clone, 3);
    assert_eq!(policy::kept::made(), made + 2, "a queue changed");
    // a kept file that does not parse is ranked over
    put(
        &clone.join(".git").join(policy::kept::FILE),
        "{not a print\n{}\n",
    );
    assert_eq!(idle(&clone, 3), first.clone());
    assert_eq!(policy::kept::made(), made + 3);
}

// A ranking is not kept where a printed file was written within the racy bound, or where its reading read an event
// log for a landing's day.
#[test]
fn a_ranking_over_a_file_just_written_or_an_event_log_is_not_kept() {
    let (_dir, clone) = world(
        "kept-racy",
        "T3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    let file = clone.join(".git").join(policy::kept::FILE);
    let _ = idle(&clone, 3);
    assert!(!file.exists(), "every file was written just now");
    age(&clone);
    let common = clone.join(".git");
    let r = policy::kept::ranked_by(&clone, || {
        policy::kept::unkept();
        policy::ranked_in(
            &clone,
            "",
            &l7r_lane::lane_wake::Reading::new(common.clone()),
        )
    });
    assert!(!r.work.is_empty());
    assert!(!file.exists(), "an event log was read");
    let _ = policy::kept::ranked_by(&clone, || {
        policy::ranked_in(
            &clone,
            "",
            &l7r_lane::lane_wake::Reading::new(common.clone()),
        )
    });
    assert!(file.is_file(), "the flag lasts one ranking");
}

// The print's world - a queued task, a plan part, a crate, a setting, a reviewer note, the Makefile and every common
// file, committed once; the temp dir, the clone and its common directory.
fn print_world() -> (TempDir, PathBuf, PathBuf) {
    let (dir, clone) = world(
        "kept-print",
        "T3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    let common = clone.join(".git");
    put(&clone.join("specs/451-x/plan/01-t1.md"), "part\n");
    put(
        &clone.join("rust/guard/Cargo.toml"),
        "[package]\nname = \"g\"\n",
    );
    put(&clone.join("rust/guard/src/lib.rs"), "\n");
    put(&clone.join("docs/settings/switches.json"), "{}\n");
    put(&clone.join("docs/process/reviewer-notes/a.md"), "note\n");
    // a folder in a flat directory is printed, not walked
    put(
        &clone.join("docs/process/reviewer-notes/old/b.md"),
        "note\n",
    );
    put(&clone.join("Makefile"), "all:\n");
    for f in policy::kept::COMMON {
        put(&common.join(f), "x\n");
    }
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    (dir, clone, common)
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
    moved("a queue", &|| {
        put(&clone.join("specs/451-x/queue.txt"), "T3 fix files=b\n");
    });
    moved("a tasks.md, its size kept", &|| {
        let p = clone.join("specs/451-x/tasks.md");
        let text = std::fs::read_to_string(&p)
            .unwrap()
            .replace("T3 open", "T3 OPEN");
        put(&p, &text);
    });
    moved("a file made in a feature", &|| {
        put(&clone.join("specs/451-x/spec.md"), "s\n");
    });
    moved("a plan part", &|| {
        put(&clone.join("specs/451-x/plan/01-t1.md"), "part two\n");
    });
    moved("a plan part made", &|| {
        put(&clone.join("specs/451-x/plan/02-t2.md"), "p\n");
    });
    moved("a feature made", &|| {
        put(&clone.join("specs/452-y/queue.txt"), "T1 fix files=c\n");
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
        put(&clone.join("docs/settings/switches.json"), "{\"a\": 1}\n");
    });
    moved("a reviewer note", &|| {
        put(&clone.join("docs/process/reviewer-notes/b.md"), "n\n");
    });
    moved("the Makefile", &|| put(&clone.join("Makefile"), "all: x\n"));
    for f in policy::kept::COMMON {
        moved(f, &|| put(&common.join(f), "x y\n"));
    }
    moved("a ref moved", &|| {
        git(&clone, &["commit", "-q", "--allow-empty", "-m", "two"]);
    });
    moved("a ref made", &|| git(&clone, &["branch", "task/451-T3"]));
    // a runner's lock held, then let go
    age(&clone);
    let print = policy::kept::Print::take(&clone, &common, t);
    // a supervisor's lock too: a runner it is restarting is read as one living
    for lock in [
        l7r_lane::lane_wake::RUNNER_LOCK,
        l7r_lane::lane_wake::CHECK_LOCK,
        "supervise-lane.lock",
        "supervise-check.lock",
    ] {
        let held = l7r_base::tool::flock_within(&common.join("l7r-lane").join(lock), 1.0)
            .unwrap()
            .unwrap();
        assert!(!print.still(&clone, &common, t), "{lock} held");
        // let go by `flock -u`, not the close: a child another test's thread forks holds a copy of the descriptor until its exec, and the
        // next print would read the lock as held
        assert!(l7r_base::tool::flock(&held, "-u"));
        drop(held);
    }
    // a pass lapsing: the clock is read only through the passes' bound
    put(
        &common.join(crate::sched_pass::FILE),
        &format!(
            "{{\"passes\": [{{\"name\": \"451 T3\", \"line\": \"a b\", \"utc\": \"{}\", \"state\": \"s\"}}]}}\n",
            l7r_base::iso::utc(t)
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
    let (_dir, clone) = world(
        "kept-lapses",
        "T3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    age(&clone);
    let file = clone.join(".git").join(policy::kept::FILE);
    let soon = now() + 3;
    let made = policy::kept::made();
    let rank = || {
        policy::kept::lapses_at(soon + 60);
        policy::kept::lapses_at(soon);
        policy::Ranking::default()
    };
    let _ = policy::kept::ranked_by(&clone, rank);
    assert!(file.is_file());
    let _ = policy::kept::ranked_by(&clone, rank);
    assert_eq!(policy::kept::made(), made + 1);
    std::thread::sleep(std::time::Duration::from_secs(4));
    let _ = policy::kept::ranked_by(&clone, rank);
    assert_eq!(policy::kept::made(), made + 2);
}

// A hold until a time, and a task line's own, each end the kept ranking when they come, though no file it reads changes.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_ranking_under_a_hold_or_a_line_until_a_time_is_kept_only_till_then() {
    let (_dir, clone) = world("kept-until", "T3 fix files=a\n", POOL);
    let common = clone.join(".git");
    let file = common.join(policy::kept::FILE);
    let lapses = || {
        age(&clone);
        let _ = std::fs::remove_file(&file);
        let logs = l7r_lane::lane_wake::Reading::new(common.clone());
        let _ = policy::kept::ranked(&clone, &logs);
        let print = std::fs::read_to_string(&file).unwrap();
        let print: serde_json::Value = serde_json::from_str(print.lines().next().unwrap()).unwrap();
        print["lapses"].as_u64()
    };
    assert_eq!(lapses(), None);
    let (held, lined) = (32_472_144_000, 32_472_144_060);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 (waits: 2999-01-01T00:01Z) the cap\n",
    );
    assert_eq!(lapses(), Some(lined));
    let names = ["451 T3".to_owned()];
    l7r_lane::pool_hold::set_until(&common, &names, ("the days", "t"), Some(held)).unwrap();
    assert_eq!(lapses(), Some(held));
}
