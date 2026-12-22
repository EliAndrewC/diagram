// The manifest reader on small workspaces (501 T89).

use std::path::Path;

use super::{asked, bare, entries, written};
use l7r_base::tempdir::TempDir;

fn put(rust: &Path, name: &str, text: &str) {
    let path = rust.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn every_form_of_a_dependency_is_read_and_the_optional_target_and_dev_ones_left_out() {
    let base = TempDir::new("guard-dead-manifest");
    put(
        &base,
        "Cargo.toml",
        "[workspace]\nmembers = [ # the crates\n  \"a\",\n  \"more/*\",\n  \"missing\",\n]\n",
    );
    put(
        &base,
        "a/Cargo.toml",
        r#"
[package]
name = "l7r-a"   # a comment
[dependencies]
l7r_b = { path = "../more/b", features = ["x", "y"] }
unicode-normalization = "=0.1.24"
other = { package = "l7r_b", version = "1" }
maybe = { version = "1", optional = true }
dotted.workspace = true
perhaps.optional = true
long = { version = "1#2", features = [
  "one",
] }
[dependencies.whole]
version = "1"
[dependencies.never]
optional = true
[target.'cfg(windows)'.dependencies]
win = "1"
[dev-dependencies]
dev = "1"
[build-dependencies]
build = "1"
"#,
    );
    // a library named otherwise than its package; a manifest not read, one of no package
    put(
        &base,
        "more/b/Cargo.toml",
        "[package]\nname = \"l7r_b\"\n[lib]\nname = \"l7r_bee\"\n",
    );
    put(
        &base,
        "more/c/Cargo.toml",
        "[package]\nname = \"l7r_c\"\nabout = \"\"\"\n",
    );
    put(&base, "more/d/Cargo.toml", "[dependencies]\nx = \"1\"\n");
    let asked = asked(&base);
    let names: Vec<&String> = asked.keys().collect();
    assert_eq!(names, ["l7r-a", "l7r_b"]);
    let a: Vec<&String> = asked["l7r-a"].iter().collect();
    let want = [
        "dotted",
        "l7r_bee",
        "long",
        "other",
        "unicode_normalization",
        "whole",
    ];
    assert_eq!(a, want);
    assert!(asked["l7r_b"].is_empty());
}

#[test]
fn a_string_hides_its_brackets_and_an_open_one_is_not_read() {
    assert_eq!(bare(r#"a = "\"[#" # b"#), (r#"a = "\"[#""#, 0));
    assert_eq!(bare("a = ['{'"), ("a = ['{'", 1));
    assert!(entries("a = [\n\"b\"\n").is_none());
}

#[test]
fn the_stamp_moves_with_a_manifest_written_or_gone() {
    let base = TempDir::new("guard-dead-stamp");
    let lock = base.join("Cargo.lock");
    assert_eq!(written(&lock), "");
    put(&base, "Cargo.lock", "");
    put(&base, "Cargo.toml", "[workspace]\nmembers = [\"a\"]\n");
    put(&base, "a/Cargo.toml", "");
    let first = written(&lock);
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(9);
    let a = std::fs::File::options()
        .write(true)
        .open(base.join("a/Cargo.toml"));
    a.unwrap().set_modified(later).unwrap();
    let second = written(&lock);
    assert_ne!(first, second);
    std::fs::remove_file(base.join("a/Cargo.toml")).unwrap();
    assert_ne!(written(&lock), second);
}
