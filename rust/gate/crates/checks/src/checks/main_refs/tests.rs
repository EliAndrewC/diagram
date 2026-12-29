use super::{judged, naming, own, scan};
use crate::checks::tests::repo;
use karo_gate_core::ci::fixtures::put;

const ASK: &str = "let b = git(&[\"merge-base\", \"HEAD\", \"origin/main\"]);\n";

// The problems of a tree holding `files`, each up to its remedy.
fn said(tag: &str, files: &[(&str, &str)]) -> Vec<String> {
    let root = repo(tag);
    for (name, text) in files {
        put(&root, name, text);
    }
    let cut = |s: String| s.split(" - ").next().unwrap_or_default().to_owned();
    scan(&root).into_iter().map(cut).collect()
}

// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
// Would catch a check that names main beside the helper passed over, and a marked place, prose, a comment or a test refused.
#[test]
fn a_source_that_names_main_is_named_by_its_line_unless_a_mark_gives_the_reason() {
    let bare = format!("fn a() {{}}\n{ASK}");
    let one = format!("fn a() {{}}\n// NAMES MAIN: it lands\n{ASK}{ASK}");
    let whole = format!("// It lands.\n// NAMES MAIN: it lands\n\n{ASK}{ASK}");
    let files = [
        ("rust/gate/crates/a/src/a.rs", bare.as_str()),
        ("rust/gate/crates/a/src/a/tests.rs", &bare),
        ("rust/building_maps/src/c.rs", &bare),
        ("rust/shop/stock/src/d.rs", &bare),
        (
            ".settings/project/names.toml",
            "[lists]\ntools = [\"rust/shop\"]\n",
        ),
        ("rust/gate/crates/b/src/one.rs", &one),
        ("rust/gate/crates/b/src/whole.rs", &whole),
        ("rust/gate/crates/lands/src/deep/b.rs", &bare),
        (
            "rust/gate/crates/lands/src/lib.rs",
            "// NAMES MAIN: it lands\n\nmod deep;\n",
        ),
        (
            "rust/guard/prose.rs",
            "// origin/main\nsay(\"not on origin/main yet\");\n",
        ),
        ("scripts/x.sh", "# origin/main\ngit log refs/heads/main\n"),
    ];
    assert_eq!(
        said("main-refs", &files),
        [
            "rust/gate/crates/a/src/a.rs:2: names main",
            "rust/gate/crates/b/src/one.rs:4: names main",
            "rust/shop/stock/src/d.rs:2: names main",
            "scripts/x.sh:2: names main",
        ]
    );
}

// Would catch a mark left behind when its code moved away: over a line, over a crate, or with no reason said.
// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
#[test]
fn a_mark_over_nothing_or_with_no_reason_is_named() {
    let empty = format!("fn a() {{}}\n// NAMES MAIN:\n{ASK}");
    let files = [
        (
            "rust/guard/a.rs",
            "fn a() {}\n// NAMES MAIN: it lands\nfn b() {}\n",
        ),
        ("rust/guard/b.rs", empty.as_str()),
        (
            "rust/guard/c/src/lib.rs",
            "// NAMES MAIN: it lands\n\nmod a;\n",
        ),
    ];
    assert_eq!(
        said("main-refs-marks", &files),
        [
            "rust/guard/a.rs:2: its `NAMES MAIN:` stands over nothing that names main",
            "rust/guard/b.rs:2: its `NAMES MAIN:` gives no reason",
            "rust/guard/c/src/lib.rs:1: its `NAMES MAIN:` covers rust/guard/c/, where nothing names main",
        ]
    );
}

// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
#[test]
fn a_range_is_read_and_a_file_s_own_unit_tests_are_not() {
    let text = "f(\"{base}..origin/main\")\n#[cfg(test)]\nfn only() {}\n#[cfg(test)]\nmod tests {\n\"origin/main\"\n";
    assert_eq!(naming(true, &own(true, text)), [0]);
    assert!(judged("scripts/hooks/karo-hook") && judged("scripts/a.py"));
    assert!(!judged("scripts/a.json") && !judged("rust/guard/x/start_tests.rs"));
}

// Would catch a scan that is green where git answered nothing or the sources moved: no table is left whose rows would be told as gone.
// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn a_tree_with_no_source_to_judge_is_refused_and_one_clean_source_is_not() {
    let want = ["no source found under rust/gate, rust/guard, scripts, so nothing was judged"];
    assert_eq!(said("main-refs-none", &[]), want);
    let unread = [("rust/gate/a/tests.rs", ASK), ("docs/a.sh", ASK)];
    assert_eq!(said("main-refs-unread", &unread), want);
    let clean = [("scripts/a.sh", "git log develop\n")];
    assert!(said("main-refs-clean", &clean).is_empty());
}
