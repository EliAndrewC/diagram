// A test run past its CEILING is ended and read red (`alive.rs`): nothing else ends a test binary whose test threads hang, and a
// gate would stand on it for hours. A stand-in that would run about 20 s and pass is killed at a short ceiling, with every process
// under it, through both paths a test binary runs - a crate's built binary (`side.rs`) and the coverage run's (`cover.rs`) - and
// the run is red, naming the ceiling, what still ran and its record.

use std::time::{Duration, Instant};

use super::super::alive::GATE_KNOB;
use super::super::cover::uncovered_each;
use super::alive::{gate, sleeping};
use super::*;

// A fake cargo whose `--no-run` build names one binary for the crate, `<target>/a-lib`, as the test build's and the coverage build's
// JSON both name it (`executable`, and the `manifest_path` the coverage build keys it by).
fn one_binary(c: &fakes::Call) -> Ran {
    if !c.opens("test --no-run") {
        return fakes::says(0, "");
    }
    let of = c.after("--manifest-path").unwrap().display();
    let named = fakes::names(c, "a-lib", "lib");
    fakes::says(
        0,
        &named.replacen('{', &format!("{{\"manifest_path\":\"{of}\","), 1),
    )
}

// A stand-in test binary, a real process, that starts `sleep <secs>` (a duration of its test's own, so no other test's child is taken for
// it), makes `root`'s gate once that child runs as `sleep`, so the ceiling's time starts there, and would pass after about 20 s with its
// child: on code with no ceiling it passes slowly and leaves nothing behind.
fn slow(root: &Path, secs: &str) -> String {
    format!(
        "#!/bin/sh\n{}wait $s\necho 'test result: ok. 1 passed'\n",
        sleeping(secs, &gate(root))
    )
}

// The world over `root` with the record's bound at 1 ms, held for the gate, and the ceiling 19 ms after it.
fn ceiled(root: &Path) -> Held<World> {
    let gate = gate(root).display().to_string();
    fakes::world_of(root, one_binary).map(|w| World {
        root: karo_text::env::Rooted::with(
            root,
            &[
                ("KARO_RUST_ALIVE_MS", "1"),
                ("KARO_RUST_CEILING_MS", "20"),
                (GATE_KNOB, &gate),
            ],
        ),
        ..w
    })
}

// Whether a `sleep <secs>` still runs (the stand-in's child, which the ceiling must end too).
fn sleeper_left(secs: &str) -> bool {
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let args = std::fs::read(e.path().join("cmdline")).unwrap_or_default();
            args == format!("sleep\0{secs}\0").as_bytes()
        })
}

// Whether a `sleep <secs>` is gone within 5 s. A SIGKILL is sent, not waited: the killed child runs on until the kernel schedules
// its exit, so under load it can still be listed the instant the run is read red. One the ceiling missed lives its 20 s, far past
// the 5 s.
fn sleeper_gone(secs: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(5);
    while sleeper_left(secs) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    true
}

// Asserts COMPILER_RUNS_SUPERVISED.overlong_run_killed.
#[test]
fn a_built_binary_past_its_ceiling_is_killed_and_read_red_naming_what_still_ran() {
    let (root, _, _) = kept_crates();
    let world = ceiled(&root);
    crate::write_executable(&world.target.join("a-lib"), &slow(&root, "20.71"));
    let began = Instant::now();
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(15), "{took:?}");
    assert_ne!(done.code, 0, "{}", done.stdout);
    let err = &done.stderr;
    let said = "ran past its ceiling of 0.02 s (KARO_RUST_CEILING_MS) and was killed";
    assert!(err.contains(said), "{err}");
    assert!(err.contains("sleep 20.71"), "{err}");
    assert!(sleeper_gone("20.71"));
    assert!(err.contains("/alive/"), "{err}");
    assert!(!err.contains("left 1 process"), "{err}");
}

// Asserts COMPILER_RUNS_SUPERVISED.overlong_run_killed.
#[test]
fn the_coverage_run_s_binary_past_its_ceiling_is_killed_and_its_crate_failed() {
    let (root, a, _) = two_crates();
    let world = ceiled(&root);
    crate::write_executable(&world.target.join("a-lib"), &slow(&root, "20.72"));
    let began = Instant::now();
    let (got, _) = uncovered_each(&world, &[&a]);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(15), "{took:?}");
    let dir = root.join("rust/a").display().to_string();
    assert_eq!(got[&a], BTreeMap::from([(dir, vec![0])]));
    assert!(sleeper_gone("20.72"));
}
