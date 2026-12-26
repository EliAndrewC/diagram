use super::*;

// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_bugfix_tag_is_read_among_the_tags_after_the_id_and_never_from_the_title() {
    assert!(bugfix("[bugfix] the lane drops a superseded change"));
    assert!(bugfix("[P] [bugfix] a tag after another"));
    assert!(bugfix("[bugfix] [perf] before perf"));
    assert!(bugfix("[bugfix]"));
    assert!(!bugfix("names a [bugfix] tag in its prose"));
    assert!(!bugfix("[P] plain"));
    assert!(!bugfix(""));
    // a tag holding a space is read whole, a tag run into the next word, or left open, ends the scan
    assert!(bugfix("[waits: T80] [bugfix] after a spaced tag"));
    assert!(bugfix("[P]  [bugfix] two spaces"));
    assert!(!bugfix("[bugfix]x run on"));
    assert!(!bugfix("[P]x [bugfix] run on"));
    assert!(!bugfix("[open tag [bugfix]"));
}

// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_detection_tag_is_read_among_the_leading_tags_alone() {
    assert!(detection(
        "[detection] [kind: local/tooling] the lane-wait misses a stall"
    ));
    assert!(detection("[blocking] [detection] after another tag"));
    assert!(!detection("names a [detection] tag in its prose"));
    assert!(!detection("[blocking] only"));
}

// The reading: either tag among the leading tags, or a line the brief reads as a measurement; never a tag the prose only names.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_measurement_is_its_tag_or_a_line_read_as_one() {
    assert!(measurement(
        "[measurement] [kind: speed/tooling] the runs a day"
    ));
    assert!(measurement("[perf] [measure] the hit rate: which binaries"));
    assert!(measurement("measure which tier runs hold the crate"));
    assert!(!measurement("names a [measurement] tag in its prose"));
    assert!(!measurement("[bugfix] the runner stops"));
    // a fix's step, not a measurement
    assert!(!measurement(
        "[kind: speed/tooling] a check outlives its call. Measure first how long each waits"
    ));
}

// A moved task's line keeps its old reference right after its id, before its tags (`(moved from 477 T241)`, or an earlier move's
// `(470 T86)`): the tags after it are still its tags. A parenthesis that is no reference ends the scan.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_moved_line_s_old_reference_does_not_hide_its_tags() {
    assert!(blocking(
        "(moved from 477 T241) [kind: local/tooling] [blocking] the lane stops"
    ));
    assert!(bugfix("(470 T86) [bugfix] a refusal"));
    // the task's own file is read with its fields first, so the reference its title opens with comes after them
    assert!(blocking(
        "[touches: none] [moved-from: F493.T35] (moved from 477 T525) [blocking] an ejected task"
    ));
    assert!(!blocking("(see 477 T241) [blocking] quoted"));
    assert!(!blocking("(moved from 477 T241 [blocking]"));
}
