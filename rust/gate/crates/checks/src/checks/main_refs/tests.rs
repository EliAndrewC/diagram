use super::{judged, lines_of, over, scan, LISTED};
use crate::checks::tests::repo;
use l7r_gate_core::ci::fixtures::{git, put};

// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
// Would catch a check that names main beside the helper passed over, and a listed file, prose, a comment or a test refused.
#[test]
fn a_source_that_names_main_is_named_by_its_line_unless_it_is_listed() {
    let root = repo("main-refs");
    let ask = "fn a() {}\nlet b = git(&[\"merge-base\", \"HEAD\", \"origin/main\"]);\n";
    put(&root, "rust/gate/crates/a/src/a.rs", ask);
    put(&root, "rust/gate/crates/lands/src/deep/b.rs", ask);
    put(&root, "rust/gate/crates/a/src/a/tests.rs", ask);
    put(&root, "rust/building_maps/src/c.rs", ask);
    put(
        &root,
        "rust/guard/prose.rs",
        "// origin/main\nsay(\"not on origin/main yet\");\n",
    );
    put(
        &root,
        "scripts/x.sh",
        "# origin/main\ngit log refs/heads/main\n",
    );
    git(&root, &["add", "rust"]);
    let listed = [
        ("rust/gate/crates/lands/", "lands"),
        ("rust/guard/prose.rs", "once"),
    ];
    let said = over(&root, &listed);
    let starts: Vec<&str> = said.iter().filter_map(|s| s.split(" - ").next()).collect();
    assert_eq!(
        starts,
        [
            "rust/gate/crates/a/src/a.rs:2: names main",
            "scripts/x.sh:2: names main",
            "rust/guard/prose.rs: names main no more",
        ]
    );
    assert!(said[0].contains("l7r_os::work_base"), "{}", said[0]);
}

// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
#[test]
fn a_range_is_read_and_a_file_s_own_unit_tests_are_not() {
    let text = "f(\"{base}..origin/main\")\n#[cfg(test)]\nfn only() {}\n#[cfg(test)]\nmod tests {\n\"origin/main\"\n";
    assert_eq!(lines_of("a.rs", text), [1]);
    assert!(judged("scripts/hooks/l7r-hook") && judged("scripts/a.py"));
    assert!(!judged("scripts/a.json") && !judged("rust/guard/x/start_tests.rs"));
}

// Asserts WORK_COMPARED_WITH_DEVELOP.main_name_refused.
// Every row of the list gives its reason, and over a tree that holds none of its files each is asked to go.
#[test]
fn every_row_has_a_reason_and_goes_with_its_file() {
    assert_eq!(scan(&repo("main-refs-none")).len(), LISTED.len());
    assert!(LISTED.iter().all(|(_, why)| !why.trim().is_empty()));
}
