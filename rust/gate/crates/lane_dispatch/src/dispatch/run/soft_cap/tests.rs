// The runner's pause at the weekly soft cap: the newest live reading is read, the pause is written at the cap once a run list,
// account and cap, said with an INFO line, and lifted once the cap is raised above the figure.

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{at_cap, newest, PAUSED};
use crate::dispatch::run::tests::{moves_named, run_list};
use crate::dispatch::stand::repo;

// A reading of `sid` under `dir` for `account` at `usage`, its week resetting at `resets`, written `age` seconds ago.
fn reading(
    dir: &Path,
    (sid, account): (&str, Option<&str>),
    (usage, resets): (f64, f64),
    age: u64,
) {
    let mut v = json!({"seven_day": usage, "seven_day_resets_at": resets});
    if let Some(a) = account {
        v["account"] = json!({"uuid": a, "name": "Eli"});
    }
    let p = dir.join(format!("latest-{sid}.json"));
    std::fs::write(&p, v.to_string()).unwrap();
    let f = std::fs::File::options().write(true).open(&p).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(age))
        .unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn the_newest_live_reading_naming_its_account_is_read() {
    let (t, _) = repo("soft-cap-newest");
    let dir = t.path().join("caps");
    assert_eq!(newest(&dir, 50.0), None);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("caps.json"), "{}").unwrap();
    reading(&dir, ("old", Some("a")), (40.0, 100.0), 300);
    reading(&dir, ("mid", Some("a")), (55.0, 100.0), 200);
    let r = newest(&dir, 50.0).unwrap();
    assert_eq!((r.account.as_str(), r.usage), ("a", 55.0));
    // a newer reading naming no account, and one whose week has reset, are passed over
    reading(&dir, ("bare", None), (99.0, 100.0), 10);
    reading(&dir, ("reset", Some("a")), (99.0, 20.0), 5);
    assert_eq!(newest(&dir, 50.0).map(|r| r.usage), Some(55.0));
}

// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn at_the_cap_the_runner_pauses_once_and_the_pause_lifts_when_the_cap_is_raised() {
    let (t, common) = repo("soft-cap-pause");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    let now = "2026-12-20T12:00:00Z";
    let resets = karo_os::iso::parse(now).unwrap() + 3600.0;
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    reading(&dir, ("s1", Some("a")), (59.5, resets), 10);
    // no run list: no pause; under the cap: none
    assert!(at_cap(&common, &env, now).is_empty());
    run_list(&common, &["499 T10"], now);
    assert!(at_cap(&common, &env, now).is_empty());
    // at the cap: the pause written with its record, said once and waking no one
    reading(&dir, ("s1", Some("a")), (61.0, resets), 10);
    let made = at_cap(&common, &env, now);
    let line = made[0]["line"].as_str().unwrap();
    let said = line.contains("the weekly soft cap (60%) is reached at 61% on Eli's account");
    assert!(said, "{line}");
    assert_eq!(made[0][karo_lane::lane_wake::INFO], true);
    let z = karo_lane::pool_hold::paused_at(&common, Some(&dir), resets).unwrap();
    let s = z.soft_cap.unwrap();
    assert_eq!((s.account.as_str(), s.usage, s.cap), ("a", 61.0, 60.0));
    assert_eq!(s.resets, Some(resets));
    assert!(at_cap(&common, &env, now).is_empty());
    // a session's resume of the pause, the run list standing: not paused again at that cap
    karo_lane::pool_hold::resume(&common).unwrap();
    assert!(at_cap(&common, &env, now).is_empty());
    assert_eq!(moves_named(&common, PAUSED).len(), 1);
    // paused again at a new cap; the pause stands no more once the cap is raised above the figure
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 61}}"#).unwrap();
    assert_eq!(at_cap(&common, &env, now).len(), 2);
    assert!(karo_lane::pool_hold::paused_at(&common, Some(&dir), resets).is_some());
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 85}}"#).unwrap();
    assert!(karo_lane::pool_hold::paused_at(&common, Some(&dir), resets).is_none());
    assert!(at_cap(&common, &env, now).is_empty());
    // no cap directory: nothing read
    assert!(at_cap(&common, &|_| None, now).is_empty());
}

// Would catch the second week to reach the cap pausing nothing: the stand-in for a run list is never set anew, so a pause said once
// for it would be said once for good.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn with_no_run_list_the_runner_pauses_once_in_each_week() {
    use karo_lane::{tiers::set, tiers::RUN_DISPATCH};
    let (t, common) = repo("soft-cap-weeks");
    let by = crate::dispatch::run::tests::BY;
    set(t.path(), RUN_DISPATCH, "runner", by).unwrap();
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    let at = |utc: &str| karo_os::iso::parse(utc).unwrap();
    reading(
        &dir,
        ("s1", Some("a")),
        (61.0, at("2026-12-24T00:00:00Z")),
        10,
    );
    let paused = |now: &str| {
        let made = at_cap(&common, &env, now).len();
        let _ = karo_lane::pool_hold::resume(&common);
        made
    };
    // said once in its week, a pause the session lifted not written again
    assert_eq!(paused("2026-12-20T12:00:00Z"), 2);
    assert_eq!(paused("2026-12-23T12:00:00Z"), 0);
    reading(
        &dir,
        ("s1", Some("a")),
        (61.0, at("2026-12-31T00:00:00Z")),
        10,
    );
    assert_eq!(paused("2026-12-27T12:00:00Z"), 2);
    assert_eq!(paused("2026-12-27T13:00:00Z"), 0);
}

// Would catch a run list that outlasts the week pausing nothing in the next: the reset lifts the first week's pause, left in the file, and
// the cap reached again writes the second.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_run_list_over_two_weeks_is_paused_in_each() {
    let (t, common) = repo("soft-cap-list-weeks");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    let at = |utc: &str| karo_os::iso::parse(utc).unwrap();
    let (first, next) = (at("2026-12-24T00:00:00Z"), at("2026-12-31T00:00:00Z"));
    run_list(&common, &["499 T10"], "2026-12-20T12:00:00Z");
    reading(&dir, ("s1", Some("a")), (61.0, first), 10);
    assert_eq!(at_cap(&common, &env, "2026-12-20T12:00:00Z").len(), 2);
    let stands = |now: f64| karo_lane::pool_hold::paused_at(&common, Some(&dir), now).is_some();
    assert!(stands(first) && !stands(first + 1.0));
    reading(&dir, ("s1", Some("a")), (5.0, next), 10);
    assert!(at_cap(&common, &env, "2026-12-24T12:00:00Z").is_empty());
    reading(&dir, ("s1", Some("a")), (61.0, next), 10);
    assert_eq!(at_cap(&common, &env, "2026-12-27T12:00:00Z").len(), 2);
    assert!(stands(next));
}

// Would catch a pause being said that its file could not hold.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn a_pause_that_cannot_be_written_is_not_said() {
    let (t, common) = repo("soft-cap-unwritten");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    let now = "2026-12-20T12:00:00Z";
    let resets = karo_os::iso::parse(now).unwrap() + 3600.0;
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    reading(&dir, ("s1", Some("a")), (61.0, resets), 10);
    run_list(&common, &["499 T10"], now);
    // the scratch file the write goes through stands as a directory
    let scratch = format!("{}.{}.tmp", karo_lane::pool_hold::FILE, std::process::id());
    std::fs::create_dir_all(common.join(scratch)).unwrap();
    assert!(at_cap(&common, &env, now).is_empty());
    assert!(moves_named(&common, PAUSED).is_empty());
}

// Would catch the soft cap's pause holding builders that run on an API key, whose spending the login's cap does not count. On a
// key with budget left no pause is written at the cap, and one standing is passed; at `inherit`, or with the key spent, the pause
// is written.
// Asserts BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn at_the_cap_on_an_api_key_with_budget_left_the_runner_does_not_pause() {
    use karo_lane::tiers::{set, BUILDER_ACCOUNT};
    let (t, common) = repo("t40-keyed");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let home = t.path().to_string_lossy().into_owned();
    let env = move |k: &str| match k {
        "USAGE_CAP_DIR" => Some(caps.clone()),
        "HOME" => Some(home.clone()),
        _ => None,
    };
    let now = "2026-12-20T12:00:00Z";
    let resets = karo_os::iso::parse(now).unwrap() + 3600.0;
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    reading(&dir, ("s1", Some("a")), (95.0, resets), 10);
    run_list(&common, &["499 T40"], now);
    set(
        t.path(),
        BUILDER_ACCOUNT,
        "julie",
        crate::dispatch::run::tests::BY,
    )
    .unwrap();
    let secrets = crate::dispatch::account::path(&env).unwrap();
    std::fs::create_dir_all(secrets.parent().unwrap()).unwrap();
    let keys = |budget: u32| {
        format!(
            "KARO_KEY_JULIE=sk-j\nKARO_WORKSPACE_JULIE=w\nKARO_BUDGET_JULIE={budget}\nKARO_MARGIN=10\n"
        )
    };
    std::fs::write(&secrets, keys(100)).unwrap();
    // a key with budget left: no pause at the cap
    assert!(super::keyed(&common, &env));
    assert!(at_cap(&common, &env, now).is_empty());
    assert!(karo_lane::pool_hold::paused_at(&common, Some(&dir), resets).is_none());
    assert!(!super::passes(&common, &env));
    // a soft cap's pause standing (a session's) passes the key's builders; the GM's own does not
    let z = karo_lane::pool_hold::Pause {
        reason: "the soft cap".to_owned(),
        utc: now.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "a".to_owned(),
            usage: 95.0,
            cap: 60.0,
            resets: None,
        }),
    };
    karo_lane::pool_hold::pause_as(&common, &z).unwrap();
    assert!(super::passes(&common, &env));
    karo_lane::pool_hold::pause(&common, "the GM's stop", now).unwrap();
    assert!(!super::passes(&common, &env));
    karo_lane::pool_hold::resume(&common).unwrap();
    // the key spent past its budget less the margin: paused as at inherit
    std::fs::write(&secrets, keys(10)).unwrap();
    assert!(!super::keyed(&common, &env));
    assert_eq!(at_cap(&common, &env, now).len(), 2);
    assert!(!super::passes(&common, &env));
    // at inherit the pause stands for the runner too
    set(
        t.path(),
        BUILDER_ACCOUNT,
        "inherit",
        crate::dispatch::run::tests::BY,
    )
    .unwrap();
    assert!(!super::keyed(&common, &env));
}
