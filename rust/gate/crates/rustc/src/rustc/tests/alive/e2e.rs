// A slow run caught, over real processes (491 D4). No description stands in for them: the record is read from the machine's own `/proc`
// while the program and its child run, through both ways a run is started, and a run that ends first is one the watch's thread sees end.
// The stand-in starts a child and stays until the record appears, so the record catches both alive whatever the load.

use serde_json::Value;

use super::super::super::alive::GATE_KNOB;
use super::*;

// A fake cargo whose `--no-run` build names one binary for the crate, its library's.
fn one_binary(c: &fakes::Call) -> Ran {
    let named = fakes::names(c, &format!("{}-lib", c.krate()), "lib");
    let builds = c.opens("test --no-run");
    fakes::says(0, if builds { &named } else { "" })
}

// The knob a test shortens the bound with (`alive.rs`).
const KNOB: &str = "KARO_RUST_ALIVE_MS";

// The shortened bound, in ms: any bound will do, as the record is held until the stand-in's child runs (`gate`). Without the gate
// no bound rules out the race, since on a loaded machine the record can hold the stand-in's shell alone, its `sleep 46.3` not yet
// forked.
const SHORT: &str = "1";

// A stand-in test that starts `sleep 46.3`, makes the `gate` beside `dir`'s tree once that child runs, waits until crate `rust/a`'s record
// is in `dir`, then ends its child and passes on its own. The waits are an event's; the cap of about 60 s only ends a broken run before
// the ceiling would.
fn lingering(root: &Path) -> String {
    format!(
        "{}i=0\nset -- \"{dir}\"/*-rust-a-*\n\
         while [ $i -lt 6000 ] && [ ! -e \"$1\" ]; do sleep 0.01; i=$((i+1)); set -- \"{dir}\"/*-rust-a-*; done\n\
         kill $s\nwait $s 2>/dev/null\necho 'test result: ok. 1 passed'",
        sleeping("46.3", &gate(root)),
        dir = alive_dir(root).display()
    )
}

// The world with its bound shortened to `ms`.
fn bounded(world: Held<World>, root: &Path, ms: &str) -> Held<World> {
    world.map(|w| World {
        root: karo_text::env::Rooted::with(
            root,
            &[(KNOB, ms), (GATE_KNOB, &gate(root).display().to_string())],
        ),
        ..w
    })
}

// The `test` Phase line of `krate`.
fn test_line<'a>(lines: &'a [Value], krate: &str) -> &'a Value {
    lines
        .iter()
        .find(|l| l["step"] == "test" && l["crates"][0] == krate)
        .unwrap()
}

// The one record a run wrote, named on its line, checked for what it must hold.
fn caught(root: &Path, line: &Value, crate_dir: &Path) {
    let named = PathBuf::from(line["alive"].as_str().unwrap());
    assert_eq!(named.parent(), Some(alive_dir(root).as_path()));
    assert_eq!(std::fs::read_dir(alive_dir(root)).unwrap().count(), 1);
    let text = std::fs::read_to_string(&named).unwrap();
    assert!(text.contains("sleep 46.3"), "{text}");
    let cwd = format!("cwd={}", crate_dir.display());
    assert!(text.contains(&cwd), "{text}");
    assert!(text.contains("SigIgn="), "{text}");
    assert!(text.contains("thread "), "{text}");
    assert!(text.starts_with("=== "), "{text}");
}

// A built binary is asked libtest's per-test times (`-Z unstable-options --report-time`, under `RUSTC_BOOTSTRAP=1`), and a
// run past its bound has them on the end of its record, slowest first, a test with no time (ignored) last; the test lines are out of
// the crate's output, its summary kept.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_built_binary_past_its_bound_is_caught_once_and_its_per_test_times_end_its_record_slowest_first(
) {
    // one binary for the crate, so no quick binary beside it can pass the short bound on a loaded machine and be caught too
    let (root, _, _) = kept_crates();
    let world = bounded(fakes::world_of(&root, one_binary), &root, SHORT);
    let exe = world.target.join("a-lib");
    let pretty = "case \"$RUSTC_BOOTSTRAP $*\" in \"1 -Z unstable-options --report-time\") \
                  printf '\\nrunning 3 tests\\ntest t::fast ... ok <0.001s>\\ntest t::off ... ignored\\ntest t::slow ... ok <31.250s>\\n\\n';; esac";
    crate::write_executable(
        &exe,
        &format!("#!/bin/sh\n{pretty}\n{}\n", lingering(&root)),
    );
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let (out, summary) = (
        &done.stdout,
        "rust-checks: test on rust/a: test result: ok. 1 passed",
    );
    assert!(
        out.contains(summary) && !out.contains("test t::fast"),
        "{out}"
    );
    let lines = phases(&root);
    caught(&root, test_line(&lines, "rust/a"), &root.join("rust/a"));
    // the green crate's output names the run past its bound, what it stood in and its record; its tests and its processes
    let named = test_line(&lines, "rust/a")["alive"]
        .as_str()
        .unwrap()
        .to_owned();
    let said = "rust-checks: SLOW: a test program still ran past its bound of 0.001 s (KARO_RUST_ALIVE_MS): tests still running ";
    assert!(
        out.contains(said) && out.contains(&format!("its record: {named}\n")),
        "{out}"
    );
    assert!(out.contains("; processes "), "{out}");
    let text = std::fs::read_to_string(&named).unwrap();
    let times = "=== per-test times, slowest first (libtest --report-time)\ntest t::slow ... ok <31.250s>\ntest t::fast ... ok <0.001s>\ntest t::off ... ignored\n";
    assert!(text.ends_with(times), "{text}");
    // the slowest tests named in full on the check's output, after the bound's line, an ignored test never
    let slowest = "rust-checks: SLOW: its slowest tests: t::slow 31.250 s, t::fast 0.001 s\n";
    assert!(out.contains(slowest), "{out}");
    assert!(
        super::super::super::alive::slowest(&["test t::off ... ignored".to_owned()]).is_empty()
    );
}

// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_cargo_test_run_past_its_bound_is_caught_through_cargo() {
    let (root, _, _) = kept_crates();
    // the stand-in is the crate's test run alone: cargo is asked `--version` too, unwatched, where a stand-in would make the gate
    // before the watched run starts and wait out its cap for a record never written
    let body = format!(
        "case \"$*\" in *--no-run*) exit 0;; \"test \"*) ;; *) exit 0;; esac\n{}",
        lingering(&root)
    );
    let world = bounded(world_with(&root, &body), &root, SHORT);
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    let done = answer(&fresh, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let lines = phases(&root);
    // cargo runs from the tree's root, and the record holds cargo's whole tree: the stand-in's child among it
    caught(&root, test_line(&lines, "rust/a"), &root);
    // a stand-in printing no per-test times has no slowest tests to name
    let out = &done.stdout;
    assert!(!out.contains("its slowest tests"), "{out}");
}

// A run that ends before its gate is made records nothing, though past its bound.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_run_ended_before_its_gate_records_nothing() {
    let (root, _, _) = kept_crates();
    let world = bounded(fakes::world_of(&root, one_binary), &root, SHORT);
    let exe = world.target.join("a-lib");
    crate::write_executable(
        &exe,
        "#!/bin/sh\nsleep 0.02\necho 'test result: ok. 1 passed'\n",
    );
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(test_line(&phases(&root), "rust/a").get("alive").is_none());
    assert!(!alive_dir(&root).exists());
}
