use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::{answer, cli, USAGE};
use crate::sides::DIR;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

fn tree(by_hand: &str) -> TempDir {
    let tree = TempDir::new("split-count");
    let at = tree.path().join(DIR);
    std::fs::create_dir_all(&at).unwrap();
    let sides = r#"{"factory": ["tools/", "gone/"], "map project": ["cakes/"]}"#;
    std::fs::write(at.join("sides.json"), sides).unwrap();
    std::fs::write(at.join("by-hand.json"), by_hand).unwrap();
    tree
}

fn said(args: &[&str], root: &Path, tracked: &[&str]) -> String {
    let reply = answer(&words(args), root, Some(words(tracked)));
    assert_eq!((reply.code, reply.stderr.as_str()), (0, ""));
    reply.stdout
}

// Would catch a file left out of every count, or counted twice.
#[test]
fn every_file_is_counted_once_and_the_unplaced_by_folder() {
    let tree = tree("[]");
    let files = [
        "tools/a",
        "tools/b",
        "cakes/c",
        "x/1/2/3/d",
        "x/1/2/e",
        "LICENSE",
    ];
    let counts = "      2  factory
      1  map project
      0  project settings
      3  unplaced
      6  files git tracks
the unplaced, by folder (each file: LIST=unplaced):
      1  LICENSE
      2  x/1/2/
fits no file: gone/
";
    assert_eq!(said(&[], tree.path(), &files), counts);
    assert!(!said(&[], tree.path(), &files[..3]).contains("by folder"));
}

#[test]
fn one_list_is_printed_a_file_a_line() {
    let tree = tree("[]");
    let files = ["tools/a", "tools/b", "cakes/c", "LICENSE"];
    assert_eq!(
        said(&["factory"], tree.path(), &files),
        "tools/a\ntools/b\n"
    );
    assert_eq!(said(&["unplaced"], tree.path(), &files), "LICENSE\n");
}

#[test]
fn what_cannot_be_counted_is_refused() {
    let bad = tree("no list");
    let refused = |args: &[&str]| {
        let reply = answer(&words(args), bad.path(), Some(Vec::new()));
        assert_eq!(reply.stdout, "");
        (reply.code, reply.stderr)
    };
    assert_eq!(refused(&["bakery"]), (2, USAGE.to_owned()));
    assert_eq!(refused(&["factory", "unplaced"]), (2, USAGE.to_owned()));
    let (code, why) = refused(&[]);
    assert_eq!(code, 1);
    let at = "split-count: .settings/split/by-hand.json: ";
    assert!(why.starts_with(at), "{why}");
    let gone = cli(&[], &bad.path().join("no-such-folder"));
    assert_eq!(gone.code, 1);
    assert!(gone
        .stderr
        .starts_with("split-count: git lists no files of "));
}
