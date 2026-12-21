use super::*;

#[test]
fn the_gate_s_binary_is_known_by_its_name_and_a_test_harness_is_none() {
    for p in ["/b/l7r-gate", "/b/l7r-gate (deleted)", "/b/l7r-gate-lane"] {
        assert!(is_gate(Path::new(p)), "{p}");
    }
    for p in [
        "/b/l7r_gate_lane-0f3a",
        "/b/l7r_gate-0f3a",
        "/b/l7r-gate.sh",
        "/b/l7r-gate-land",
        "/",
    ] {
        assert!(!is_gate(Path::new(p)), "{p}");
    }
    assert_eq!(exe(), None);
}
