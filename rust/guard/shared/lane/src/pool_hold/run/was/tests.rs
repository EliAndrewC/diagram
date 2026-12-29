// Each change of the priority's list, the standing one or the run list's own, leaves the list before it in the pool's log; a write
// that changes no name leaves none, and a list whose names cannot be logged is not changed.

use serde_json::{json, Value};

use super::super::*;
use super::EVENT;
use karo_text::names::POOL_LOG;

fn world(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(&format!("priority-was-{tag}"));
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    (dir, common)
}

fn own(names: &[&str]) -> Vec<String> {
    names.iter().map(|&n| n.to_owned()).collect()
}

// Each line of the log as its list, its names and those that joined.
fn lines(common: &Path) -> Vec<Value> {
    std::fs::read_to_string(common.join(POOL_LOG))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .inspect(|l| assert_eq!(l["event"], EVENT))
        .map(|l| json!([l["list"], l["was"], l["joined"]]))
        .collect()
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn each_change_of_the_standing_list_logs_the_list_before_it() {
    let (_d, common) = world("standing");
    write_priority(&common, &own(&["477 T1", "477 T2"]), "u1").unwrap();
    // the same names again change nothing
    write_priority(&common, &own(&["477 T1", "477 T2"]), "u2").unwrap();
    beside(&common, "477 T9", &own(&["477 T1"]), "u3").unwrap();
    last(&common, "477 T5", "u4").unwrap();
    let left = |n: &str| (n != "477 T2").then(|| n.to_owned());
    turned(&common, &left, "u5").unwrap();
    write_priority(&common, &[], "u6").unwrap();
    // none stands: nothing to end
    write_priority(&common, &[], "u7").unwrap();
    let want = [
        json!(["standing", [], []]),
        json!(["standing", ["477 T1", "477 T2"], []]),
        json!(["standing", ["477 T1", "477 T9", "477 T2"], ["477 T9"]]),
        json!([
            "standing",
            ["477 T1", "477 T9", "477 T2", "477 T5"],
            ["477 T9"]
        ]),
        json!(["standing", ["477 T1", "477 T9", "477 T5"], ["477 T9"]]),
    ];
    assert_eq!(lines(&common), want);
    let log = std::fs::read_to_string(common.join(POOL_LOG)).unwrap();
    assert!(log.lines().last().unwrap().contains(r#""utc":"u6""#));
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn each_change_of_a_run_list_s_own_priority_logs_it_and_a_run_s_other_writes_do_not() {
    let (_d, common) = world("run");
    let names = parse("477 T1 477 T2 477 T3").unwrap();
    set(&common, &names, ("a set", "u"), (true, 2, 10)).unwrap();
    kinds(&common, &BTreeMap::new()).unwrap();
    assert!(lines(&common).is_empty());
    prioritize(&common, &[("477 T2".to_owned(), 1)], &BTreeMap::new()).unwrap();
    last(&common, "477 T3", "u").unwrap();
    turned(&common, &|n| (n != "477 T2").then(|| n.to_owned()), "u").unwrap();
    clear(&common).unwrap();
    let want = [
        json!(["run", [], []]),
        json!(["run", ["477 T2"], []]),
        json!(["run", ["477 T2", "477 T3"], []]),
        json!(["run", ["477 T3"], []]),
    ];
    assert_eq!(lines(&common), want);
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_list_that_cannot_be_logged_is_not_changed() {
    let (_d, common) = world("unlogged");
    write_priority(&common, &own(&["477 T1"]), "u").unwrap();
    let names = parse("477 T1 477 T2").unwrap();
    set(&common, &names, ("a set", "u"), (true, 2, 10)).unwrap();
    let log = common.join(POOL_LOG);
    std::fs::remove_file(&log).unwrap();
    std::fs::create_dir(&log).unwrap();
    let no = write_priority(&common, &[], "u").unwrap_err();
    assert!(no.starts_with(&log.display().to_string()), "{no}");
    assert_eq!(standing_priority(&common), ["477 T1"]);
    assert!(clear(&common).is_err());
    assert_eq!(read(&common).unwrap().priority, ["477 T1"]);
}
