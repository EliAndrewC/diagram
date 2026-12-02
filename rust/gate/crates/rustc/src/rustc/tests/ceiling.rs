//! A test run past its CEILING is ended and read red (feature 461 T107, `alive.rs`): batch 461-4's gate ran the lane crate's coverage
//! test binary for 4 h 51 min with two test threads hung, and nothing ended it. A stand-in that would run about 20 s and pass is killed
//! at a short ceiling, with every process under it, through both paths a test binary runs - a crate's built binary (`side.rs`) and the
//! coverage run's (`cover.rs`, the path of the incident) - and the run is red, naming the ceiling, what still ran and its record.

use std::time::{Duration, Instant};

use super::super::cover::uncovered_each;
use super::*;

/// A fake cargo whose `--no-run` build names one binary for the crate, `<target>/a-lib`, as the test build's and the coverage build's
/// JSON both name it (`executable`, and the `manifest_path` the coverage build keys it by).
const ONE_BINARY: &str = r#"d="$(dirname "$0")"; m=""; p=""; for a in "$@"; do [ "$p" = --manifest-path ] && m="$a"; p="$a"; done
case "$1 $2" in
  "test --no-run") echo '{"reason":"build-finished"}'
    echo '{"executable":"'"$d/a-lib"'","manifest_path":"'"$m"'","target":{"kind":["lib"],"name":"x"}}';;
esac
exit 0"#;

/// A stand-in test binary that starts `sleep <secs>` (a duration of its test's own, so no other test's child is taken for it) and
/// would pass after about 20 s, ending its child itself: on code with no ceiling it passes slowly and leaves nothing behind.
fn slow(secs: &str) -> String {
    format!(
        "#!/bin/sh\nsleep {secs} &\ns=$!\ni=0\nwhile [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done\n\
         kill $s\nwait $s 2>/dev/null\necho 'test result: ok. 1 passed'\n"
    )
}

/// The world over `root` with the record's bound at 100 ms and the ceiling at 400 ms.
fn ceiled(root: &Path) -> Held<World> {
    world_with(root, ONE_BINARY).map(|w| World {
        root: l7r_shared::env::Rooted::with(
            root,
            &[("L7R_RUST_ALIVE_MS", "100"), ("L7R_RUST_CEILING_MS", "400")],
        ),
        ..w
    })
}

/// Whether a `sleep <secs>` still runs (the stand-in's child, which the ceiling must end too).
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

/// Whether a `sleep <secs>` is gone within 5 s. A SIGKILL is sent, not waited: the killed child runs on until the kernel schedules its
/// exit, so under load it can still be listed the instant the run is read red (468 T79: 2 of 39 crate runs under load red at the first
/// test's look, 1 of 39 at the second's). One the ceiling missed lives its 46 s, far past the 5 s.
fn sleeper_gone(secs: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(5);
    while sleeper_left(secs) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[test]
fn a_built_binary_past_its_ceiling_is_killed_and_read_red_naming_what_still_ran() {
    let (root, _, _) = kept_crates();
    let world = ceiled(&root);
    crate::write_executable(&world.target.join("a-lib"), &slow("46.71"));
    let began = Instant::now();
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(15), "{took:?}");
    assert_ne!(done.code, 0, "{}", done.stdout);
    let err = &done.stderr;
    let said = "ran past its ceiling of 0.4 s (L7R_RUST_CEILING_MS) and was killed";
    assert!(err.contains(said), "{err}");
    assert!(err.contains("sleep 46.71"), "{err}");
    assert!(sleeper_gone("46.71"));
    assert!(err.contains("/alive/"), "{err}");
    assert!(!err.contains("left 1 process"), "{err}");
}

#[test]
fn the_coverage_run_s_binary_past_its_ceiling_is_killed_and_its_crate_failed() {
    let (root, a, _) = two_crates();
    let world = ceiled(&root);
    crate::write_executable(&world.target.join("a-lib"), &slow("46.72"));
    let began = Instant::now();
    let (got, _) = uncovered_each(&world, &[&a]);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(15), "{took:?}");
    let dir = root.join("rust/a").display().to_string();
    assert_eq!(got[&a], BTreeMap::from([(dir, vec![0])]));
    assert!(sleeper_gone("46.72"));
}
