use std::cell::RefCell;
use std::path::Path;

use l7r_lane_facts::watch_filing::{waiting, Filing};
use l7r_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::take::{counted, take, World, DAMAGE, DONE};
use super::*;
use crate::checks::tests::{git, put, repo};

const AT: &str = "docs/process/SOME_RULE/ident.json";
const RECORDS: &str = "docs/process/SOME_RULE/measurements/looks.jsonl";
const EVENT: &str = r#"{"kind": "event", "case": "a case"}"#;
const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";
pub(super) const HOUR: f64 = 3_600.0;
// 2026-12-01T00:00:00Z
pub(super) const T0: f64 = 1_796_083_200.0;

fn figure(line: f64) -> Value {
    json!({"target": "count SINCE={start}", "figure": "N ([0-9.]+)", "above": line, "before": 5, "ongoing": true})
}

pub(super) fn trigger(task: &str) -> Value {
    json!({"kind": "looks", "task": task, "rule": "one", "figures": {
        "works": figure(3.0),
        "unbroken": {"by_hand": "the session reads the log"},
        "used": {"target": "uses", "figure": "N ([0-9.]+)", "below": 2}}})
}

// A repository whose `develop` was promoted at T0 with the triggers `all`, `staging` beside it.
pub(super) fn world(tag: &str, all: &[Value]) -> TempDir {
    let dir = repo(tag);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "before"]);
    let list: Vec<String> = std::iter::once(EVENT.to_owned())
        .chain(all.iter().map(Value::to_string))
        .collect();
    put(
        &dir,
        AT,
        &format!(
            "{{\n  \"label\": \"RULED\",\n  \"triggers\": [\n    {}\n  ]\n}}\n",
            list.join(",\n    ")
        ),
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the change"]);
    let old = git(&dir, &["rev-parse", "HEAD~1"]);
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["update-ref", STAGING, "HEAD"]);
    git(&dir, &["update-ref", DEVELOP, "HEAD"]);
    let lines = format!(
        "{{\"utc\":\"2026-11-30T00:00:00Z\",\"event\":\"promoted\",\"develop\":\"{}\"}}\n{{\"utc\":\"2026-12-01T00:00:00Z\",\"event\":\"promoted\",\"develop\":\"{}\"}}\n",
        old.trim(), tip.trim()
    );
    let lane = l7r_text::names::lane_dir(&dir.join(".git"));
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(lane.join(l7r_text::names::LANE_LOG), lines).unwrap();
    dir
}

// The looks taken at `hours` past the start, `works` printing `n` and the use count 1.
pub(super) fn at(dir: &Path, hours: f64, n: &str) -> Result<String, String> {
    let filed = |sha: &str| {
        git(dir, &["update-ref", STAGING, sha]);
        Ok(())
    };
    at_by(dir, hours, n, &filed)
}

fn at_by(
    dir: &Path,
    hours: f64,
    n: &str,
    file: &dyn Fn(&str) -> Result<(), String>,
) -> Result<String, String> {
    let common = dir.join(".git");
    let run = |target: &str| {
        Some(if target == "uses" {
            "N 1".to_owned()
        } else {
            n.to_owned()
        })
    };
    let now = T0 + hours * HOUR;
    take(&World {
        tree: dir,
        common: &common,
        now,
        before: Some(now - 2.0 * HOUR),
        run: &run,
        file,
    })
}

pub(super) fn records(dir: &Path) -> Vec<Value> {
    let text = l7r_gate_core::checks::git_text(dir, &["show", &format!("{STAGING}:{RECORDS}")]);
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn filed(dir: &Path) -> Vec<Filing> {
    waiting(&dir.join(".git"))
}

// Would catch a look taken at the ninth task or before its hour, one that waits for tasks past its latest time, and an earlier look taken
// late in place of the one now due.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_look_waits_for_its_count_and_its_time_and_never_past_the_latest() {
    let (day, week) = (24.0 * HOUR, 168.0 * HOUR);
    for (last, tasks, gone, want) in [
        (0, 9, HOUR, None),
        (0, 10, HOUR - 1.0, None),
        (0, 10, HOUR, Some(1)),
        (0, 0, 3.0 * HOUR, Some(1)),
        (1, 99, day, None),
        (1, 100, day, Some(2)),
        (0, 0, 3.0 * week, Some(3)),
        (2, 1_000, week, Some(3)),
        (3, 9_999, 9.0 * week, None),
    ] {
        assert_eq!(next(last, tasks, gone), want, "{last} {tasks} {gone}");
    }
}

// Would catch ongoing damage called at any miss, a line of none that lets a miss by, and a use count judged before its look.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_stands_by_its_line_its_mark_and_its_look() {
    let of = |f: Value, x: f64| stands("works", &f, 1, Some(x));
    let over = |line: f64, on: bool| json!({"target": "t", "above": line, "ongoing": on});
    let under = json!({"target": "t", "below": 10, "ongoing": true});
    assert_eq!(of(over(3.0, true), 3.0), Stands::Good);
    assert_eq!(of(over(3.0, true), 5.9), Stands::Missed);
    assert_eq!(of(over(3.0, true), 6.0), Stands::Damage);
    assert_eq!(of(over(3.0, false), 60.0), Stands::Missed);
    assert_eq!(of(over(0.0, true), 0.0), Stands::Good);
    assert_eq!(of(over(0.0, true), 1.0), Stands::Damage);
    assert_eq!(of(under.clone(), 6.0), Stands::Missed);
    assert_eq!(of(under.clone(), 5.0), Stands::Damage);
    assert_eq!(of(json!({"target": "t"}), 5.0), Stands::Good);
    assert_eq!(stands("works", &under, 1, None), Stands::Unread);
    assert_eq!(stands("used", &under, 2, None), Stands::Unjudged);
    assert_eq!(stands("used", &under, 3, Some(9.0)), Stands::Missed);
    let soon = json!({"target": "t", "below": 10, "by": 1});
    assert_eq!(stands("used", &soon, 1, Some(9.0)), Stands::Missed);
    assert_eq!(
        stands("works", &json!({"by_hand": "x"}), 1, None),
        Stands::Unjudged
    );
}

// Would catch a trigger that could never come due let into the tree: no task, no rule, a figure with no number or two lines.
// Asserts DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed.
#[test]
fn a_malformed_trigger_says_what_it_wants() {
    assert_eq!(form(&trigger("T1"), false), None);
    assert!(form(&trigger("T1"), true).unwrap().contains("another kind"));
    let broken = |path: &str, v: Value| {
        let mut t = trigger("T1");
        *t.pointer_mut(path).unwrap() = v;
        form(&t, false).unwrap_or_default()
    };
    assert!(broken("/task", json!("")).starts_with("task:"));
    assert!(broken("/rule", json!("SOME_RULE.one")).starts_with("task:"));
    assert!(broken("/figures/works/figure", json!("N [0-9]")).starts_with("figures.works"));
    assert!(broken("/figures/works/above", json!(null)).starts_with("figures.works"));
    assert!(broken("/figures/unbroken", json!({})).starts_with("figures.unbroken"));
    assert!(broken("/figures/used", json!({"by_hand": "x", "by": 4})).starts_with("figures.used"));
    let mut t = trigger("T1");
    t["landed"] = json!("soon");
    assert!(form(&t, false).unwrap().starts_with("landed:"));
}

// Would catch a cut that takes a neighbor's bytes or leaves a comma that breaks the file.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_trigger_is_cut_out_and_the_rest_stays() {
    let t = trigger("T1").to_string();
    let gone = |text: &str| without(text, "T1", "one");
    assert_eq!(
        gone(&format!("{{\"a\": [\n {EVENT},\n {t}\n]}}")).unwrap(),
        format!("{{\"a\": [\n {EVENT}\n]}}")
    );
    assert_eq!(
        gone(&format!("{{\"a\": [{t}, {EVENT}]}}")).unwrap(),
        format!("{{\"a\": [{EVENT}]}}")
    );
    assert_eq!(gone(&format!("{{\"a\": [{EVENT}]}}")), None);
}

// Would catch the share of past cases that a change was to catch lost between its trigger and its looks, so that nobody sets one against the other.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_look_holds_the_share_of_past_cases_beside_its_figures() {
    let mut one = trigger("T1");
    one["past_cases"] = json!("caught 4 of 5, stopped 0 of 2");
    let dir = world("looks-past", &[one]);
    at(&dir, 3.0, "N 4").unwrap();
    assert_eq!(
        records(&dir)[0]["past_cases"],
        "caught 4 of 5, stopped 0 of 2"
    );
    let note = &filed(&dir)[0].note;
    let says = "it was 5; of past cases it was to have caught 4 of 5, stopped 0 of 2";
    assert!(note.contains(says), "{note}");
}

// Would catch a look missed, taken twice or not recorded, a miss with no task, and a trigger left standing after its last look.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_change_goes_through_its_three_looks() {
    let dir = world("looks-three", &[trigger("T1")]);
    assert!(at(&dir, 2.0, "N 1")
        .unwrap()
        .contains("1 trigger(s) stand: 0 look(s) taken, 1 not due"));
    assert!(at(&dir, 3.0, "N 1")
        .unwrap()
        .contains("T1 look 1: works 1.0 (good)"));
    assert!(at(&dir, 4.0, "N 1").unwrap().contains("0 look(s) taken"));
    assert!(filed(&dir).is_empty());
    at(&dir, 72.0, "N 4").unwrap();
    let second = filed(&dir);
    assert_eq!(
        (second.len(), second[0].rule.as_str(), second[0].place()),
        (1, "changes SOME_RULE.one", "no")
    );
    assert!(second[0].note.contains("is 4.0, above 3.0 its line (`make count SINCE=2026-12-01T00:00:00Z`); before the change it was 5"), "{}", second[0].note);
    at(&dir, 504.0, "none").unwrap();
    assert!(filed(&dir)
        .iter()
        .any(|f| f.note.contains("gives no number")));
    assert!(filed(&dir).iter().any(|f| f.mark.ends_with(" used")));
    let all = records(&dir);
    assert_eq!(
        all.iter()
            .map(|r| r["look"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(
        (&all[0]["late_s"], &all[1]["late_s"]),
        (&json!(7_200.0), &json!(7_200.0))
    );
    let left = git(&dir, &["show", &format!("{STAGING}:{AT}")]);
    assert!(left.contains("a case") && !left.contains("looks"), "{left}");
    assert!(at(&dir, 600.0, "N 1")
        .unwrap()
        .starts_with("process-looks: 0 trigger(s)"));
    let count = counted(&dir).stdout;
    assert!(count.starts_with("TAKEN 3 LATE 3 SLOWEST "), "{count}");
}

// Would catch a look on record under its rule's full name taken again (17 were, on 2026-12-26), and a look taken twice that the count
// does not show.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_record_that_names_its_decision_already_is_that_look() {
    let dir = world("looks-full-name", &[trigger("T1")]);
    at(&dir, 3.0, "N 1").unwrap();
    let bare = records(&dir)[0].to_string();
    let named = bare.replace(r#""rule":"one""#, r#""rule":"SOME_RULE.one""#);
    assert_ne!(bare, named);
    let hold = |text: &str| {
        put(&dir, RECORDS, text);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", "its records"]);
        git(&dir, &["update-ref", STAGING, "HEAD"]);
    };
    hold(&format!("{named}\n"));
    assert!(at(&dir, 4.0, "N 1").unwrap().contains("0 look(s) taken"));
    assert!(counted(&dir).stdout.contains(" TWICE 0 "));
    hold(&format!("{named}\n{bare}\n"));
    let count = counted(&dir).stdout;
    assert!(count.starts_with("TAKEN 2 ") && count.contains(" TWICE 1 "));
}

// Would catch a run cut short that loses its look or its miss, and damage said again by the run that does it over.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_run_whose_filing_fails_is_done_over_whole() {
    let dir = world("looks-cut", &[trigger("T1"), trigger("T2")]);
    let tries = RefCell::new(Vec::new());
    let fails = |sha: &str| {
        tries.borrow_mut().push(sha.to_owned());
        Err("the swap was lost".to_owned())
    };
    assert_eq!(
        at_by(&dir, 3.0, "N 9", &fails),
        Err("the swap was lost".to_owned())
    );
    assert!(records(&dir).is_empty());
    at(&dir, 3.2, "N 9").unwrap();
    let all = records(&dir);
    assert_eq!(
        (tries.borrow().len(), all.len(), filed(&dir).len()),
        (1, 2, 2)
    );
    assert!(filed(&dir).iter().all(|f| f.first));
    // each names the other, which was to move the same figure
    assert_eq!(all[0]["figures"]["works"]["beside"], json!(["T2 (one)"]));
    assert!(filed(&dir)[0]
        .note
        .contains("by T2 (SOME_RULE.one) too, so neither is credited"));
    let damage = l7r_text::names::lane_dir(&dir.join(".git")).join(DAMAGE);
    assert_eq!(std::fs::read_to_string(damage).unwrap().lines().count(), 2);
}

// Would catch a hand fix looked at from the day its trigger was written, a long sleep's early looks lost without a word, and a commit
// nobody holds passed over in silence.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_change_that_landed_before_its_trigger_starts_where_it_landed() {
    let (mut by_hand, mut lost) = (trigger("a hand fix"), trigger("T9"));
    by_hand["landed"] = json!("placeholder");
    lost["landed"] = json!("1234567890");
    let dir = world("looks-hand", &[by_hand, lost]);
    let old = git(&dir, &["rev-parse", "HEAD~1"]);
    let text = std::fs::read_to_string(dir.join(AT))
        .unwrap()
        .replace("placeholder", old.trim());
    put(&dir, AT, &text);
    git(&dir, &["commit", "-qam", "its trigger"]);
    git(&dir, &["update-ref", STAGING, "HEAD"]);
    git(&dir, &["update-ref", DEVELOP, "HEAD"]);
    assert!(at(&dir, 480.0, "N 1")
        .unwrap_err()
        .contains("names a commit nobody holds: 1234567890"));
    let all = records(&dir);
    assert_eq!(
        (all.len(), &all[0]["start"], &all[0]["passed_over"]),
        (1, &json!("2026-11-30T00:00:00Z"), &json!([1, 2]))
    );
}

// Would catch the command run with no lock, a good end left unstamped and a listing that hides the trigger.
// Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
#[test]
fn the_command_stamps_its_end_and_the_listing_names_the_trigger() {
    let dir = world("looks-cli", &[]);
    let lane = l7r_text::names::lane_dir(&dir.join(".git"));
    let ask = |mode: &str| super::super::cli(&[mode.to_owned(), dir.display().to_string()]);
    let done = ask("--looks");
    assert_eq!(done.code, 0);
    assert!(done.stdout.starts_with("process-looks: 0 trigger(s)"));
    assert!(lane.join(DONE).exists());
    let held = l7r_os::tool::flock_within(&lane.join("looks.lock"), 0.0).unwrap();
    assert!(held.is_some() && ask("--looks").stdout.contains("another run"));
    drop(held);
    assert!(ask("--looks-count").stdout.starts_with("TAKEN 0 LATE 0"));
    let mut events = Vec::new();
    let read: super::super::Figure<'_> = &|_| None;
    let main = super::super::owed::Main::new(&dir);
    super::super::owed::due(
        &main,
        "SOME_RULE",
        &[trigger("T1")],
        "2026-12-01",
        Some(read),
        &mut Vec::new(),
        &mut events,
    );
    assert_eq!(
        events,
        ["looks: SOME_RULE: T1 (one), taken by make process-looks as they come due"]
    );
}
