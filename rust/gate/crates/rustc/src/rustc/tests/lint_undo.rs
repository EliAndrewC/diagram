// What a lint fix notes of its own writes, and what it puts back of them (`lint/undo.rs`): its own alone, and no file moved since.

use super::fakes::errs;
use super::scratch;
use crate::rustc::lint::undo::{sources, Wrote};

const FIXED: &str =
    "    Checking a v0.1.0\n       Fixed src/a.rs (2 fixes)\nwarning: Fixed nothing (0)\n";

#[test]
fn a_file_the_call_wrote_twice_goes_back_to_what_was_first_found_there() {
    let dir = scratch("lint-undo-twice");
    let a = dir.join("a/src/a.rs");
    std::fs::create_dir_all(a.parent().unwrap()).unwrap();
    let mut wrote = Wrote::default();
    std::fs::write(&a, "found").unwrap();
    let before = sources(&dir);
    std::fs::write(&a, "fixed").unwrap();
    wrote.pass(&before, &dir, &errs(0, FIXED));
    let before = sources(&dir);
    std::fs::write(&a, "formatted").unwrap();
    wrote.rewrite(&before, &dir);
    assert_eq!(wrote.back(&dir), (1, String::new()));
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "found");
    // put back once, it no longer holds what the call left, so it is not put back again
    assert_eq!(wrote.back(&dir).0, 0);
}

#[test]
fn a_file_edited_between_two_of_the_calls_writes_goes_back_to_that_edit() {
    let dir = scratch("lint-undo-between");
    let a = dir.join("src/a.rs");
    std::fs::create_dir_all(a.parent().unwrap()).unwrap();
    let mut wrote = Wrote::default();
    std::fs::write(&a, "found").unwrap();
    let before = sources(&dir);
    std::fs::write(&a, "fixed").unwrap();
    wrote.pass(&before, &dir, &errs(0, FIXED));
    std::fs::write(&a, "edited").unwrap();
    let before = sources(&dir);
    std::fs::write(&a, "edited, fixed").unwrap();
    wrote.pass(&before, &dir, &errs(0, FIXED));
    assert_eq!(wrote.back(&dir), (1, String::new()));
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "edited");
}

#[test]
fn a_file_the_pass_does_not_name_and_one_new_since_it_began_are_left_and_named() {
    let dir = scratch("lint-undo-named");
    let [b, new] = ["b.rs", "new.rs"].map(|f| dir.join(f));
    std::fs::write(&b, "found").unwrap();
    let before = sources(&dir);
    std::fs::write(&b, "edited").unwrap();
    std::fs::write(&new, "new").unwrap();
    let mut wrote = Wrote::default();
    wrote.pass(&before, &dir, &errs(0, FIXED));
    wrote.rewrite(&sources(&dir), &dir);
    assert_eq!(
        wrote.back(&dir),
        (0, "left as edited meanwhile: b.rs, new.rs".to_owned())
    );
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "edited");
    assert_eq!(std::fs::read_to_string(&new).unwrap(), "new");
}

#[test]
fn a_crates_sources_are_its_own_and_not_a_nested_crates() {
    let dir = scratch("lint-undo-nested");
    for at in ["src/a.rs", "crates/b/src/b.rs", "target/c.rs", ".d/d.rs"] {
        let at = dir.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, "x").unwrap();
    }
    std::fs::write(dir.join("crates/b/Cargo.toml"), "").unwrap();
    let own: Vec<_> = sources(&dir).into_keys().collect();
    assert_eq!(own, [dir.join("src/a.rs")]);
}
