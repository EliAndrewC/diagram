// The map work switched off: while the clone's record reads `map-work` `off`, a map-only change runs no map build or test. `rust/building_maps`
// and `rust/phases` are left out of a run's crates, a line naming the switch says so, and `on` restores them.

use std::path::Path;

use super::{answer, calls, two_crates, world_with};
use crate::rustc::map_work::{kept, left_out};

// `rust/a`, `rust/b` and the two map crates, in a clone with its own git directory whose record holds `map-work` at `state`.
fn clone(state: &str) -> l7r_os::tempdir::TempDir {
    let (root, ..) = two_crates();
    for dir in ["rust/building_maps", "rust/phases"] {
        std::fs::create_dir_all(root.join(dir).join("src")).unwrap();
        std::fs::write(root.join(dir).join("Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(root.join(dir).join("src/lib.rs"), "// x\n").unwrap();
    }
    super::fakes::held(&root);
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    let body = format!("{{\"map-work\": {{\"state\": \"{state}\", \"why\": \"w\"}}}}");
    std::fs::write(root.join("docs/settings/switches.json"), body).unwrap();
    root
}

fn named(dirs: &[&str]) -> Vec<String> {
    dirs.iter().map(|d| (*d).to_owned()).collect()
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out.
#[test]
fn a_map_only_change_runs_no_map_build_or_test_while_off() {
    let root = clone("off");
    let world = world_with(&root, "exit 0");
    let done = answer(
        &world,
        "test",
        &named(&["rust/building_maps", "rust/phases"]),
        false,
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains(
            "rust-checks: map-work off: the Rust checks of rust/building_maps, rust/phases skipped"
        ),
        "{}",
        done.stdout
    );
    // no cargo was asked anything: nothing built, nothing tested
    assert!(calls(&world).is_empty(), "{:?}", calls(&world));
    // every crate: the process crates alone
    let all = answer(&world, "dead", &[], false);
    assert!(
        all.stdout.contains("dead clean on 2 crate(s)"),
        "{}",
        all.stdout
    );
    assert!(
        all.stdout
            .contains("rust/building_maps, rust/phases skipped"),
        "{}",
        all.stdout
    );
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out.
#[test]
fn on_restores_the_map_crates() {
    let root = clone("on");
    let world = world_with(&root, "exit 0");
    let done = answer(&world, "dead", &named(&["rust/building_maps"]), false);
    assert!(
        done.stdout.contains("dead clean on 1 crate(s)"),
        "{}",
        done.stdout
    );
    assert!(!done.stdout.contains("map-work"), "{}", done.stdout);
    let all = answer(&world, "dead", &[], false);
    assert!(
        all.stdout.contains("dead clean on 4 crate(s)"),
        "{}",
        all.stdout
    );
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out.
#[test]
fn the_pre_warm_and_the_dependents_leave_out_a_map_crate_alone() {
    let root = clone("off");
    let manifest = |d: &str| root.join(d).join("Cargo.toml");
    assert!(left_out(&root, true, &manifest("rust/building_maps")));
    assert!(left_out(&root, true, &manifest("rust/phases")));
    assert!(!left_out(&root, true, &manifest("rust/a")));
    assert!(!left_out(&root, false, &manifest("rust/building_maps")));
    let (found, said) = kept(&root, vec![manifest("rust/a")]);
    assert_eq!((found, said), (vec![manifest("rust/a")], String::new()));
    assert!(
        said_of(&root).contains("of rust/building_maps skipped"),
        "{}",
        said_of(&root)
    );
}

// The line a run over the map crate alone says.
fn said_of(root: &Path) -> String {
    kept(root, vec![root.join("rust/building_maps/Cargo.toml")]).1
}
