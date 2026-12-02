//! THE WINDOW OF APPENDED WAKES (468 T45, `wake::settling`): a fix-up's appended-red wakes written together wake the session once.

use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::{nothing, owed, run};
use crate::log;

/// 468 T45: a fix-up's appended-red wake is held until [`super::SETTLE_S`] has passed since it was written, so a second appended
/// wake written inside that window - the gate end's reds and the tier review's reply, 7 to 23 s apart on lane-72, -73, -84 and -85
/// (2026-12-01/02) - is printed with it, ONE wake; a line of any other kind takes them all at once.
#[test]
fn appended_wakes_written_together_wake_the_session_once() {
    let t = TempDir::new("lane-wake-settle");
    let c = t.path();
    // the test clock starts at 1000 s since the epoch: the first appended wake written at 1000 s
    let at = |s: u64| format!("1970-01-01T00:{:02}:{:02}Z", s / 60, s % 60);
    let appended = |utc: &str, units: &[&str]| {
        log::append(c, utc, "owed",
            &json!({"batch": "lane-84", "repair": "r129", "appended": units, "line": format!("lane: appended {}", units.join(","))}))
        .unwrap();
    };
    appended(&at(1000), &["a.rs cover-run"]);
    // the reply's wake comes 20 s later (the fourth 5 s sleep)
    let (got, sleeps) = run(c, true, &|n| {
        if n == 4 {
            appended(&at(1020), &["review f132 edge"]);
        }
    });
    let got = got.unwrap();
    assert_eq!(
        got,
        [
            "lane: appended a.rs cover-run",
            "lane: appended review f132 edge"
        ]
    );
    assert!(sleeps >= 4, "{sleeps}");
    // any other line is taken at once with the appended ones held
    appended(&at(1000), &["b.rs cover-run"]);
    owed(
        c,
        "lane: batch lane-84 ended by the lane's runner as superseded",
    );
    let (got, sleeps) = run(c, true, &nothing);
    assert_eq!(got.unwrap().len(), 2);
    assert_eq!(sleeps, 0);
    // an appended wake whose time does not parse, or lies ahead of the clock, is held by nothing
    appended("2026-12-02T05:37:56Z", &["c.rs cover-run"]);
    let (got, sleeps) = run(c, true, &nothing);
    assert_eq!(got.unwrap().len(), 1);
    assert_eq!(sleeps, 0);
}
