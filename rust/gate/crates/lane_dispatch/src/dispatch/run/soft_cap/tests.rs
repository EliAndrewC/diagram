// The runner's pause at the weekly soft cap (499 T10): the newest live reading read, the pause written at the cap once a run list,
// account and cap, said with an INFO line, and lifted once the cap is raised above the figure.

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{at_cap, newest, PAUSED};
use crate::dispatch::run::tests::{moves_named, repo, run_list};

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

#[test]
fn at_the_cap_the_runner_pauses_once_and_the_pause_lifts_when_the_cap_is_raised() {
    let (t, common) = repo("soft-cap-pause");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    let now = "2026-12-20T12:00:00Z";
    let resets = l7r_base::iso::parse(now).unwrap() + 3600.0;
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
    assert_eq!(made[0][l7r_lane::lane_wake::INFO], true);
    let z = l7r_lane::pool_hold::paused_in(&common, Some(&dir)).unwrap();
    let s = z.soft_cap.unwrap();
    assert_eq!((s.account.as_str(), s.usage, s.cap), ("a", 61.0, 60.0));
    assert!(at_cap(&common, &env, now).is_empty());
    // a session's resume of the pause, the run list standing: not paused again at that cap
    l7r_lane::pool_hold::resume(&common).unwrap();
    assert!(at_cap(&common, &env, now).is_empty());
    assert_eq!(moves_named(&common, PAUSED).len(), 1);
    // paused again at a new cap; the pause stands no more once the cap is raised above the figure
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 61}}"#).unwrap();
    assert_eq!(at_cap(&common, &env, now).len(), 2);
    assert!(l7r_lane::pool_hold::paused_in(&common, Some(&dir)).is_some());
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 85}}"#).unwrap();
    assert!(l7r_lane::pool_hold::paused_in(&common, Some(&dir)).is_none());
    assert!(at_cap(&common, &env, now).is_empty());
    // no cap directory: nothing read
    assert!(at_cap(&common, &|_| None, now).is_empty());
}

// Would catch a pause the hold's file refused said as written: nothing is said where the write fails.
#[test]
fn a_pause_that_cannot_be_written_is_not_said() {
    let (t, common) = repo("soft-cap-unwritten");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    let now = "2026-12-20T12:00:00Z";
    let resets = l7r_base::iso::parse(now).unwrap() + 3600.0;
    std::fs::write(dir.join("caps.json"), r#"{"a": {"cap": 60}}"#).unwrap();
    reading(&dir, ("s1", Some("a")), (61.0, resets), 10);
    run_list(&common, &["499 T10"], now);
    // the scratch file the write goes through stands as a directory
    let scratch = format!("{}.{}.tmp", l7r_lane::pool_hold::FILE, std::process::id());
    std::fs::create_dir_all(common.join(scratch)).unwrap();
    assert!(at_cap(&common, &env, now).is_empty());
    assert!(moves_named(&common, PAUSED).is_empty());
}

// Would catch the soft cap's pause holding builders that run on an API key (499 T40, the GM 2026-12-20, of builders on API keys
// while Julie's weekly subscription usage stood at 95%): on a key with budget left no pause is written at the cap, and one standing
// passes; at `inherit`, or with the key spent, the pause is written as before.
#[test]
fn at_the_cap_on_an_api_key_with_budget_left_the_runner_does_not_pause() {
    use l7r_lane::tiers::{set, BUILDER_ACCOUNT};
    let (t, common) = repo("t40-keyed");
    let dir = t.path().join("caps");
    std::fs::create_dir_all(&dir).unwrap();
    let caps = dir.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.clone());
    let now = "2026-12-20T12:00:00Z";
    let resets = l7r_base::iso::parse(now).unwrap() + 3600.0;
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
    let secrets = crate::dispatch::account::path(&common);
    std::fs::create_dir_all(secrets.parent().unwrap()).unwrap();
    let keys = |budget: u32| {
        format!(
            "L7R_KEY_JULIE=sk-j\nL7R_WORKSPACE_JULIE=w\nL7R_BUDGET_JULIE={budget}\nL7R_MARGIN=10\n"
        )
    };
    std::fs::write(&secrets, keys(100)).unwrap();
    // a key with budget left: no pause at the cap
    assert!(super::keyed(&common, &env));
    assert!(at_cap(&common, &env, now).is_empty());
    assert!(l7r_lane::pool_hold::paused_in(&common, Some(&dir)).is_none());
    assert!(!super::passes(&common, &env));
    // a soft cap's pause standing (a session's) passes the key's builders; the GM's own does not
    let z = l7r_lane::pool_hold::Pause {
        reason: "the soft cap".to_owned(),
        utc: now.to_owned(),
        soft_cap: Some(l7r_base::soft_cap::SoftCap {
            account: "a".to_owned(),
            usage: 95.0,
            cap: 60.0,
        }),
    };
    l7r_lane::pool_hold::pause_as(&common, &z).unwrap();
    assert!(super::passes(&common, &env));
    l7r_lane::pool_hold::pause(&common, "the GM's stop", now).unwrap();
    assert!(!super::passes(&common, &env));
    l7r_lane::pool_hold::resume(&common).unwrap();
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
