// The pool's hold for the GM's go: its words read, set beside what stands, lifted by name or whole, a damaged file holding nothing.

use std::os::unix::fs::{MetadataExt, PermissionsExt};

use super::*;
use karo_os::tempdir::TempDir;

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn the_tasks_are_read_with_their_feature() {
    assert_eq!(
        parse("468 T108 T109, 451-x T3a").unwrap(),
        vec!["468 T108", "468 T109", "451 T3a"]
    );
    // a standalone task's id names it alone, with a feature before it or none
    assert_eq!(
        parse("S2 468 T108 S3 T109").unwrap(),
        vec!["standalone S2", "468 T108", "standalone S3", "468 T109"]
    );
    assert_eq!(parse("standalone S2").unwrap(), vec!["standalone S2"]);
    assert!(parse("T108").unwrap_err().contains("TASKS=\"468 T108\""));
    assert!(parse("468 bogus").unwrap_err().contains("bogus is neither"));
    assert!(parse("468 T").unwrap_err().contains("T is neither"));
    assert!(parse("468 T1ab").is_err());
    assert!(parse("468 T1A").is_err());
    // a feature with no task after it is held whole; the standalone tasks have no whole
    assert_eq!(parse("468").unwrap(), ["468"]);
    assert_eq!(parse("384-x 468 T1 500").unwrap(), ["384", "468 T1", "500"]);
    assert!(parse("standalone").unwrap_err().contains("no task named"));
    assert_eq!(parse("r224 468 T1").unwrap(), ["r224", "468 T1"]);
    assert!(parse("r").unwrap_err().contains("r224"));
    assert!(parse("  ").is_err());
    // a feature before several tasks, and the pair joined by a colon, both read; a bad word's refusal shows the forms
    assert_eq!(
        parse("463 T032 T033").unwrap(),
        parse("463:T032 463:T033").unwrap()
    );
    assert_eq!(parse("463:T032 T033").unwrap(), ["463 T032", "463 T033"]);
    assert!(parse("463:bogus")
        .unwrap_err()
        .contains("TASKS=\"468 T108 T109 451 T3\""));
    assert!(parse(":T1").is_err());
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_is_set_beside_what_stands_and_lifted_by_name_or_whole() {
    let dir = TempDir::new("pool-hold");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    assert!(read(&common).is_empty());
    assert!(clear(&common, &[]).is_empty());
    let n = |s: &str| parse(s).unwrap();
    set(
        &common,
        &n("468 T108 T109"),
        "the GM's go",
        "2026-12-03T11:00:00Z",
    )
    .unwrap();
    set(
        &common,
        &n("468 T109 451 T3"),
        "a later word",
        "2026-12-03T12:00:00Z",
    )
    .unwrap();
    let held = read(&common);
    let names: Vec<&str> = held.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["468 T108", "468 T109", "451 T3"]);
    assert_eq!(holding(&held, "468 T109").unwrap().reason, "a later word");
    assert_eq!(
        holding(&held, "468 T108").unwrap().utc,
        "2026-12-03T11:00:00Z"
    );
    assert!(holding(&held, "468 T1").is_none());
    assert_eq!(clear(&common, &n("468 T109")), ["468 T109"]);
    assert!(clear(&common, &n("468 T7")).is_empty());
    assert_eq!(clear(&common, &[]), ["468 T108", "451 T3"]);
    assert!(!path(&common).exists());
    // an empty hold over a missing file writes nothing; a directory in the file's place is an error said
    write(&common, &[]).unwrap();
    std::fs::create_dir_all(path(&common).join("x")).unwrap();
    assert!(write(&common, &[]).is_err());
    assert!(set(&common, &n("468 T1"), "the GM's go", "t").is_err());
}

#[test]
fn a_damaged_file_holds_nothing() {
    let dir = TempDir::new("pool-hold-damaged");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::write(path(&common), "{not json").unwrap();
    assert!(read(&common).is_empty());
    std::fs::write(
        path(&common),
        r#"{"tasks": [{"reason": "no name"}, {"name": "468 T1"}]}"#,
    )
    .unwrap();
    assert_eq!(
        read(&common),
        [Held {
            name: "468 T1".to_owned(),
            reason: String::new(),
            utc: String::new(),
            until: None,
            on: Vec::new(),
            covers: None,
        }]
    );
    // a write that fails lifts nothing
    std::fs::remove_file(path(&common)).unwrap();
    set(&common, &parse("468 T1").unwrap(), "the GM's go", "t").unwrap();
    let ro = std::fs::Permissions::from_mode(0o555);
    std::fs::set_permissions(&common, ro).unwrap();
    let lifted = clear(&common, &[]);
    std::fs::set_permissions(&common, std::fs::Permissions::from_mode(0o755)).unwrap();
    // root ignores a directory's mode, so the failing write is not reached there
    let root = std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0);
    assert!(lifted.is_empty() || root);
}

// The pool's pause stands beside the hold and is lifted alone; a task filed under it is held with the pause's reason, and none
// where no pause stands; a damaged pause is none.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn a_pause_stands_beside_the_hold_and_holds_each_filing() {
    let dir = TempDir::new("pool-hold-pause");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(paused(&common), None);
    assert_eq!(resume(&common).unwrap(), None);
    // no pause: a filing is not held
    assert_eq!(hold_filed(&common, "468 T1", "t").unwrap(), None);
    assert!(read(&common).is_empty());
    set(&common, &parse("468 T2").unwrap(), "the GM's go", "t0").unwrap();
    pause(&common, "the GM stopped the run", "2026-12-03T15:40:00Z").unwrap();
    let z = paused(&common).unwrap();
    assert_eq!(
        (z.reason.as_str(), z.utc.as_str()),
        ("the GM stopped the run", "2026-12-03T15:40:00Z")
    );
    let line = hold_filed(&common, "470 T86", "t1").unwrap().unwrap();
    assert!(line.contains("470 T86 held as it is filed"), "{line}");
    assert!(line.contains("TASKS=\"470 T86\""), "{line}");
    let held = read(&common);
    assert_eq!(
        holding(&held, "470 T86").unwrap().reason,
        format!("{FILED} - the GM stopped the run")
    );
    // lifting every task keeps the pause; the resume ends the hold of what was filed under it
    assert_eq!(clear(&common, &[]), ["468 T2", "470 T86"]);
    assert!(paused(&common).is_some());
    hold_filed(&common, "470 T87", "t2").unwrap();
    assert_eq!(
        resume(&common).unwrap().unwrap().reason,
        "the GM stopped the run"
    );
    assert_eq!(paused(&common), None);
    assert_eq!((read(&common).len(), recorded(&common).len()), (0, 1));
    assert_eq!(clear(&common, &[]), ["470 T87"]);
    assert!(!path(&common).exists());
    // a pause with no reason, or a damaged file, is none
    std::fs::write(path(&common), r#"{"tasks": [], "paused": {"utc": "t"}}"#).unwrap();
    assert_eq!(paused(&common), None);
    std::fs::write(path(&common), "{not json").unwrap();
    assert_eq!(paused(&common), None);
    // a pause that cannot be written is said, and a filing under one that cannot be held is too
    std::fs::remove_file(path(&common)).unwrap();
    pause(&common, "the GM stopped the run", "t").unwrap();
    set(&common, &parse("468 T2").unwrap(), "the GM's go", "t").unwrap();
    // the scratch file a write goes through blocked by a directory: the file read, its rewrite fails
    std::fs::create_dir_all(scratch(&common).join("x")).unwrap();
    assert!(paused(&common).is_some());
    assert!(hold_filed(&common, "470 T88", "t").is_err());
    assert!(resume(&common).is_err());
    std::fs::remove_dir_all(scratch(&common)).unwrap();
    std::fs::remove_file(path(&common)).unwrap();
    std::fs::create_dir_all(path(&common).join("x")).unwrap();
    assert!(pause(&common, "the GM stopped the run", "t").is_err());
}

// The hold on filing stands beside the pause and the hold and is lifted alone; while it stands a task filed is held as it is filed
// with its reason, the pool not paused; a pause over it gives the pause's reason; a damaged one is none.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn the_hold_on_filing_holds_each_filing_while_handouts_run() {
    let dir = TempDir::new("pool-hold-filings");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(filings(&common), None);
    assert_eq!(filings_off(&common).unwrap(), None);
    set(&common, &parse("468 T2").unwrap(), "the GM's go", "t0").unwrap();
    filings_on(
        &common,
        "the GM decides each filing",
        "2026-12-04T09:00:00Z",
    )
    .unwrap();
    let f = filings(&common).unwrap();
    assert_eq!(
        (f.reason.as_str(), f.utc.as_str()),
        ("the GM decides each filing", "2026-12-04T09:00:00Z")
    );
    // the pool is not paused: handouts run
    assert_eq!(paused(&common), None);
    let line = hold_filed(&common, "470 T86", "t1").unwrap().unwrap();
    assert!(line.contains("470 T86 held as it is filed"), "{line}");
    assert!(line.contains("FILINGS=off"), "{line}");
    assert!(line.contains("TASKS=\"470 T86\""), "{line}");
    assert_eq!(
        holding(&read(&common), "470 T86").unwrap().reason,
        format!("{FILED_ON} - the GM decides each filing")
    );
    // a pause over it: the pause's reason; its resume keeps the hold on filing
    pause(&common, "the GM stopped the run", "t2").unwrap();
    hold_filed(&common, "470 T87", "t2").unwrap();
    assert_eq!(
        holding(&read(&common), "470 T87").unwrap().reason,
        format!("{FILED} - the GM stopped the run")
    );
    resume(&common).unwrap();
    assert!(filings(&common).is_some());
    // lifting every task keeps it; lifting it keeps the tasks
    assert_eq!(clear(&common, &[]).len(), 3);
    assert!(filings(&common).is_some());
    hold_filed(&common, "470 T88", "t3").unwrap();
    assert_eq!(
        filings_off(&common).unwrap().unwrap().reason,
        "the GM decides each filing"
    );
    assert_eq!(filings(&common), None);
    assert_eq!(hold_filed(&common, "470 T89", "t4").unwrap(), None);
    assert_eq!(clear(&common, &[]), ["470 T88"]);
    assert!(!path(&common).exists());
    // one with no reason, or a damaged file, is none
    std::fs::write(
        path(&common),
        r#"{"tasks": [], "hold_filings": {"utc": "t"}}"#,
    )
    .unwrap();
    assert_eq!(filings(&common), None);
    std::fs::write(path(&common), "{not json").unwrap();
    assert_eq!(filings(&common), None);
    std::fs::remove_file(path(&common)).unwrap();
    std::fs::create_dir_all(path(&common).join("x")).unwrap();
    assert!(filings_on(&common, "the GM decides each filing", "t").is_err());
    std::fs::remove_dir_all(path(&common)).unwrap();
    filings_on(&common, "the GM decides each filing", "t").unwrap();
    set(&common, &parse("468 T2").unwrap(), "the GM's go", "t").unwrap();
    // the scratch file a write goes through blocked by a directory: the file read, its rewrite fails
    std::fs::create_dir_all(scratch(&common).join("x")).unwrap();
    assert!(filings_off(&common).is_err());
    assert!(hold_filed(&common, "470 T90", "t").is_err());
}

// An entry carrying a `"state"` is an old `SCHED_OK` pass: it holds nothing, and the next write drops it.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_remembered_sched_ok_holds_nothing_and_the_next_write_drops_it() {
    let dir = karo_os::tempdir::TempDir::new("pool-hold-remembered");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::write(
        path(&common),
        r#"{"tasks": [{"name": "468 T228", "reason": "SCHED_OK: 468 T228 waits", "utc": "u", "state": "cmd"}, {"name": "470 T1", "reason": "the GM's go", "utc": "t"}]}"#,
    )
    .unwrap();
    let held = read(&common);
    assert_eq!(held.len(), 1);
    assert!(holding(&held, "468 T228").is_none());
    set(&common, &parse("470 T2").unwrap(), "the GM's go", "t").unwrap();
    let text = std::fs::read_to_string(path(&common)).unwrap();
    let dropped = !text.contains("468 T228") && !text.contains("state");
    assert!(dropped, "{text}");
}

// A soft cap's pause stands while its account's cap is at or under the figure it was made at, and stands no more - for every reader
// - once the cap is raised above it; the lift takes it out of the file and says so once, the tasks held and the hold on filing
// kept. A pause made with a reason alone never lifts itself, whatever the cap; nor does any with no cap's directory.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn a_soft_cap_pause_lifts_itself_once_the_cap_passes_its_usage() {
    let dir = TempDir::new("pool-hold-soft-cap");
    let common = dir.join("git");
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::create_dir_all(&caps).unwrap();
    let cap = |n: f64| {
        let v = serde_json::json!({"acct": {"cap": n, "name": "Eli"}});
        std::fs::write(caps.join("caps.json"), v.to_string()).unwrap();
    };
    set(&common, &parse("477 T1").unwrap(), "the GM's go", "t0").unwrap();
    filings_on(&common, "the GM's run", "t0").unwrap();
    let z = Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: "2026-12-10T00:18:39Z".to_owned(),
        soft_cap: Some(soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
            resets: None,
        }),
    };
    pause_as(&common, &z).unwrap();
    // kept whole through another write of the file
    set(&common, &parse("477 T2").unwrap(), "the GM's go", "t0").unwrap();
    let mut said = 0;
    for (now, stands) in [(60.0, true), (61.0, true), (85.0, false)] {
        cap(now);
        let standing = paused_in(&common, Some(&caps));
        assert_eq!(standing.as_ref(), stands.then_some(&z), "cap {now}");
        if let Some(line) = lift_raised(&common, Some(&caps)).unwrap() {
            said += 1;
            let says = "the weekly soft cap's pause lifted (the cap now 85%); handouts resume";
            assert!(line.contains(says), "{line}");
        }
    }
    assert_eq!(said, 1);
    // taken out of the file, said once; the rest kept
    assert_eq!(lift_raised(&common, Some(&caps)).unwrap(), None);
    assert_eq!(paused_in(&common, None), None);
    assert_eq!(read(&common).len(), 2);
    assert!(filings(&common).is_some());
    // an account caps.json names none of is under the hook's default cap
    let other = Pause {
        soft_cap: Some(soft_cap::SoftCap {
            account: "unnamed".to_owned(),
            usage: 89.0,
            cap: 89.0,
            resets: None,
        }),
        ..z.clone()
    };
    pause_as(&common, &other).unwrap();
    assert_eq!(paused_in(&common, Some(&caps)), None);
    assert_eq!(paused_in(&common, None), Some(other));
    // its week reset: it stands no more whatever the cap, said once; before the reset it stands
    let dated = Pause {
        soft_cap: Some(soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 99.0,
            cap: 60.0,
            resets: Some(1000.0),
        }),
        ..z.clone()
    };
    pause_as(&common, &dated).unwrap();
    assert_eq!(paused_at(&common, Some(&caps), 999.0), Some(dated));
    assert_eq!(paused_in(&common, Some(&caps)), None);
    let line = lift_raised(&common, Some(&caps)).unwrap().unwrap();
    let says = "the weekly soft cap's pause lifted (the account's week has reset); handouts resume";
    assert!(line.contains(says), "{line}");
    assert_eq!(lift_raised(&common, Some(&caps)).unwrap(), None);
    // a pause made with a reason alone never lifts itself
    pause(&common, "the GM stopped the run", "t").unwrap();
    cap(99.0);
    assert!(paused_in(&common, Some(&caps)).is_some());
    assert_eq!(lift_raised(&common, Some(&caps)).unwrap(), None);
    assert!(paused(&common).is_some());
    resume(&common).unwrap();
    assert_eq!(lift_raised(&common, Some(&caps)).unwrap(), None);
    // unwritable: the lift's error said, the pause still lifted for every reader
    pause_as(&common, &z).unwrap();
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    assert!(lift_raised(&common, Some(&caps)).is_err());
    assert_eq!(paused_in(&common, Some(&caps)), None);
}

// A session's reading - its account, name and 7-day figure - none where it has no file, no figure, no account or its week has
// reset; the cap's directory from `USAGE_CAP_DIR`, else the home's; a percentage said as the hook says it.
#[test]
fn a_session_s_usage_reading_is_read_as_the_hook_reads_it() {
    fn env(k: &'static str, v: &'static str) -> impl Fn(&str) -> Option<String> {
        move |n: &str| (n == k).then(|| v.to_owned())
    }
    let dir = TempDir::new("pool-hold-reading");
    let latest = |sid: &str, v: &serde_json::Value| {
        std::fs::write(dir.join(format!("latest-{sid}.json")), v.to_string()).unwrap();
    };
    let acct = serde_json::json!({"uuid": "u", "name": "Julie"});
    latest(
        "s_1",
        &serde_json::json!({"seven_day": 79, "seven_day_resets_at": 100.0, "account": acct}),
    );
    let r = soft_cap::reading(&dir, "s/1", 50.0).unwrap();
    assert_eq!(
        (r.account.as_str(), r.name.as_str(), r.usage),
        ("u", "Julie", 79.0)
    );
    assert_eq!(soft_cap::reading(&dir, "s/1", 101.0), None);
    assert_eq!(soft_cap::reading(&dir, "none", 50.0), None);
    latest("x", &serde_json::json!({"seven_day": 79}));
    assert_eq!(soft_cap::reading(&dir, "x", 50.0), None);
    latest(
        "y",
        &serde_json::json!({"seven_day": 79, "account": {"uuid": "u"}}),
    );
    assert_eq!(soft_cap::reading(&dir, "y", 50.0).unwrap().name, "");
    assert_eq!(
        soft_cap::cap_dir(&env("USAGE_CAP_DIR", "/c")),
        Some("/c".into())
    );
    assert_eq!(
        soft_cap::cap_dir(&env("HOME", "/h")),
        Some("/h/.claude/usage-cap".into())
    );
    assert_eq!(soft_cap::cap_dir(&env("HOME", "")), None);
    assert_eq!(
        (soft_cap::pct(60.0), soft_cap::pct(61.5)),
        ("60".to_owned(), "61.5".to_owned())
    );
}

// A hold until a time stands till then, says when it lifts itself, and holds nothing past it, a write keeping it for the
// ranking to drop and say; a task held again with no time stands until it is lifted.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_until_a_time_lifts_itself() {
    let common = TempDir::new("pool-hold-until");
    let names = |t: &str| parse(t).unwrap();
    let far = karo_records::features::waits::time("2999-01-01T00:00Z");
    set_until(&common, &names("501 T24"), ("days of samples", "t"), far).unwrap();
    set_until(
        &common,
        &names("501 T40"),
        ("a day each side", "t"),
        Some(1),
    )
    .unwrap();
    let held = read(&common);
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!((held[0].name.as_str(), held[0].until), ("501 T24", far));
    assert_eq!(
        held[0].said("held", " TASKS=\"501 T24\""),
        "held until 2999-01-01T00:00:00Z, make pool-hold (days of samples; it lifts itself then, make pool-hold CLEAR=1 TASKS=\"501 T24\" before)"
    );
    let text = || std::fs::read_to_string(path(&common)).unwrap();
    assert!(text().contains("501 T40"), "{}", text());
    set(&common, &names("501 T24"), "the GM's go", "t").unwrap();
    assert!(text().contains("501 T40") && read(&common).len() == 1);
    assert_eq!(
        read(&common)[0].said("held", ""),
        "held, make pool-hold (the GM's go; make pool-hold CLEAR=1 lifts it)"
    );
}
