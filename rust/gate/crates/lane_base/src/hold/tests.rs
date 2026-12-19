// A standing hold as each verb says it.

use crate::locks::tests::locked;

use super::*;

#[test]
fn a_hold_is_said_by_each_verb_with_its_age_holder_and_reason() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-hold-read");
    let common = dir.path();
    assert_eq!(
        (standing(common), status_line(common, 0.0)),
        (None, String::new())
    );
    let mut hold = Hold {
        utc: "2026-11-28T03:00:00Z".into(),
        reason: "a hand landing".into(),
        who: "me".into(),
        wind_down: false,
    };
    lane_hold::write(common, &hold).unwrap();
    assert_eq!(standing(common), Some(hold.clone()));
    let at = l7r_shared::iso::parse("2026-11-28T03:05:00Z").unwrap();
    assert!(now() > at);
    let said = "5 min, by me: a hand landing";
    let line = status_line(common, at);
    let held = line.starts_with(&format!("lane: HELD ({said}) - "));
    assert!(held, "{line}");
    assert!(line.ends_with("until make lane-release\n"), "{line}");
    let runner = locked(&runner::lock_path(common));
    let line = status_line(common, at);
    let held = line.ends_with("; the runner is finishing its batch in flight\n");
    assert!(held, "{line}");
    hold.wind_down = true;
    lane_hold::write(common, &hold).unwrap();
    let line = status_line(common, at);
    assert!(line.contains("parks its batch in flight"), "{line}");
    drop(runner);
    for (line, words) in [
        (refusal(&hold, at), "no runner started"),
        (alone(&hold, at), "starts alone"),
        (queued(&hold, at), "this hand-in is committed and queued"),
    ] {
        assert!(line.contains(said) && line.contains(words), "{line}");
    }
}
