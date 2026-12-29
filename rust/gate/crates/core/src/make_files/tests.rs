// A make file's added targets and recipe forms against the lists: over the repository's own files, and over a tree a test writes.

use super::*;
use crate::via_make::OPERATIONS;
use karo_os::tempdir::TempDir;

fn top() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

// Every make file of the repository, whole.
fn every() -> Vec<(String, String)> {
    use karo_text::makefile;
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
    let elsewhere = karo_project::testkit::elsewhere("verbs");
    let its = |f: &&String| elsewhere.iter().any(|v| f.split(' ').next() == Some(v));
    let gone: Vec<&String> = gone.into_iter().filter(|f| !its(f)).collect();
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
    let right = "one: x\ntwo-more:\n\t@\"$$g\" task list; \"$$gate\" task add\n\t@karo-gate.sh rust anew; karo-gate.sh other word\n\t@karo-gate.sh --root . record check write\nFREE = karo-gate.sh task gone\nv := 1\nw:=1\nmany of: | x\n\t@karo-gate.sh land now --flag\n";
    assert_eq!(asked(&root, "a.mk", right), Vec::<String>::new());
    assert_eq!(asked(&root, "a.mk", "new: x\n"), ["scripts/make/a.mk: the target `new` belongs in the third column of a.mk's own row of scripts/make/CLAUDE.md, and there alone; it is in: no row"]);
    let twice = asked(&root, "b.mk", "both: x\none: x\n");
    assert!(twice[0].ends_with("it is in: b.mk, c.mk"), "{twice:?}");
    assert!(twice[1].ends_with("it is in: a.mk"), "{twice:?}");
    let strays =
        "\t@karo-gate.sh task fresh; karo-gate.sh task fresh x\n\t@karo-gate.sh record check read\n";
    let got = asked(&root, "a.mk", strays);
    assert_eq!(got.len(), 2, "{got:?}");
    let first = "scripts/make/a.mk: a recipe runs `karo-gate record check read`, which belongs in one list: OPERATIONS of rust/gate/crates/core/src/via_make.rs";
    assert!(got[0].starts_with(first), "{got:?}");
    assert!(got[1].contains("runs `karo-gate task fresh`"), "{got:?}");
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

// The gate's verbs of a tree that [`tree`] wrote: `add` as `VERBS` gives it, and the list of those that ask nothing.
fn with_verbs(verbs: &str, bare: &str) -> TempDir {
    let root = tree();
    let lib = format!(
        "// [`VERBS`]\npub const VERBS: &[&str] = &[{verbs}];\nfn f() -> &str {{ \"arm\" }}\n"
    );
    let list = format!("const BARE: [(&str, &[&str]); 2] = [\n    (\"a script asks\", &[{bare}]),\n    (\"it answers\", &[\"find\"]),\n];\nfn g() -> &str {{ \"later\" }}\n");
    for (path, text) in [
        ("rust/gate/programs/rest/src/lib.rs", lib.as_str()),
        ("rust/gate/programs/common/src/lib.rs", "// no list\n"),
        (BARE, &list),
        (LAUNCHER, "  case $1 in\n    task|record|find|fresh) GATE_AREA=rest ;;\n    land) GATE_AREA=rest ;;\n  esac\n"),
    ] {
        let at = root.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    root
}

fn words(all: &[&str]) -> BTreeSet<String> {
    all.iter().map(|w| (*w).to_owned()).collect()
}

const VERBS: &str = "\"task\", \"record\", \"land\", \"find\"";

// Catches the fault of r765, a new verb on neither list, handed in; a verb on both, and a listed word that is no verb any more, passed;
// and a fault of a word the change did not move, or a word that is no verb at all, refused.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn a_moved_verb_stands_on_one_list_and_a_listed_word_is_a_verb() {
    let moved = words(&["task", "find", "fresh", "arm", "later", "a script asks"]);
    let right = with_verbs(&format!("{VERBS}, \"fresh\""), "\"fresh\"");
    assert_eq!(unsided(&right, &moved), Ok(Vec::new()));
    let neither = with_verbs(&format!("{VERBS}, \"fresh\""), "");
    assert_eq!(unsided(&neither, &moved).unwrap(), ["rust/gate/programs/rest/src/lib.rs: the verb `fresh` belongs in one list: OPERATIONS of rust/gate/crates/core/src/via_make.rs where only make may start it (it writes, compiles or tests), else BARE of rust/gate/src/tests/operations.rs under who starts it; it is in neither"]);
    assert_eq!(unsided(&neither, &words(&["task"])), Ok(Vec::new()));
    let both = unsided(&with_verbs(VERBS, "\"task\""), &moved).unwrap();
    assert_eq!(both.len(), 1, "{both:?}");
    assert!(both[0].contains("`task`") && both[0].ends_with("it is in both"));
    let gone = with_verbs("\"record\", \"land\", \"find\"", "\"fresh\"");
    let gone = unsided(&gone, &moved).unwrap();
    assert_eq!(gone.len(), 4, "{gone:?}");
    let to_none = "scripts/gates/karo-gate.sh: gate_program hands the verb `fresh` to rest, and the program whose VERBS names it is none";
    assert!(gone[0].starts_with(to_none), "{gone:?}");
    assert!(gone[1].starts_with("rust/gate/src/tests/operations.rs: `fresh` is listed"));
    assert!(gone[3].starts_with("rust/gate/crates/core/src/via_make.rs: `task` is listed"));
}

// Catches the fault of check-4030, a new verb the launcher hands to no program, and one it hands to another's.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn a_moved_verb_is_handed_by_the_launcher_to_its_own_program() {
    let root = with_verbs(&format!("{VERBS}, \"anew\""), "\"anew\"");
    let moved = words(&["anew", "task"]);
    let none = unsided(&root, &moved).unwrap();
    assert_eq!(none, ["scripts/gates/karo-gate.sh: gate_program hands the verb `anew` to no program, and the program whose VERBS names it is rest: put it in that program's arm alone"]);
    let arm = |area: &str| format!("    task) GATE_AREA=rest ;;\n    anew) GATE_AREA={area} ;;\n");
    std::fs::write(root.join(LAUNCHER), arm("lane")).unwrap();
    let other = unsided(&root, &moved).unwrap();
    assert!(other.len() == 1 && other[0].contains("`anew` to lane"));
    std::fs::write(root.join(LAUNCHER), arm("rest")).unwrap();
    assert_eq!(unsided(&root, &moved), Ok(Vec::new()));
    std::fs::remove_file(root.join(LAUNCHER)).unwrap();
    assert!(unsided(&root, &moved).unwrap_err().starts_with(LAUNCHER));
}

// Catches a list of verbs that is gone or is read as empty taken for one with nothing amiss, and any list asked for with no word moved.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn a_list_of_verbs_that_cannot_be_read_is_said() {
    let some = words(&["task"]);
    let bare_tree = tree();
    assert_eq!(unsided(&bare_tree, &BTreeSet::new()), Ok(Vec::new()));
    assert!(unsided(&bare_tree, &some).unwrap_err().starts_with(BARE));
    for (path, text, why) in [
        (ASKING, "none", "its list of verbs was not found"),
        (BARE, "none", "its list of verbs was not found"),
        (
            "rust/gate/programs/rest/src/lib.rs",
            "none",
            "no VERBS found",
        ),
    ] {
        let root = with_verbs(VERBS, "");
        std::fs::write(root.join(path), text).unwrap();
        let said = unsided(&root, &some).unwrap_err();
        assert!(said.contains(why), "{said}");
    }
    let root = with_verbs(VERBS, "");
    std::fs::remove_dir_all(root.join(PROGRAMS)).unwrap();
    assert!(unsided(&root, &some).unwrap_err().starts_with(PROGRAMS));
    std::fs::remove_file(root.join(ASKING)).unwrap();
    assert!(unsided(&root, &some).unwrap_err().starts_with(ASKING));
}

// Catches the repository's own lists written in a form the check no longer reads: a verb missed, or a whole list read as none.
// Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
#[test]
fn the_gate_s_own_verbs_are_read_and_each_stands_on_one_list() {
    let verbs = verbs(&top()).unwrap();
    let of = |file: &str| verbs.values().filter(|f| f.contains(file)).count();
    for program in [
        "checks", "land", "lane", "measure", "rest", "reviews", "task",
    ] {
        assert!(of(&format!("/{program}/")) > 0, "{program}");
    }
    let mut all: BTreeSet<String> = verbs.into_keys().collect();
    assert!(all.len() > 50, "{}", all.len());
    all.extend(
        OPERATIONS
            .iter()
            .filter_map(|(w, _)| w.split(' ').next())
            .map(str::to_owned),
    );
    assert_eq!(unsided(&top(), &all), Ok(Vec::new()));
}
