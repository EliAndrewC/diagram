// What a delta owes, on scratch repositories: detected occasions, declared ones, the dedupe, the refusal for undeclared code, the
// command line.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use serde_json::json;

use super::super::tests::{
    cleared, commit, compound, drawn, drawn_as, events, feature, gits, hamlet, held, map, put,
    repo, sheet, started, unstarted,
};
use super::*;
use crate::Reply;

// Each test reads its own environment, never the session's exports: the readers below shadow the crate's.
fn own(root: &Path) -> Rooted {
    Rooted::with(root, &[])
}

fn owed(root: &Path, landing: bool) -> (String, Vec<Unit>, Vec<String>) {
    super::owed_in(&own(root), landing)
}

fn slugs(units: &[Unit]) -> Vec<String> {
    units.iter().map(Unit::slug).collect()
}

fn owed_slugs(root: &Path) -> Vec<String> {
    slugs(&all_owed(root).1)
}

fn cli_in(root: &Path, extra: &[&str]) -> Reply {
    let mut a = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
    a.extend(extra.iter().map(|s| (*s).to_owned()));
    super::cli_in(&a, &own(Path::new(".")))
}

#[test]
fn a_slug_is_file_safe_and_a_glyph_unit_names_its_map() {
    let u = Unit::new(
        "glyph-check",
        "Village Lane!",
        "Ochiba Magistracy",
        String::new(),
    );
    assert_eq!(u.slug(), "glyph-check--village-lane--ochiba-magistracy");
    assert_eq!(
        Unit::new("glyph-check", "x", "", String::new()).slug(),
        "glyph-check--x"
    );
    assert_eq!(
        Unit::new("size-audit", "--a--b--", "m", String::new()).slug(),
        "size-audit--a-b"
    );
}

// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn the_base_is_the_merge_base_else_head_else_nothing() {
    let empty = super::super::tests::dir("unborn");
    held(&empty);
    assert_eq!(
        base_of(&empty),
        (String::new(), "no commits yet".to_owned())
    );
    // with no base, every folder is new, every declared line owed, and untracked code needs declaring
    put(&empty, "map-data/x.py", "x\n");
    assert!(check_declared(&empty).is_some());
    // (a frozen exhibit, a map the pool holds that owes no review of its own)
    map(&empty, "pool/legacy", "m", &[]);
    feature(&empty, "900-x", "- [ ] T1\n\n## Occasions\n\n- gm-fix: m\n");
    assert_eq!(owed_slugs(&empty), ["fix-check--m"]);
    let r = repo("base");
    let head = git(&r, &["rev-parse", "HEAD"]).unwrap();
    let (b, desc) = base_of(&r);
    assert_eq!(b, head);
    assert!(desc.starts_with("origin/main (merge base "));
    gits(&r, "git update-ref -d refs/remotes/origin/main");
    let (b, desc) = base_of(&r);
    assert_eq!(b, head);
    assert_eq!(desc, format!("HEAD ({}; no origin/main)", &head[..8]));
    // an origin/main with no history in common: no merge base, so HEAD
    let tree = git(&r, &["rev-parse", "HEAD^{tree}"]).unwrap();
    let other = git(&r, &["commit-tree", &tree, "-m", "other"]).unwrap();
    gits(
        &r,
        &format!("git update-ref refs/remotes/origin/main {other}"),
    );
    assert!(base_of(&r).1.contains("no origin/main"));
}

#[test]
fn ink_classes_and_sheet_kinds_read_their_census() {
    assert_eq!(
        ink_classes(Some(r#"{"ink_classes": {"well": 1, "-": 2, "place": 3}}"#)),
        ["well".to_owned()].into()
    );
    assert!(ink_classes(Some("[1]")).is_empty());
    assert!(ink_classes(Some(r#"{"ink_classes": [1]}"#)).is_empty());
    assert!(ink_classes(Some("not json")).is_empty());
    assert!(ink_classes(None).is_empty());
    assert_eq!(
        sheet_kinds(Some(r#"<g data-kind="a"/><g data-kind="b"/>"#)).len(),
        2
    );
    assert!(sheet_kinds(None).is_empty());
}

// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
// Asserts REVIEW_OWED_ON_OCCASION.hand_drawn_exempt.
#[test]
fn new_maps_and_sheets_are_occasions_and_their_elements_too() {
    let r = repo("new");
    hamlet(&r, "old", &["well"]);
    commit(&r, "old map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    hamlet(&r, "fresh", &["well", "kiln"]);
    sheet(&r, "pool", "hall", &["engawa", "well"]);
    // a generated compound with no svg drawn yet is a sheet by its program, by the pool walk's precedence
    put(&r, "pool/compounds/genonly/genonly.compound.json", "{}");
    put(&r, "pool/hamlets/empty/readme.txt", "x");
    // a legacy hand-drawn map owes nothing; a legacy sheet keeps its review
    map(&r, "pool/legacy", "handmap", &["tannery"]);
    sheet(&r, "pool/legacy", "oldhall", &["altar"]);
    assert_eq!(
        owed_slugs(&r),
        [
            "settlement-review--fresh",
            "building-review--genonly",
            "building-review--hall",
            "building-review--oldhall",
            "glyph-check--altar--oldhall",
            "glyph-check--engawa--hall",
            "glyph-check--kiln--fresh",
            "size-audit--altar",
            "size-audit--engawa",
        ]
    );
    assert_eq!(
        pool_map_names(&r),
        ["fresh", "genonly", "hall", "handmap", "old", "oldhall"]
    );
    let units = all_owed(&r).1;
    let kiln = units.iter().find(|u| u.subject == "kiln").unwrap();
    assert_eq!(
        kiln.occasion,
        "'kiln' is new to the pool's legend (on the new map fresh)"
    );
}

// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn an_element_new_to_a_standing_map_is_owed_and_a_moved_folder_is_not_new() {
    let r = repo("element");
    hamlet(&r, "m", &["well"]);
    sheet(&r, "pool", "s", &["gate"]);
    put(&r, "pool/hamlets/m/m.notes.md", "notes\n");
    commit(&r, "maps");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    hamlet(&r, "m", &["well", "shrine"]);
    sheet(&r, "pool", "s", &["gate", "bell"]);
    let units = all_owed(&r).1;
    assert_eq!(
        slugs(&units),
        [
            "glyph-check--bell--s",
            "glyph-check--shrine--m",
            "size-audit--bell"
        ]
    );
    assert_eq!(units[1].occasion, "'shrine' is new to m");
    // renamed by the delta: no new map, its legend the one it had
    gits(&r, "git checkout -q -- pool && git mv pool/hamlets/m pool/hamlets/moved && git mv pool/hamlets/moved/m.json pool/hamlets/moved/moved.json && git mv pool/hamlets/moved/m.spec.json pool/hamlets/moved/moved.spec.json");
    commit(&r, "rename");
    assert!(owed_slugs(&r).is_empty(), "{:?}", owed_slugs(&r));
}

// A map is new to the pool unless git's rename detection over the delta says its spec moved with it from a folder the delta removed.
// Files that match a blob the base held do not make it moved: a new hamlet whose spec or notes match another's text owes its
// settlement-review.
// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn a_map_not_at_the_base_is_new_to_the_pool_whatever_its_files_hold() {
    let r = repo("newmatch");
    hamlet(&r, "m", &["well"]);
    put(&r, "pool/hamlets/m/m.notes.md", "notes\n");
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    // a new hamlet whose spec, census and notes are byte for byte m's
    hamlet(&r, "n", &["well"]);
    put(&r, "pool/hamlets/n/n.notes.md", "notes\n");
    commit(&r, "a new hamlet");
    assert_eq!(owed_slugs(&r), ["settlement-review--n"]);
    // a copy beside its source is new too: rename detection pairs only a path the delta removed
    for kind in ["spec.json", "json", "notes.md"] {
        let text = std::fs::read_to_string(r.join(format!("pool/hamlets/m/m.{kind}"))).unwrap();
        put(&r, &format!("pool/hamlets/c/c.{kind}"), &text);
    }
    commit(&r, "a copy");
    assert_eq!(
        owed_slugs(&r),
        ["settlement-review--c", "settlement-review--n"]
    );
}

// Each kind's spec, the file whose rename is its folder's.
#[test]
fn each_kind_names_its_spec() {
    let all = [
        Kind::Hamlet,
        Kind::Compound,
        Kind::HandSheet,
        Kind::Frozen,
        Kind::Report,
    ]
    .map(spec_suffix);
    assert_eq!(
        all,
        [
            Some(".spec.json"),
            Some(".compound.json"),
            Some(".svg"),
            Some(".json"),
            None
        ]
    );
}

// A live hamlet's legend is the Rust driver's ink census. Its tracked `<name>.json` is an older record that nothing writes now: read
// from that, an element only the driver draws would be new to no map, and owe no glyph-check.
// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn an_element_the_driver_draws_new_to_a_hamlet_is_owed() {
    let r = repo("driver");
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    // the driver draws a weir; the tracked manifest, never rewritten, still says the well alone
    drawn(&r, "m", &["well", "weir"]);
    let units = all_owed(&r).1;
    assert_eq!(slugs(&units), ["glyph-check--weir--m"]);
    assert_eq!(units[0].occasion, "'weir' is new to m");
}

// A hamlet whose drawing the cache does not serve as current, or whose record keeps no census, owes nothing from it and says why.
// Asserts REVIEW_OWED_ON_OCCASION.drawn_first.
#[test]
fn a_hamlet_drawing_not_current_or_with_no_census_is_a_problem() {
    let r = repo("driver-stale");
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    drawn(&r, "m", &["well", "weir"]);
    put(&r, "pool/hamlets/m/m.spec.json", "{\"seed\": 2}");
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{units:?}");
    assert_eq!(
        problems,
        ["pool/hamlets/m: its Rust drawing is not current, so the elements it draws are not known - `make map MAP=pool/hamlets/m` \
          draws it, and the reviews it owes are read from that; the units it HIDES until it is drawn, at least (its last drawing's; a \
          drawing older than the change hides more): glyph-check--weir--m"]
    );
    drawn_as(&r, "m", "{}");
    let problems = all_owed(&r).2;
    let (first, want) = (
        &problems[0],
        "its Rust drawing records no ink census (drawn before 449 T230)",
    );
    assert!(first.contains(want), "{first}");
    assert!(ruling("x", &[], &problems).contains(" | PROBLEMS: pool/hamlets/m: "));
}

// A generated compound's legend is its drawn `.svg`, read only where the cache serves the drawing as current now: read as last drawn, an
// edit to the program not redrawn would owe none of the reviews its new elements owe, and no caller would be told.
// Asserts REVIEW_OWED_ON_OCCASION.drawn_first.
#[test]
fn a_compound_drawing_not_current_is_a_problem_not_a_stale_legend() {
    let r = repo("compound-stale");
    compound(&r, "c", &["gate"]);
    commit(&r, "sheet");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    // drawn again with a bell, and current: owed
    compound(&r, "c", &["gate", "bell"]);
    assert_eq!(owed_slugs(&r), ["glyph-check--bell--c", "size-audit--bell"]);
    assert!(all_owed(&r).2.is_empty());
    // its program edited and not redrawn: the `.svg` as last drawn is no legend
    put(&r, "pool/compounds/c/c.compound.json", "{\"edited\": 1}");
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{units:?}");
    assert_eq!(
        problems,
        ["pool/compounds/c: its drawing is not current, so the elements it draws are not known - `make map MAP=pool/compounds/c` \
          draws it, and the reviews it owes are read from that; the units it HIDES until it is drawn, at least (its last drawing's; a \
          drawing older than the change hides more): glyph-check--bell--c, size-audit--bell"]
    );
    // a legacy compound is frozen, never drawn by the cache: what it has is read as it stands (here no `.svg`, so no legend), no problem
    put(&r, "pool/legacy/compounds/old/old.compound.json", "{}");
    let (_, units, problems) = all_owed(&r);
    assert_eq!(
        (slugs(&units), problems.len()),
        (vec!["building-review--old".to_owned()], 1)
    );
}

// A frozen sheet or spec is drawing code; its notes and manifest are not.
#[test]
fn a_frozen_maps_drawing_is_drawing_code() {
    for (file, is) in [
        ("s.svg", true),
        ("s.spec.json", true),
        ("s.compound.json", true),
        ("s.json", false),
        ("s.notes.md", false),
    ] {
        let path = format!("pool/legacy/compounds/s/{file}");
        assert_eq!(super::found(&super::CODE, &path), is, "{path}");
    }
}

// The base's census of a hamlet: main's mirror copy of its `.driver.json`, else (none there keeps a census) its tracked `<name>.json`
// at the base, else the mirror's copy of that. The tree is the coordinator's worktree under `<checkout>/.worktrees/`, and main's mirror
// is the layout resolver's main checkout.
// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn a_hamlets_base_census_is_the_mirrors_drawing_else_its_old_manifest() {
    let top = super::super::tests::dir("driver-mirror");
    held(&top);
    put(
        &top,
        ".gitignore",
        "*.driver.json\n.gencache/\nscripts/\nMakefile\n.worktrees/\n",
    );
    commit(&top, "base");
    let r = crate::layout_world::coordinator_of(&top);
    gits(
        &top,
        &format!("git worktree add -q --detach {}", r.display()),
    );
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    drawn(&r, "m", &["well", "weir", "kiln"]);
    // main's mirror drew the weir already: only the kiln is new
    put(
        &top,
        "pool/hamlets/m/m.driver.json",
        r#"{"ink_classes": {"well": 1, "weir": 1}}"#,
    );
    assert_eq!(owed_slugs(&r), ["glyph-check--kiln--m"]);
    // the mirror's drawing keeps no census: the base's tracked manifest, the well alone
    put(&top, "pool/hamlets/m/m.driver.json", "{}");
    assert_eq!(
        owed_slugs(&r),
        ["glyph-check--kiln--m", "glyph-check--weir--m"]
    );
    // no tracked manifest at the base either: the mirror's copy of it
    gits(&r, "git rm -q --cached pool/hamlets/m/m.json && git commit -qm untrack && git update-ref refs/remotes/origin/main HEAD");
    put(
        &top,
        "pool/hamlets/m/m.json",
        r#"{"ink_classes": {"well": 1, "kiln": 1}}"#,
    );
    assert_eq!(owed_slugs(&r), ["glyph-check--weir--m"]);
}

// A tree at `<checkout>/.worktrees/<role>` reads an untracked render of the base from the layout resolver's main checkout; the checkout
// itself reads no mirror of its own (its render is the delta, not the base).
#[test]
fn in_the_develop_branch_layout_an_untracked_render_is_read_from_the_main_checkout() {
    let top = super::super::tests::dir("mirror-layout");
    held(&top);
    put(&top, ".gitignore", "*.svg\n.worktrees/\n");
    put(&top, "pool/compounds/s/s.notes.md", "notes\n");
    sheet(&top, "pool", "s", &["gate"]);
    commit(&top, "sheet");
    gits(&top, "git update-ref refs/remotes/origin/main HEAD && git worktree add -q --detach .worktrees/b1");
    crate::layout_world::coordinator_of(&top);
    let wt = top.join(".worktrees/b1");
    sheet(&wt, "pool", "s", &["gate", "bell"]);
    // the base has no svg; the main checkout's copy has the gate, so only the bell is new
    assert_eq!(
        owed_slugs(&wt),
        ["glyph-check--bell--s", "size-audit--bell"]
    );
    // the checkout's own render is its delta: the gate is new to it
    assert_eq!(
        owed_slugs(&top),
        ["glyph-check--gate--s", "size-audit--gate"]
    );
    // with no copy in the main checkout either, the tree's whole sheet is new
    std::fs::remove_file(top.join("pool/compounds/s/s.svg")).unwrap();
    assert_eq!(owed_slugs(&wt).len(), 4);
}

const OCCASIONS: &str = "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn: well - redrawn\n- placement-changed: well on m - moved\n- placement-changed: well on nowhere\n- glyph-redrawn: ghost\n- new-form: m\n- new-program: granary s - the stores\n- gm-fix: m\n- none: nothing\n- bogus: x\n\n## Notes\n";

// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn a_feature_declares_its_occasions() {
    let r = repo("declared");
    hamlet(&r, "m", &["well"]);
    sheet(&r, "pool", "s", &["gate"]);
    commit(&r, "maps");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    feature(&r, "900-x", OCCASIONS);
    let (_, units, problems) = all_owed(&r);
    assert_eq!(
        slugs(&units),
        [
            "settlement-review--m",
            "building-review--s",
            "glyph-check--well--m",
            "size-audit--granary",
            "fix-check--m",
        ]
    );
    let well = units
        .iter()
        .find(|u| u.slug() == "glyph-check--well--m")
        .unwrap();
    assert_eq!(
        well.occasion,
        "declared glyph-redrawn (specs/open/features/900-x): redrawn; moved"
    );
    assert_eq!(
        problems,
        [
            // a map the pool does not hold owes no unit
            "`- placement-changed: well on nowhere` (specs/open/features/900-x) names `nowhere`, no pool map or sheet - the closest: m, s; write it \
             `- placement-changed: <element>` or `- placement-changed: <element> on <map>`, the element a class the map draws, the map \
             its folder's name",
            // an element no current drawing holds owes no unit
            "`- glyph-redrawn: ghost` (specs/open/features/900-x) names `ghost`, which no pool map or sheet draws - the closest drawn kinds: gate, \
             well; write the element as the drawing names it, or `- none: <why>` where nothing drawn is re-placed or redrawn",
            "specs/open/features/900-x: unknown occasion 'bogus' (one of glyph-redrawn, placement-changed, new-form, new-tier, layout-revised, new-program, gm-fix, none)",
        ]
    );
    let ruled = ruling("d", &units, &problems);
    assert!(ruled.starts_with(
        "owed against d: settlement-review:m on m (declared new-form (specs/open/features/900-x))"
    ));
    assert!(ruled.contains("glyph-check:well on m (") && ruled.contains(" | PROBLEMS: "));
    assert_eq!(
        ruling("d", &[], &[]),
        "no review owed against d: no occasion in the delta"
    );
    // the lines the base already had were judged when they landed
    commit(&r, "declared");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    task_files(
        &r.join("specs/open/features/900-x"),
        &(OCCASIONS.to_owned() + "\n## Occasions\n\n- gm-fix: other\n"),
    );
    assert!(owed_slugs(&r).is_empty());
    task_files(
        &r.join("specs/open/features/900-x"),
        &OCCASIONS.replace("- gm-fix: m", "- gm-fix: m - again"),
    );
    assert_eq!(owed_slugs(&r), ["fix-check--m"]);
}

// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn a_detected_unit_gathers_the_declared_waves_words() {
    let r = repo("merge");
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    hamlet(&r, "m", &["well", "kiln"]);
    feature(&r, "900-x", "- [ ] T1\n\n## Occasions\n\n- placement-changed: kiln on m - wave one\n- glyph-redrawn: kiln on m - wave one\n");
    let units = all_owed(&r).1;
    assert_eq!(units[0].occasion, "'kiln' is new to m: wave one");
}

// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn the_active_features_are_the_open_pointer_and_the_touched_unlanded_ones() {
    let r = repo("active");
    hamlet(&r, "m", &["well"]);
    feature(
        &r,
        "901-landed",
        "- [x] T1\n\n## Occasions\n\n- gm-fix: m\n",
    );
    put(&r, "specs/open/features/903-notasks/x.md", "x");
    commit(&r, "features");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    task_files(
        &r.join("specs/open/features/902-open"),
        "- [ ] T1\n\n## Occasions\n\n- gm-fix: m - open\n",
    );
    // the pointer names a closed feature, a later record written into its folder is no work of it
    put(
        &r,
        "specs/open/features/901-landed/note.md",
        "a later record\n",
    );
    put(&r, "specs/open/features/902-open/note.md", "x\n");
    put(&r, "specs/open/features/903-notasks/y.md", "x\n");
    put(&r, "specs/top.md", "x\n");
    commit(&r, "touch");
    let (_, units, _) = all_owed(&r);
    assert_eq!(slugs(&units), ["fix-check--m"]);
    assert_eq!(
        units[0].occasion,
        "declared gm-fix (specs/open/features/902-open): open"
    );
    // the pointer, open, declares; a pointer that is not JSON names none
    task_files(
        &r.join("specs/open/features/901-landed"),
        "- [ ] T2\n\n## Occasions\n\n- new-tier: m\n",
    );
    assert_eq!(owed_slugs(&r).len(), 2);
    put(&r, ".tooling/feature.json", "{");
    assert_eq!(owed_slugs(&r).len(), 2);
}

// A pointer kept from before its feature's directory moved still declares: the feature's files are untracked, so the delta names none
// of them and the pointer alone finds it.
// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn a_pointer_kept_from_before_the_move_still_declares() {
    let r = repo("active-moved");
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    feature(&r, "901-x", "- [ ] T1\n\n## Occasions\n\n- gm-fix: m\n");
    let point = |at: &str| {
        let text = format!("{{\"feature_directory\": \"{at}\"}}");
        put(&r, ".tooling/feature.json", &text);
        owed_slugs(&r)
    };
    assert_eq!(point("specs/777-gone"), Vec::<String>::new());
    assert_eq!(point("specs/open/features/901-x"), ["fix-check--m"]);
    assert_eq!(point("specs/901-x/"), ["fix-check--m"]);
}

// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn a_tweak_declares_in_its_commit_message() {
    let r = repo("tweak");
    hamlet(&r, "m", &["well"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    gits(&r, "git commit -q --allow-empty -m 'tweak' -m 'Occasion: glyph-redrawn: well - its second crossbar' -m 'Occasion: nonsense'");
    let units = all_owed(&r).1;
    assert_eq!(
        units[0].occasion,
        "declared glyph-redrawn (the delta's commit messages): its second crossbar"
    );
}

#[test]
fn a_section_and_its_lines_read_as_python_split_them() {
    assert_eq!(occasions_section("no section"), None);
    assert_eq!(
        occasions_section(
            "## Occasions  \r\n- a-b : c d  \u{2028}- x: y\r\n- not one\r## Next\n- z: w"
        ),
        Some(vec![
            ("a-b".to_owned(), "c d".to_owned()),
            ("x".to_owned(), "y".to_owned()),
            // a heading after a bare `\r` ends no section, since `^` follows `\n` alone
            ("z".to_owned(), "w".to_owned())
        ])
    );
    assert_eq!(occasions_section("## Occasions\n"), Some(Vec::new()));
}

// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn undeclared_drawing_code_is_refused() {
    let r = repo("code");
    assert_eq!(check_declared(&r), None);
    for i in 0..7 {
        put(&r, &format!("map-data/t{i}.py"), "x = 1\n");
    }
    put(&r, "map-data/tests/t.py", "x\n");
    put(&r, "pool/hamlets/m/m.svg", "<svg/>\n");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.starts_with("drawing or placement code moved (map-data/t0.py, map-data/t1.py, map-data/t2.py, map-data/t3.py, map-data/t4.py and 3 more)"));
}

// Committed drawing code is refused until the feature declares its occasion.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn committed_drawing_code_is_refused_until_an_occasion_is_declared() {
    let r2 = repo("code2");
    put(&r2, "map-data/x.py", "x\n");
    commit(&r2, "code");
    assert!(check_declared(&r2).unwrap().contains("(map-data/x.py)"));
    feature(&r2, "900-x", "- [ ] T1\n\n## Occasions\n\n- none: a test\n");
    assert!(check_declared(&r2).is_some());
    started(&r2, "900-x", "T1");
    feature(
        &r2,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- none: T1 - a test\n",
    );
    assert_eq!(check_declared(&r2), None);
}

// At a hand-in the work stands uncommitted on its base, so the delta has no commit messages: the `Occasion:` line of the message its
// commit will carry answers drawing code moved. A batch's fix-up depends on it, having no task section to declare in.
// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn at_a_hand_in_the_pending_message_s_occasion_line_answers_drawing_code_moved() {
    let r = repo("pending");
    let base = git(&r, &["rev-parse", "HEAD"]).unwrap();
    put(&r, "map-data/x.py", "x\n");
    gits(&r, "git add -A");
    let asked = |msg: &str| {
        karo_gate_core::delta_base::with(&base, || {
            karo_gate_core::pending_message::with(msg, || check_declared(&r))
        })
    };
    assert!(asked("fix-up: a gap").unwrap().contains("(map-data/x.py)"));
    let msg = "fix-up: a gap\n\nOccasion: none: a test closing a coverage gap\n";
    assert_eq!(asked(msg), None);
}

// Code the delta only moved is no change.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn drawing_code_only_moved_is_no_change() {
    let r3 = repo("code3");
    put(&r3, "map-data/a.py", "x = 1\n");
    commit(&r3, "a");
    gits(
        &r3,
        "git update-ref refs/remotes/origin/main HEAD && git mv map-data/a.py map-data/b.py",
    );
    assert_eq!(check_declared(&r3), None);
}

// Asserts GLYPH_CHECK_HOURLY.waiting_named.
#[test]
fn the_command_line_reads_as_argparse_did() {
    let r = repo("cli");
    hamlet(&r, "m", &["well"]);
    let out = |extra: &[&str]| cli_in(&r, extra);
    assert_eq!(out(&[]).stdout, "settlement-review--m\n");
    assert_eq!(
        out(&["--units"]).stdout,
        "settlement-review--m\tsettlement-review\tm\tm\ta map new to the pool\n"
    );
    let why = out(&["--why"]);
    assert!(why
        .stdout
        .starts_with("owed against origin/main (merge base "));
    assert!(why.stdout.contains("glyph checks owed and not yet due (feature 375 amendment 9 - on the feature's hour, or at landing): glyph-check--well--m (at landing)\n"));
    assert_eq!(
        out(&["--landing"]).stdout,
        "settlement-review--m\nglyph-check--well--m\n"
    );
    // what the push's review gate reads: the same units, one line each
    let rows = out(&["--landing", "--verdicts"]).stdout;
    let named: Vec<&str> = rows.lines().filter_map(|l| l.split('\t').next()).collect();
    assert_eq!(named, ["settlement-review--m", "glyph-check--well--m"]);
    // what the hourly checkpoint reads: a unit is answered by a verdict at the tree's engine key
    let answered = || out(&["--landing", "--answered"]).stdout;
    let none = "settlement-review--m\tno\nglyph-check--well--m\tno\n";
    assert_eq!(answered(), none);
    put(&r, ".git/key", "K");
    put(&r, "Makefile", "engine-key:\n\t@cat .git/key\n");
    let verdict = r#"{"verdict": "PASS", "engine_key": "K"}"#;
    put(
        &r,
        ".git/review-verdicts/settlement-review--m.json",
        verdict,
    );
    assert_eq!(answered(), none.replacen("no", "yes", 1));
    assert!(!out(&["--why", "--landing"]).stdout.contains("not yet due"));
}

// `--check-declared` through the command line.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn the_command_line_refuses_undeclared_code_until_an_occasion_is_declared() {
    let r = repo("cli-declared");
    hamlet(&r, "m", &["well"]);
    let out = |extra: &[&str]| cli_in(&r, extra);
    let refused = out(&["--check-declared"]);
    assert_eq!(
        (
            refused.code,
            refused
                .stdout
                .starts_with("drawing or placement code moved (pool/hamlets/m/m.spec.json)")
        ),
        (1, true)
    );
    started(&r, "900-x", "T1");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- none: T1 - a test\n",
    );
    assert_eq!(out(&["--check-declared"]).code, 0);
}

// `--undrawn` names each live map whose drawing the generation cache does not serve as current - a hamlet or a generated compound, whose
// elements are then not known - so the review gate can redraw it before it asks what is owed; a hand sheet (its `.svg` is its spec) and
// a legacy folder never.
// Asserts REVIEW_OWED_ON_OCCASION.drawn_first.
#[test]
fn the_command_line_names_the_maps_whose_drawing_is_not_current() {
    let r = repo("cli-undrawn");
    hamlet(&r, "m", &["well"]);
    sheet(&r, "pool", "hall", &["engawa"]);
    sheet(&r, "pool/legacy", "oldhall", &["altar"]);
    let out = |extra: &[&str]| cli_in(&r, extra);
    assert_eq!(out(&["--undrawn"]).stdout, "");
    // the hamlet edited and not redrawn; a compound whose program the cache never drew
    put(&r, "pool/hamlets/m/m.spec.json", "{\"seed\": 2}");
    put(&r, "pool/compounds/c/c.compound.json", "{}");
    let named = out(&["--undrawn"]);
    assert_eq!(
        (named.code, named.stdout.as_str()),
        (0, "compound\tpool/compounds/c\nhamlet\tpool/hamlets/m\n")
    );
    assert_eq!(out(&["--undrawn", "--why"]).code, 2);
    // a compound the cache serves as current is not listed
    let all = folders(&r);
    let listed = undrawn(&r, &all, &mut |d| d.name == "c");
    assert_eq!(listed, [("hamlet", "pool/hamlets/m".to_owned())]);
}

// The command line's refusals, its help, the landing mark and the glyph gate.
// Asserts GLYPH_CHECK_HOURLY.landing_due.
// Asserts GLYPH_CHECK_HOURLY.early_refused.
#[test]
fn the_command_line_refuses_what_argparse_refused_and_sets_the_marks() {
    let r = repo("cli-marks");
    hamlet(&r, "m", &["well"]);
    let out = |extra: &[&str]| cli_in(&r, extra);
    assert_eq!(out(&["--why", "--units"]).code, 2);
    assert_eq!(out(&["--landing-mark", "maybe"]).code, 2);
    assert_eq!(out(&["--glyph-gate"]).code, 2);
    assert!(out(&["--help"])
        .stdout
        .starts_with("usage: karo-gate reviews owed"));
    assert_eq!(out(&["--landing-mark", "on"]).code, 0);
    assert!(r.join(".git/glyph-landing").is_file());
    assert_eq!(out(&["--landing-mark", "off"]).code, 0);
    assert!(!r.join(".git/glyph-landing").exists());
    let gate = out(&["--glyph-gate", "glyph-check--well--m"]);
    assert_eq!(gate.code, 1);
    assert!(gate
        .stdout
        .starts_with("glyph-check--well--m is owed but not yet due - due at landing ("));
    assert_eq!(out(&["--glyph-dispatched", "glyph-check--well--m"]).code, 0);
    let not = cli(&["--root".to_owned(), "/".to_owned()]);
    assert_eq!(
        (not.code, not.stderr.as_str()),
        (1, "_review_owed: / is not a git repository\n")
    );
}

// Asserts GLYPH_CHECK_HOURLY.due_on_hour.
// Asserts GLYPH_CHECK_HOURLY.landing_due.
// Asserts GLYPH_CHECK_HOURLY.other_checks_unheld.
#[test]
fn the_glyph_hour_keeps_the_due_units_only() {
    let r = repo("hour");
    hamlet(&r, "m", &["well"]);
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(7200, "PreToolUse", false)]);
    assert_eq!(
        slugs(&owed(&r, false).1),
        ["settlement-review--m", "glyph-check--well--m"]
    );
    events(&r, "900-x", &[(60, "PreToolUse", false)]);
    assert_eq!(slugs(&owed(&r, false).1), ["settlement-review--m"]);
    assert_eq!(owed(&r, true).1.len(), 2);
}

#[test]
fn a_folder_of_one_name_in_both_trees_keeps_its_first_place() {
    let r = repo("twice");
    sheet(&r, "pool", "s", &["a"]);
    sheet(&r, "pool/legacy", "s", &["b"]);
    hamlet(&r, "z", &["b"]);
    let tree = Tree::read(&r);
    assert_eq!(tree.legends.get("s").unwrap(), &["b".to_owned()].into());
    assert_eq!(tree.legends.first_drawing("b"), "s");
    assert_eq!(tree.legends.first_drawing("nothing"), "");
    let _ = json!(null);
}

// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn a_map_in_a_repository_with_no_commits_is_new_to_the_pool() {
    let root = super::super::tests::dir("unborn-map");
    held(&root);
    put(&root, "pool/hamlets/m/m.spec.json", "{}");
    put(&root, "pool/hamlets/m/m.json", "{}");
    let (_, units, _) = super::owed(&root, true);
    assert_eq!(slugs(&units), ["settlement-review--m"]);
}

// A live folder the pool walk could not classify (a manifest with no spec) is no map: its elements are in no legend.
#[test]
fn an_unclassified_folder_draws_nothing() {
    let r = repo("unclassified");
    put(
        &r,
        "pool/hamlets/stray/stray.json",
        r#"{"ink_classes": {"kiln": 1}}"#,
    );
    hamlet(&r, "m", &["well"]);
    let tree = Tree::read(&r);
    assert!(tree.legends.get("stray").is_none());
    assert_eq!(tree.legends.first_drawing("kiln"), "");
    assert_eq!(tree.legends.first_drawing("well"), "m");
}

// The declarations' own refusals: a Rust stage's change, a declaration naming nothing or no pool map, and the one line that answers a
// delta.
mod declared;

// At a hand-in the units owed are read against the base it names, the work uncommitted on it: the merge base with origin/main would owe
// another task's staged batch below the base too.
// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn at_a_hand_in_the_units_owed_are_the_work_s() {
    let r = repo("hand-in");
    hamlet(&r, "m", &["well"]);
    commit(&r, "another task's staged batch");
    let base = git(&r, &["rev-parse", "HEAD"]).unwrap();
    hamlet(&r, "n", &["well"]);
    gits(&r, "git add -A");
    assert_eq!(
        owed_slugs(&r),
        [
            "settlement-review--m",
            "settlement-review--n",
            "glyph-check--well--m"
        ]
    );
    let (desc, units, _) = karo_gate_core::delta_base::with(&base, || all_owed(&r));
    assert_eq!(slugs(&units), ["settlement-review--n"]);
    assert_eq!(desc, format!("the hand-in base ({})", &base[..8]));
}

// A root that does not stand (gone since its delta was read) inside a repository is compared as written, and reads no mirror copy the
// checkout lacks.
#[test]
fn a_root_that_does_not_stand_reads_no_mirror_copy_the_checkout_lacks() {
    let d = karo_os::tempdir::TempDir::new("owed-mirror-gone");
    std::fs::create_dir_all(d.path().join(".git")).unwrap();
    crate::layout_world::name_coordinator(
        &d.path().join(".git"),
        &d.path().join(".worktrees/coordinator"),
    );
    assert_eq!(mirror_copy(&d.path().join("gone"), "pool/x.svg"), None);
}

// The test kept on the real program.
mod e2e {
    use super::super::super::tests::real_repo;
    use super::*;

    // Kept on real `git`: whether a map is new to the pool is git's own rename detection over the delta, read from the merge base with
    // `origin/main`; every other test here is answered by the repository in memory.
    #[test]
    fn a_renamed_map_and_a_new_one_are_told_apart_by_git_itself() {
        let r = real_repo("owed-real");
        hamlet(&r, "m", &["well"]);
        let spec = r#"{"name": "a spec long enough for its rename to be told"}"#;
        put(&r, "pool/hamlets/m/m.spec.json", spec);
        commit(&r, "map");
        let base = git(&r, &["rev-parse", "HEAD"]).unwrap();
        put(&r, ".git/refs/remotes/origin/main", &base);
        let moved = |from: &str, to: &str| std::fs::rename(r.join(from), r.join(to)).unwrap();
        moved("pool/hamlets/m", "pool/hamlets/moved");
        for kind in ["spec.json", "json"] {
            moved(
                &format!("pool/hamlets/moved/m.{kind}"),
                &format!("pool/hamlets/moved/moved.{kind}"),
            );
        }
        drawn(&r, "moved", &["well"]);
        hamlet(&r, "n", &["well"]);
        commit(&r, "one renamed, one new");
        assert_eq!(owed_slugs(&r), ["settlement-review--n"]);
    }
}
