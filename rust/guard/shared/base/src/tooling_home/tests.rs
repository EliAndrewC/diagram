// GUARD_EDIT_OK: feature 496 T17 - adding an operation, the tooling home's tests
// The tooling home's paths and its move (feature 496 T17).

use std::path::Path;

use super::{conflict, exchange, path, point, pointer, relocate, under, Moved, NEW, OLD};
use crate::tempdir::TempDir;
use crate::tool::flock_within;

fn put(root: &Path, rel: &str, text: &str) {
    let at = root.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

#[test]
fn the_new_path_where_it_exists_else_the_old_one() {
    let d = TempDir::new("tooling-path");
    // neither: the old path, where code from before the move creates it, with or without its directory
    assert_eq!(path(&d, "x.lock"), d.join(OLD).join("x.lock"));
    put(&d, ".specify/x.lock", "");
    assert_eq!(path(&d, "x.lock"), d.join(OLD).join("x.lock"));
    assert_eq!(under(&d.join(OLD), "x.lock"), d.join(OLD).join("x.lock"));
    put(&d, ".tooling/x.lock", "");
    assert_eq!(path(&d, "x.lock"), d.join(NEW).join("x.lock"));
    for home in [OLD, NEW] {
        assert_eq!(under(&d.join(home), "x.lock"), d.join(NEW).join("x.lock"));
    }
    // a home named by hand holds its own
    assert_eq!(
        under(Path::new("/elsewhere"), "x"),
        Path::new("/elsewhere/x")
    );
    assert_eq!(under(Path::new("/"), "x"), Path::new("/x"));
}

#[test]
fn a_file_and_a_directory_move_and_the_old_name_reaches_them() {
    let d = TempDir::new("tooling-move");
    put(&d, ".specify/a.jsonl", "1\n");
    put(&d, ".specify/cache/deep/b", "b");
    assert_eq!(relocate(&d, "a.jsonl"), Ok(Moved::Now));
    assert_eq!(relocate(&d, "cache"), Ok(Moved::Now));
    assert!(d.join(".tooling/a.jsonl").is_file() && !d.join(".tooling/a.jsonl").is_symlink());
    assert!(d.join(".specify/a.jsonl").is_symlink() && d.join(".specify/cache").is_symlink());
    put(&d, ".specify/a.jsonl", "1\n2\n");
    assert_eq!(
        std::fs::read_to_string(path(&d, "a.jsonl")).unwrap(),
        "1\n2\n"
    );
    assert_eq!(
        std::fs::read_to_string(d.join(".specify/cache/deep/b")).unwrap(),
        "b"
    );
    assert_eq!(path(&d, "cache"), d.join(".tooling/cache"));
    // again: nothing done
    assert_eq!(relocate(&d, "a.jsonl"), Ok(Moved::Already));
    assert!(d.join(".tooling/a.jsonl").is_file());
}

#[test]
fn a_link_not_yet_swapped_reads_as_absent_and_the_next_run_swaps_it() {
    let d = TempDir::new("tooling-half");
    put(&d, ".specify/a", "kept");
    std::fs::create_dir(d.join(NEW)).unwrap();
    std::os::unix::fs::symlink("../.tooling/a", d.join(".tooling/a")).unwrap();
    assert_eq!(path(&d, "a"), d.join(".specify/a"));
    assert_eq!(relocate(&d, "a"), Ok(Moved::Now));
    assert_eq!(
        std::fs::read_to_string(d.join(".tooling/a")).unwrap(),
        "kept"
    );
}

#[test]
fn a_lock_held_across_the_move_refuses_a_taker_by_either_path() {
    let d = TempDir::new("tooling-lock");
    let old = d.join(".specify/n.lock");
    let held = flock_within(&old, 1.0).unwrap().unwrap();
    assert_eq!(relocate(&d, "n.lock"), Ok(Moved::Now));
    assert!(flock_within(&old, 0.05).unwrap().is_none());
    assert!(flock_within(&path(&d, "n.lock"), 0.05).unwrap().is_none());
    drop(held);
    assert!(flock_within(&path(&d, "n.lock"), 1.0).unwrap().is_some());
}

#[test]
fn what_cannot_be_moved_is_said_and_left() {
    let d = TempDir::new("tooling-conflict");
    put(&d, ".specify/two", "old");
    put(&d, ".tooling/two", "new");
    assert!(conflict(&d, "two").ends_with("/.tooling/two both stand"));
    assert_eq!(relocate(&d, "two"), Err(conflict(&d, "two")));
    assert_eq!(
        std::fs::read_to_string(d.join(".specify/two")).unwrap(),
        "old"
    );
    std::os::unix::fs::symlink("/else", d.join(".specify/far")).unwrap();
    assert!(conflict(&d, "far").ends_with("/.specify/far is a link to /else"));
    std::os::unix::fs::symlink("../.tooling/gone", d.join(".specify/gone")).unwrap();
    assert!(conflict(&d, "gone").ends_with("/.specify/gone is a link to nothing"));
    // a name that is not there has nothing to swap
    assert!(relocate(&d, "absent").unwrap_err().contains("No such file"));
    // the disk's own refusals: the new home a file, and a name no path can hold
    let f = TempDir::new("tooling-file");
    put(&f, ".specify/a", "a");
    put(&f, NEW, "a file");
    assert!(relocate(&f, "a").unwrap_err().contains("/.specify/a: "));
    assert!(exchange(Path::new("a\0"), Path::new("b")).is_err());
    assert!(exchange(Path::new("b"), Path::new("a\0")).is_err());
}

// 496 T18: the pointer is written at the new path in every tree, and code from before the move reads and writes it by the old one.
#[test]
fn the_pointer_is_written_at_the_new_path_and_the_old_name_reaches_it() {
    let read = |at: &Path| std::fs::read_to_string(at).unwrap();
    let d = TempDir::new("tooling-pointer");
    let (new, old) = (
        d.join(".tooling/feature.json"),
        d.join(".specify/feature.json"),
    );
    // a tree with neither home, then the same tree again
    for text in ["a", "b"] {
        point(&d, text).unwrap();
        assert!(!new.is_symlink() && old.is_symlink());
        assert_eq!((read(&new), read(&old)), (text.to_owned(), text.to_owned()));
    }
    // the old code's write goes through the link
    std::fs::write(&old, "c").unwrap();
    assert!(old.is_symlink());
    assert_eq!(read(&new), "c");
    assert_eq!(pointer(&d), new);
    // a tree whose pointer the old code wrote: read where it stands, then moved by the next write
    let o = TempDir::new("tooling-pointer-old");
    put(&o, ".specify/feature.json", "old");
    assert_eq!(pointer(&o), o.join(".specify/feature.json"));
    point(&o, "new").unwrap();
    assert!(o.join(".specify/feature.json").is_symlink());
    assert_eq!(read(&pointer(&o)), "new");
    assert_eq!(std::fs::read_dir(o.join(OLD)).unwrap().count(), 1);
}

#[test]
fn a_pointer_that_cannot_be_written_is_an_error_and_leaves_no_scrap() {
    for home in [NEW, OLD] {
        let d = TempDir::new("tooling-pointer-file");
        put(&d, home, "a file");
        assert!(point(&d, "x").is_err(), "{home}");
        // a directory where the pointer goes
        let d = TempDir::new("tooling-pointer-dir");
        put(&d, &format!("{home}/feature.json/x"), "");
        assert!(point(&d, "x").is_err(), "{home}");
        assert_eq!(std::fs::read_dir(d.join(home)).unwrap().count(), 1);
    }
}
