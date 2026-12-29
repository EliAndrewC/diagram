// The made-up project of these tests bakes cakes: its lists and words are its own, none of them this project's.

use std::path::Path;

use karo_os::tempdir::TempDir;

use super::{change, cli, found};
use crate::sides::{Side, DIR};
use crate::source::Source;

const FILES: &[(&str, &str)] = &[
    (".settings/split/by-hand.json", "[]"),
    (
        ".settings/split/words.json",
        r#"{"cakes": ["marzipan", "plum cake"]}"#,
    ),
    (
        "tools/oven/Cargo.toml",
        "[package]\nname = \"oven\"\n\n[dependencies]\n",
    ),
    (
        "tools/oven/src/lib.rs",
        "pub mod heat;\npub mod icing;\npub mod tin;\n",
    ),
    (
        "tools/oven/src/heat.rs",
        "// how marzipan melts\npub fn up() {}\n",
    ),
    ("tools/oven/src/icing.rs", "pub fn spread() {}\n"),
    ("tools/oven/src/tin.rs", "pub fn hold() {}\n"),
    ("cakes/plum/Cargo.toml", "[package]\nname = \"plum\"\n"),
    ("cakes/plum/stones.rs", "// marzipan keeps them in\n"),
];

// The list of the sides, in which the project's hold `icing`, a module of the factory's oven.
fn sides(dir: &Path, icing: &str) {
    let [factory, project, settings] = [0, 1, 2].map(|n| Side::ALL[n].name());
    let text = format!(
        r#"{{"{factory}": ["tools/"], "{project}": ["cakes/", "{icing}"], "{settings}": [".settings/"]}}"#
    );
    put(dir, ".settings/split/sides.json", &text);
}

fn git(dir: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out
}

fn put(dir: &Path, path: &str, text: &str) {
    let at = dir.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "baked"]);
}

fn bakery() -> TempDir {
    let dir = TempDir::new("split-added");
    git(&dir, &["init", "-q", "-b", "main"]);
    sides(&dir, ICING);
    for (path, text) in FILES {
        put(&dir, path, text);
    }
    commit(&dir);
    dir
}

fn asked(dir: &Path) -> karo_gate_core::Reply {
    cli(&["--delta".to_owned(), dir.display().to_string()])
}

// What the check says of a bakery whose files read `files`, "" for one taken away: the things it refuses, "" where it passes.
fn said(files: &[(&str, &str)]) -> String {
    let dir = bakery();
    for (path, text) in files {
        if text.is_empty() {
            std::fs::remove_file(dir.join(path)).unwrap();
        } else {
            put(&dir, path, text);
        }
    }
    let got = asked(&dir);
    assert_eq!(got.code == 0, got.stderr.is_empty(), "{}", got.stderr);
    let lines = got
        .stderr
        .lines()
        .filter(|l| l.contains('`') || l.contains("no side"));
    let lines = lines.map(|l| l.trim_start_matches("check-split-ties: "));
    lines.collect::<Vec<_>>().join("\n")
}

const HEAT: &str = "tools/oven/src/heat.rs";
const TIN: &str = "tools/oven/src/tin.rs";
const ICING: &str = "tools/oven/src/icing.rs";
const LIB: &str = "tools/oven/src/lib.rs";
const STONES: &str = "cakes/plum/stones.rs";

// Would catch a tie of any of the first three kinds, or a new code file on no side, added and passed, or one not named by its line.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_planted_tie_of_each_kind_and_an_unplaced_code_file_are_refused() {
    let manifest =
        "[package]\nname = \"oven\"\n\n[dependencies]\nplum = { path = \"../../cakes/plum\" }\n";
    let on_package = said(&[("tools/oven/Cargo.toml", manifest)]);
    assert_eq!(
        on_package,
        "tools/oven/Cargo.toml:5: is built on the project's `cakes/plum`"
    );
    let on_module = said(&[(TIN, "pub fn hold() {}\nuse crate::icing::spread;\n")]);
    assert_eq!(
        on_module,
        format!("{TIN}:2: is built on the project's `{ICING}`")
    );
    let path = said(&[(TIN, "pub fn hold() {}\nconst AT: &str = \"cakes/plum\";\n")]);
    assert_eq!(
        path,
        format!("{TIN}:2: names the project's folder or file `cakes/plum`")
    );
    let word = said(&[(TIN, "pub fn hold() {}\nfn plum_cakes() {}\n")]);
    assert_eq!(word, format!("{TIN}:2: names the project's `plum cake`"));
    let new = said(&[("tools/pan.sh", "echo marzipan\n"), ("shelf/a.sh", "ls\n")]);
    assert_eq!(new, "tools/pan.sh:1: names the project's `marzipan`\nshelf/a.sh: a new code file that .settings/split/ puts on no side");
}

// Would catch a builder refused for work that ties nothing anew: a programming term, a change of the project's, a document on no side, an edit
// beside a tie that stood.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn work_that_adds_no_tie_passes() {
    assert_eq!(said(&[]), "");
    assert_eq!(
        said(&[(
            TIN,
            "pub fn hold() { let _ = [1].iter().map(|n| n + 1); }\n"
        )]),
        ""
    );
    assert_eq!(said(&[(STONES, "// marzipan and plum cake\n")]), "");
    assert_eq!(
        said(&[
            ("shelf/note.md", "marzipan\n"),
            ("docs/a.txt", "marzipan\n")
        ]),
        ""
    );
    assert_eq!(
        said(&[(HEAT, "// how marzipan melts\npub fn up() { down() }\n")]),
        ""
    );
    assert_eq!(said(&[(HEAT, "")]), "");
}

// Would catch a tie that stood refused once its line moves or changes, and one more of the same name, or one from the project's own file, let in
// with it.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tie_that_stood_may_move_and_be_edited_within_the_factory() {
    let moved = [
        (HEAT, "pub fn up() {}\n"),
        (TIN, "// how marzipan melts\npub fn hold() {}\n"),
    ];
    assert_eq!(said(&moved), "");
    assert_eq!(
        said(&[(HEAT, "// marzipan melts at heat\npub fn up() {}\n")]),
        ""
    );
    let twice = said(&[(
        HEAT,
        "// marzipan melts\n// as marzipan does\npub fn up() {}\n",
    )]);
    assert_eq!(twice, format!("{HEAT}:2: names the project's `marzipan`"));
    let from_maps = [
        (STONES, "// they stay in\n"),
        (TIN, "// marzipan keeps them in\npub fn hold() {}\n"),
    ];
    assert_eq!(
        said(&from_maps),
        format!("{TIN}:1: names the project's `marzipan`")
    );
    // a whole file that takes another name
    let whole = [
        (HEAT, ""),
        ("tools/warm.rs", "// how marzipan melts\npub fn up() {}\n"),
    ];
    assert_eq!(said(&whole), "");
}

// Would catch the factory held up where the project gives a file another name: the tie to it is the one that stood.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tie_to_a_file_that_takes_another_name_is_the_same_tie() {
    let dir = bakery();
    put(
        &dir,
        TIN,
        "use crate::icing::spread;\nconst AT: &str = \"cakes/plum/stones.rs\";\n",
    );
    put(&dir, LIB, "pub mod heat;\npub mod icing;\npub mod tin;\npub mod sugar { pub use super::icing::spread; }\n");
    commit(&dir);
    sides(&dir, "tools/oven/src/glaze.rs");
    std::fs::rename(dir.join(ICING), dir.join("tools/oven/src/glaze.rs")).unwrap();
    std::fs::rename(dir.join(STONES), dir.join("cakes/plum/pits.rs")).unwrap();
    put(
        &dir,
        TIN,
        "use crate::icing::spread;\nconst AT: &str = \"cakes/plum/pits.rs\";\n",
    );
    let got = asked(&dir);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    // a second one is new
    put(&dir, TIN, "use crate::icing::spread;\nconst AT: &str = \"cakes/plum/pits.rs\";\n// cakes/plum/pits.rs\n");
    let got = asked(&dir);
    assert!(
        got.stderr
            .contains("tin.rs:3: names the project's folder or file"),
        "{}",
        got.stderr
    );
}

// Would catch the factory held up where a module of the project's leaves the factory's crate for a package of its own: the old line, read by the
// lists and modules of today, leads nowhere, and the manifest's line is told as a new tie (F532.T68). Each old line lets one stand and no more.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tie_to_a_module_that_becomes_a_package_is_the_same_tie() {
    let dir = bakery();
    put(&dir, TIN, "use crate::icing::spread;\n");
    commit(&dir);
    sides(&dir, "cakes/icing/");
    std::fs::remove_file(dir.join(ICING)).unwrap();
    put(
        &dir,
        "cakes/icing/Cargo.toml",
        "[package]\nname = \"icing\"\n",
    );
    put(&dir, "cakes/icing/src/lib.rs", "pub fn spread() {}\n");
    put(&dir, LIB, "pub mod heat;\npub mod tin;\n");
    put(&dir, TIN, "use icing::spread;\n");
    let on = "icing = { path = \"../../cakes/icing\" }\n";
    let manifest = format!("{}{on}", FILES[2].1);
    put(&dir, FILES[2].0, &manifest);
    let got = asked(&dir);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    // two lines led to the module, `lib.rs`'s and `tin.rs`'s: a third is new
    let thrice = format!("{manifest}\n[dev-dependencies]\n{on}\n[build-dependencies]\n{on}");
    put(&dir, FILES[2].0, &thrice);
    let got = asked(&dir).stderr;
    assert!(got.contains("oven/Cargo.toml:11: is built on"), "{got}");
}

// Would catch the check blind to what a tree read before it holds, or to a commit that no work tree stands on, which the look reads.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tree_handed_on_and_a_commit_are_judged_as_the_disk_is() {
    let dir = bakery();
    let base = git(&dir, &["rev-parse", "HEAD"]).trim().to_owned();
    put(
        &dir,
        TIN,
        "pub fn hold() {}\n// marzipan\nuse crate::icing::spread;\n",
    );
    put(&dir, "tools/pan.sh", "echo cakes/plum/\n");
    let by_disk = asked(&dir).stderr;
    assert_eq!(by_disk.lines().count(), 5, "{by_disk}");
    commit(&dir);
    let tree = git(&dir, &["rev-parse", "HEAD^{tree}"]);
    git(&dir, &["reset", "-q", "--soft", &base]);
    let told = format!("{} {}", tree.trim(), dir.path().display());
    let by_tree = karo_base::untracked::given(&told, || asked(&dir)).stderr;
    assert_eq!(by_tree, by_disk);
    commit(&dir);
    for (path, _) in FILES {
        std::fs::remove_file(dir.join(path)).unwrap();
    }
    let rev = git(&dir, &["rev-parse", "HEAD"]).trim().to_owned();
    let changed = change(&dir, &[base.clone(), rev.clone()]).unwrap();
    let source = Source::Commit(dir.path().to_owned(), rev);
    let added = found(&dir, &base, &changed, &source).unwrap();
    let lines: Vec<String> = by_disk
        .lines()
        .take(3)
        .map(|l| l["check-split-ties: ".len()..].to_owned())
        .collect();
    assert_eq!(added.lines(), lines);
}

// Would catch a change that cannot be read passed as a clean one.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tree_that_cannot_be_read_is_refused() {
    let dir = TempDir::new("split-added-none");
    git(&dir, &["init", "-q", "-b", "main"]);
    let got = asked(&dir);
    assert_eq!(
        (got.code, got.stderr.as_str()),
        (
            1,
            "check-split-ties: git could not say what the change since HEAD adds\n"
        )
    );
    let dir = bakery();
    std::fs::remove_file(dir.join(DIR).join("words.json")).unwrap();
    put(&dir, TIN, "pub fn hold() { up() }\n");
    let got = asked(&dir);
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("words.json: it could not be read"),
        "{}",
        got.stderr
    );
    assert_eq!(cli(&["--all".to_owned()]).code, 2);
}
