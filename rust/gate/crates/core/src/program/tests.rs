use super::{answering, answering_in, is_gate, LAND, MEASURE};
use std::path::Path;

// 502 T64: a verb of another area is asked through the launcher, never of the program that has no such subcommand.
#[test]
fn another_area_s_verb_goes_through_the_launcher() {
    let of = |exe: &str, area: &str| {
        answering_in(Path::new(exe), area, Path::new("/t"))
            .display()
            .to_string()
    };
    let launcher = "/t/scripts/gates/l7r-gate.sh";
    for (exe, area, want) in [
        ("/x/l7r-gate", LAND, "/x/l7r-gate"),
        ("/x/l7r-gate", MEASURE, "/x/l7r-gate"),
        ("/x/l7r-gate-land", LAND, "/x/l7r-gate-land"),
        ("/x/l7r-gate-land", MEASURE, launcher),
        ("/x/l7r-gate-task", LAND, launcher),
        ("/x/l7r-gate-task", MEASURE, launcher),
        ("/x/l7r-gate-lane", LAND, launcher),
        ("/x/l7r-gate-rest", LAND, launcher),
        // a build replaced under a running process: its path no longer runs
        ("/x/l7r-gate (deleted)", LAND, launcher),
        ("/x/l7r-gate-land (deleted)", LAND, launcher),
        // a stand-in and a test's harness are themselves
        ("/x/gate", LAND, "/x/gate"),
        ("/x/l7r_gate_core-0a1b", LAND, "/x/l7r_gate_core-0a1b"),
        ("", LAND, ""),
    ] {
        assert_eq!(of(exe, area), want, "{exe} asked for {area}");
    }
}

#[test]
fn the_live_form_takes_the_launcher_of_the_tree_it_was_started_from() {
    let got = answering(Path::new("/x/l7r-gate-task"), LAND);
    assert!(got.is_absolute() && got.ends_with("scripts/gates/l7r-gate.sh"));
    assert!(is_gate(Path::new("/x/l7r-gate-task (deleted)")));
    assert!(!is_gate(Path::new("/x/other")));
}
