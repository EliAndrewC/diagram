use super::{Lists, Side};

const SIDES: &str = r#"{
  "factory": ["tools/", "tools/bakery/oven/", "notes/*/plan.md", "even/a*"],
  "map project": ["tools/bakery/", "tools/one.rs", "even/*b", "loaf-*/"],
  "project settings": ["set.json"]
}"#;
const BY_HAND: &str = r#"[{"path": "tools/two.rs", "side": "map project", "reason": "it bakes"}]"#;

// Would catch a shorter pattern winning over a longer one, a `*` running on into the next folder, a file taken for a folder, a hand placing
// passed over, and a file guessed at where two patterns of one length disagree.
#[test]
fn a_file_is_on_the_side_of_the_longest_pattern_that_fits_it() {
    let lists = Lists::of(SIDES, BY_HAND).unwrap();
    let cases = [
        ("tools/x.rs", Some(Side::Factory)),
        ("tools/bakery/x.rs", Some(Side::MapProject)),
        ("tools/bakery/oven/x.rs", Some(Side::Factory)),
        ("tools/one.rs", Some(Side::MapProject)),
        ("tools/one.rs.md", Some(Side::Factory)),
        ("tools/two.rs", Some(Side::MapProject)),
        ("notes/monday/plan.md", Some(Side::Factory)),
        ("notes/monday/late/plan.md", None),
        ("notes/monday", None),
        ("loaf-brød/crumb", Some(Side::MapProject)),
        ("even/ax", Some(Side::Factory)),
        ("even/ab", None),
        ("set.json", Some(Side::Settings)),
        ("elsewhere", None),
    ];
    for (path, side) in cases {
        assert_eq!(lists.side(path), side, "{path}");
    }
}

#[test]
fn a_pattern_that_fits_no_file_is_named() {
    let lists = Lists::of(r#"{"factory": ["tools/", "gone/"]}"#, BY_HAND).unwrap();
    let paths = ["tools/x.rs".to_owned()];
    assert_eq!(lists.idle(&paths), ["tools/two.rs", "gone/"]);
}

// Would catch a mistyped list read as an empty one, which would show its files as unplaced and not say why.
#[test]
fn a_list_of_the_wrong_form_is_refused_with_what_is_wrong() {
    let cases = [
        ("{", "[]", "sides.json: EOF"),
        ("[]", "[]", "each side's name holds a list"),
        (
            r#"{"factory": "tools/"}"#,
            "[]",
            "each side's name holds a list",
        ),
        (r#"{"factory": [1]}"#, "[]", "each side's name holds a list"),
        (
            r#"{"bakery": []}"#,
            "[]",
            "no side `bakery`; there are factory, map project, project settings",
        ),
        (
            r#"{"factory": ["a"], "map project": ["a"]}"#,
            "[]",
            "sides.json: `a` is listed twice",
        ),
        ("{}", "{}", "a list of rows"),
        (
            "{}",
            r#"[{"path": "a", "side": "factory", "reason": " "}]"#,
            "a `reason`",
        ),
        (
            "{}",
            r#"[{"path": "a", "side": "oven", "reason": "r"}]"#,
            "by-hand.json: no side `oven`",
        ),
    ];
    for (sides, by_hand, says) in cases {
        let refused = Lists::of(sides, by_hand).unwrap_err();
        assert!(refused.contains(says), "{refused}");
    }
}

// The lists as committed can be read, and hold what the feature settles in words: the settings, these lists among them, and the research
// tools on the map project's side.
#[test]
fn the_committed_lists_are_read() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let lists = Lists::read(&root).unwrap();
    let cases = [
        (".settings/split/sides.json", Side::Settings),
        ("rust/gate/crates/research/src/lib.rs", Side::MapProject),
        ("rust/gate/crates/split/src/lib.rs", Side::Factory),
    ];
    for (path, side) in cases {
        assert_eq!(lists.side(path), Some(side), "{path}");
    }
}
