// A make file's added targets and recipe forms against the lists: over the repository's own files, and over a tree a test writes.

use super::*;
use crate::via_make::OPERATIONS;
use l7r_os::tempdir::TempDir;

fn top() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

// Every make file of the repository, whole.
fn every() -> Vec<(String, String)> {
    use l7r_text::makefile;
    let pieces = &makefile::files(&top())[1..];
    assert!(pieces.len() > 1);
    let named = |p: &String| p.trim_start_matches(makefile::PIECES).to_owned();
    let text = |p: &String| std::fs::read_to_string(top().join(p)).unwrap();
    pieces.iter().map(|p| (named(p), text(p))).collect()
}

// Catches a target added or moved with no row of the index that sends its reader to its file, or with a second row that sends them
// elsewhere; and a new form of a verb that is an operation in part, run by a recipe and put on neither side.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn each_make_file_s_targets_and_forms_are_listed() {
    let all = every();
    let targets = all.iter().flat_map(|(_, t)| t.lines().filter_map(target));
    assert!(targets.count() > 100);
    assert_eq!(unlisted(&top(), &all), Ok(Vec::new()));
}

// Catches a form listed that no recipe runs any more, and the table read from its text as anything but what is compiled.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn each_listed_form_is_run_and_the_table_is_read_as_it_is_compiled() {
    let lists = Lists::read(&top()).unwrap();
    let words: Vec<&str> = OPERATIONS.iter().map(|(w, _)| *w).collect();
    assert_eq!(lists.asking, words);
    let run: Vec<String> = every().iter().flat_map(|(_, t)| lists.run_by(t)).collect();
    assert!(run.len() > 100, "{}", run.len());
    let gone: Vec<&String> = lists.forms.iter().filter(|f| !run.contains(f)).collect();
    assert_eq!(gone, Vec::<&String>::new());
}

const TABLE: &str = "pub const OPERATIONS: &[(&str, &str)] = &[\n    (\"task add\", \"task-add\"),\n    (\"record check write\", \"x\"),\n    (\"land\", \"land\"),\n];\n";

// A tree with the three lists: one file's row, by a name and a prefix, two files' that share a name, and one form that asks nothing.
fn tree() -> TempDir {
    let root = TempDir::new("make-lists");
    let index = "| open | when | targets |\n|---|---|---|\n| `a.mk` | x | one two-* |\n| `b.mk` | x | both |\n| `c.mk` | x | both |\n";
    for (path, text) in [
        (INDEX, index),
        (FORMS, "{\"it answers\": [\"task list\"]}"),
        (ASKING, TABLE),
    ] {
        let at = root.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    root
}

fn asked(root: &Path, file: &str, text: &str) -> Vec<String> {
    unlisted(root, &[(file.to_owned(), text.to_owned())]).unwrap()
}

// Catches a fault of the kinds that reached promotion (r735, r737, r750, r752) passed, and a line that owes no list refused.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn a_target_with_no_row_of_its_own_and_a_form_on_no_list_are_named() {
    let root = tree();
    let right = "one: x\ntwo-more:\n\t@\"$$g\" task list; \"$$gate\" task add\n\t@l7r-gate.sh rust anew; l7r-gate.sh other word\n\t@l7r-gate.sh --root . record check write\nFREE = l7r-gate.sh task gone\nv := 1\nw:=1\nmany of: | x\n\t@l7r-gate.sh land now --flag\n";
    assert_eq!(asked(&root, "a.mk", right), Vec::<String>::new());
    assert_eq!(asked(&root, "a.mk", "new: x\n"), ["scripts/make/a.mk: the target `new` belongs in the third column of a.mk's own row of scripts/make/CLAUDE.md, and there alone; it is in: no row"]);
    let twice = asked(&root, "b.mk", "both: x\none: x\n");
    assert!(twice[0].ends_with("it is in: b.mk, c.mk"), "{twice:?}");
    assert!(twice[1].ends_with("it is in: a.mk"), "{twice:?}");
    let strays =
        "\t@l7r-gate.sh task fresh; l7r-gate.sh task fresh x\n\t@l7r-gate.sh record check read\n";
    let got = asked(&root, "a.mk", strays);
    assert_eq!(got.len(), 2, "{got:?}");
    let first = "scripts/make/a.mk: a recipe runs `l7r-gate record check read`, which belongs in one list: OPERATIONS of rust/gate/crates/core/src/via_make.rs";
    assert!(got[0].starts_with(first), "{got:?}");
    assert!(got[1].contains("runs `l7r-gate task fresh`"), "{got:?}");
}

// Catches a list that is gone or is read as empty taken for one that lists nothing amiss.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn a_list_that_cannot_be_read_is_said() {
    for (path, text, why) in [
        (INDEX, None, "No such file"),
        (FORMS, Some("[]"), "not a list of forms"),
        (ASKING, Some("nothing"), "no row of OPERATIONS"),
    ] {
        let root = tree();
        match text {
            Some(text) => std::fs::write(root.join(path), text).unwrap(),
            None => std::fs::remove_file(root.join(path)).unwrap(),
        }
        let said = unlisted(&root, &[]).unwrap_err();
        assert!(said.starts_with(path) && said.contains(why), "{said}");
    }
}
