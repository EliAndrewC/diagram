use super::{Lists, Matter, Side};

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
        (
            "{}",
            r#"[{"path": "a", "reason": "r"}]"#,
            "a `factory` of `held` or `used`",
        ),
        (
            "{}",
            r#"[{"path": "a", "factory": "baked", "reason": "r"}]"#,
            "a `factory` of `held` or `used`",
        ),
    ];
    for (sides, by_hand, says) in cases {
        let refused = Lists::of(sides, by_hand).unwrap_err();
        assert!(refused.contains(says), "{refused}");
    }
}

// Asserts MAP_DECISIONS_MARKED_APART.about_maps_marked: the committed marks are read.
// The lists as committed can be read, and hold what the feature settles in words: the settings, these lists among them, and the research
// tools on the map project's side; and the decisions' marks are read beside them.
#[test]
fn the_committed_lists_are_read() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let lists = Lists::read(&root).unwrap();
    let cases = [
        (".settings/split/sides.json", Side::Settings),
        ("rust/gate/crates/research/src/lib.rs", Side::MapProject),
        ("rust/gate/crates/split/src/lib.rs", Side::Factory),
        (
            "docs/process/DOORS_SHOW_THE_WAY_IN/why.md",
            Side::MapProject,
        ),
        (
            "docs/process/MAP_DECISIONS_MARKED_APART/why.md",
            Side::Factory,
        ),
    ];
    // a file of the other side is not here once the two repositories are parted
    for (path, side) in cases.into_iter().filter(|(p, _)| root.join(p).exists()) {
        assert_eq!(lists.side(path), Some(side), "{path}");
    }
}

fn decision(name: &str, ident: &str) -> (String, String) {
    (name.to_owned(), ident.to_owned())
}

// Would catch a mark passed over, which sends a decision to the wrong repository, and an unmarked one taken for the map project's.
// Asserts MAP_DECISIONS_MARKED_APART.about_maps_marked. Asserts MAP_DECISIONS_MARKED_APART.unmarked_is_tooling.
#[test]
fn a_decision_is_on_the_side_its_own_mark_gives() {
    let mut lists = Lists::of(r#"{"factory": ["docs/process/"]}"#, "[]").unwrap();
    let decisions = [
        decision("DOORS_DRAWN", r#"{"about": "maps"}"#),
        decision("TREES_HELD", "{}"),
    ];
    lists.take_marks(&decisions).unwrap();
    let of = |file: &str| lists.side(&format!("docs/process/{file}"));
    assert_eq!(of("DOORS_DRAWN/why.md"), Some(Side::MapProject));
    assert_eq!(of("TREES_HELD/why.md"), Some(Side::Factory));
    assert_eq!(of("checklist.md"), Some(Side::Factory));
}

// Would catch a second home for a decision's side, which once disagreed with the marks on 26 of 297, and a misspelled mark read as none.
// Asserts MAP_DECISIONS_MARKED_APART.mark_alone_places.
#[test]
fn a_decision_placed_by_a_list_or_marked_with_another_word_is_refused() {
    let row = r#"{"map project": ["docs/process/DOORS_DRAWN/"]}"#;
    let hand = r#"[{"path": "docs/process/DOORS_DRAWN/", "side": "factory", "reason": "r"}]"#;
    let cases = [
        (row, "[]", r#"{"about": "maps"}"#, "whose own mark alone"),
        ("{}", hand, "{}", "whose own mark alone"),
        (
            "{}",
            "[]",
            r#"{"about": "map"}"#,
            "`about` is \"map\"; it is \"maps\" or left out",
        ),
        ("{}", "[]", "{", "docs/process/DOORS_DRAWN/ident.json: EOF"),
    ];
    for (sides, by_hand, ident, says) in cases {
        let mut lists = Lists::of(sides, by_hand).unwrap();
        let refused = lists.take_marks(&[decision("DOORS_DRAWN", ident)]);
        let refused = refused.unwrap_err();
        assert!(refused.contains(says), "{refused}");
    }
}

// Would catch a mark that moves its file to another side, and one that outlived its files and is not named.
#[test]
fn a_mark_says_what_a_file_holds_and_leaves_its_side_alone() {
    let hand = r#"[{"path": "cakes/", "factory": "used", "reason": "r"},
        {"path": "tools/a.md", "side": "map project", "factory": "held", "reason": "r"}]"#;
    let sides = r#"{"map project": ["cakes/"], "factory": ["tools/", "cakes/tin.rs"]}"#;
    let lists = Lists::of(sides, hand).unwrap();
    let (side, matter) = (|p| lists.side(p), |p| lists.matter(p));
    assert_eq!(side("cakes/tin.rs"), Some(Side::Factory));
    assert_eq!(matter("cakes/plum.md"), Some(Matter::Used));
    assert_eq!(side("tools/a.md"), Some(Side::MapProject));
    assert_eq!(matter("tools/a.md"), Some(Matter::Held));
    assert_eq!(matter("tools/b.md"), None);
    let files = ["tools/a.md", "tools/b.md", "cakes/tin.rs"].map(str::to_owned);
    assert_eq!(lists.idle(&files), Vec::<&str>::new());
    assert_eq!(
        lists.idle(&files[..2]),
        ["cakes/", "cakes/", "cakes/tin.rs"]
    );
}
