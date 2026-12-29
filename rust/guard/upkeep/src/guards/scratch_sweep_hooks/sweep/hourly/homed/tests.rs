// The bundles' folder and the passes' made links into the kept folder, on a scratch main checkout and `/tmp`.

use std::os::unix::fs::symlink;
use std::path::Path;

use super::super::tests::{act, at, drop_held, hold, put, world};
use super::super::{run, Config};
use super::swap;

const KEPT: &str = ".git/karo-tmp-kept";

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn linked(c: &Config, group: &str) -> bool {
    std::fs::read_link(c.tmp.join(group)).is_ok_and(|to| to == c.mirror.join(KEPT).join(group))
}

// Catches a bundle written to `/tmp`'s own disk, one lost in the change, and a sweep that takes a fresh one or keeps an old one.
// Asserts DISK_SWEPT_BY_AGE.bundles_on_image.
#[test]
fn a_bundle_keeps_its_path_and_stands_on_the_repository_s_disk_till_its_days_are_over() {
    let (_base, c) = world("homed");
    let kept = c.mirror.join(KEPT);
    let check = c.tmp.join("karo-check");
    put(&check.join("one/MANIFEST.md"));
    // a link that a move by hand left, its bundle since deleted
    symlink(kept.join("karo-check/gone"), check.join("gone")).unwrap();
    let listed = run(&c, at(0), false);
    assert_eq!(listed.code, 0);
    assert!(!check.is_symlink());
    act(&c, at(0));
    // the passes' folder did not stand yet, and is a link before anything is written to it
    assert!(linked(&c, "karo-check") && linked(&c, "karo-pass"));
    assert!(check.join("one/MANIFEST.md").is_file() && !check.join("gone").is_symlink());
    assert!(!c.tmp.join("karo-check-moving").exists());
    put(&check.join("two/MANIFEST.md"));
    assert!(kept.join("karo-check/two/MANIFEST.md").is_file());
    act(&c, at(70));
    assert!(check.join("one").exists() && check.join("two").exists());
    act(&c, at(74));
    assert!(linked(&c, "karo-check") && !check.join("one").exists());
}

// Asserts DISK_SWEPT_BY_AGE.bundles_on_image.
#[test]
fn what_a_process_holds_stays_aside_till_a_later_sweep_and_a_newer_file_is_kept() {
    let (_base, c) = world("homed-held");
    let (check, aside) = (c.tmp.join("karo-check"), c.tmp.join("karo-check-moving"));
    put(&check.join("one/x"));
    let held = hold(&check.join("one"));
    act(&c, at(0));
    assert!(linked(&c, "karo-check") && aside.join("one/x").is_file());
    // its holder writes on in the folder aside, and another by the bundle's path
    std::fs::write(aside.join("one/late"), "late").unwrap();
    std::fs::write(check.join("one/x"), "newer").unwrap();
    // no other rule takes it for old scratch meanwhile
    act(&c, at(30));
    assert!(aside.is_dir());
    drop_held(held);
    act(&c, at(31));
    assert!(!aside.exists());
    assert_eq!(text(&check.join("one/late")), "late");
    assert_eq!(text(&check.join("one/x")), "newer");
}

// Asserts DISK_SWEPT_BY_AGE.bundles_on_image.
#[test]
fn a_folder_stays_where_it_is_when_the_disk_is_short_it_holds_the_credential_or_the_change_fails() {
    let (_base, mut c) = world("homed-short");
    let check = c.tmp.join("karo-check");
    put(&check.join("one/x"));
    c.floor = u64::MAX / 2;
    act(&c, at(0));
    assert!(!check.is_symlink() && !c.tmp.join("karo-pass").is_symlink());
    c.floor = 0;
    put(&check.join("two/github-credentials"));
    act(&c, at(0));
    assert!(!check.is_symlink() && linked(&c, "karo-pass"));
    // nothing stands at the place to change
    let aside = c.tmp.join("aside");
    let root = c.mirror.join(KEPT);
    swap(&c.tmp.join("none"), &root.join("karo-check"), &aside, &root);
    assert!(!aside.is_symlink());
}
