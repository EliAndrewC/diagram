use std::path::Path;

use karo_os::tempdir::TempDir;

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
    std::fs::write(at.join("words.json"), r#"{"cakes": ["icing"]}"#).unwrap();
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
      0  factory
      0  map project
      0  project settings
      0  unplaced
      0  process decisions
      0  factory
      0  map project
      0  project settings
      0  unplaced
      0  open tasks
the unplaced, by folder (each file: LIST=unplaced):
      1  LICENSE
      2  x/1/2/
fits no file: gone/
";
    let out = said(&[], tree.path(), &files);
    assert_eq!(out.split_once("the ties").unwrap().0, counts);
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
    std::fs::write(tree.path().join("LICENSE"), "icing\n\nof icing\n").unwrap();
    let files = ["tools/a", "LICENSE", "x"];
    let unplaced = "      2  LICENSE\n      0  x\n";
    assert_eq!(said(&["unplaced"], tree.path(), &files), unplaced);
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
    assert_eq!(refused(&["--ties", "icing"]), (2, USAGE.to_owned()));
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

// Would catch a decision or an open task left out of its table, a decision counted once a file, and the two mixed up.
// Asserts MAP_DECISIONS_MARKED_APART.mark_alone_places.
#[test]
fn the_decisions_and_the_open_tasks_are_counted_apart_from_the_files() {
    let tree = tree("[]");
    let task = "specs/open/standalone-tasks/S1.md";
    let ident = |name: &str| format!("docs/process/{name}/ident.json");
    let (drawn, hot) = (ident("DOORS_DRAWN"), ident("OVENS_HOT"));
    let texts = [
        (task, "---\nid: S1\ntitle: tools/a\ntype: Check\n---\n"),
        (&drawn, r#"{"about": "maps"}"#),
        (&hot, "{}"),
    ];
    for (path, text) in texts {
        let at = tree.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let deep = "docs/process/OVENS_HOT/measurements/ident.json";
    let files = ["tools/a", task, &drawn, &hot, deep];
    let tables = "      0  factory
      1  map project
      0  project settings
      1  unplaced
      2  process decisions
      1  factory
      0  map project
      0  project settings
      0  unplaced
      1  open tasks
";
    let out = said(&[], tree.path(), &files);
    assert!(out.contains(tables), "{out}");
}

// Would catch a kind left out of the table, a tie put in another's row or column, a file that holds no text counted as read, and a marked
// file counted among those not marked.
#[test]
fn the_ties_are_counted_by_kind_and_printed_with_their_lines() {
    let marks = r#"[{"path": "cakes/held.md", "factory": "held", "reason": "rules"}]"#;
    let tree = tree(marks);
    let write = |path: &str, text: &[u8]| {
        let at = tree.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    write("tools/a.rs", b"icing cakes/held.md\n// icing\nT1 S2\n");
    write("tools/tests.rs", b"icing T1\n");
    write("tools/logs/b.txt", b"icing\n");
    write("tools/packed", &[0xff, 0xfe]);
    write("cakes/held.md", b"tools/a.rs\n");
    write("cakes/more.md", b"a.rs, a.rs\n");
    let files = [
        "tools/a.rs",
        "tools/tests.rs",
        "tools/logs/b.txt",
        "tools/packed",
        "cakes/held.md",
        "cakes/more.md",
    ];
    let table = "the ties, one a name on a line (each: TIES=<kind>); in comments, in tests and in records of work done apart:
   ties  files  plain comment   test record
      0      0      0       0      0      0  dependencies: factory code built on the map project's code
      1      1      1       0      0      0  paths: factory code naming the map project's folders and files
      3      2      1       1      1      0  words: factory code naming maps, research or the setting otherwise
      1      1      0       0      0      1  documents: factory decisions and documents naming any of these
      2      2      2       0      0      0  candidates: the map project's files naming the factory's, which may hold its rules or code
      0      0      0       0      0      0  needs: the map project's code built on factory code, not to be removed
      0      0      0       0      0      0  names: left out of the ties: this repository's own names in the factory's files, for one renaming
      3      2      2       0      1      0  one-project: left out of the ties: places in factory code that take it there is one project
one-project by sort, a path being one of `paths` too:
      0 path, and 0 in tests
      0 git directory, and 0 in tests
      0 branch, and 0 in tests
      2 task id, and 1 in tests
      0 id pattern, and 0 in tests
the candidates' files marked as holding factory matter: 1; not marked: 1
files of either side that hold no text, not read for ties: 1
";
    let out = said(&[], tree.path(), &files);
    assert!(out.ends_with(table), "{out}");
    let words =
        "tools/a.rs:1: icing\ntools/a.rs:2: icing (comment)\ntools/tests.rs:1: icing (test)\n";
    assert_eq!(said(&["--ties", "words"], tree.path(), &files), words);
    let record = "tools/logs/b.txt:1: icing (record)\n";
    assert_eq!(said(&["--ties", "documents"], tree.path(), &files), record);
    let candidates = "cakes/held.md:1: tools/a.rs\ncakes/more.md:1: a.rs\n";
    assert_eq!(
        said(&["--ties", "candidates"], tree.path(), &files),
        candidates
    );
    assert_eq!(said(&["--ties", "needs"], tree.path(), &files), "");
}

// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
// Would catch a step of `make split-count` that names none of its time.
#[test]
fn the_count_names_each_of_its_steps() {
    let root = tree("[]");
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&told);
    let write = move |e: &karo_os::steps::Ended| to.lock().unwrap().push(e.step.clone());
    let first = ("first", std::time::SystemTime::now());
    let go = || said(&[], root.path(), &[]);
    karo_os::steps::walk(first, std::sync::Arc::new(write), go, |_| 0);
    let own = [
        "first",
        "split-count:lists",
        "split-count:reader",
        "split-count:ties",
        "split-count:table",
    ];
    assert_eq!(*told.lock().unwrap(), own);
}
