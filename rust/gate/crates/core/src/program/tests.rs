use super::{answering, answering_in, as_program, env, is_gate, real, scripts_for, LAND, MEASURE};
use std::path::Path;

// A test takes nothing from the process it runs in, and code run as a program does; `started` is asked of the programs themselves,
// since it holds for the whole process.
#[test]
fn a_program_reads_its_process_and_a_test_does_not() {
    let seen = || {
        (
            real(),
            env("PATH").is_some(),
            crate::record::bundle::default_root() == Path::new("/tmp/karo-check"),
        )
    };
    assert_eq!(seen(), (false, false, false));
    assert_eq!(as_program(seen), (true, true, true));
    assert_eq!(seen(), (false, false, false));
}

// A verb of another area is asked through the launcher, never of the program that has no such subcommand.
#[test]
fn another_area_s_verb_goes_through_the_launcher() {
    let of = |exe: &str, area: &str| {
        answering_in(Path::new(exe), area, Path::new("/t"))
            .display()
            .to_string()
    };
    let launcher = "/t/scripts/gates/karo-gate.sh";
    for (exe, area, want) in [
        ("/x/karo-gate", LAND, "/x/karo-gate"),
        ("/x/karo-gate", MEASURE, "/x/karo-gate"),
        ("/x/karo-gate-land", LAND, "/x/karo-gate-land"),
        ("/x/karo-gate-land", MEASURE, launcher),
        ("/x/karo-gate-task", LAND, launcher),
        ("/x/karo-gate-task", MEASURE, launcher),
        ("/x/karo-gate-lane", LAND, launcher),
        ("/x/karo-gate-rest", LAND, launcher),
        // a build replaced under a running process: its path no longer runs
        ("/x/karo-gate (deleted)", LAND, launcher),
        ("/x/karo-gate-land (deleted)", LAND, launcher),
        // a stand-in and a test's harness are themselves
        ("/x/gate", LAND, "/x/gate"),
        ("/x/karo_gate_core-0a1b", LAND, "/x/karo_gate_core-0a1b"),
        ("", LAND, ""),
    ] {
        assert_eq!(of(exe, area), want, "{exe} asked for {area}");
    }
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    let d = karo_os::tempdir::TempDir::new("program-kept");
    std::fs::create_dir_all(d.join("scripts/gates")).unwrap();
    std::fs::write(d.join("scripts/gates/karo-gate.sh"), "").unwrap();
    karo_os::testkit::tools_elsewhere(d.path(), &d.join("kept"));
    let served = answering_in(Path::new("/x/karo-gate-task"), LAND, d.path());
    assert_eq!(served, d.join("kept/scripts/gates/karo-gate.sh"));
}

#[test]
fn the_live_form_takes_the_launcher_of_the_tree_it_was_started_from() {
    let got = answering(Path::new("/x/karo-gate-task"), LAND);
    assert!(got.is_absolute() && got.ends_with("scripts/gates/karo-gate.sh"));
    assert!(is_gate(Path::new("/x/karo-gate-task (deleted)")));
    assert!(!is_gate(Path::new("/x/other")));
}

// Catches `make land` or `make procedure-take` looking for the tools' scripts in a project that holds none (No such file), and a tree
// with its own gates losing them to the running build's.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_with_no_gates_takes_the_scripts_kept_beside_the_program() {
    let dir = std::env::temp_dir().join(format!("karo-scripts-for-{}", std::process::id()));
    let (tree, build) = (dir.join("project"), dir.join("build"));
    let exe = build.join("karo-gate");
    std::fs::create_dir_all(tree.join("scripts/make")).unwrap();
    assert_eq!(scripts_for(&tree, Some(&exe)), tree.join("scripts"));
    std::fs::create_dir_all(build.join("scripts/gates")).unwrap();
    assert_eq!(scripts_for(&tree, Some(&exe)), build.join("scripts"));
    assert_eq!(scripts_for(&tree, None), tree.join("scripts"));
    std::fs::create_dir_all(tree.join("scripts/gates")).unwrap();
    assert_eq!(scripts_for(&tree, Some(&exe)), tree.join("scripts"));
    std::fs::remove_dir_all(&dir).unwrap();
}
