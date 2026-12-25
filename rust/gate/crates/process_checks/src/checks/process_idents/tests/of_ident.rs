// `--of` and `--of-whole`: the check a close-out asks of the one ident it writes. A problem of that ident, a citation of it or a file
// changed here refuses; any other is printed as passed over and refuses nothing.

use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, ident, run, GOOD};
use crate::checks::process_idents::settings::BASELINE;
use crate::checks::tests::{based, commit, held as repo, put};

const MODES: [&str; 2] = ["--of", "--of-whole"];

// Catches a close-out stopped by a red the base already held, or one whose own red is passed over.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop.
#[test]
fn another_task_s_problem_is_said_and_passed_over_and_the_ident_s_own_refuses() {
    let root = repo("pi-of");
    ident(&root, "SOME_RULE", GOOD);
    put(&root, BASELINE, "");
    // two problems that stand at the base: an uncited setting, and a citation of an ident with no directory
    put(&root, "rust/gate/old.rs", "pub const DAY: u32 = 4;\n");
    let gone = cite("//", "GONE_RULE");
    put(&root, "rust/gate/cites.rs", &format!("{gone}fn f() {{}}\n"));
    commit(&root);
    based(&root);
    let passed = "check-process-idents: passed over, another task's: rust/gate/";
    for mode in MODES {
        let out = run(&root, &[mode, "SOME_RULE"]);
        assert_eq!((out.code, out.stderr.as_str()), (0, ""), "{mode}");
        assert!(out.stdout.contains(&format!("{passed}cites.rs:1")));
        // the settings are read whole only once, before the filing, where the change here can move none
        let read = out.stdout.contains(&format!("{passed}old.rs:1"));
        assert_eq!(read, mode == "--of-whole", "{}", out.stdout);
    }
    // the ident's own file, unchanged here: an earlier round's edit may be filed already
    let empty = GOOD.replace("{\"label\"", "{\"summary\": \"\", \"label\"");
    put(&root, &format!("{DIR}/SOME_RULE/ident.json"), &empty);
    commit(&root);
    based(&root);
    for mode in MODES {
        let out = run(&root, &[mode, "SOME_RULE"]);
        assert_eq!(out.code, 1, "{mode}: {}", out.stdout);
        assert!(out.stderr.contains("SOME_RULE's summary is empty"));
        assert!(!out.stderr.contains("rust/gate/"), "{}", out.stderr);
        assert!(out.stdout.contains(passed), "{}", out.stdout);
    }
}

// Catches a citation line the close-out added, malformed or beside a setting, that waits for the filing to be judged.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop.
#[test]
fn a_file_changed_here_is_judged_between_the_rounds_its_settings_too() {
    let root = repo("pi-of-delta");
    ident(&root, "SOME_RULE", GOOD);
    ident(&root, "OTHER_RULE", &GOOD.replace("CONVENTION", "ODD"));
    put(&root, BASELINE, "");
    commit(&root);
    based(&root);
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    let out = run(&root, &["--of", "SOME_RULE"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains("rust/gate/new.rs:1: the setting NEW"));
    // another ident's own form is not asked between the rounds, and is passed over at the end
    assert!(!out.stdout.contains("OTHER_RULE"), "{}", out.stdout);
    let whole = run(&root, &["--of-whole", "SOME_RULE"]);
    assert!(whole.stdout.contains("OTHER_RULE's label ODD"));
    assert!(!whole.stderr.contains("OTHER_RULE"), "{}", whole.stderr);
}

// Catches a value the text gives that differs from the code's going unread where no file of settings changed.
#[test]
fn the_ident_s_values_are_matched_with_no_file_of_settings_changed() {
    let root = repo("pi-of-values");
    put(&root, BASELINE, "");
    let code = format!("{}pub const CAP: u32 = 4;\n", cite("//", "NEW_RULE"));
    put(&root, "rust/gate/cap.rs", &code);
    new_ident(&root, "NEW_RULE");
    commit(&root);
    based(&root);
    let clean = run(&root, &["--of", "NEW_RULE"]);
    assert_eq!(clean.code, 0, "{}", clean.stderr);
    let path = root.join(format!("{DIR}/NEW_RULE/ident.json"));
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let value = |at: &str| serde_json::json!({"name": "cap", "value": 5, "date": "2026-12-23", "measurement": null, "at": at});
    v["values"] = serde_json::json!([value("rust/gate/cap.rs:CAP"), value("docs/x.md:CAP")]);
    std::fs::write(&path, v.to_string()).unwrap();
    let out = run(&root, &["--of", "NEW_RULE"]);
    let differs = "the value 5 differs from the literal 4";
    assert!(out.stderr.contains(differs), "{}", out.stderr);
}

#[test]
fn an_ident_with_no_directory_or_none_named_is_a_usage_error() {
    let root = repo("pi-of-none");
    let out = run(&root, &["--of", "NO_RULE"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("NO_RULE has no directory"));
    assert_eq!(run(&root, &["--of-whole", "--of"]).code, 2);
}
