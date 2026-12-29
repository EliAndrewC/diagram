// The checks' phase lines: each step a check runs - a test binary's build, its run, a family's coverage build, a crate's coverage run, a
// lint, a format - writes one `Phase` line to the event log with its wall-clock span, so that a `make static`'s compile and its tests
// can be told apart. A kept result ran nothing and writes none.

use std::time::Duration;

use serde_json::Value;

use super::reach::part_of;
use super::reaching::{edit, shape};
use super::side::built;
use super::*;
use crate::Reply;
use karo_event_log::guards::event_log_hooks::now_stamp;

// Every `Phase` line in the tree's event logs, in the order written (the log a line is filed in is the process's feature's, so every
// log is read).
pub(super) fn phases(root: &Path) -> Vec<Value> {
    let mut logs: Vec<PathBuf> = std::fs::read_dir(root.join(".git/karo-events"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    logs.sort();
    logs.iter()
        .flat_map(|p| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect::<Vec<_>>()
        })
        .filter(|v| v["ev"] == "Phase")
        .collect()
}

// The lines one call wrote: those past the `before` already there, each a rust phase of this tree whose span lies inside the call's.
fn during(root: &Path, before: usize, go: impl FnOnce() -> Reply) -> (Reply, Vec<Value>) {
    let began = now_stamp(std::time::SystemTime::now());
    let reply = go();
    let ended = now_stamp(std::time::SystemTime::now());
    let new: Vec<Value> = phases(root).into_iter().skip(before).collect();
    for line in &new {
        let (t0, t1) = (line["t0"].as_str().unwrap(), line["t1"].as_str().unwrap());
        assert!(
            began.as_str() <= t0 && t0 <= t1 && t1 <= ended.as_str(),
            "{line} outside {began}..{ended}"
        );
        assert_eq!(line["src"], "rust", "{line}");
        assert_eq!(line["t"], line["t1"], "{line}");
        assert_eq!(line["clone"], root.display().to_string(), "{line}");
    }
    (reply, new)
}

// Each line's step and crates, sorted (the side-by-side runs finish in any order).
fn steps(lines: &[Value]) -> Vec<(String, Vec<String>, i64)> {
    let mut got: Vec<(String, Vec<String>, i64)> = lines
        .iter()
        .map(|l| {
            let crates = l["crates"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c.as_str().unwrap().to_owned())
                .collect();
            (
                l["step"].as_str().unwrap().to_owned(),
                crates,
                l["code"].as_i64().unwrap(),
            )
        })
        .collect();
    got.sort();
    got
}

fn step(name: &str, krate: &str, code: i64) -> (String, Vec<String>, i64) {
    (name.to_owned(), vec![krate.to_owned()], code)
}

#[test]
fn a_test_run_writes_each_crate_s_build_and_its_run_and_a_kept_result_writes_none() {
    let (root, world) = built("phases");
    let (done, lines) = during(&root, 0, || answer(&world, "test", &[], false));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [
            step("build", "rust/a", 0),
            step("build", "rust/b", 0),
            step("test", "rust/a", 0),
            step("test", "rust/b", 0),
        ]
    );
    assert!(lines.iter().all(|l| l["make"] == "static"), "{lines:?}");
    // nothing moved: the kept result stands, nothing ran, nothing is written
    let (again, lines) = during(&root, 4, || answer(&world, "test", &[], false));
    assert!(again.stdout.contains("test unchanged on rust/a"));
    assert_eq!(lines, Vec::<Value>::new());
}

#[test]
fn a_fresh_test_run_books_its_build_apart_and_lint_and_format_one_line_a_crate() {
    let (root, world) = built("phases-fresh");
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    // a fresh run compiles from cold, so its `cargo test`'s build is asked first, `--no-run`, and booked `build`; the run that follows
    // compiles nothing and is booked `test`. Booked as one, the time that goes to recompiling could not be read
    let (done, lines) = during(&root, 0, || {
        answer(&fresh, "test", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("build", "rust/a", 0), step("test", "rust/a", 0)]
    );
    let asked: Vec<String> = calls(&fresh)
        .into_iter()
        .filter(|c| c.starts_with("test"))
        .collect();
    assert!(
        asked[0].starts_with(
            "test --no-run --quiet --message-format=json-render-diagnostics --tests --manifest-path"
        ) && asked[1].starts_with("test --tests --quiet --manifest-path"),
        "{asked:?}"
    );
    assert!(lines[0]["t1"].as_str() <= lines[1]["t0"].as_str());
    let (done, lines) = during(&root, 2, || answer(&fresh, "lint", &[], false));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("lint", "rust/a", 0), step("lint", "rust/b", 0)]
    );
    let (done, lines) = during(&root, 4, || answer(&fresh, "format", &[], true));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("format", "rust/a", 0), step("format", "rust/b", 0)]
    );
    // a check that runs no cargo writes none
    let (_, lines) = during(&root, 6, || answer(&fresh, "dead", &[], false));
    assert_eq!(lines, Vec::<Value>::new());
}

// A `check` runs a `cargo check` of each crate in a build slot and writes the slot's start mark as step `check`. Its `check` Phase
// line, one a crate, is what closes that mark for `make holder-peaks`; without it the compile cannot be read.
#[test]
fn a_check_writes_a_check_line_a_crate() {
    let (root, world) = built("phases-check");
    let (done, lines) = during(&root, 0, || answer(&world, "check", &[], false));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("check", "rust/a", 0), step("check", "rust/b", 0)]
    );
    assert_eq!(super::super::phase::step_of("check"), Some("check"));
}

// The counting-free run (`make counters-inert`'s `test-no-counters`) is split as a fresh run is, with its own features on both calls;
// a build that fails is booked `build` with its code, and nothing runs after it.
#[test]
fn a_counting_free_run_books_its_build_apart_and_a_failed_build_runs_nothing() {
    let (root, world) = built("phases-no-counters");
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\nname = \"pkg-a\"\n\n[features]\ncounters = []\nother = []\n",
    )
    .unwrap();
    let (done, lines) = during(&root, 0, || {
        answer(&world, "test-no-counters", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("build", "rust/a", 0), step("test", "rust/a", 0)]
    );
    let asked: Vec<String> = calls(&world)
        .into_iter()
        .filter(|c| c.starts_with("test"))
        .collect();
    assert!(
        asked[0].starts_with("test --no-run --quiet --features other --message-format=json-render-diagnostics --tests --manifest-path")
            && asked[1].starts_with("test --tests --quiet --features other --manifest-path"),
        "{asked:?}"
    );
    let broken = world_with(&root, "exit 101");
    let (done, lines) = during(&root, 2, || {
        answer(&broken, "test-no-counters", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 1);
    assert_eq!(steps(&lines), [step("build", "rust/a", 101)]);
    assert_eq!(calls(&broken).len(), 1, "{:?}", calls(&broken));
}

// A build that named no binary: the binary key's build passed and wrote its `build` line, so the `cargo test` after it compiles nothing,
// is booked `test` alone, and no build is asked again.
#[test]
fn a_build_that_named_no_binary_is_booked_once_and_its_run_alone() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 0");
    let (done, lines) = during(&root, 0, || {
        answer(&world, "test", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [step("build", "rust/a", 0), step("test", "rust/a", 0)]
    );
    let builds: Vec<String> = calls(&world)
        .into_iter()
        .filter(|c| c.starts_with("test --no-run"))
        .collect();
    assert_eq!(builds.len(), 1, "{builds:?}");
    // its test targets alone: without the word cargo compiles the crate's own library too, for doctests there are none of
    assert!(builds[0].starts_with("test --no-run --message-format=json --quiet --tests "));
}

#[test]
fn a_coverage_run_writes_its_family_s_build_and_each_crate_s_run() {
    let (root, _, _) = kept_crates();
    let world = fakes::world_of(&root, fakes::lcov_cargo);
    std::fs::write(world.target.join("lcov"), "").unwrap();
    let (done, lines) = during(&root, 0, || {
        answer(&world, "cover", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        steps(&lines),
        [
            step("cover-build", "rust/a", 0),
            step("cover-run", "rust/a", 0)
        ]
    );
    // the family's build counts the crates cargo compiled, a run none
    let counted: Vec<&Value> = lines.iter().map(|l| &l["compiled"]).collect();
    assert_eq!(counted, [&Value::from(1), &Value::Null]);
    // Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
    assert!(lines.iter().all(|l| l["drive"] == "laptop"), "{lines:?}");
    // a failing crate's run says its code
    std::fs::write(world.target.join("failtest"), "").unwrap();
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    let (_, lines) = during(&root, 2, || {
        answer(&fresh, "cover", &["rust/a".to_owned()], false)
    });
    assert_eq!(
        steps(&lines),
        [
            step("cover-build", "rust/a", 0),
            step("cover-run", "rust/a", 1)
        ]
    );
}

#[test]
fn a_failed_build_writes_its_build_and_no_run() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 101");
    let (done, lines) = during(&root, 0, || {
        answer(&world, "cover", &["rust/a".to_owned()], false)
    });
    assert_eq!(done.code, 1);
    assert_eq!(steps(&lines), [step("cover-build", "rust/a", 101)]);
}

#[test]
fn the_run_s_target_is_its_make_s_first_goal_or_the_gate_s_own_form() {
    use super::super::phase::{run_target, step_of};
    assert_eq!(run_target("make static", "test"), "static");
    assert_eq!(
        run_target("make -j 4 FRESH=1 rust-test CRATE=x", "test"),
        "rust-test"
    );
    assert_eq!(
        run_target("/home/u/.cache/karo-rust test --crate a", "test"),
        "rust-test"
    );
    // a goal-less make names no goal
    assert_eq!(run_target("make -j 4", "lint"), "rust-lint");
    assert_eq!(step_of("test-counters"), Some("test"));
    assert_eq!(step_of("cover"), None);
}

// The steps with no world write their time too, but only for a builder, who waits on them: a script asks them as well.
#[test]
fn a_builder_s_base_is_timed() {
    use super::super::phase::asked_under;
    let dir = karo_os::tempdir::TempDir::new("516-t21-asked");
    let events = dir.join("events").display().to_string();
    let root = karo_text::env::Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", &events)]);
    let go = |code| {
        move |_: &Path| Reply {
            stdout: "said".to_owned(),
            stderr: String::new(),
            code,
        }
    };
    assert_eq!(
        asked_under(&root, Some("done"), "base", go(0)).stdout,
        "said"
    );
    asked_under(&root, None, "base", go(0));
    asked_under(&root, Some("builder-checks"), "base", go(2));
    assert!(!dir.join("events").exists());
    let said = asked_under(&root, Some("builder-checks"), "base", go(1));
    assert_eq!((said.code, said.stdout.as_str()), (1, "said"));
    let log = std::fs::read_dir(&events).unwrap().next().unwrap().unwrap();
    let row: Value =
        serde_json::from_str(std::fs::read_to_string(log.path()).unwrap().trim()).unwrap();
    assert_eq!(row["ev"], "Phase");
    assert_eq!(
        (&row["step"], &row["make"], &row["code"]),
        (&"base".into(), &"builder-checks".into(), &1.into())
    );
}

// What a run does before its first build is told has a line of its own each, so a builder's checks leave no stretch unnamed; under the
// world's bar none is written, the lock's too. Catches a picked run that reads the tree a second time: what its pick read is its own.
#[test]
fn the_pick_the_lock_and_the_kept_read_have_their_lines() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/warm.rs", "    1\n", "    2\n");
    let steps_at = |unsaid: Duration, words: &[&str]| {
        let here = || World {
            cargo: world.cargo.clone(),
            target: world.target.clone(),
            unsaid,
            ..part_of(&root)(Vec::new())
        };
        let before = phases(&root).len();
        let taker = super::runlock::taker(std::process::id().into(), 60_000);
        crate::rustc::checks(&own(words), "test", &here, &taker);
        let new = phases(&root).split_off(before);
        let steps = new.iter().map(|p| p["step"].as_str().unwrap().to_owned());
        steps.collect::<Vec<_>>()
    };
    let picks = ["test", "--reaching", "--crate", "rust/a"];
    let hour = steps_at(Duration::from_secs(3600), &picks);
    let own_lines = ["reach-pick", "lock-wait", "kept-read"];
    assert!(
        !hour.iter().any(|s| own_lines.contains(&s.as_str())),
        "{hour:?}"
    );
    // moved again, or the green of the run before stands and nothing is run
    edit(&root, "rust/a/src/warm.rs", "    2\n", "    3\n");
    let all = steps_at(Duration::ZERO, &picks);
    let ends = ["shared-began", "times-back", "times-kept"];
    let first = [&own_lines[..2], &ends[..2]].concat();
    assert_eq!(all[..4], first, "{all:?}");
    assert_eq!(all.last().unwrap(), ends[2], "{all:?}");
    let picked = phases(&root)
        .into_iter()
        .find(|p| p["step"] == "reach-pick");
    let picked = picked.unwrap();
    assert!(picked["cpu"].is_number() && picked["crates"][0] == "rust/a");
    assert!(!all.contains(&"kept-read".to_owned()), "{all:?}");
    let whole = steps_at(Duration::ZERO, &["test", "--crate", "rust/a"]);
    let first = [own_lines[1], ends[0], ends[1], own_lines[2]];
    assert_eq!(whole[..4], first, "{whole:?}");
}

// The builder's format writes one line a run, the crates it was given in it and its span from the program's start, whether it wrote a
// file, knew every text or found none changed; a line a file would leave out what is done before the first.
// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn the_builder_s_format_writes_one_line_a_run_from_the_program_s_start() {
    let (root, ..) = two_crates();
    fakes::held(&root);
    fakes::commit(&root, "base");
    let words = ["format", "--changed", "--crate", "rust/a rust/b"].map(str::to_owned);
    let run = |before: usize| {
        let (began, lines) = during(&root, before, || {
            let world = world_with(&root, "exit 0");
            fmtfile::e2e::scripted_rustfmt(&world);
            let began = now_stamp(world.began);
            dispatch(&world, &words);
            Reply {
                stdout: began,
                stderr: String::new(),
                code: 0,
            }
        });
        assert_eq!(lines[0]["t0"], began.stdout.as_str());
        steps(&lines)
    };
    let one = [(
        "format".to_owned(),
        vec!["rust/a".to_owned(), "rust/b".to_owned()],
        0,
    )];
    assert_eq!(run(0), one);
    for file in ["rust/a/src/lib.rs", "rust/a/src/new.rs"] {
        std::fs::write(root.join(file), "fn  f( ) {}\n").unwrap();
    }
    assert_eq!(run(1), one);
    assert_eq!(run(2), one);
}

// Would catch a build that a signal stopped leaving no line, as `make rust-test` left none of three minutes of compiling on 2026-12-29:
// the line must name the build's crates and say that it was stopped.
#[test]
fn a_stopped_build_s_line_names_its_crates() {
    let (root, world) = built("phases-cut");
    let write = crate::rustc::phase::stopped(&world, "build", &[root.join("rust/a/Cargo.toml")]);
    let ended = karo_os::steps::Ended {
        step: "build".to_owned(),
        span: (std::time::SystemTime::now(), std::time::SystemTime::now()),
        code: 143,
        cut: true,
    };
    let lines = phases(&root).len();
    write(&ended);
    let line = &phases(&root)[lines];
    assert_eq!(
        steps(std::slice::from_ref(line)),
        [step("build", "rust/a", 143)]
    );
    assert_eq!(line["cut"], true);
    assert_eq!(line["make"], "static");
}
