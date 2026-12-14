use super::{tasks_of, ticked};

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(f, t)| ((*f).to_owned(), (*t).to_owned()))
        .collect()
}

fn tasks(list: &[&str]) -> Vec<String> {
    list.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn a_fix_ticks_its_own_tasks_and_each_it_builds_inside_it() {
    let message = "900 T01: the work\n\nBuilt here: T07 - built in full by this hand-in (make builder-done ALSO=)\nBuilt here: 481:T22 - its rest\n\nDecisions: none\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01", "T02"]), message),
        pairs(&[
            ("900", "T01"),
            ("900", "T02"),
            ("900", "T07"),
            ("481", "T22")
        ])
    );
}

#[test]
fn a_measurement_ticks_what_it_completes_alone_and_a_repair_s_id_is_no_task() {
    let message = "900 T01: measured\n\nCompletes: T01\nLeaves open: T02 -> T09\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01", "T02"]), message),
        pairs(&[("900", "T01")])
    );
    assert_eq!(
        tasks_of("main", &tasks(&["r12"]), "main r12: mended\n"),
        pairs(&[])
    );
}

#[test]
fn a_task_named_twice_is_ticked_once() {
    let message = "900 T01: the work\n\nBuilt here: T01 - itself\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01"]), message),
        pairs(&[("900", "T01")])
    );
}

/// A feature number naming two spec directories is refused, its box not to be told; one naming none is said and not ticked.
#[test]
fn a_number_naming_two_directories_is_refused_and_one_naming_none_is_said() {
    let dir = l7r_shared::tempdir::TempDir::new("own-tick-dirs");
    for d in ["specs/9001-a", "specs/9001-b", "specs/9002-c"] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    let why = ticked(dir.path(), &pairs(&[("9001", "T01")]), &[]).unwrap_err();
    assert!(why.contains("2 match, so T01' box cannot be told"), "{why}");
    let said = ticked(dir.path(), &pairs(&[("9003", "T01")]), &[]).unwrap();
    assert_eq!(said, "hand-in: no specs/9003* directory - T01 not ticked\n");
}
