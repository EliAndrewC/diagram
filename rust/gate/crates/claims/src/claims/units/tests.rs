// The units: a procedure document's sections, a Rust file's items, the tests' own JSON form, and the walk of `rust/`. The expected
// cores are written out, so that a change in how one is computed, which would owe every claim a new check, fails here.

use std::path::Path;

use serde_json::json;

use super::{
    all_rust_units, doc_units, from_json, items, rglob, rust_units, section_blocks, splitlines,
    splitlines_keep,
};
use crate::claims::tests::{fixture, BUILDINGS, LIB};
use crate::record::testkit::put;

#[test]
fn a_procedure_document_is_read_by_its_headings() {
    let units = doc_units(BUILDINGS, "map-data/buildings/drawing.md", None);
    let got: Vec<(&str, usize, usize, usize, &str)> = units
        .iter()
        .map(|u| {
            (
                u.qualname.as_str(),
                u.lineno,
                u.end_lineno,
                u.claims.len(),
                u.core.as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("Walls", 3, 13, 2, "5a446aed967da80f"),
            ("Deep", 14, 17, 0, "ade2e04867162908")
        ]
    );
    assert_eq!(
        units[0].blocks,
        vec!["Walls stand.", "- a list item continued", "| a | table |"]
    );
    assert!(units[0].line_keyed() && units[0].uid() == "map-data/buildings/drawing.md::Walls");
    let tops: &[&str] = &["Deep"];
    let only = doc_units(
        "## A\n\n### Deep\n<!-- Research: bad -->\n#### Under\n\n## B\n",
        "d.md",
        Some(tops),
    );
    assert_eq!(
        only.iter().map(|u| u.qualname.as_str()).collect::<Vec<_>>(),
        vec!["Deep", "Under"]
    );
    assert!(only[0].errors[0].contains("has no `<label> - <backing>`"));
    assert_eq!(
        section_blocks("para one\nline two\n\n- item\n  cont\n| a | b |\n|---|---|\n# head\nafter head\n<!-- x -->\n1) n\n"),
        vec!["para one line two", "- item cont", "| a | b |", "# head", "after head", "1) n"]
    );
}

#[test]
fn a_rust_file_is_read_by_its_items() {
    let found: Vec<(String, String, usize, usize)> = items(LIB, 0, "", false)
        .into_iter()
        .map(|(q, k, f, l, _, _)| (q, k, f, l))
        .collect();
    let want = [
        ("GAP", "constant", 10, 10),
        ("reach", "function", 13, 16),
        ("Thing.m", "method", 20, 24),
        ("helper", "function", 27, 29),
    ];
    assert_eq!(
        found,
        want.map(|(q, k, f, l)| (q.to_owned(), k.to_owned(), f, l))
            .to_vec()
    );
    let (errors, units) = rust_units(LIB, "rust/phases/src/lib.rs");
    assert!(errors.is_empty());
    let cores: Vec<(&str, &str, bool)> = units
        .iter()
        .map(|u| (u.qualname.as_str(), u.core.as_str(), u.inherited))
        .collect();
    assert_eq!(
        cores,
        vec![
            ("GAP", "2397112476f581b8", false),
            ("reach", "004681655ed00657", false),
            ("Thing.m", "08b04300c56f01ee", false),
            ("helper", "88d9634f1ba5eae9", true)
        ]
    );
    assert_eq!(units[3].claims[0].line, "plumbing - NONE");
    let odd = "impl<T> Foo<T> {\n    fn a() {}\n}\nimpl Bar for Baz {\n    const C: [u8; 2] = [1, 2];\n}\nstruct S;\nfn f() -> ([Pt; 4], f64) { let c = '{'; let s = \"}\\\"}\"; /* } */ // }\n 1 }\nfn g(x: &'a str) {}\nmod m {\n fn hidden() {}\n}\n#[expect(\n    x,\n    reason = \"y\"\n)]\nfn after() {}\nimpl Nothing\nfn unclosed() {";
    let names: Vec<(String, usize, usize)> = items(odd, 0, "", false)
        .into_iter()
        .map(|(q, _, f, l, _, _)| (q, f, l))
        .collect();
    let want = [
        ("Foo.a", 2, 2),
        ("Baz.C", 5, 5),
        ("S", 7, 7),
        ("f", 8, 9),
        ("g", 10, 10),
        ("after", 18, 18),
    ];
    assert_eq!(names, want.map(|(q, f, l)| (q.to_owned(), f, l)).to_vec());
    let (errors, units) = rust_units("// Research:\n//     bad\n\n// Research: x - NONE\nfn a() {}\n// Research: broken\nfn b() {}\n", "x.rs");
    assert_eq!(errors.len(), 1);
    assert!(units[1].claims.is_empty() && !units[1].inherited && units[1].errors.len() == 1);
}

#[test]
fn lines_split_as_python_splits_them() {
    assert_eq!(
        splitlines_keep("a\r\nb\rc\x0bd\ne"),
        vec!["a\r\n", "b\r", "c\x0b", "d\n", "e"]
    );
    assert_eq!(splitlines("a\r\nb\rc\u{2028}d\n"), vec!["a", "b", "c", "d"]);
    assert_eq!(splitlines("no end"), vec!["no end"]);
}

// The JSON form in which the tests write a deleted `.py` unit.
#[test]
fn a_unit_is_read_from_json() {
    let v = json!({"path": "l7r/a.py", "qualname": "T", "kind": "constant", "lineno": 3, "end_lineno": 5, "claims": ["t - NONE", "broken"],
                   "inherited": true, "core": "c", "errors": ["e"], "names": ["N=1"], "blocks": ["b"], "module_errors": ["m"]});
    let (u, errors) = from_json(&v);
    assert_eq!(
        (u.claims.len(), u.lineno, errors),
        (1, 3, vec!["m".to_owned()])
    );
    assert!(u.line_keyed());
    assert_eq!(from_json(&json!({})).0.qualname, "");
}

#[test]
fn the_rust_walk_skips_the_tooling_crates_and_targets_and_keeps_python_order() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let root = fixture("claims-units-walk");
    put(&root, "rust/phases/src/a-x/c.rs", "pub fn c() {}\n");
    put(&root, "rust/phases/src/a/b.rs", "pub fn b() {}\n");
    put(&root, "rust/browser/src/lib.rs", "pub fn launch() {}\n");
    // the embedder program holds no research claim either
    put(&root, "rust/embed/src/lib.rs", "pub fn cli() {}\n");
    put(&root, "rust/gate/src/lib.rs", "pub fn cli() {}\n");
    let paths: Vec<String> = rglob(&root.join("rust"), ".rs")
        .iter()
        .map(|p| super::rel(p, &root))
        .collect();
    assert!(
        paths.iter().position(|p| p.ends_with("a/b.rs"))
            < paths.iter().position(|p| p.ends_with("a-x/c.rs"))
    );
    let units = all_rust_units(&root, "", true).unwrap();
    assert!(units
        .iter()
        .all(|(u, _)| u.path.starts_with("rust/phases/src/") && !u.path.contains("target")));
    std::fs::write(root.join("rust/phases/src/bad.rs"), [0xff_u8]).unwrap();
    assert!(all_rust_units(&root, "", true).is_err());
    assert!(rglob(Path::new("/no/such/dir"), ".rs").is_empty());
}

// A new crate under `rust/` is walked with nothing declared, its `target/` and a parked copy left out, so that its claims are
// tracked from its first commit.
#[test]
fn a_new_crate_under_rust_is_walked_with_nothing_declared() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let root = crate::checks::scratch("claims-units-new-crate");
    let claimed = "// Research: the reach - NONE: plumbing\npub fn sheet() {}\n";
    put(&root, "rust/building_maps/src/lib.rs", claimed);
    put(&root, "rust/building_maps/src/sheet/walls.rs", claimed);
    put(&root, "rust/building_maps/target/debug/build/x.rs", claimed);
    put(&root, "rust/parked/building_maps/src/lib.rs", claimed);
    let units = all_rust_units(&root, "", true).unwrap();
    let keys: Vec<String> = units.iter().map(|(u, _)| u.key(&u.claims[0])).collect();
    assert_eq!(
        keys,
        vec![
            "rust/building_maps/src/lib.rs::sheet#the reach",
            "rust/building_maps/src/sheet/walls.rs::sheet#the reach"
        ]
    );
    for (inner, walked) in [
        ("building_maps/src/lib.rs", true),
        ("phases/src/lib.rs", true),
        ("gate/crates/claims/src/claims.rs", false),
        ("guard/src/lib.rs", false),
        ("browser/src/lib.rs", false),
        ("embed/src/lib.rs", false),
        ("parked/x.rs", false),
        ("building_maps/target/x.rs", false),
    ] {
        assert_eq!(super::walked(inner), walked, "{inner}");
    }
}

#[test]
fn a_statement_between_a_doc_and_its_item_ends_the_doc() {
    let got = items("// a doc\nuse x;\nfn a() {}\n", 0, "", false);
    assert_eq!(got[0].4, "");
}

// A `//` run directly above an item is its doc. The file's top `//` block, with a blank line after it, is its module header, which
// an item with no claim of its own inherits.
#[test]
fn a_plain_comment_form_carries_an_item_s_claim_and_the_module_s() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let (errors, units) = rust_units(
        "// The module.\n//\n// Research:\n//     the module - NONE: plumbing\n\n// Research: a's - GUESS: about 3 households\n#[must_use]\nfn a() {}\n\n// a note, a blank line from its item\n\nfn b() {}\n",
        "x.rs",
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(units[0].claims[0].label, "a's");
    assert!(!units[0].inherited);
    assert_eq!(units[1].claims[0].label, "the module");
    assert!(units[1].inherited);
    // a block running straight into an item is that item's doc, never the module's
    let (_, units) = rust_units(
        "// Research: c - NONE: plumbing\nfn c() {}\nfn d() {}\n",
        "x.rs",
    );
    assert!(!units[0].inherited && units[1].claims.is_empty());
}

// A raw literal's inner quotes and backslashes do not end it, so the statics after one keep their own units. Read as a plain
// string, `r#"\sid="..."#` would close at its first inner quote and the next statics would run into its unit.
#[test]
fn a_raw_string_ends_at_its_own_close() {
    let text = "static A: &str = r#\"\\sid=\"([^\"]+)\"\"#;\nstatic B: &[u8] = br##\"a\"# \"##;\nstatic C: &str = r\"\\\";\nstatic D: u8 = 1;\nfn r#type() {}\nstatic E: &str = r#\"open";
    let names: Vec<(String, usize, usize)> = items(text, 0, "", false)
        .into_iter()
        .map(|(q, _, f, l, _, _)| (q, f, l))
        .collect();
    let want = [
        ("A", 1, 1),
        ("B", 2, 2),
        ("C", 3, 3),
        ("D", 4, 4),
        ("r", 5, 5),
        ("E", 6, 6),
    ];
    assert_eq!(names, want.map(|(q, f, l)| (q.to_owned(), f, l)).to_vec());
}

#[test]
fn only_a_line_that_can_open_an_item_is_asked_the_item_pattern() {
    // a blank line, a `use`, a comment or an expression line cannot match the pattern's opening words, so it is never asked
    let source = "use std::path::Path;\n\n// a comment\nuse super::x;\n\npub fn a() {}\n  \u{2003}const B: u8 = 1;\nlet x = 2;\nfnord();\nimpl A {\n    fn m() {}\n}\n";
    super::ITEM_ASKED.with(|n| n.set(0));
    let got: Vec<String> = items(source, 0, "", false)
        .into_iter()
        .map(|i| i.0)
        .collect();
    assert_eq!(got, ["a", "B", "A.m"]);
    // `pub fn a`, `const B`, `fnord();` (opens with `fn`), `impl A` and `fn m`: five, of twelve lines
    assert_eq!(super::ITEM_ASKED.with(std::cell::Cell::get), 5);
}

// A document that is no procedure is read as it stands, the parts beside it never joined to it.
#[test]
fn a_document_no_procedure_names_is_read_as_it_stands() {
    let root = l7r_os::tempdir::TempDir::new("claims-units-plain-doc");
    put(root.path(), "docs/other.md", "# Other\n\n## Parts\n");
    put(root.path(), "docs/other/part-1.md", "a part\n");
    let got = super::procedure_text(root.path(), "docs/other.md").unwrap();
    assert_eq!(got.as_deref(), Some("# Other\n\n## Parts\n"));
}

// Would catch a hand-in that moves a claimed unit and asks no rekey, its row left at the old key, or one of tooling alone that reads every
// unit for nothing.
#[test]
fn a_rekey_is_owed_only_by_what_can_move_a_row() {
    use crate::claims::rekeys;
    for path in [
        "rust/hamlet/src/a.rs",
        "docs/generated/claims-index.json",
        "rust/gate/crates/claims/claims-deferred.json",
        ".settings/claims-deferred.json",
        "map-data/buildings/drawing.md",
        "map-data/buildings/drawing/part-2.md",
    ] {
        assert!(rekeys(path), "{path}");
    }
    for path in [
        "rust/gate/crates/land/src/a.rs",
        "rust/guard/a.rs",
        "rust/hamlet/Cargo.toml",
        "map-data/buildings/drawing-old.md",
        "docs/a.md",
        "specs/open/standalone-tasks/S1.md",
    ] {
        assert!(!rekeys(path), "{path}");
    }
}
