// What a change is held to of the baseline by the few files that bear on it, set beside what the whole reading says of the same tree.

use std::path::Path;

use super::super::{for_delta, judged, BASELINE};
use crate::checks::process_idents::ASKED;
use crate::checks::tests::{based, commit, held as repo, put};

const A: &str = "rust/gate/a.rs";
const B: &str = "rust/gate/b.rs";
const C: &str = "rust/gate/c.rs";

// The baseline's line for `name` of `file`, whose initializer is 4.
fn row(file: &str, name: &str) -> String {
    format!("{{\"file\":\"{file}\",\"name\":\"{name}\",\"kind\":\"rust\",\"init\":\"4\"}}\n")
}

fn item(name: &str) -> String {
    format!("const {name}: u32 = 4;\n")
}

// What the change of `files` is refused, and the same tree read whole; the first reads no setting of every file.
fn both(root: &Path, files: &[&str]) -> (Vec<String>, Vec<String>) {
    let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
    let (mut few, mut whole) = (Vec::new(), Vec::new());
    ASKED.with(|a| a.borrow_mut().clear());
    for_delta(root, &files, &[], &mut few);
    assert!(!ASKED.with(|a| a.borrow().contains(&"settings")));
    judged(root, &mut whole);
    (few, whole)
}

// A tree of `files` whose baseline holds `lines`, committed.
fn tree(tag: &str, files: &[(&str, String)], lines: &[String]) -> karo_os::tempdir::TempDir {
    let root = repo(tag);
    for (file, text) in files {
        put(&root, file, text);
    }
    put(&root, BASELINE, &lines.concat());
    commit(&root);
    based(&root);
    root
}

// Catches a setting moved long ago refused, or read for with every file's settings, whenever its file or its old one is changed.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_setting_its_old_line_carries_passes_from_either_file() {
    let files = [(A, "fn a() {}\n".to_owned()), (B, item("MOVED"))];
    let root = tree("kin-moved", &files, &[row(A, "MOVED")]);
    for change in [A, B] {
        assert_eq!(both(&root, &[change]), (vec![], vec![]), "{change}");
    }
}

// Catches a chain cut short: B's setting has A's line, so the one renamed in A must take A's other line, and a third finds none.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn a_line_another_file_s_setting_took_carries_no_second() {
    let files = [(A, item("RENAMED")), (B, item("MOVED"))];
    let lines = [row(A, "OLD"), row(A, "MOVED")];
    let root = tree("kin-chain", &files, &lines);
    assert_eq!(both(&root, &[A]), (vec![], vec![]));
    put(&root, A, &(item("RENAMED") + &item("THIRD")));
    let (few, whole) = both(&root, &[A]);
    assert_eq!(few, whole);
    assert_eq!(few.len(), 1, "{few:?}");
    assert!(few[0].contains("the setting "), "{few:?}");
}

// Catches a line whose setting went or now cites passed over, a new setting passed, and a new one of a moved one's name taking its line.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks, SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn what_the_change_breaks_is_refused_as_by_the_whole_reading() {
    let files = [(A, item("STOOD")), (C, item("MOVED"))];
    let root = tree("kin-broke", &files, &[row(A, "STOOD"), row(B, "MOVED")]);
    let cited = format!("// {}: GUESS\n{}", "PROCESS", item("STOOD"));
    let cases = [
        (A, "fn a() {}\n".to_owned(), "STOOD (4), no longer found"),
        (A, cited, "STOOD (4), which now cites"),
        (A, item("STOOD") + &item("NEW"), "the setting NEW (4)"),
        (
            A,
            item("STOOD") + &item("MOVED"),
            "a.rs:2: the setting MOVED",
        ),
    ];
    for (file, text, says) in cases {
        put(&root, file, &text);
        let (few, whole) = both(&root, &[file]);
        assert_eq!(few, whole, "{says}");
        assert!(few.len() == 1 && few[0].contains(says), "{few:?}");
    }
}

// Catches a builder refused for another file's fault, which its change cannot move.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_fault_that_the_change_does_not_touch_is_the_landing_s() {
    let files = [(A, item("STOOD")), (B, item("FAULT"))];
    let root = tree("kin-other", &files, &[row(A, "STOOD")]);
    let (few, whole) = both(&root, &[A]);
    assert_eq!((few.len(), whole.len()), (0, 1), "{whole:?}");
}

// Catches every file read for a setting of a short name, or one that sets it in a form passed over.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_file_is_read_for_a_name_only_where_it_could_set_it() {
    for (path, text) in [
        ("a.rs", "const N: u32 = 4;"),
        ("a.rs", "// N\npub static mut  N : u32 = 4;"),
        ("a.sh", "export N=4"),
        ("Makefile", "M = 3\nN ?= 4"),
        ("a.sh", "echo ${N:-4}"),
        ("a.sh", "echo ${N-4}"),
    ] {
        assert!(super::sets(path, text, "N"), "{text}");
    }
    for (path, text) in [
        ("a.rs", "const NO: u32 = 4; const IN: u32 = 4;"),
        ("a.rs", "f(N); let n: N = 4;"),
        ("a.sh", "echo $N # N of them"),
    ] {
        assert!(!super::sets(path, text, "N"), "{text}");
    }
}
