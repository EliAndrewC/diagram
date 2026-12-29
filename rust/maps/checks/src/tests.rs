// The command line reaches each check. Catches a name whose arm is lost, and an unknown one taken as passed.

use super::{dispatch, NAME};

fn run(a: &[&str]) -> l7r_gate_core::Reply {
    dispatch(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn each_name_reaches_its_check_and_no_other_is_answered() {
    let usage = run(&[]);
    assert_eq!(usage.code, 2);
    assert!(usage.stderr.starts_with(&format!("usage: {NAME}")));
    for other in [&["check"][..], &["check", "x"], &["partial-citations"]] {
        assert_eq!(run(other), usage, "{other:?}");
    }
    let dir = l7r_gate_core::checks::scratch("maps-checks");
    let tree = dir.display().to_string();
    let ask = || run(&["check", "partial-citations", &tree]);
    assert_eq!(ask().code, 0);
    std::fs::create_dir_all(dir.join("research")).unwrap();
    std::fs::write(dir.join("research/source-access.json"), "not json").unwrap();
    assert_eq!(ask().code, 1);
}
