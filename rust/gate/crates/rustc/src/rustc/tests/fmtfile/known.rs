// The texts a builder's format keeps as formatted (`fmtfile/known.rs`): one is not given to rustfmt again, and whatever decides
// rustfmt's answer, changed, has it given again.

use std::path::{Path, PathBuf};

use super::super::fakes::{commit, errs, give, held, noted, says};
use super::super::{dispatch, two_crates, world_with};
use super::{read, words, World};
use crate::rustc::fmtfile::known::{FILE, LEFT, MOST};
use crate::Reply;

const TIDY: &str = "fn t() {}\n";

// A rustfmt that says the version in the file `version` beside it (none there: it fails), notes each text it is given, squeezes double
// spaces, and cannot read `BROKEN`.
fn versioned(world: &World, version: &str) {
    let at = world.path_dir.join("rustfmt");
    std::fs::write(&at, "# rustfmt\n").unwrap();
    std::fs::write(world.path_dir.join("version"), version).unwrap();
    give(&at, |c| {
        if c.line() == "--version" {
            noted(c.beside, "versions", &c.cwd());
            return says(0, &c.text("version"));
        }
        noted(c.beside, "formats", &c.line());
        if c.input.contains("BROKEN") {
            return errs(1, "error: unclosed delimiter\n");
        }
        says(0, &c.input.replace("  ", " "))
    });
}

// How many lines `log` holds beside the fake rustfmt: `formats`, one a text given to it, or `versions`.
fn count(world: &World, log: &str) -> usize {
    let text = std::fs::read_to_string(world.path_dir.join(log)).unwrap_or_default();
    text.lines().count()
}

fn format(world: &World) -> Reply {
    dispatch(
        world,
        &words(&["format", "--changed", "--crate", "rust/a rust/b"]),
    )
}

fn write(root: &Path, rel: &str, text: &str) {
    std::fs::write(root.join(rel), text).unwrap();
}

// The two crates in a repository, their commit made, and the file that keeps the texts, not there yet.
macro_rules! tree {
    ($root:ident, $world:ident, $kept:ident) => {
        let ($root, ..) = two_crates();
        held(&$root);
        commit(&$root, "base");
        let $world = world_with(&$root, "exit 0");
        versioned(&$world, "rustfmt 1\n");
        let common = karo_gate_core::codeid::common_git_dir(&$root).unwrap();
        let $kept: PathBuf = common.join(FILE);
        let _ = std::fs::remove_file(&$kept);
    };
}

// A text rustfmt left as it was is not given to it again, under whatever name it stands; one it wrote anew is given to it once more,
// and one it could not read each time. The version is asked once a run.
#[test]
fn a_text_left_as_it_was_is_not_formatted_again() {
    tree!(root, world, kept);
    write(&root, "rust/a/src/t.rs", TIDY);
    write(&root, "rust/a/src/u.rs", "fn  u() {}\n");
    write(&root, "rust/a/src/x.rs", "BROKEN\n");
    let first = format(&world);
    assert_eq!((first.code, count(&world, "formats")), (1, 3));
    assert_eq!(
        first.stdout,
        "rust-checks: format --changed over rust/a rust/b: 3 changed Rust file(s), rewrote rust/a/src/u.rs\n"
    );
    assert_eq!(std::fs::read_to_string(&kept).unwrap().lines().count(), 1);
    // `t.rs` is known; `u.rs`, as rustfmt wrote it, is not yet
    write(&root, "rust/a/src/same.rs", TIDY);
    let second = format(&world);
    assert_eq!((second.code, count(&world, "formats")), (1, 5));
    assert_eq!(
        second.stdout,
        "rust-checks: format --changed over rust/a rust/b: 4 changed Rust file(s), 2 known as formatted, nothing to rewrite\n"
    );
    assert!(second.stderr.contains("unclosed delimiter"));
    format(&world);
    assert_eq!(count(&world, "formats"), 6);
    assert_eq!(count(&world, "versions"), 3);
}

// The text, the edition, the configuration and the version are each in the kept line: one of them changed, the file is formatted again.
#[test]
fn whatever_decides_rustfmts_answer_changed_has_the_text_formatted_again() {
    tree!(root, world, _kept);
    write(&root, "rust/a/src/t.rs", TIDY);
    let formats = || {
        assert_eq!(format(&world).code, 0);
        count(&world, "formats")
    };
    assert_eq!((formats(), formats()), (1, 1));
    write(&root, "rust/a/src/t.rs", "fn t2() {}\n");
    assert_eq!((formats(), formats()), (2, 2));
    let manifest = "[package]\nname = \"a\"\nedition = \"2018\"\n";
    write(&root, "rust/a/Cargo.toml", manifest);
    assert_eq!((formats(), formats()), (3, 3));
    write(&root, "rust/rustfmt.toml", "max_width = 90\n");
    assert_eq!((formats(), formats()), (4, 4));
    // a nearer one takes its place
    write(&root, "rust/a/.rustfmt.toml", "max_width = 80\n");
    assert_eq!((formats(), formats()), (5, 5));
    std::fs::write(world.path_dir.join("version"), "rustfmt 2\n").unwrap();
    assert_eq!((formats(), formats()), (6, 6));
}

// The configuration of the home and of the user's own directory count where the tree has none.
#[test]
fn a_configuration_outside_the_tree_counts() {
    tree!(root, world, _kept);
    let mut world = world;
    let home = root.join("home");
    std::fs::create_dir_all(home.join(".config/rustfmt")).unwrap();
    let vars = [("HOME", home.to_str().unwrap())];
    world.root = karo_text::env::Rooted::with(root.to_path_buf(), &vars);
    write(&root, "rust/a/src/t.rs", TIDY);
    let formats = || {
        assert_eq!(format(&world).code, 0);
        count(&world, "formats")
    };
    assert_eq!((formats(), formats()), (1, 1));
    write(&home, ".config/rustfmt/rustfmt.toml", "max_width = 90\n");
    assert_eq!((formats(), formats()), (2, 2));
    write(&home, "rustfmt.toml", "max_width = 80\n");
    assert_eq!((formats(), formats()), (3, 3));
}

// A crate under a toolchain file of its own has its version asked where it stands, and the others theirs, once each.
#[test]
fn the_version_is_asked_once_for_each_toolchain_file() {
    tree!(root, world, _kept);
    write(&root, "rust/b/rust-toolchain.toml", "[toolchain]\n");
    write(&root, "rust/a/src/t.rs", TIDY);
    std::fs::create_dir_all(root.join("rust/a/src/deep")).unwrap();
    write(&root, "rust/a/src/deep/t.rs", TIDY);
    write(&root, "rust/b/src/t.rs", TIDY);
    assert_eq!(format(&world).code, 0);
    assert_eq!(count(&world, "versions"), 2);
}

// With no version to be had nothing is kept, and each text is formatted each time.
#[test]
fn without_a_version_nothing_is_kept() {
    tree!(root, world, kept);
    versioned(&world, "");
    write(&root, "rust/a/src/t.rs", TIDY);
    format(&world);
    format(&world);
    assert_eq!((count(&world, "formats"), kept.exists()), (2, false));
}

// An assert's message on a line of its own is as red in a known text as in one just formatted.
#[test]
fn a_known_text_is_still_red_by_its_assert_message() {
    tree!(root, world, _kept);
    let text = "fn k() {\nassert_eq!(\ngot,\nwant,\n\"a message {got}\"\n);\n}\n";
    write(&root, "rust/a/src/k.rs", text);
    let (first, second) = (format(&world), format(&world));
    assert_eq!((first.code, second.code), (1, 1));
    assert!(second.stdout.contains("1 known as formatted"));
    assert_eq!(first.stderr, second.stderr);
    assert!(second.stderr.contains("a message"), "{}", second.stderr);
    assert_eq!(count(&world, "formats"), 1);
}

// Past its bound the file is cut to its newest lines, this run's among them.
#[test]
fn the_kept_file_is_cut_to_its_newest_lines() {
    tree!(root, world, kept);
    write(&root, "rust/a/src/t.rs", TIDY);
    let old: String = (0..MOST).map(|n| format!("{n}\n")).collect();
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::write(&kept, old).unwrap();
    assert_eq!(format(&world).code, 0);
    let text = read(kept.parent().unwrap(), "formatted-texts");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), LEFT);
    let first = (MOST - LEFT + 1).to_string();
    assert_eq!(lines[0], first);
    assert_eq!(lines[LEFT - 1].len(), 32);
    // the text is known from the cut file
    assert!(format(&world).stdout.contains("1 known as formatted"));
}
