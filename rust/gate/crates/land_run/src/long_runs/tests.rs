// The second pass: the gates the stamp names, the cohort beside them, the work-budget run.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tests::{fx, has, tool};
use super::{gate_machinery, stop_cohort};

fn stamp() -> String {
    format!("{} stamp --check origin/main", tool("gates/l7r-gate.sh"))
}

fn gate(rest: &str) -> String {
    format!("{} {rest}", tool("gates/l7r-gate.sh"))
}

// Asserts PUSH_NEEDS_GREEN_GATE.landing_runs_named.
#[test]
fn a_covered_delta_runs_nothing_long() {
    let fx = fx("long-none");
    assert_eq!(fx.land.long_runs(), Ok(0));
    assert!(!fx.log().contains("make"));
}

// An engine delta on a Rust-only port.
fn rust_engine(tag: &str) -> super::super::tests::Fx {
    let fx = fx(tag);
    fx.in_delta("rust/phases/src/a.rs", "fn a() {}\n");
    fx.answer(&gate("cohort port"), "out", "rust-only\n");
    fx
}

// The work-budget review's refusal stops the landing, and nothing is run for it, since the review does its own counting. Apart
// from the other second passes because together in one test they run over the time a test may take.
#[test]
fn the_work_budget_review_s_refusal_stops_the_landing() {
    let fx = rust_engine("long-budget");
    fx.answer(
        "make --no-print-directory work-budget-review ROUTE=GATED",
        "rc",
        "1",
    );
    fx.answer(
        "make --no-print-directory work-budget-review ROUTE=GATED",
        "out",
        "stage seat is over its figure\n",
    );
    assert_eq!(fx.land.long_runs(), Ok(1));
    assert!(fx
        .said()
        .1
        .contains("the work-budget review refuses this engine - nothing landed:\nstage seat"));
    fx.answer(
        "make --no-print-directory work-budget-review ROUTE=GATED",
        "rc",
        "0",
    );
    assert_eq!(fx.land.long_runs(), Ok(0));
    // a review skipped while the map work is off says its line, the switch named
    fx.answer(
        "make --no-print-directory work-budget-review ROUTE=GATED",
        "out",
        "map-work off: the work-budget review skipped\n",
    );
    assert_eq!(fx.land.long_runs(), Ok(0));
    assert!(fx
        .said()
        .0
        .contains("map-work off: the work-budget review skipped"));
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn a_machinery_delta_whose_stamp_passes_runs_the_guard_suites() {
    let fx = fx("long-machinery");
    fx.in_delta("scripts/gates/x.sh", "true\n");
    assert_eq!(fx.land.long_runs(), Ok(0));
    fx.answer(&gate("stamp --fresh hooks"), "rc", "1");
    fx.answer("make --no-print-directory hooks-test", "rc", "1");
    assert_eq!(fx.land.long_runs(), Ok(1));
    assert!(fx.said().1.contains("land: make hooks-test is red"));
    assert!(fx
        .said()
        .0
        .contains("(scripts/gates/x.sh) - the gate's reuse stands"));
}

// An engine delta whose stamp names `make done` and `make hooks-test`, with no landing cohort and 8 GB free.
fn named(tag: &str) -> super::super::tests::Fx {
    let fx = fx(tag);
    fx.in_delta("l7r/diagram/a.py", "x = 1\n");
    fx.answer(&gate("cohort rust-owed"), "rc", "1");
    fx.answer(
        &stamp(),
        "out",
        "stale (make done again) and (make hooks-test again) (make done again)\n",
    );
    fx.answer(&gate("cohort check"), "rc", "1");
    std::fs::write(&fx.land.meminfo, "MemAvailable: 8192000 kB\n").unwrap();
    fx
}

// Asserts PUSH_NEEDS_GREEN_GATE.landing_runs_named.
#[test]
fn the_gates_the_stamp_names_run_and_the_cohort_beside_make_done() {
    let fx = named("long-named");
    fx.answer(&stamp(), "rcs", "1\n1\n");
    fx.answer(
        "make --no-print-directory cohort-landing JOBS=8",
        "sh",
        "echo 'seed 7 passed the whole gate'; echo noise; echo 'a regression'\n",
    );
    assert_eq!(fx.land.long_runs(), Ok(1));
    let (out, err) = fx.said();
    assert!(out.contains("land: make cohort-landing JOBS=8 beside the gate (8000 MB free"));
    // the gate line names the gate alone: no coverage runs beside it
    assert!(out.contains("land: the green-gate stamp does not cover this content - make done\n"));
    assert!(
        out.contains("land: the green-gate stamp does not cover this content - make hooks-test\n")
    );
    assert!(!out.contains("coverage"));
    assert!(out.contains("seed 7 passed the whole gate\na regression\n"));
    assert!(err.contains("the green-gate stamp still refuses"));
}

// The cohort beside the gate refusing, and a red gate stopping it, apart from the passing run above because the three second
// passes in one test run over the time a test may take.
// Asserts PUSH_NEEDS_GREEN_GATE.landing_runs_named.
#[test]
fn a_refusing_cohort_or_a_red_gate_beside_it_stops_the_landing() {
    let fx = named("long-named-red");
    // the cohort refuses
    fx.answer(&stamp(), "rcs", "1\n");
    fx.answer("make --no-print-directory cohort-landing JOBS=8", "rc", "1");
    assert_eq!(fx.land.long_runs(), Ok(1));
    assert!(fx
        .said()
        .1
        .contains("land: the landing cohort refused - nothing landed ("));
    // a red gate stops it and the cohort with it
    fx.answer(&stamp(), "rcs", "1\n");
    fx.answer(
        "make --no-print-directory cohort-landing JOBS=8",
        "sh",
        "sleep 20\n",
    );
    fx.answer(
        "make --no-print-directory hooks-test NO_CUTOFF=1",
        "rc",
        "2",
    );
    assert_eq!(fx.land.long_runs(), Ok(1));
    assert!(fx.said().1.contains("land: make hooks-test is red"));
}

#[test]
fn a_green_gate_s_regenerated_maps_are_filed_onto_staging_and_its_records_stay_in_the_store() {
    // the gate writes its run and cohort records to the run records' store, outside the tree: nothing of them is committed and
    // nothing is left untracked. Its regenerated maps go onto staging, never the landing's HEAD (`pool_filed.rs`)
    let fx = fx("long-records");
    git(&fx.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    fx.answer(&stamp(), "rcs", "1\n0\n");
    let root = fx.root.clone();
    fx.acts("make --no-print-directory done NO_CUTOFF=1", move || {
        put(&root, ".git/l7r-records/run-log/r.json", "r\n");
        put(&root, ".git/l7r-records/cohort-log/c.json", "c\n");
        put(&root, "pool/m.json", "m\n");
    });
    assert_eq!(fx.land.long_runs(), Ok(0));
    let subjects = fx.subjects();
    assert!(!subjects.contains("the run records (make land)"));
    assert!(!subjects.contains("regenerated by the landing's gate"));
    let filed = git(
        &fx.root,
        &["log", "-1", "--format=%s", "refs/heads/staging"],
    );
    has(&filed, "regenerated by the landing's gate (make land)");
    assert_eq!(fx.land.dirty().unwrap(), "");
    assert!(l7r_records::records::log_dir(&fx.root, "run-log")
        .join("r.json")
        .is_file());
}

#[test]
fn an_engine_delta_with_no_cohort_owes_make_cohort_landing() {
    let fx = fx("long-cohort-after");
    fx.in_delta("pool/a.json", "{}\n");
    fx.answer(&gate("cohort rust-owed"), "rc", "1");
    fx.answer(&gate("cohort check"), "rc", "1");
    fx.answer("make --no-print-directory cohort-landing", "rc", "1");
    assert_eq!(fx.land.long_runs(), Ok(1));
    assert!(fx
        .said()
        .1
        .contains("land: the landing cohort refused - nothing landed (above)"));
    let root = fx.root.clone();
    fx.acts("make --no-print-directory cohort-landing", move || {
        put(&root, "pool/b.json", "m\n");
    });
    fx.answer("make --no-print-directory cohort-landing", "rc", "0");
    assert_eq!(fx.land.long_runs(), Ok(0));
    assert!(fx.said().1.contains(
        "pool/b.json regenerated by the landing's cohort could not be filed onto staging"
    ));
    assert!(!fx
        .subjects()
        .contains("regenerated by the landing's cohort"));
}

#[test]
fn a_gate_or_cohort_that_cannot_start_is_a_raise() {
    let mut fx = fx("long-raise");
    fx.land.make = "/no/such/make".to_owned();
    assert!(fx.land.run_gate("done").is_err());
    assert!(fx.land.start_cohort().is_err());
    fx.land.root = fx.land.root.at(fx.dir.join("none"));
    assert!(fx.land.start_cohort().is_err());
    stop_cohort(None);
    let mut done = std::process::Command::new("true").spawn().unwrap();
    let _ = done.wait();
    stop_cohort(Some(&mut done));
}

// A member of the cohort's group the first TERM missed is ended once the cohort is waited on: dash blocks every signal across its
// fork, so a TERM that lands there reaches the shell alone and the forked `sleep` runs on in the group. The race itself is too
// rare to wait for, so the stand-in starts its member after the TERM, from its trap, which leaves one as the race does.
#[test]
fn a_member_the_first_term_missed_is_ended_with_the_cohort() {
    use std::os::unix::process::CommandExt;
    let dir = super::super::tests::fx("long-missed").dir;
    let note = dir.path().join("member");
    let ready = dir.path().join("ready");
    let script = format!(
        "trap 'sleep 30 & echo $! > {}; exit 143' TERM; : > {}; while {}; do sleep 0.01; done",
        note.display(),
        ready.display(),
        l7r_base::poll::stands(dir.path())
    );
    let mut cohort = std::process::Command::new("sh")
        .args(["-c", &script])
        .process_group(0)
        .spawn()
        .unwrap();
    let wait = |p: &std::path::Path, whole: bool| {
        (0..400).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(5));
            std::fs::read_to_string(p).is_ok_and(|t| !whole || t.ends_with('\n'))
        })
    };
    assert!(wait(&ready, false));
    stop_cohort(Some(&mut cohort));
    assert!(wait(&note, true));
    let member: u32 = std::fs::read_to_string(&note)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let alive = |pid: u32| {
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .unwrap_or_default()
            .contains(" S ")
    };
    let ended = (0..400).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        !alive(member)
    });
    // the test's own member, never left running whatever the outcome
    l7r_base::signal::send(
        l7r_base::signal::Target::Process(member),
        l7r_base::signal::SIGKILL,
    );
    assert!(ended);
}

// A member of the cohort's group that ignores TERM is sent KILL once [`super::end_group`]'s TERMs run out: three here, never the
// hundred (1 s) a landing sends.
#[test]
fn a_member_that_ignores_term_is_killed_with_the_cohort() {
    use std::os::unix::process::CommandExt;
    let dir = super::super::tests::fx("long-deaf").dir;
    let note = dir.path().join("member");
    let script = format!(
        "trap 'exit 143' TERM; (trap '' TERM; exec sleep 30) & echo $! > {}; while {}; do sleep 0.01; done",
        note.display(),
        l7r_base::poll::stands(dir.path())
    );
    let mut cohort = std::process::Command::new("sh")
        .args(["-c", &script])
        .process_group(0)
        .spawn()
        .unwrap();
    let read = || {
        std::fs::read_to_string(&note)
            .ok()
            .filter(|t| t.ends_with('\n'))
    };
    // one poll a step, written with no branch for a first read that finds the note, which no run would reach
    let text = (0..400).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        read()
    });
    let member: u32 = text.unwrap().trim().parse().unwrap();
    // the member's TERM ignored once it has exec'd `sleep`
    let deaf = (0..400).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        std::fs::read_to_string(format!("/proc/{member}/comm")).is_ok_and(|c| c.trim() == "sleep")
    });
    assert!(deaf);
    assert!(super::super::stop::kill_group(cohort.id()));
    assert_eq!(cohort.wait().unwrap().code(), Some(143));
    super::end_group(cohort.id(), 3);
    let gone = (0..400).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        !std::fs::read_to_string(format!("/proc/{member}/stat"))
            .unwrap_or_default()
            .contains(" S ")
    });
    l7r_base::signal::send(
        l7r_base::signal::Target::Process(member),
        l7r_base::signal::SIGKILL,
    );
    assert!(gone);
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn the_machinery_is_python_s() {
    let names = |n: &[&str]| n.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        gate_machinery(&names(&[
            "Makefile",
            "rust/gate/crates/land_run/src/lib.rs",
            "rust/gate/crates/land_hand_in/src/lib.rs",
            "rust/gate/crates/landx/src/lib.rs",
            "scripts/land.py",
            "scripts/gates/x.sh"
        ])),
        names(&[
            "Makefile",
            "rust/gate/crates/land_run/src/lib.rs",
            "rust/gate/crates/land_hand_in/src/lib.rs",
            "scripts/gates/x.sh"
        ])
    );
}
