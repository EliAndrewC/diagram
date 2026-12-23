// The pre-warm builds the tree's own `l7r-gate` too. After the test builds it asks the tree's launcher, `scripts/gates/l7r-gate.sh`, for
// a print-fresh build in its pre-warm mode, under the pre-warm's slot and booked on a `prewarm` line of its own. A red build of it holds
// back no base, because the launcher checks its own freshness at every pre-warm. The knob leaves the build out, and a launcher past the
// hung bound is killed as a test build is.

use std::path::Path;
use std::time::Duration;

use super::phases::phases;
use super::prewarm::{built, git, knobs, moved_tree, since};
use super::{calls, world_with, World};
use crate::rustc::prewarm::{run, Knobs, STEP};
use l7r_base::tempdir::{Held, TempDir};

// What the pre-warm asked of the fake cargo and the launcher, less cargo's `--version` look.
fn asked(world: &World) -> Vec<String> {
    calls(world)
        .into_iter()
        .filter(|c| c != "--version")
        .collect()
}

// A stand-in launcher under the tree's root that writes one line to the fake cargo's call log - what it was handed - then runs `body`.
fn launcher(root: &Path, world: &World, body: &str) {
    let path = root.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let line = "launcher PRINT_FRESH=${L7R_GATE_PRINT_FRESH:-} PREWARM=${L7R_GATE_PREWARM:-} HELD=${L7R_BUILD_SLOT_HELD:-} \
                TOOLS=${L7R_GATE_TOOLS:-} FRESH=${L7R_GATE_FRESH:-} BY=${L7R_PREWARM_BY:+set}";
    let calls = world.target.join("calls");
    std::fs::write(
        &path,
        format!("echo \"{line}\" >> \"{}\"\n{body}\n", calls.display()),
    )
    .unwrap();
}

// The world over a moved tree with the lint passes off, so the queue is the two test builds and the launcher's build.
fn tree(body: &str) -> (TempDir, String, Held<World>) {
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, "exit 0");
    world.root = l7r_base::env::Rooted::with(&*root, &[("L7R_PREWARM_LINT", "0")]);
    launcher(&root, &world, body);
    (root, from, world)
}

#[test]
fn the_tree_s_own_l7r_gate_is_built_after_the_test_builds_by_its_launcher_in_pre_warm_mode() {
    let (root, from, world) = tree("exit 0");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let done = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(done.code, 0);
    let all = asked(&world);
    // the two test builds first, then the launcher: a print-fresh call in its pre-warm mode, under the pre-warm's slot, marked as its
    // build, and handed none of the words that send it past the tree's own build
    assert_eq!(all.len(), 3, "{all:?}");
    assert!(all[..2].iter().all(|c| c.starts_with("test ")), "{all:?}");
    assert_eq!(
        all[2],
        "launcher PRINT_FRESH=1 PREWARM=1 HELD=1 TOOLS= FRESH= BY=set"
    );
    assert!(
        done.stdout
            .contains("prewarm: rust/gate - its l7r-gate build (the tool profile) is fresh ("),
        "{}",
        done.stdout
    );
    // booked as the pre-warm's own build, never a `tool-build`
    let named: Vec<String> = phases(&root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(ToString::to_string)
        .collect();
    assert_eq!(named.len(), 3, "{named:?}");
    assert!(named[2].contains("rust/gate"), "{named:?}");
    assert!(phases(&root).iter().all(|l| l["step"] != "tool-build"));
    assert_eq!(built(&root), head);
}

#[test]
fn a_red_launcher_build_is_said_and_holds_back_no_base() {
    let (root, from, world) = tree("exit 1");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let done = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(done.code, 0);
    assert!(done.stdout.contains("prewarm: rust/gate - scripts/gates/l7r-gate.sh's build of l7r-gate exited 1; left to the builder's own make, which says why\n"), "{}", done.stdout);
    // the launcher asks its own freshness at every pre-warm: the test builds' base advances on theirs alone
    assert_eq!(built(&root), head);
}

#[test]
fn it_is_left_out_at_its_knob_and_where_the_tree_has_no_launcher() {
    let (root, from, mut world) = tree("exit 0");
    world.root = l7r_base::env::Rooted::with(
        &*root,
        &[("L7R_PREWARM_LINT", "0"), ("L7R_PREWARM_TOOL", "0")],
    );
    run(&world, &since(&from), &knobs(60_000));
    assert_eq!(asked(&world).len(), 2, "{:?}", asked(&world));
    let (root, from, mut world) = tree("exit 0");
    std::fs::remove_file(root.join("scripts/gates/l7r-gate.sh")).unwrap();
    world.root = l7r_base::env::Rooted::with(&*root, &[("L7R_PREWARM_LINT", "0")]);
    run(&world, &since(&from), &knobs(60_000));
    assert_eq!(asked(&world).len(), 2, "{:?}", asked(&world));
}

#[test]
fn a_launcher_past_the_hung_bound_is_killed_as_a_test_build_is() {
    let (_root, from, world) = tree("exec sleep 30");
    let quick_bound = Knobs {
        hung: Duration::from_millis(300),
        ..knobs(60_000)
    };
    let done = run(&world, &since(&from), &quick_bound);
    assert_eq!(done.code, 0);
    assert!(
        done.stdout.contains(
            "prewarm: rust/gate - its l7r-gate build (the tool profile) ran past 0 s (L7R_PREWARM_HUNG) and was killed"
        ),
        "{}",
        done.stdout
    );
    assert!(
        done.stdout
            .contains("prewarm: a build hung - 0 crate(s) not built\n"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_launcher_still_building_when_the_ceiling_passes_says_its_time_past_it() {
    // the launcher waits for `go`, laid once the ceiling has passed with it in its build
    let stands = l7r_base::poll::stands(Path::new("."));
    let waits = format!("until [ -e go ] || ! {stands}; do sleep 0.02; done");
    let (root, from, world) = tree(&waits);
    // the ceiling counts from the run's start, so it is long enough to leave the two test builds room under load: a short one passes in
    // them and the launcher is never asked. That start is after the run's own setup, not at the spawn, so `go` is laid a ceiling after
    // the launcher is asked, which is always past it; counted from the spawn it can be laid too early
    let ceiling = Duration::from_secs(5);
    let done = std::thread::scope(|s| {
        let going = s.spawn(|| run(&world, &since(&from), &knobs(5_000)));
        while asked(&world).len() < 3 && !going.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(asked(&world).len(), 3, "{:?}", asked(&world));
        std::thread::sleep(ceiling + Duration::from_millis(100));
        std::fs::write(root.join("go"), "").unwrap();
        going.join().unwrap()
    });
    let past = " s of it finishing after a run started, no slot was spare or the ceiling passed)\n";
    assert!(
        done.stdout
            .contains("prewarm: rust/gate - its l7r-gate build (the tool profile) is fresh (")
            && done.stdout.contains(past),
        "{}",
        done.stdout
    );
}

#[test]
fn a_launcher_that_cannot_be_started_is_said_as_exit_127() {
    // the last test build (`b`'s) shuts the tree's root to its owner, so the launcher's call cannot enter it
    let (root, from) = moved_tree("a");
    let shut = format!(
        "case \"$*\" in *b/Cargo.toml*) chmod 000 '{}';; esac\nexit 0",
        root.display()
    );
    let mut world = world_with(&root, &shut);
    world.root = l7r_base::env::Rooted::with(&*root, &[("L7R_PREWARM_LINT", "0")]);
    launcher(&root, &world, "exit 0");
    let done = run(&world, &since(&from), &knobs(60_000));
    std::fs::set_permissions(&*root, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert!(
        done.stdout.contains(
            "prewarm: rust/gate - scripts/gates/l7r-gate.sh's build of l7r-gate exited 127; left to the builder's own make"
        ),
        "{}",
        done.stdout
    );
}
