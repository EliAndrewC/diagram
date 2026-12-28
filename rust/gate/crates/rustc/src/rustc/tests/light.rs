// A light tree runs the format and the steps that only read a delta, and refuses every other; a Rust builder's runs them all.

use std::path::Path;

use super::super::light::{refusal, unbuilt};

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn a_light_tree_refuses_every_step_but_the_format() {
    let light = Path::new("/d/.worktrees/light2");
    for step in ["test", "check", "lint", "cover", "under-load"] {
        let said = refusal(light, step).unwrap();
        assert_eq!(said.code, 2);
        assert!(said.stderr.contains("/d/.worktrees/light2 is a light tree"));
        assert!(said.stderr.contains(&format!("`{step}` compiles")));
        // a measurement that needs a build is told its way out
        assert!(said
            .stderr
            .contains("or a measurement needs a build, hand in as it stands (make builder-done)"));
        // and a tree of documents alone the other, which its hand-in would take for the finished task (S1572)
        assert!(said.stderr.contains("with no work or documents alone, hand in nothing and report `RUNNER: a Rust builder takes it`"));
        assert!(refusal(Path::new("/d/.worktrees/b2"), step).is_none());
    }
    assert!(refusal(light, "format").is_none());
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn the_delta_s_readers_answer_in_a_light_tree() {
    let light = || Path::new("/d/.worktrees/light1").to_path_buf();
    // the run of the tests a change reaches answers a change of comments, and refuses any other itself (`tests/reaching.rs`)
    assert!(unbuilt(&light, "test", &["--reaching".to_owned()]).is_none());
    assert!(unbuilt(&light, "fn-length", &[]).is_some());
    assert!(unbuilt(&light, "test", &[])
        .unwrap()
        .stderr
        .contains("is a light tree"));
    assert!(unbuilt(&light, "format", &[]).is_none());
}
