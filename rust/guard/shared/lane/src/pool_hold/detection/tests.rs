// 477 T626: a [detection] filing is held by no filing hold - the pause's, FILINGS=on's or the run list's end - joins a standing run
// list after its prioritized head, and has its filing time recorded once.

use std::collections::BTreeMap;

use super::*;
use crate::pool_hold::{filings_on, holding, pause, read, run};
use l7r_base::tempdir::TempDir;

fn common(tag: &str) -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new(&format!("pool-detection-{tag}"));
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    (dir, common)
}

#[test]
fn with_no_run_it_is_held_by_neither_the_pause_nor_filings_on_and_its_time_is_kept() {
    let (_d, common) = common("no-run");
    assert!(filed(&common).is_empty());
    pause(&common, "the GM away", "t0").unwrap();
    filings_on(&common, "quiet", "t0").unwrap();
    let line = detected(&common, "477 T606", "2026-12-16T15:40:00Z", Some("local")).unwrap();
    let want =
        "detection: 477 T606 is held by no filing hold - the scheduling policy ranks it first";
    assert!(line.starts_with(want), "{line}");
    assert!(line.contains("the pool is paused (the GM away)"), "{line}");
    assert!(holding(&read(&common), "477 T606").is_none());
    detected(&common, "477 T606", "2026-12-16T18:00:00Z", None).unwrap();
    detected(&common, "477 T611", "2026-12-16T16:00:00Z", None).unwrap();
    let want: BTreeMap<String, String> = [
        ("477 T606", "2026-12-16T15:40:00Z"),
        ("477 T611", "2026-12-16T16:00:00Z"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    assert_eq!(filed(&common), want);
    std::fs::write(common.join(FILE), "not json").unwrap();
    assert!(filed(&common).is_empty());
}

#[test]
fn under_a_run_list_it_joins_after_the_prioritized_head_never_its_end() {
    let (_d, common) = common("run");
    let names: Vec<(String, Option<u64>)> = ["477 T500", "477 T501", "477 T502"]
        .iter()
        .map(|n| ((*n).to_owned(), None))
        .collect();
    run::set(&common, &names, ("the GM's set", "u"), (true, 2, 10)).unwrap();
    let mut r = run::read(&common).unwrap();
    run::first(&mut r, &[("477 T502".to_owned(), 1)], &BTreeMap::new());
    crate::pool_hold::write_run(&common, Some(&r)).unwrap();
    let line = detected(&common, "477 T613", "2026-12-16T16:10:00Z", Some("local")).unwrap();
    assert_eq!(line, "detection: 477 T613 is held by no filing hold - it joins the run list at place 2, after make prioritize's names (477 T626), make pool-run lists it\n");
    let r = run::read(&common).unwrap();
    assert_eq!(r.tasks, ["477 T502", "477 T613", "477 T500", "477 T501"]);
    assert_eq!(
        (r.depth["477 T613"], r.kind["477 T613"].as_str()),
        (1, "local")
    );
    assert!(holding(&read(&common), "477 T613").is_none());
    // filed again (a second line for one name), it keeps its place
    let again = detected(&common, "477 T613", "later", None).unwrap();
    assert!(again.contains("at place 2"), "{again}");
    // a later detection filing stands behind the earlier one; no kind: run-follow-depth's depth (its default 2, 490 T66: the
    // decision's "A task with no kind ... takes run-follow-depth 2"; it took 0 and its follow-ups were held), no kind recorded
    detected(&common, "477 T617", "t", None).unwrap();
    let r = run::read(&common).unwrap();
    assert_eq!(r.tasks[2], "477 T617");
    assert_eq!((r.depth["477 T617"], r.kind.get("477 T617")), (2, None));
}

#[test]
fn a_record_that_cannot_be_written_is_said() {
    let (_d, common) = common("unwritable");
    std::fs::create_dir_all(common.join(FILE)).unwrap();
    let err = detected(&common, "477 T625", "t", None).unwrap_err();
    assert!(err.contains(FILE), "{err}");
}
