// The map-work switch: `off` only where the clone's record says so; the map crates named; the skip line names the switch.

use super::{is_map_crate, off_at, skipped, MAP_CRATES};
use l7r_os::tempdir::TempDir;

// A clone with its own git directory and, where given, a record holding `map-work` at `state`.
fn clone(state: Option<&str>) -> TempDir {
    let root = TempDir::new("map-work");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    if let Some(state) = state {
        let body = format!("{{\"map-work\": {{\"state\": \"{state}\", \"why\": \"w\"}}}}");
        std::fs::write(root.join(l7r_lane_facts::switches::FILE), body).unwrap();
    }
    root
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out.
// Asserts MAP_CHECKS_WAIT_ON_SWITCH.no_record_is_on.
#[test]
fn the_switch_is_off_only_where_the_record_says_off() {
    assert!(off_at(&clone(Some("off"))));
    assert!(!off_at(&clone(Some("on"))));
    // no entry, and a value the knob does not take, are every check whole
    assert!(!off_at(&clone(None)));
    assert!(!off_at(&clone(Some("maybe"))));
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.shared_crates_kept.
#[test]
fn the_map_crates_are_building_maps_and_phases_alone() {
    assert_eq!(MAP_CRATES, ["rust/building_maps", "rust/phases"]);
    assert!(is_map_crate("rust/building_maps"));
    assert!(is_map_crate("rust/phases/"));
    assert!(is_map_crate("rust/building_maps/Cargo.toml"));
    for kept in [
        "rust/browser",
        "rust/embed",
        "rust/gate/crates/pool",
        "rust/gate/crates/registry",
    ] {
        assert!(!is_map_crate(kept), "{kept}");
    }
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.skip_named.
#[test]
fn a_skip_names_the_switch_and_its_restore() {
    let line = skipped("make quick's building-maps building-programs --check");
    assert!(line
        .starts_with("map-work off: make quick's building-maps building-programs --check skipped"));
    assert!(line.contains("make tiers SET=map-work=on"));
}
