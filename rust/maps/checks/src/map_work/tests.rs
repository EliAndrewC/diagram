// The map-work switch: `off` only where the clone's record says so; the skip line names the switch.

use super::{off_at, skipped};
use karo_os::tempdir::TempDir;

// A clone with its own git directory and, where given, a record holding `map-work` at `state`.
fn clone(state: Option<&str>) -> TempDir {
    let root = TempDir::new("map-work");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    if let Some(state) = state {
        let body = format!("{{\"map-work\": {{\"state\": \"{state}\", \"why\": \"w\"}}}}");
        karo_os::testkit::knobs::write(&root, &body);
    }
    root
}

// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out.
// Asserts HELD_CODE_LEFT_UNCHECKED.no_record_is_on.
#[test]
fn the_switch_is_off_only_where_the_record_says_off() {
    assert!(off_at(&clone(Some("off"))));
    assert!(!off_at(&clone(Some("on"))));
    // no entry, and a value the knob does not take, are every check whole
    assert!(!off_at(&clone(None)));
    assert!(!off_at(&clone(Some("maybe"))));
}

// Asserts HELD_CODE_LEFT_UNCHECKED.skip_named.
#[test]
fn a_skip_names_the_switch_and_its_restore() {
    let line = skipped("make quick's building-maps building-programs --check");
    assert!(line
        .starts_with("map-work off: make quick's building-maps building-programs --check skipped"));
    assert!(line.contains("make tiers SET=map-work=on"));
}
