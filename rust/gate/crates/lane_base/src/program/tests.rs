use karo_gate_core::ci::fixtures::{put, scratch};

use super::same_program;

// Catches a process that lives past its build taking a copy of its own program for a new one, or a changed one of the same size for its own.
#[test]
fn two_files_are_one_program_by_inode_else_by_size_and_bytes() {
    let dir = scratch("lane-program-bytes");
    let at = |name: &str| dir.path().join(name);
    let long = "x".repeat(70_000);
    put(dir.path(), "a", &long);
    put(dir.path(), "copy", &long);
    put(dir.path(), "shorter", "x");
    put(dir.path(), "other", &format!("{}y", &long[1..]));
    std::fs::hard_link(at("a"), at("link")).unwrap();
    let same = |b: &str| same_program(&at("a"), &at(b));
    assert!(same("link"));
    assert!(same("copy"));
    assert!(!same("shorter"));
    assert!(!same("other"));
    assert!(!same("none"));
}
