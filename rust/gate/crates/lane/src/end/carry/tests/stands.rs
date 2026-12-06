//! 468 T265: a fix-up carry onto `staging` lays no second copy of a hunk `staging` already holds at that place. Lane-224's r273
//! (e9df6482fe) appended a test to `repairs/tests/runner.rs` after its last `}`; `staging` had taken the same test from main, laid
//! before that `}` with another test and a `drop(lock);`, so git's merge saw two insertions one line apart and laid both - 7ed9cb4470
//! held the test twice (E0428), ejecting check-1352 and costing repair r275.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, repo};

use super::super::{onto, Ended, STAGING};

const FILE: &str = "rust/runner.rs";

/// A test of the file: its doc, its name and its body's `line`.
fn test(name: &str, line: &str) -> String {
    format!("\n/// {name}'s doc\n#[test]\nfn {name}() {{\n    let x = 1;\n    {line}\n}}\n")
}

/// The base's file: one test whose last line is `assert!(old);`.
fn base() -> String {
    "use super::*;\n\n#[test]\nfn old() {\n    let lock = 1;\n    assert!(old);\n}\n".to_owned()
}

/// A repository whose `staging` holds `ours` over [`base`], and a fix-up on the base writing `theirs` and `other.rs` (so its delta is
/// never wholly held): the repository and the fix-up.
fn world(tag: &str, ours: &str, theirs: &str) -> (l7r_shared::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    commit(p, FILE, &base());
    let at = git(p, &["rev-parse", "HEAD"]);
    commit(p, FILE, ours);
    git(p, &["update-ref", STAGING, "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &at]);
    std::fs::write(p.join(FILE), theirs).unwrap();
    std::fs::write(p.join("other.rs"), "mended\n").unwrap();
    git(p, &["add", "-A"]);
    git(p, &["commit", "-qm", "the fix-up"]);
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r273".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

/// Lane-224's shape: `staging` laid the fix-up's test before the base's last `}` (with a `drop(lock);` and another test), the
/// fix-up after it; the carry holds the test once, and the fix-up's other file all the same.
#[test]
fn a_hunk_staging_holds_at_that_place_is_carried_once() {
    let held = test("owed_a_tree", "assert_eq!(x, 1);");
    let before = base();
    let before = before.trim_end_matches("}\n");
    let ours = format!(
        "{before}    drop(lock);\n}}\n{}{held}",
        test("head_start", "assert!(x);")
    );
    let theirs = format!("{}{held}", base());
    let (dir, fix) = world("lane-end-carry-stands", &ours, &theirs);
    let p: &Path = dir.path();
    let to = onto(p, &fix, "lane-224", "t", &|| ()).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    let carried = git(p, &["show", &format!("{to}:{FILE}")]) + "\n";
    assert_eq!(carried.matches("fn owed_a_tree()").count(), 1, "{carried}");
    assert_eq!(carried, ours);
    assert_eq!(git(p, &["show", &format!("{to}:other.rs")]), "mended");
}

/// 468 T270: `staging` laid the fix-up's whole test far from where the fix-up puts it - after the file's `use`, 6 base lines above
/// the fix-up's insertion past the last `}` - so git's merge reads two insertions apart; the carry still holds the test once.
#[test]
fn a_whole_item_staging_holds_far_from_that_place_is_carried_once() {
    let held = test("owed_a_tree", "assert_eq!(x, 1);");
    let ours = base().replacen("use super::*;\n", &format!("use super::*;\n{held}"), 1);
    let theirs = format!("{}{held}", base());
    let (dir, fix) = world("lane-end-carry-stands-far", &ours, &theirs);
    let p: &Path = dir.path();
    let to = onto(p, &fix, "lane-224", "t", &|| ()).unwrap();
    let carried = git(p, &["show", &format!("{to}:{FILE}")]) + "\n";
    assert_eq!(carried.matches("fn owed_a_tree()").count(), 1, "{carried}");
    assert_eq!(carried, ours);
    let said = git(p, &["log", "-1", "--format=%B", &to]);
    assert!(said.contains("Left out") && said.contains(FILE), "{said}");
}
