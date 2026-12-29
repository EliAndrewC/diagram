// What a run compiled twice, counted on the build rows of six promotion checks of 2026-12-25 as the event log holds them: four that one
// split feature set had compile the gate twice, and two ordinary ones beside them.

use serde_json::{json, Value};

use super::super::progress::{CHECK, LAND};
use super::*;

const BUILDS: &str = include_str!("fixtures/builds-2026-12-25.jsonl");
const CHECKS: &str = include_str!("fixtures/checks-2026-12-25.jsonl");

fn at(s: &str) -> f64 {
    karo_os::iso::parse(s).unwrap()
}

fn rows(text: &str) -> Vec<Value> {
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

pub fn recorded() -> Vec<Build> {
    rows(BUILDS).iter().filter_map(Build::of).collect()
}

pub fn checks() -> Vec<Value> {
    rows(CHECKS)
}

// The recorded runs named by the recorded starts, their outputs `out`.
fn said(builds: &[Build], log: &[Value], now: &str, out: Option<&str>) -> Vec<Finding> {
    let lines = checks();
    // a repository of its own, whose registry names a coordinator's tree: the live one is this machine's
    let dir = karo_os::tempdir::TempDir::new("twice-named");
    let common = dir.path().join(".git");
    std::fs::create_dir(&common).unwrap();
    let row = json!({"tree": "/x/coordinator", "tasks": ["coordinator"]});
    std::fs::write(
        common.join("builder-pool.json"),
        json!({"trees": [row]}).to_string(),
    )
    .unwrap();
    let reads = Reads {
        name: &|clone, pid, start| {
            let role = std::path::Path::new(clone).file_name().unwrap();
            let clone = dir.path().join(".worktrees").join(role);
            live::name(&common, &lines, (&clone.to_string_lossy(), pid), start)
        },
        output: &|_, _, _| out.map(str::to_owned),
    };
    found(builds, log, at(now), TWICE_S, &reads)
}

// A build of `crates` in run `run`, from second `from` for a minute and a half.
fn one(run: u64, step: &str, crates: &[&str], compiled: usize, from: f64) -> Build {
    Build {
        clone: "/w/b2".to_owned(),
        run,
        make: "builder-checks".to_owned(),
        step: step.to_owned(),
        from,
        to: from + 90.0,
        green: true,
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        compiled,
    }
}

// Catches a run that wasted its time passed over, and an ordinary one flagged: the checks of 1:54, 2:13, 2:45 and 3:09 PM ET wake, each
// while it runs, and those of 1:31 and 1:43 PM do not.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn the_four_checks_that_compiled_twice_wake_and_the_two_ordinary_ones_do_not() {
    let all = recorded();
    let woke = |now: &str| -> Vec<String> {
        let until: Vec<Build> = all.iter().filter(|b| b.to <= at(now)).cloned().collect();
        let found = said(&until, &[], now, None);
        found
            .iter()
            .map(|f| f.evidence["flag"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(woke("2026-12-25T18:36:59Z"), [""; 0]);
    assert_eq!(woke("2026-12-25T18:48:01Z"), [""; 0]);
    assert_eq!(woke("2026-12-25T19:09:07Z"), ["check-4024"]);
    assert!(woke("2026-12-25T19:37:21Z").contains(&"check-4025".to_owned()));
    assert!(woke("2026-12-25T20:06:55Z").contains(&"check-4026".to_owned()));
    // check-4027 began at 20:09:26: said 16 minutes in, by the build that ended at 20:25:28, and not before it
    assert!(!woke("2026-12-25T20:25:27Z").contains(&"check-4027".to_owned()));
    assert!(woke("2026-12-25T20:25:30Z").contains(&"check-4027".to_owned()));
}

// The line names the run, the crates, the minutes and the library with its features where the run's output says it, and says so where not.
// A run already flagged is not flagged again, nor one whose second compiles ended an hour ago.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_wake_names_the_crates_the_minutes_and_the_library() {
    let own: Vec<Build> = recorded()
        .into_iter()
        .filter(|b| b.from >= at("2026-12-25T20:09:26Z") && b.to <= at("2026-12-25T20:25:30Z"))
        .collect();
    let now = "2026-12-25T20:26:00Z";
    let out = "BUILT TWICE: rust/gate's own build compiled 77 package(s) again after the joined build: karo_lane_facts (`test-env` in the \
               joined build alone), and what is built on it. Give it one feature set\n";
    let f = said(&own, &[], now, Some(out)).remove(0);
    for want in [
        "promotion's check check-4027 has compiled 77 crate(s) a second time",
        "7.6 minutes so far - rust/gate (77 crate(s), 7.6 min)",
        "the library built twice: karo_lane_facts (`test-env` in the joined build alone) - ",
        "make slow-run RUN=check-4027",
    ] {
        assert!(f.line.contains(want), "{want}: {}", f.line);
    }
    assert_eq!((f.kind, &f.evidence["tier"]), (KIND, &json!("check")));
    let bare = said(&own, &[], now, None).remove(0);
    assert!(bare.line.contains("no BUILT TWICE line"), "{}", bare.line);
    let log =
        [json!({"event": "wake", "t": 1.0, "found": [{"kind": f.kind, "evidence": f.evidence}]})];
    assert_eq!(said(&own, &log, now, None), []);
    assert_eq!(said(&own, &[], "2026-12-25T21:25:30Z", None), []);
}

// Catches a first compile counted as a second: another step's, another run's, one after a red build, and one of a crate not yet built; and
// a second build with nothing to compile.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn only_a_crate_this_run_had_built_is_compiled_twice() {
    let red = Build {
        green: false,
        compiled: 0,
        ..one(1, "build", &["c"], 0, 200.0)
    };
    let builds = [
        one(1, "build", &["a", "b"], 5, 0.0),
        one(1, "build", &["a"], 0, 100.0),
        red,
        one(1, "build", &["c"], 1, 300.0),
        one(1, "build", &["a", "d"], 2, 400.0),
        one(1, "check", &["a"], 1, 500.0),
        one(2, "build", &["a"], 1, 600.0),
    ];
    let by = runs(&builds);
    assert_eq!(count(by[&("/w/b2", 1)].iter().copied()).again, 0);
    let c = count(by[&("/w/b2", 1)].iter().copied());
    assert_eq!((c.crates, c.passed(1.0)), (9, None));
    // the run of a day before gives the usual seconds of a crate; with no other run there is none
    assert_eq!(usual(&builds, ("/w/b2", 1)), Some(90.0));
    assert_eq!(usual(&builds[..6], ("/w/b2", 1)), None);
}

// A builder's check is said by its tree, its pid and its make target, the longest builds first and the rest counted.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_builder_s_check_is_named_by_its_tree_with_its_longest_builds() {
    let mut builds = vec![one(7, "build", &["a", "b", "c", "d"], 9, 0.0)];
    for (i, k) in ["a", "b", "c", "d"].iter().enumerate() {
        let from = 100.0 * f64::from(u32::try_from(i).unwrap() + 1);
        let mut b = one(7, "build", &[k], i + 1, from);
        b.to += f64::from(u32::try_from(i).unwrap());
        builds.push(b);
    }
    builds.push(one(7, "build", &["a", "b"], 2, 600.0));
    let reads = Reads {
        name: &|clone, pid, start| {
            live::name(std::path::Path::new("/w/.git"), &[], (clone, pid), start)
        },
        output: &|_, clone, start| {
            assert_eq!((clone, start), ("/w/b2", 0.0));
            None
        },
    };
    let got = found(&builds, &[], 700.0, TWICE_S, &reads);
    let want = "make builder-checks b2-7 has compiled 12 crate(s) a second time with nothing changed between, 7.6 minutes so far - d (4 \
                crate(s), 1.6 min), c (3 crate(s), 1.5 min), b (2 crate(s), 1.5 min), 2 more build(s) - ";
    assert!(got[0].line.contains(want), "{}", got[0].line);
    assert_eq!(got[0].evidence["tier"], Value::Null);
    let c = count(&builds);
    assert!(c.builds.iter().any(|b| b.0 == "2 crates together"));
}

// Catches a row of another kind read as a compile, and one that lacks what a run is known by.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_row_that_is_no_compile_or_names_no_run_is_passed_over() {
    let row = rows(BUILDS).remove(0);
    assert!(Build::of(&row).is_some());
    let with = |k: &str, v: Value| {
        let mut r = row.clone();
        r[k] = v;
        Build::of(&r)
    };
    for (k, v) in [
        ("step", json!("test")),
        ("ev", json!("Slot")),
        ("run", Value::Null),
        ("clone", Value::Null),
        ("crates", Value::Null),
        ("t0", json!("x")),
        ("t1", json!("x")),
    ] {
        assert_eq!(with(k, v), None, "{k}");
    }
    assert_eq!(with("compiled", Value::Null).unwrap().compiled, 0);
}

// Each library once, whichever way the line tells of it.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn the_libraries_are_read_from_the_output_s_lines() {
    let split = "x\nBUILT TWICE: a's own build compiled 2 package(s) again after the joined build: base (`y` in its own alone), and what is built on it. G\n";
    let moved = "BUILT TWICE: b's own build compiled 1 package(s) again after the joined build: lane. No feature of them differs: a source\n";
    let all = format!("{split}{split}{moved}");
    assert_eq!(
        library(&all).as_deref(),
        Some("base (`y` in its own alone); lane")
    );
    assert_eq!(
        library("BUILT TWICE: other words").as_deref(),
        Some("BUILT TWICE: other words")
    );
    assert_eq!(library("nothing"), None);
    assert_eq!((CHECK.tree, LAND.tree), ("check", "land"));
}
