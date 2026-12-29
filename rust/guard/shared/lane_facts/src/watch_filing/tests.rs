// What the watchdog leaves to be filed waits, whole, until it is filed.

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{waiting, Filing};

fn one(key: &str, note: &str) -> Filing {
    Filing {
        key: key.to_owned(),
        mark: "slow-hook a-hooks/part".to_owned(),
        hook: "a-hooks/part".to_owned(),
        title: "a title".to_owned(),
        note: note.to_owned(),
        asks: "Find it.".to_owned(),
        benefit: "1.0 min/day, counted".to_owned(),
        ..Filing::default()
    }
}

// Would catch a filing kept once it is filed, a file that does not read taken for one, and newer figures dropped with the older ones that
// were filed.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn each_filing_waits_until_it_is_filed_and_newer_figures_stay() {
    let d = TempDir::new("watch-filing");
    assert_eq!(waiting(&d), []);
    let (a, b) = (
        one("Stop a-hooks/part 1", "3 runs"),
        one("Stop b", "4 runs"),
    );
    b.keep(&d).unwrap();
    a.keep(&d).unwrap();
    let torn = a.section(&d).with_file_name("0.json");
    std::fs::write(&torn, "{\"key\": \"no more\"}").unwrap();
    std::fs::write(torn.with_file_name("1.json"), "torn").unwrap();
    std::fs::write(a.section(&d), "its text").unwrap();
    assert_eq!(waiting(&d), [a.clone(), b.clone()]);
    let newer = one("Stop a-hooks/part 1", "9 runs");
    newer.keep(&d).unwrap();
    a.done(&d);
    assert!(!a.section(&d).exists());
    assert_eq!(waiting(&d), [newer.clone(), b.clone()]);
    newer.done(&d);
    b.done(&d);
    assert_eq!(waiting(&d), []);
    // the lane's directory cannot be made
    std::fs::write(d.join("file"), "").unwrap();
    assert!(a.keep(&d.join("file")).is_err());
}

// Would catch a task that its own mark does not find again, and a filing that comes back from its JSON another.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_s_task_carries_its_mark_and_its_figures() {
    let a = one("k", "slow in 3 of 9");
    assert_eq!(Filing::of(&a.json()), Some(a.clone()));
    assert_eq!(Filing::of(&json!({"key": "k"})), None);
    let text = a.text();
    let opens = text.starts_with("---\nwatch: slow-hook a-hooks/part\n---\n\n### {T} (");
    let ends = text.ends_with("\n\nslow in 3 of 9.\n\nFind it.\n");
    assert!(opens && ends, "{text}");
    let kind = |f: &Filing| f.answers().into_iter().find(|(k, _)| *k == "TASK_KIND");
    assert_eq!(kind(&a).unwrap().1, "speed/tooling");
    let build = Filing {
        hook: String::new(),
        benefit: String::new(),
        ..a.clone()
    };
    assert_eq!(kind(&build).unwrap().1, "local/tooling");
    let tail = |f: &Filing| f.answers().into_iter().rev().take(2).collect::<Vec<_>>();
    // a filing that names no rule says so, for its builder to settle
    let unsettled = ("TASK_RULE", "unsettled".to_owned());
    let (of_a, of_build) = (tail(&a), tail(&build));
    assert_eq!([&of_a[0], &of_build[0]], [&unsettled; 2]);
    assert_eq!(
        (of_a[1].0, of_build[1].0),
        ("TASK_BENEFIT", "TASK_DOCS_MINUTES")
    );
}

// Would catch a filing that loses the rule its task changes or its place in the queue, and one kept before these were asked dropped.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_may_name_its_rule_and_go_first() {
    let own = Filing {
        rule: "changes A.one".to_owned(),
        first: true,
        saves_tokens: true,
        hook: String::new(),
        ..one("k", "n")
    };
    assert_eq!(Filing::of(&own.json()), Some(own.clone()));
    let said = own.answers();
    assert!(said.contains(&("TASK_RULE", "changes A.one".to_owned())));
    assert!(said.contains(&("TASK_PRIORITY", "first".to_owned())));
    // Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
    assert!(said.contains(&("TASK_TYPE", "Lane, Token-efficiency".to_owned())));
    let mut old = one("k", "n").json();
    old.as_object_mut()
        .unwrap()
        .retain(|k, _| !["rule", "first", "saves_tokens"].contains(&k.as_str()));
    assert_eq!(Filing::of(&old), Some(one("k", "n")));
    assert_eq!(one("k", "n").place(), "no");
}

// Would catch the time a finding was first kept moved on by newer figures, one left behind by a filing for the next finding of its key, and
// a time made up for one kept before it was written down.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_finding_holds_the_time_it_was_first_kept() {
    let d = TempDir::new("watch-filing-kept");
    let a = one("k", "3 runs");
    assert_eq!(a.first_kept(&d), None);
    a.keep(&d).unwrap();
    assert!(a.first_kept(&d).unwrap() > 1_700_000_000);
    let file = a.section(&d).with_extension("json");
    let mut held = a.json();
    held["kept"] = 5.into();
    std::fs::write(&file, held.to_string()).unwrap();
    one("k", "9 runs").keep(&d).unwrap();
    assert_eq!(a.first_kept(&d), Some(5));
    std::fs::write(&file, a.json().to_string()).unwrap();
    assert_eq!(a.first_kept(&d), None);
    a.done(&d);
    assert_eq!(a.first_kept(&d), None);
}
