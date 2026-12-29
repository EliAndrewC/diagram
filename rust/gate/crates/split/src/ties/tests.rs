use std::path::Path;

use karo_os::tempdir::TempDir;

use super::place::Place;
use super::{Kind, Reader, HELD};
use crate::sides::{Lists, DIR};
use crate::source::Source;

const LISTS: &str = r#"{
  "factory": ["tools/", "docs/process/", "Makefile"],
  "map project": ["cakes/", "tools/oven/src/icing.rs", "docs/process/ICING_IS_WHITE/"]
}"#;
const BY_HAND: &str = r#"[
  {"path": "cakes/guide.md", "factory": "used", "reason": "it says what to run"},
  {"path": "cakes/tests.rs", "factory": "held", "reason": "it says how work is tried"},
  {"path": "cakes/rules.md", "factory": "held", "reason": "it says how work is done"}
]"#;
const FILES: &[&str] = &[
    "Makefile",
    "tools/a.rs",
    "tools/oven/Cargo.toml",
    "tools/oven/src/lib.rs",
    "tools/oven/src/icing.rs",
    "cakes/plum/Cargo.toml",
    "cakes/plum/stones.rs",
    "cakes/plum/pan.rs",
    "docs/process/ICING_IS_WHITE/ident.json",
    "docs/process/OVENS_ARE_HOT/ident.json",
    "LICENSE",
];

const OVEN: &str = "mod icing;\npub fn heat() {}\nuse crate::icing::bakery; // icing\n";
const ICING: &str = "use crate::heat;\n";

fn tree() -> TempDir {
    let tree = TempDir::new("split-ties");
    let at = tree.path().join(DIR);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(
        at.join("words.json"),
        r#"{"cakes": ["icing"], "not files": ["pan.rs"], "own names": ["bakery"], "root": ["/bakery"]}"#,
    )
    .unwrap();
    let make = "X := 1\nA:=1\nbake heat:  ## heat it\n\tsee: this\n";
    std::fs::write(tree.path().join("Makefile"), make).unwrap();
    let oven = tree.path().join("tools/oven/src");
    std::fs::create_dir_all(&oven).unwrap();
    std::fs::write(oven.join("lib.rs"), OVEN).unwrap();
    std::fs::write(oven.join("icing.rs"), ICING).unwrap();
    tree
}

// The ties of a file at `path` that reads `text`, each as its line, its kind, its name and its place.
fn ties(path: &str, text: &str) -> Vec<(usize, Kind, String, Place)> {
    let tree = tree();
    let lists = Lists::of(LISTS, BY_HAND).unwrap();
    let tracked: Vec<String> = FILES.iter().map(|f| (*f).to_owned()).collect();
    let mut reader = Reader::of(&Source::Tree(tree.path().to_owned()), &tracked, &lists).unwrap();
    let ties = reader.ties(path, text);
    ties.into_iter()
        .map(|t| (t.line, t.kind, t.name, t.place))
        .collect()
}

type Wanted<'a> = &'a [(usize, Kind, &'a str, Place)];

fn check(path: &str, text: &str, wanted: Wanted) {
    let wanted: Vec<_> = wanted
        .iter()
        .map(|(line, kind, name, place)| (*line, *kind, (*name).to_owned(), *place))
        .collect();
    assert_eq!(ties(path, text), wanted, "{path}");
}

// Would catch a path's own words counted beside it, a name counted twice on a line, and the factory's own names taken for ties.
#[test]
fn factory_code_is_tied_by_the_paths_and_the_words_it_names() {
    let text = "use tools::a;\nlet at = \"cakes/plum/\"; // cakes/plum/ and the icing\n// tools/a.rs, icing, Icing\npan.rs\n\"/bakery/tools/a.rs\" bakery_oven /bakery // /bakery/x T12\n";
    let wanted: Wanted = &[
        (2, Kind::Paths, "cakes/plum/", Place::Code),
        (2, Kind::Words, "icing", Place::Comment),
        (3, Kind::Words, "icing", Place::Comment),
        (5, Kind::Paths, "/bakery/tools/a.rs", Place::Code),
        (5, Kind::Paths, "/bakery", Place::Code),
        (5, Kind::Paths, "/bakery/x", Place::Comment),
        (5, Kind::Names, "bakery", Place::Code),
        (5, Kind::OneProject, "path /bakery/tools/a.rs", Place::Code),
        (5, Kind::OneProject, "path /bakery", Place::Code),
    ];
    check("tools/a.rs", text, wanted);
    let wanted: Wanted = &[
        (1, Kind::Documents, "cakes/plum/stones.rs", Place::Code),
        (1, Kind::Documents, "icing", Place::Code),
    ];
    let text = "the icing of `cakes/plum/stones.rs`\n";
    check("docs/process/OVENS_ARE_HOT/why.md", text, wanted);
}

// Would catch a file that every project has, or a test makes up, taken for a tie by its name, and the project's own file of such a name missed.
#[test]
fn a_name_that_any_project_has_ties_only_in_a_folder_of_the_other_side() {
    let wanted: Wanted = &[(2, Kind::Paths, "cakes/plum/pan.rs", Place::Code)];
    let text = "\"pan.rs\" ./pan.rs {dir}/pan.rs ../../pan.rs plum/pan.rs\ncakes/plum/pan.rs\n";
    check("tools/a.rs", text, wanted);
}

// Would catch a dependency for tests alone not told apart, one on the crate's own side counted, a path outside the tables taken for one,
// and the package's name counted again as a word.
#[test]
fn a_package_is_tied_by_what_it_is_built_on_across_the_line() {
    let text = "[package]\npath = \"../../cakes/plum\"\n[dependencies]\nicing = { path = \"../../cakes/plum\" }\n# path = \"../../cakes/plum\"\na = { path = \".\" }\ngone = { path = \"../../far\" }\nserde = \"1\"\n\n[dev-dependencies]\nicing = { path = \"../../cakes/plum\" }\n";
    let wanted: Wanted = &[
        (2, Kind::Paths, "../../cakes/plum", Place::Code),
        (4, Kind::Dependencies, "cakes/plum", Place::Code),
        (5, Kind::Paths, "../../cakes/plum", Place::Comment),
        (11, Kind::Dependencies, "cakes/plum", Place::Test),
    ];
    check("tools/oven/Cargo.toml", text, wanted);
    let text = "[dependencies]\noven = { path = \"../../tools/oven\" }\n";
    let wanted: Wanted = &[(2, Kind::Needs, "tools/oven", Place::Code)];
    check("cakes/plum/Cargo.toml", text, wanted);
}

// Would catch the code of a module left out where its crate is on its user's side, its words counted again as words, and the same on the map
// project's side.
#[test]
fn code_is_tied_by_the_modules_it_is_built_on() {
    let wanted: Wanted = &[
        (
            1,
            Kind::Dependencies,
            "tools/oven/src/icing.rs",
            Place::Code,
        ),
        (3, Kind::Names, "bakery", Place::Code),
        (
            3,
            Kind::Dependencies,
            "tools/oven/src/icing.rs",
            Place::Code,
        ),
    ];
    check("tools/oven/src/lib.rs", OVEN, wanted);
    let wanted: Wanted = &[(1, Kind::Needs, "tools/oven/src/lib.rs", Place::Code)];
    check("tools/oven/src/icing.rs", ICING, wanted);
}

// Would catch a file that a session marked as the factory's left out of the list since it names nothing of it.
#[test]
fn a_held_file_that_names_nothing_of_the_factory_is_a_candidate_still() {
    let wanted: Wanted = &[(1, Kind::Candidates, HELD, Place::Code)];
    check("cakes/rules.md", "wash your hands\n", wanted);
    let wanted: Wanted = &[(1, Kind::Candidates, HELD, Place::Test)];
    check("cakes/tests.rs", "", wanted);
    check("cakes/plum.md", "wash your hands\n", &[]);
}

// Would catch a marked file still asked of a session, and a file that holds factory matter left out of the count.
#[test]
fn a_file_of_the_map_project_that_names_the_factory_is_a_candidate_until_it_is_marked_as_using_it()
{
    let text = "OVENS_ARE_HOT, ICING_IS_WHITE: make  heat, make tea, then tools/a.rs\nmake heat, make heat\n";
    let wanted: Wanted = &[
        (1, Kind::Candidates, "tools/a.rs", Place::Code),
        (1, Kind::Candidates, "OVENS_ARE_HOT", Place::Code),
        (1, Kind::Candidates, "make  heat", Place::Code),
        (2, Kind::Candidates, "make heat", Place::Code),
    ];
    check("cakes/plum.md", text, wanted);
    check("cakes/rules.md", text, wanted);
    check("cakes/guide.md", text, &[]);
    check("LICENSE", text, &[]);
}

#[test]
fn the_map_words_of_a_text_are_counted_a_line_each() {
    let tree = tree();
    let lists = Lists::of(LISTS, "[]").unwrap();
    let reader = Reader::of(&Source::Tree(tree.path().to_owned()), &[], &lists).unwrap();
    assert_eq!(reader.map_words("icing, icing\ncakes/ icing\nbakery\n"), 2);
}

#[test]
fn a_tree_without_the_words_is_refused() {
    let lists = Lists::of(LISTS, "[]").unwrap();
    let refused = |root: &Path| {
        Reader::of(&Source::Tree(root.to_owned()), &[], &lists)
            .err()
            .unwrap()
    };
    let tree = tree();
    let at = tree.path().join(DIR).join("words.json");
    std::fs::write(&at, "[]").unwrap();
    assert!(refused(tree.path()).contains("each heading"));
    std::fs::remove_file(&at).unwrap();
    assert!(refused(tree.path()).contains("words.json: "));
}

// Would catch a place told twice on a line, one in a comment of a test told, and a document or the other side's file told at all.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn what_takes_it_that_there_is_one_project_is_told_in_factory_code_alone() {
    let text = "say(\"T12 T12\"); // T13\n";
    let wanted: Wanted = &[(1, Kind::OneProject, "task id T12", Place::Test)];
    check("tools/tests.rs", text, wanted);
    check("docs/process/OVENS_ARE_HOT/why.md", text, &[]);
    check("cakes/plum.rs", text, &[]);
}
