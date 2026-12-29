// The pool's log read as holds, and a `Phase` line re-tasked by them.

use serde_json::{json, Value};

use super::{first, holder, holds, logs, of, retask, Hold};
use crate::measure::events::{get, or_s, ts, Event};

fn at(hm: &str) -> String {
    format!("2026-11-26T{hm}:00Z")
}

fn secs(hm: &str) -> f64 {
    ts(&at(hm)).unwrap()
}

fn row(hm: &str, event: &str, tree: &str, detail: &str) -> String {
    format!(
        "{}\n",
        json!({"utc": at(hm), "event": event, "tree": tree, "detail": detail})
    )
}

// A clone at `d/<name>` whose pool log holds `rows`.
fn clone_with(d: &std::path::Path, name: &str, rows: &[String]) -> std::path::PathBuf {
    let base = d.join(name);
    std::fs::create_dir_all(base.join(".git")).unwrap();
    std::fs::write(base.join(".git/builder-pool.log"), rows.concat()).unwrap();
    base
}

fn phase(tree: &str, hm: &str, task: &str, feature: &str) -> Event {
    let mut v = json!({"ev": "Phase", "clone": format!("/c/{tree}"), "t0": at(hm), "task": task});
    if !feature.is_empty() {
        v["feature"] = json!(feature);
    }
    v.as_object().unwrap().clone().into()
}

#[test]
fn a_holder_s_detail_splits_on_spaces_and_commas() {
    let own = |list: &[&str]| list.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        holder("451 T324,T345"),
        ("451".to_owned(), own(&["T324", "T345"]))
    );
    assert_eq!(holder("451 T309"), ("451".to_owned(), own(&["T309"])));
    assert_eq!(
        holder("451 T1, T2  T3"),
        ("451".to_owned(), own(&["T1", "T2", "T3"]))
    );
    assert_eq!(holder("free"), ("free".to_owned(), own(&[])));
    assert_eq!(holder(""), (String::new(), own(&[])));
    assert_eq!(first("451 T324,T345"), "451 T324");
    assert_eq!(first("451 T309"), "451 T309");
    assert_eq!(first("free"), "free");
    assert_eq!(first(""), "");
}

#[test]
fn the_log_is_read_as_holds_each_ended_by_its_release_or_the_next_handout() {
    let d = crate::checks::scratch("task-time-holds");
    let rows = [
        // an adopted tree that was held is a hold; one adopted free is none
        row("10:00", "adopt", "/c/a", "451 T1"),
        row("10:00", "adopt", "/c/b/", "free"),
        row("10:10", "release", "/c/a", "451 T1"),
        // a release of a tree nobody holds, a pin's row, a row with no time and a line that is no record change nothing
        row("10:11", "release", "/c/b", "451 T7"),
        row("10:12", "pin", "/c/a", "since abc"),
        format!(
            "{}\n",
            json!({"event": "take", "tree": "/c/a", "detail": "451 T8"})
        ),
        "not a record\n".to_owned(),
        row("10:20", "take", "/c/a", "451 T2,T3"),
        // handed on with no release between
        row("10:30", "take", "/c/a", "452 T4"),
        row("10:25", "take", "/c/b", "451 T5"),
        // a tree made for a task is that task's from its making
        row("10:40", "make", "/c/m", "451 T9"),
        // a tree freed by hand and put back is its holder's again
        row("10:41", "take", "/c/r", "451 T10"),
        row("10:45", "release", "/c/r", "451 T10"),
        row("10:45", "hand-release", "/c/r", "451 T10"),
        row("10:50", "rehold", "/c/r", "451 T10"),
    ];
    let one = clone_with(&d, "one", &rows);
    // a second clone's own log, and the first named again (a worktree's base): each log read once
    let two = clone_with(&d, "two", &[row("11:00", "take", "/c/z", "451 T6")]);
    // the checkout a report reads is of the develop branch layout: its registry names the coordinator's tree
    crate::layout_world::coordinator_of(&two);
    let hold = |from: &str, until: Option<&str>, tree: &str, feature: &str, tasks: &[&str]| Hold {
        from: secs(from),
        until: until.map_or(f64::INFINITY, secs),
        tree: tree.to_owned(),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
    };
    let want = vec![
        hold("10:00", Some("10:10"), "a", "451", &["T1"]),
        hold("10:20", Some("10:30"), "a", "451", &["T2", "T3"]),
        hold("10:30", None, "a", "452", &["T4"]),
        hold("10:25", None, "b", "451", &["T5"]),
        hold("10:40", None, "m", "451", &["T9"]),
        hold("10:41", Some("10:45"), "r", "451", &["T10"]),
        hold("10:50", None, "r", "451", &["T10"]),
        hold("11:00", None, "z", "451", &["T6"]),
    ];
    assert_eq!(holds(&[one.clone(), two, one, d.join("none")]), want);
    // the trees a report reads: its root, and every clone beside it
    assert_eq!(of(&d.join("two")), want[7..]);
}

#[test]
fn a_phase_line_takes_its_tree_s_holder_s_first_task_and_keeps_its_own_elsewhere() {
    let d = crate::checks::scratch("task-time-retask");
    let rows = [
        row("10:00", "take", "/c/a", "451 T1"),
        row("10:10", "release", "/c/a", "451 T1"),
        row("10:20", "take", "/c/a", "451 T2,T3"),
    ];
    let held = holds(&[clone_with(&d, "one", &rows)]);
    let mut lines: Vec<Event> = vec![
        // held by T1: the stale task goes
        phase("a", "10:05", "T9", "451-x"),
        // nobody held it: its own task stands
        phase("a", "10:15", "T9", "451-x"),
        // before the log's first row, and a tree the log does not know
        phase("a", "09:00", "T9", "451-x"),
        phase("q", "10:05", "T9", "451-x"),
        // a bundle: the stale task goes to its first, its second member's own line stands
        phase("a", "10:25", "T9", "451-x"),
        phase("a", "10:26", "T3", "451-x"),
        // filed under a feature the holder was not held for, by its tag and by `home`
        phase("a", "10:27", "T9", "4510-y"),
        phase("a", "10:28", "T9", ""),
        // the holder's feature by its number alone
        phase("a", "10:29", "T9", "451"),
        // a line with no task and one with no start
        phase("a", "10:29", "", "451-x"),
        json!({"ev": "Phase", "clone": "/c/a", "task": "T9", "feature": "451-x"})
            .as_object()
            .unwrap()
            .clone()
            .into(),
        // never a line that is no phase
        json!({"ev": "BgEnd", "clone": "/c/a", "t0": at("10:25"), "task": "T9", "feature": "451-x"})
            .as_object()
            .unwrap()
            .clone()
            .into(),
    ];
    retask(&mut lines, &held, "900-z");
    let tasks: Vec<String> = lines.iter().map(|e| or_s(e, "task")).collect();
    assert_eq!(
        tasks,
        ["T1", "T9", "T9", "T9", "T2", "T3", "T9", "T9", "T2", "T2", "T9", "T9"]
    );
    // `home` is the feature of a line that carries none
    let mut bare = vec![phase("a", "10:25", "T9", "")];
    retask(&mut bare, &held, "451-x");
    assert_eq!(bare[0].get("task"), Some(Value::String("T2".to_owned())));
    // a held line names its holder's tasks for the tie, and one filed under no feature is the holder's
    assert_eq!(bare[0].get("held_for"), Some(json!(["T2", "T3"])));
    let mut unfiled = vec![
        phase("a", "10:25", "", "_unassigned"),
        phase("a", "10:15", "", "_unassigned"),
    ];
    retask(&mut unfiled, &held, "");
    let got: Vec<(String, bool)> = unfiled
        .iter()
        .map(|e| (or_s(e, "task"), e.get("held_for").is_some()))
        .collect();
    assert_eq!(got, [("T2".to_owned(), true), (String::new(), false)]);
}

#[test]
fn each_tree_s_lines_take_that_tree_s_latest_hold_among_others_interleaved() {
    // another tree's holds stand between, and two holds of one tree are open at once (a second take with no release): the later
    // written wins
    let d = crate::checks::scratch("task-time-retask-trees");
    let rows = [
        row("10:00", "take", "/c/a", "451 T1"),
        row("10:01", "take", "/c/b", "451 T5"),
        row("10:02", "take", "/c/a", "452 T7"),
        row("10:03", "release", "/c/b", "451 T5"),
    ];
    let mut held = holds(&[clone_with(&d, "one", &rows)]);
    // a hold of `a` for 451 still open beside 452's (a log of two clones read together), written after it
    held.push(held[0].clone());
    held[3].from = secs("10:02");
    held[3].until = f64::INFINITY;
    let mut lines = vec![
        phase("a", "10:04", "T9", "451-x"),
        phase("a", "10:04", "T9", "452-y"),
        phase("b", "10:02", "T9", "451-x"),
        phase("b", "10:04", "T9", "451-x"),
        phase("a", "10:04", "T9", "45"),
    ];
    retask(&mut lines, &held, "");
    let tasks: Vec<String> = lines.iter().map(|e| or_s(e, "task")).collect();
    assert_eq!(tasks, ["T1", "T7", "T5", "T9", "T9"]);
}

#[test]
fn a_task_qualified_by_its_own_feature_s_number_is_read_as_its_plain_id() {
    // a fix-up batch's tree is held as `464 464:T48,464:T18,461:T189`, and its lines carry `464:T48`, a key no landed task has:
    // it is read as `T48` under 464, and another number's task is kept as it is
    let d = crate::checks::scratch("task-time-retask-own");
    let rows = [row("10:00", "take", "/c/f", "464 464:T48,464:T18,461:T189")];
    let held = holds(&[clone_with(&d, "one", &rows)]);
    let mut lines = vec![
        phase("f", "10:01", "T1", "464-x"),
        phase("f", "10:01", "464:T18", "464-x"),
        phase("f", "10:01", "T18", "464-x"),
        phase("g", "10:01", "464:T51", "464-x"),
        phase("g", "10:01", "461:T189", "464-x"),
        phase("g", "10:01", "4x:T1", "464-x"),
        phase("g", "10:01", "464:T51", ""),
    ];
    lines.push(
        json!({"ev": "PreToolUse", "task": "473:T03", "feature": "473-y"})
            .as_object()
            .unwrap()
            .clone()
            .into(),
    );
    retask(&mut lines, &held, "_unassigned");
    let tasks: Vec<String> = lines.iter().map(|e| or_s(e, "task")).collect();
    assert_eq!(
        tasks,
        ["T48", "T18", "T18", "T51", "461:T189", "4x:T1", "464:T51", "T03"]
    );
    assert_eq!(
        get(&lines[0], "held_for"),
        json!(["T48", "T18", "461:T189"])
    );
}

// Red if what a hand-in was built on were kept (46 MB of a pool log's 50), or any other word of the log lost.
#[test]
fn a_pool_log_is_read_without_what_a_hand_in_was_built_on() {
    let d = karo_os::tempdir::TempDir::new("held-unread");
    let done = "{\"utc\":\"u\",\"event\":\"done\",\"built_on\":[\"a\",\"b\"],\"commit\":\"c\"}\n";
    let take = row("10:00", "take", "/c/b1", "451 T1");
    let base = clone_with(
        &d,
        "x",
        &[done.to_owned(), take.clone(), "no JSON".to_owned()],
    );
    let said = format!("{{\"utc\":\"u\",\"event\":\"done\",\"commit\":\"c\"}}\n{take}no JSON");
    assert_eq!(logs(&[base, d.join("none")]), [said, String::new()]);
}
