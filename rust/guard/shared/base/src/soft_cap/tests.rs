// The soft cap's record and the state it is read against, over a scratch state directory.

use std::path::Path;

use serde_json::json;

use super::{
    cap_dir, cap_in_force, lifted, object, of, pct, raised, reading, safe, value, SoftCap,
};
use super::{Reading, DEFAULT_CAP};
use karo_os::tempdir::TempDir;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn paused(usage: f64) -> SoftCap {
    SoftCap {
        account: "u1".to_owned(),
        usage,
        cap: 60.0,
        resets: None,
    }
}

#[test]
fn a_pause_s_record_round_trips_and_one_with_no_account_or_figure_is_none() {
    let s = paused(61.5);
    assert_eq!(of(&value(&s)), Some(s.clone()));
    let dated = SoftCap {
        resets: Some(20.0),
        ..s
    };
    assert_eq!(of(&value(&dated)), Some(dated));
    assert_eq!(of(&json!({"usage": 1.0, "cap": 2.0})), None);
    assert_eq!(of(&json!({"account": "u1", "cap": 2.0})), None);
    assert_eq!(of(&json!({"account": "u1", "usage": 1.0})), None);
}

#[test]
fn the_state_directory_is_the_variable_s_else_under_home() {
    let named = |k: &str| (k == "USAGE_CAP_DIR").then(|| "/u".to_owned());
    assert_eq!(cap_dir(&named).as_deref(), Some(Path::new("/u")));
    // an empty variable is none
    let home = |k: &str| Some(if k == "HOME" { "/h" } else { "" }.to_owned());
    let under = cap_dir(&home);
    assert_eq!(under.as_deref(), Some(Path::new("/h/.claude/usage-cap")));
    assert_eq!(cap_dir(&|_| None), None);
}

#[test]
fn a_session_s_file_name_keeps_letters_digits_underscores_and_hyphens() {
    assert_eq!(safe("a-B_9/../x y"), "a-B_9____x_y");
}

#[test]
fn the_cap_in_force_is_the_account_s_else_the_default_and_a_pause_lifts_above_its_figure() {
    let d = TempDir::new("soft-cap-force");
    assert!(object(&d.join("caps.json")).is_empty());
    assert!(near(cap_in_force(&d, "u1"), DEFAULT_CAP));
    let caps = json!({"u1": {"cap": 70}, "u2": {}});
    std::fs::write(d.join("caps.json"), caps.to_string()).unwrap();
    assert!(near(cap_in_force(&d, "u1"), 70.0));
    assert!(near(cap_in_force(&d, "u2"), DEFAULT_CAP));
    assert_eq!(raised(&paused(61.5), &d), Some(70.0));
    assert_eq!(raised(&paused(70.0), &d), None);
    std::fs::write(d.join("caps.json"), "[]").unwrap();
    assert!(object(&d.join("caps.json")).is_empty());
}

// Would catch a pause that outlasts the week its figure covers, or one with no week recorded lifted by the clock.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn a_pause_lifts_past_its_week_s_reset_whatever_the_cap() {
    let d = TempDir::new("soft-cap-lifted");
    let dated = SoftCap {
        resets: Some(20.0),
        ..paused(95.0)
    };
    let week = Some("the account's week has reset".to_owned());
    assert_eq!(lifted(&dated, Some(&d), 20.0), None);
    assert_eq!(lifted(&dated, Some(&d), 21.0), week);
    assert_eq!(lifted(&dated, None, 21.0), week);
    assert_eq!(lifted(&paused(95.0), Some(&d), 21.0), None);
    let cap = Some("the cap now 90%".to_owned());
    assert_eq!(lifted(&paused(61.5), Some(&d), 1.0), cap);
}

#[test]
fn a_session_s_reading_is_its_account_and_figure_until_its_week_resets() {
    let d = TempDir::new("soft-cap-reading");
    let put = |v: serde_json::Value| std::fs::write(d.join("latest-s_1.json"), v.to_string());
    assert_eq!(reading(&d, "s/1", 10.0), None);
    let account = json!({"uuid": "u1", "name": "main"});
    put(json!({"seven_day": 42.5, "seven_day_resets_at": 20.0, "account": account})).unwrap();
    let want = Reading {
        account: "u1".to_owned(),
        name: "main".to_owned(),
        usage: 42.5,
        resets: Some(20.0),
    };
    assert_eq!(reading(&d, "s/1", 10.0), Some(want));
    assert_eq!(reading(&d, "s/1", 21.0), None);
    put(json!({"seven_day": 42.5})).unwrap();
    assert_eq!(reading(&d, "s/1", 10.0), None);
    put(json!({"seven_day": 1.0, "account": {"uuid": "u2"}})).unwrap();
    let bare = reading(&d, "s/1", 10.0).unwrap();
    assert_eq!((bare.name.as_str(), bare.resets), ("", None));
}

#[test]
fn a_percentage_is_said_without_an_empty_decimal() {
    assert_eq!([pct(60.0), pct(61.5), pct(100.0)], ["60", "61.5", "100"]);
    assert_eq!([61.5, f64::INFINITY].map(super::cap_said), ["61.5%", "off"]);
}

// An account whose cap is off, as `usage_cap.py cap off` writes it, has none in force, a number left beside it or not: no figure pauses
// the pool, and a pause made before stands no more.
#[test]
fn an_account_whose_cap_is_off_has_none() {
    let dir = std::env::temp_dir().join(format!("karo-cap-off-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let caps =
        r#"{"a": {"off": true}, "b": {"off": true, "cap": 60}, "c": {"off": false, "cap": 60}}"#;
    std::fs::write(dir.join("caps.json"), caps).unwrap();
    let got = ["a", "b", "c", "d"].map(|a| super::cap_in_force(&dir, a));
    let made = |account: &str| super::SoftCap {
        account: account.to_owned(),
        usage: 95.0,
        cap: 90.0,
        resets: None,
    };
    let lifted = ["a", "c"].map(|a| super::raised(&made(a), &dir).map(super::pct));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        got,
        [f64::INFINITY, f64::INFINITY, 60.0, super::DEFAULT_CAP]
    );
    assert_eq!(lifted, [Some("off".to_owned()), None]);
}
