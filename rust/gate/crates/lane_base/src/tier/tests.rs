// The correctness tier's lines written and read, and the lane's without them.

use super::*;

#[test]
fn the_tier_s_lines_are_written_under_its_name_and_left_out_of_the_lane_s() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-tier-lines");
    let common = dir.path();
    log::append(common, "2026-11-28T03:00:00Z", "start", &json!({"pid": 1})).unwrap();
    line(common, "stop", &json!({"pid": 2})).unwrap();
    line(common, "stop", &Value::Null).unwrap();
    let own = lines(common);
    assert_eq!(own.len(), 2);
    assert_eq!((&own[0]["tier"], &own[0]["pid"]), (&json!(TIER), &json!(2)));
    let lane = lane_only(&log::read(common));
    assert_eq!(lane.len(), 1);
    assert_eq!(lane[0]["pid"], 1);
}

#[test]
fn a_file_s_error_is_said_naming_it() {
    let path = Path::new("/no/such/file");
    // the one type in both cases: a second would be a copy whose error is never said
    assert_eq!(at(path, Ok(vec![1_u8])), Ok(vec![1]));
    let said = at(path, std::fs::read(path)).unwrap_err();
    let held = said.starts_with("lane: /no/such/file: No such file");
    assert!(held, "{said}");
}
