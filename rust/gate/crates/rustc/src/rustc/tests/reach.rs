// The tests that a change reaches, in the changed crates and in those of the run built on them (`kept/reach.rs`).

use super::*;
use crate::rustc::kept::own_reached;

// A small workspace, committed: `plan`, `land` building on it with a test reaching its tick and one that does not, the gate's binary
// building on `land` with a test of its own, and `core`, building on neither.
fn shape() -> TempDir {
    let root = scratch("rustc-reach");
    let make = |dir: &str, deps: &str, lib: &str| {
        std::fs::create_dir_all(root.join(format!("rust/{dir}/src"))).unwrap();
        let manifest = format!(
            "[package]\nname = \"{}\"\n[dependencies]\n{deps}",
            dir.replace('/', "_")
        );
        std::fs::write(root.join(format!("rust/{dir}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/src/lib.rs")), lib).unwrap();
    };
    make(
        "gate/crates/plan",
        "",
        "//! x\npub const WIDE: bool = true;\n\npub fn tick_gate(x: u8) -> bool {\n    held(x)\n}\n\nfn held(x: u8) -> bool {\n    x > 1\n}\n\npub fn other() -> u8 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn holds() {\n        assert!(super::held(2));\n    }\n}\n",
    );
    make(
        "gate/crates/land",
        "plan = { path = \"../plan\" }\n",
        "//! x\npub struct Land;\n\nimpl Land {\n    pub fn tick(&self) -> bool {\n        plan::tick_gate(2)\n    }\n}\n\npub fn untouched() -> u8 {\n    plan::other()\n}\n\npub fn wide() -> bool {\n    plan::WIDE\n}\n\npub fn held() -> bool {\n    true\n}\n\npub fn tick_gate() -> bool {\n    false\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn its_own_held() {\n        assert!(super::held());\n    }\n\n    #[test]\n    fn its_own_gate() {\n        assert!(!super::tick_gate());\n    }\n\n    #[test]\n    fn a_tick_refuses() {\n        assert!(super::Land.tick());\n    }\n\n    #[test]\n    fn untouched_stays() {\n        assert_eq!(super::untouched(), 1);\n    }\n\n    #[test]\n    fn wide_is_wide() {\n        assert!(super::wide());\n    }\n}\n",
    );
    make(
        "gate",
        "land = { path = \"crates/land\" }\n",
        "//! x\npub use land::untouched;\n\n#[test]\nfn the_binary_s_own() {\n    assert_eq!(land::untouched(), 1);\n}\n",
    );
    make("gate/crates/core", "", "//! x\n");
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    fakes::held(&root);
    commit(&root);
    root
}

// The work tree committed, so that what a test edits after it is the whole change.
fn commit(root: &Path) {
    fakes::commit(root, "shape");
}

// `plan`'s lib.rs with `from` replaced by `to`, in the work tree.
fn edit(root: &Path, from: &str, to: &str) {
    let lib = root.join("rust/gate/crates/plan/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    assert!(text.contains(from), "{from}");
    std::fs::write(&lib, text.replacen(from, to, 1)).unwrap();
}

fn manifests(root: &Path, dirs: &[&str]) -> Vec<PathBuf> {
    dirs.iter()
        .map(|d| root.join(format!("rust/{d}/Cargo.toml")))
        .collect()
}

// The tests reached in `land` and in the gate's binary, by the crate's directory under `rust/`, for a change against HEAD.
fn reaching(root: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let named = manifests(root, &["gate/crates/plan", "gate/crates/land", "gate"]);
    let (_, each) = own_reached(root, &named, "HEAD")?;
    Ok(each
        .into_iter()
        .skip(1)
        .map(|(m, tests)| {
            let dir = m.parent().unwrap().strip_prefix(root.join("rust")).unwrap();
            let hit = tests.into_iter().filter(|t| t.1).map(|t| t.0).collect();
            (dir.display().to_string(), hit)
        })
        .collect())
}

// The tests of `plan` alone that a change against HEAD reaches.
fn hit_in_plan(root: &Path) -> Vec<String> {
    let (_, each) = own_reached(root, &manifests(root, &["gate/crates/plan"]), "HEAD").unwrap();
    let tests = each.into_iter().flat_map(|(_, tests)| tests);
    tests.filter(|t| t.1).map(|t| t.0).collect()
}

// The names a change of `plan` against HEAD changes.
fn changed(root: &Path) -> Result<Vec<String>, String> {
    let named = manifests(root, &["gate/crates/plan"]);
    own_reached(root, &named, "HEAD").map(|got| got.0)
}

// `plan`'s private `held` changed: its public caller `tick_gate` crosses to `land`, met there as `plan::tick_gate(`. The name `held`
// itself never crosses, and `land`'s own `tick_gate`, called as `super::tick_gate(`, is not `plan`'s, so `land`'s own `held` and
// `tick_gate` and their tests stay unreached. Catches a change taken as a change of the like-named function of every crate in the run.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_private_helper_s_change_reaches_the_dependent_test_that_calls_its_public_caller_alone() {
    let root = shape();
    edit(&root, "    x > 1\n", "    x > 2\n");
    assert_eq!(
        reaching(&root).unwrap(),
        [
            (
                "gate/crates/land".to_owned(),
                vec!["tests::a_tick_refuses".to_owned()]
            ),
            ("gate".to_owned(), vec![])
        ]
    );
}

// A bare call is the function its module sees: `land`'s `side` has its own private `tick`, so its `sided`'s `tick()` is not
// `Land::tick`, and `Other::tick()` is `Other`'s. Matched by bare names alone, a change would reach nearly every test through like-named
// helpers (`run`, `take`, `put`, `of`). A method call, a `use` (a glob's too) and a path through `crate::` or `super::` still reach.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_bare_call_reaches_only_the_function_its_module_sees() {
    let root = shape();
    let lib = root.join("rust/gate/crates/land/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, text.replacen("//! x\n", "//! x\npub mod side;\n", 1)).unwrap();
    std::fs::write(
        root.join("rust/gate/crates/land/src/side.rs"),
        "//! x\nfn tick() -> bool {\n    true\n}\n\npub fn sided() -> bool {\n    tick()\n}\n\npub fn through() -> bool {\n    crate::Land.tick()\n}\n\npub fn pathed() -> bool {\n    crate::side::nested::via()\n}\n\nstruct Other;\n\nimpl Other {\n    fn tick() -> bool {\n        true\n    }\n}\n\npub fn typed() -> bool {\n    Other::tick()\n}\n\nmod nested {\n    use super::through as it;\n\n    pub fn via() -> bool {\n        it()\n    }\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn a_same_named_helper() {\n        assert!(sided());\n    }\n\n    #[test]\n    fn a_glob_import() {\n        assert!(through());\n    }\n\n    #[test]\n    fn an_import_and_a_path() {\n        assert!(super::pathed());\n    }\n\n    #[test]\n    fn a_type_s_own() {\n        assert!(typed());\n    }\n}\n",
    )
    .unwrap();
    commit(&root);
    edit(&root, "    x > 1\n", "    x > 2\n");
    assert_eq!(
        reaching(&root).unwrap()[0].1,
        [
            "side::tests::a_glob_import".to_owned(),
            "side::tests::an_import_and_a_path".to_owned(),
            "tests::a_tick_refuses".to_owned()
        ]
    );
}

// A passed name is met by a bare call only where the caller's module imports it from the crate it crosses from: `land`'s own `tick_gate`
// and its test stay unreached though `outer` imports `plan::tick_gate`, and an `as` or a glob of `plan` reaches. Otherwise one `use`
// anywhere in a crate would have every `name(` in it read as a call of the passed function, even the definition of an unrelated `fn
// cli(`.
//
// A passed function is met by a path or an import naming where it is, by a segment of its module path or its crate's name, so
// `plan::side::tick_gate(` is not `plan`'s root `tick_gate`.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_passed_name_is_met_by_a_bare_call_only_through_its_module_s_own_import() {
    let root = shape();
    let plan = root.join("rust/gate/crates/plan/src/lib.rs");
    let text = std::fs::read_to_string(&plan).unwrap();
    let side = "pub mod side {\n    pub fn tick_gate() -> bool {\n        true\n    }\n}\n";
    std::fs::write(&plan, text + side).unwrap();
    commit(&root);
    let lib = root.join("rust/gate/crates/land/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, text.replacen("//! x\n", "//! x\npub mod outer;\n", 1)).unwrap();
    std::fs::write(
        root.join("rust/gate/crates/land/src/outer.rs"),
        "//! x\nuse plan::tick_gate;\n\npub fn imported() -> bool {\n    tick_gate(2)\n}\n\nmod aliased {\n    use plan::tick_gate as gate;\n\n    pub fn al() -> bool {\n        gate(3)\n    }\n}\n\nmod globbed {\n    use plan::*;\n\n    pub fn gl() -> bool {\n        tick_gate(4)\n    }\n}\n\nmod pathed {\n    use plan as p;\n\n    pub fn pa() -> bool {\n        p::tick_gate(5)\n    }\n}\n\npub fn sided() -> bool {\n    plan::side::tick_gate()\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t_imported() {\n        assert!(super::imported());\n    }\n\n    #[test]\n    fn t_aliased() {\n        assert!(super::aliased::al());\n    }\n\n    #[test]\n    fn t_globbed() {\n        assert!(super::globbed::gl());\n    }\n\n    #[test]\n    fn t_pathed() {\n        assert!(super::pathed::pa());\n    }\n\n    #[test]\n    fn t_sided() {\n        assert!(super::sided());\n    }\n}\n",
    )
    .unwrap();
    commit(&root);
    edit(&root, "    x > 1\n", "    x > 2\n");
    assert_eq!(
        reaching(&root).unwrap()[0].1,
        [
            "outer::tests::t_aliased".to_owned(),
            "outer::tests::t_globbed".to_owned(),
            "outer::tests::t_imported".to_owned(),
            "outer::tests::t_pathed".to_owned(),
            "tests::a_tick_refuses".to_owned()
        ]
    );
}

// The calls `scope.rs` resolves, one test of `land`'s `more` each (`reach_scope.txt`, read and never compiled): a module brought in
// under an `as`, by a glob or through `self::inner::super`, a path through a type no block names, `Self::` in a free function and a
// generic's `<T as U>::` reach `Land::tick`, a method taking `self`; `Holder`'s own `tick`, a `Self::` of `Ticks`, `std::`, a path
// leaving the modules, a cycle of globs or of imports reach nothing - nor a `.tick_gate()`, as `plan`'s `tick_gate` takes no
// `self`. The gate's binary meets `Land::tick` by a method, as it takes `self`.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_call_reaches_through_modules_imports_and_blocks_and_a_method_only_a_function_taking_self() {
    let root = shape();
    let land = root.join("rust/gate/crates/land/src");
    let lib = std::fs::read_to_string(land.join("lib.rs")).unwrap();
    std::fs::write(
        land.join("lib.rs"),
        lib.replacen("//! x\n", "//! x\npub mod more;\n", 1),
    )
    .unwrap();
    std::fs::write(land.join("more.rs"), include_str!("reach_scope.txt")).unwrap();
    let gate = root.join("rust/gate/src/lib.rs");
    let text = std::fs::read_to_string(&gate).unwrap();
    std::fs::write(
        &gate,
        text + "\n#[test]\nfn the_binary_ticks() {\n    assert!(land::Land.tick());\n}\n",
    )
    .unwrap();
    commit(&root);
    edit(&root, "    x > 1\n", "    x > 2\n");
    let got = reaching(&root).unwrap();
    let more: Vec<&str> = got[0]
        .1
        .iter()
        .filter_map(|t| t.strip_prefix("more::tests::"))
        .collect();
    assert_eq!(
        more,
        [
            "t_by_alias",
            "t_by_default",
            "t_by_generic",
            "t_by_super_path",
            "t_by_thru",
            "t_by_unknown_type",
            "t_leaf",
            "t_selfish"
        ]
    );
    assert_eq!(got[1].1, ["the_binary_ticks"]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_item_reaches_by_its_name_a_changed_test_no_other_and_a_use_line_nothing() {
    let root = shape();
    edit(
        &root,
        "pub const WIDE: bool = true;",
        "pub const WIDE: bool = false;",
    );
    edit(
        &root,
        "        assert!(super::held(2));",
        "        assert!(super::held(3));",
    );
    edit(&root, "//! x\n", "//! x\nuse std::fmt::Write as _;\n");
    assert_eq!(
        reaching(&root).unwrap()[0].1,
        ["tests::wide_is_wide".to_owned()]
    );
    assert_eq!(changed(&root).unwrap(), ["WIDE", "holds"]);
}

// `land`'s public `WIDER` holds `plan`'s changed `WIDE`, and the gate's binary names `WIDER`: the change is met two crates on, while
// `land`'s private `NARROW` stays its own and the binary's like-named one is not it.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_item_of_another_crate_naming_a_changed_one_passes_it_on_where_it_is_public() {
    let root = shape();
    let add = |dir: &str, text: &str| {
        let lib = root.join(format!("rust/{dir}/src/lib.rs"));
        let was = std::fs::read_to_string(&lib).unwrap();
        std::fs::write(lib, was + text).unwrap();
    };
    add("gate/crates/land", "\npub static WIDER: bool = plan::WIDE;\nstatic NARROW: bool = plan::WIDE;\n\n#[test]\nfn narrow_is_met() {\n    assert!(NARROW);\n}\n");
    add("gate", "\nstatic NARROW: bool = true;\n\n#[test]\nfn wider_is_met() {\n    assert!(land::WIDER);\n}\n\n#[test]\nfn its_own_narrow() {\n    assert!(NARROW);\n}\n");
    commit(&root);
    edit(&root, "WIDE: bool = true;", "WIDE: bool = false;");
    let got = reaching(&root).unwrap();
    assert_eq!(got[0].1, ["narrow_is_met", "tests::wide_is_wide"]);
    assert_eq!(got[1].1, ["wider_is_met"]);
}

// A `new` of a std type no block of the crate bears is none of the crate's: a changed `Held::new` reaches the static calling it and not
// the like static beside it, while a type of the crate's own named as std's (`Cell`) is followed as any other.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_std_type_s_new_is_no_function_of_the_crate() {
    let root = shape();
    let lib = root.join("rust/gate/crates/plan/src/lib.rs");
    std::fs::write(&lib, "pub struct Held(u8);\n\nimpl Held {\n    fn new(x: u8) -> Self {\n        Held(x)\n    }\n}\n\nmod own {\n    pub struct Cell(pub u8);\n\n    impl Cell {\n        pub fn new(x: u8) -> Self {\n            Cell(x + 1)\n        }\n    }\n}\nuse own::Cell;\n\nstatic HOLDS: LazyLock<Held> = LazyLock::new(|| Held::new(1));\nstatic PLAIN: LazyLock<u8> = LazyLock::new(|| 1);\nstatic CELL: LazyLock<Cell> = LazyLock::new(|| Cell::new(1));\n\n#[test]\nfn holds() {\n    assert_eq!(HOLDS.0, 1);\n}\n\n#[test]\nfn plain() {\n    assert_eq!(*PLAIN, 1);\n}\n\n#[test]\nfn cell() {\n    assert_eq!(CELL.0, 2);\n}\n").unwrap();
    commit(&root);
    edit(&root, "        Held(x)\n", "        Held(x + 0)\n");
    assert_eq!(hit_in_plan(&root), ["holds"]);
    edit(&root, "        Held(x + 0)\n", "        Held(x)\n");
    edit(&root, "Cell(x + 1)", "Cell(1 + x)");
    assert_eq!(hit_in_plan(&root), ["cell"]);
}

// A `const fn` is a function of the scan: a test calling a changed one is reached, and one calling neither is not. Catches it read as an
// item named `fn`, whose name every function's text holds.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_const_fn_is_followed_as_any_function() {
    let root = shape();
    let lib = root.join("rust/gate/crates/plan/src/lib.rs");
    std::fs::write(&lib, "const fn low() -> u8 {\n    1\n}\n\npub(crate) const fn high() -> u8 {\n    low()\n}\n\nfn apart() -> u8 {\n    3\n}\n\n#[test]\nfn highs() {\n    assert_eq!(high(), 1);\n}\n\n#[test]\nfn aparts() {\n    assert_eq!(apart(), 3);\n}\n").unwrap();
    commit(&root);
    edit(&root, "    1\n", "    2 - 1\n");
    assert_eq!(hit_in_plan(&root), ["highs"]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_attribute_s_change_is_its_item_s_and_a_new_file_is_changed_whole() {
    let root = shape();
    edit(&root, "fn held(", "#[inline]\nfn held(");
    std::fs::write(
        root.join("rust/gate/crates/plan/src/more.rs"),
        "pub fn more() -> u8 {\n    2\n}\n",
    )
    .unwrap();
    assert_eq!(changed(&root).unwrap(), ["held", "more"]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_line_no_rule_names_makes_every_crate_whole() {
    let root = shape();
    edit(
        &root,
        "\n#[cfg(test)]\n",
        "\nstd::thread_local!();\n\n#[cfg(test)]\n",
    );
    assert_eq!(
        reaching(&root),
        Err("rust/gate/crates/plan/src/lib.rs:16".to_owned())
    );
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_deleted_file_a_test_module_s_use_line_reach_nothing_and_a_last_attribute_names_nothing() {
    let root = shape();
    std::fs::write(
        root.join("rust/gate/crates/plan/src/gone.rs"),
        "pub fn gone() {}\n",
    )
    .unwrap();
    commit(&root);
    std::fs::remove_file(root.join("rust/gate/crates/plan/src/gone.rs")).unwrap();
    edit(
        &root,
        "mod tests {\n",
        "mod tests {\n    use super::held;\n",
    );
    assert_eq!(changed(&root), Ok(vec![]));
    // an attribute at the file's end names no item: what it reaches cannot be told
    edit(&root, "}\n}\n", "}\n}\n#[inline]\n");
    assert_eq!(
        reaching(&root),
        Err("rust/gate/crates/plan/src/lib.rs:24".to_owned())
    );
}

// The world a test's `part` gives: the named filters over a fresh test world (the recording `then` runs nothing).
pub(super) fn part_of(root: &Path) -> impl Fn(Vec<String>) -> World + '_ {
    move |only| World {
        root: karo_text::env::Rooted::with(root, &[]),
        cargo: "cargo".to_owned(),
        path_dir: PathBuf::new(),
        target_override: None,
        no_reuse: false,
        hamlet_features: String::new(),
        hamlet_bin: "hamlet".to_owned(),
        hamlet_dev: false,
        hamlet_args: String::new(),
        hamlet_spec: String::new(),
        cover_work: None,
        unsaid: super::super::phase::UNSAID,
        began: karo_event_log::guards::event_log_hooks::began(),
        at_once: Box::new(|_| ()),
        make: "builder-checks".to_owned(),
        slots: super::super::slot::Slots::off(),
        small: super::super::slot::Slots::off(),
        critical: super::super::slot::Slots::off(),
        target: PathBuf::new(),
        only,
        each: BTreeMap::new(),
        beside: Vec::new(),
        stay: crate::rustc::slot::stay::Stay::default(),
        together: crate::rustc::kept::twice::Together::default(),
        own: None,
        cover_next: false,
        read: None,
        tmpfs: super::super::tmpfs::Tmpfs::off(),
        shared: crate::rustc::shared::Shared::default(),
    }
}

// A pure deletion (a hunk of no new lines) names the lines either side of it, a blank one naming nothing.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_deletion_reaches_by_the_lines_beside_it() {
    let root = shape();
    edit(&root, "\npub fn other() -> u8 {\n    1\n}\n", "");
    assert_eq!(
        reaching(&root).unwrap(),
        [
            ("gate/crates/land".to_owned(), vec![]),
            ("gate".to_owned(), vec![])
        ]
    );
}

// What changing `from` to `to` in `plan`'s lib.rs changes, the lib holding `text` in place of its `WIDE` line and committed first.
fn changed_by(text: &str, from: &str, to: &str) -> Result<Vec<String>, String> {
    let root = shape();
    edit(&root, "pub const WIDE: bool = true;\n", text);
    commit(&root);
    edit(&root, from, to);
    changed(&root)
}

// A changed line in the middle of a `use` of several lines is common. It is read as the `use`'s own, which changes nothing: not as a
// line that no rule can name, which would run every crate whole, nor as a change of the item above.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_line_inside_a_use_of_several_lines_changes_nothing() {
    let plain = "use std::{\n    fmt,\n    io,\n};\n";
    assert_eq!(changed_by(plain, "    io,\n", "    fs,\n"), Ok(vec![]));
    let below = "const A: u8 = 1;\n\npub(crate) use std::{\n    fmt::{\n        self,\n    },\n    io,\n};\n";
    assert_eq!(changed_by(below, "    io,\n", "    fs,\n"), Ok(vec![]));
    // the `use` ended, a line below it is its own item's
    let past = "use std::{\n    fmt,\n};\nconst A: [u8; 1] = [\n    1,\n];\n";
    let got = changed_by(past, "    1,\n", "    2,\n");
    assert_eq!(got, Ok(vec!["A".to_owned()]));
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_attribute_above_a_use_changes_nothing() {
    for text in [
        "use std::fmt;\n",
        "#[allow(unused)]\npub use std::{\n    fmt,\n};\n",
    ] {
        let to = format!("#[cfg(test)]\n{text}");
        assert_eq!(changed_by(text, text, &to), Ok(vec![]), "{text}");
    }
    let same_line = changed_by("use std::fmt;\n", "use std", "#[cfg(test)] use std");
    assert_eq!(same_line, Ok(vec![]));
}

// An attribute above a field or a variant is the type's it lies in, however deep, never the next or the last item's; a type in the
// field (`&'static str`, `*const u8`) is no item's opening.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_attribute_above_a_field_is_its_item_s() {
    let held =
        "pub struct Other;\n\npub struct Held {\n    a: (u8, u8),\n    b: &'static str,\n}\n";
    for (from, to) in [
        ("    a:", "    #[serde(default)]\n    a:"),
        ("    b:", "    #[serde(default)]\n    b:"),
        ("    b:", "    #[serde(default)] b:"),
        ("    b:", "    #[serde(\n        default,\n    )]\n    b:"),
        ("&'static str", "*const u8"),
    ] {
        assert_eq!(
            changed_by(held, from, to),
            Ok(vec!["Held".to_owned()]),
            "{to}"
        );
    }
    let kinds = "pub enum Kind {\n    One,\n    Two {\n        a: u8,\n    },\n}\n";
    for (from, to) in [
        ("    Two", "    #[serde(rename)]\n    Two"),
        ("        a:", "        #[serde(default)]\n        a:"),
    ] {
        assert_eq!(
            changed_by(kinds, from, to),
            Ok(vec!["Kind".to_owned()]),
            "{to}"
        );
    }
}

// An attribute of several lines is the item's below it; one above an `impl`, no item's name, still names nothing, in a module too.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_attribute_above_an_item_is_that_item_s_and_one_above_an_impl_names_nothing() {
    let text = "pub struct Above {\n    a: u8,\n}\nimpl Above {}\npub struct Below;\n";
    let lines = "#[cfg_attr(\n    test,\n    derive(Debug)\n)]\npub struct Below";
    let got = changed_by(text, "pub struct Below", lines);
    assert_eq!(got, Ok(vec!["Below".to_owned()]));
    let at = |n: u8| Err(format!("rust/gate/crates/plan/src/lib.rs:{n}"));
    let allowed = "#[allow(dead_code)]\nimpl";
    assert_eq!(changed_by(text, "impl", allowed), at(5));
    let inner = "mod inner {\n    struct A {\n        a: u8,\n    }\n    impl A {}\n}\n";
    let allowed = "    #[allow(dead_code)]\n    impl";
    assert_eq!(changed_by(inner, "    impl", allowed), at(6));
}

// An attribute above a macro's block is the one item's that the block declares (`thread_local!`, a common one); of a block declaring
// several, which one changed cannot be told.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn an_attribute_above_a_macro_s_block_is_its_one_item_s() {
    let one = "std::thread_local! {\n    static ON: u8 = const { 1 };\n}\nconst A: u8 = 1;\n";
    let to = "#[cfg(test)]\nstd::thread";
    assert_eq!(
        changed_by(one, "std::thread", to),
        Ok(vec!["ON".to_owned()])
    );
    let two = "std::thread_local! {\n    static ON: u8 = 1;\n    static OFF: u8 = 1;\n}\n";
    let whole = Err("rust/gate/crates/plan/src/lib.rs:2".to_owned());
    assert_eq!(changed_by(two, "std::thread", to), whole);
}

// Would catch a message's edit that no test is run for: a line all inside a string blanks to nothing or to a `,`, as a comment or a
// brace does, though it is its function's or its item's. A comment's line and a blank one still change nothing.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_line_inside_a_string_is_its_function_s_or_its_item_s_and_a_comment_s_nothing() {
    let said = "pub fn said() -> &'static str {\n    // a note\n    \"first\n    // second\n    impl third\"\n}\n";
    let named = |name: &str| Ok(vec![name.to_owned()]);
    for (from, to) in [
        ("    // second\n", "    // other\n"),
        ("    impl third", "    impl other"),
    ] {
        assert_eq!(changed_by(said, from, to), named("said"), "{to}");
    }
    for to in ["    // other\n", "\n"] {
        assert_eq!(changed_by(said, "    // a note\n", to), Ok(vec![]), "{to}");
    }
    let table = "use std::fmt;\npub const TABLE: [&str; 2] = [\n    \"one\",\n    \"two\n    use it\n    \",\n];\n";
    for (from, to) in [
        ("    \"one\",", "    \"won\","),
        ("    use it\n", "    use that\n"),
        ("    \",\n", "     \",\n"),
    ] {
        assert_eq!(changed_by(table, from, to), named("TABLE"), "{to}");
    }
    assert_eq!(changed_by(table, "];\n", "]; \n"), Ok(vec![]));
    // a crate attribute holding a string is the crate's, as before
    let over = "#![doc = \"a\"]\n";
    assert_eq!(changed_by(over, "\"a\"", "\"b\""), Ok(vec![]));
}

// Would catch a constant that a function or an item names inside a format string alone, as a capture, a width or a precision, taken for
// one it does not name: its edit would run none of the tests that show it. A doubled brace, a comment and a plain word of a string
// name nothing.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_constant_named_inside_a_format_string_reaches_what_holds_the_string() {
    let root = shape();
    let lib = [
        ("plain", "format!(\"at {WIDE}\")"),
        ("shown", "format!(\"é {{{WIDE:?}}}\")"),
        ("lines", "format!(\n        \"a\n        {WIDE}\"\n    )"),
        ("raw", "format!(r#\"\"{WIDE}\"\"#)"),
        ("width", "format!(\"{:>WIDE$}\", 1)"),
        ("precision", "format!(\"{0:1$.WIDE$}\", 1.0, 2)"),
        ("escaped", "format!(\"{{WIDE}}\")"),
        ("word", "\"WIDE {} WIDE$ {\".to_owned()"),
        ("noted", "String::new() // {WIDE}"),
    ]
    .map(|(name, body)| format!("#[test]\nfn {name}() {{\n    {body};\n}}\n"))
    .concat();
    let user = format!("use plan::WIDE;\nmacro_rules! told {{\n    () => {{\n        format!(\"{{WIDE}}\")\n    }};\n}}\n#[test]\nfn through() {{\n    told!();\n}}\n{lib}");
    add(&root, "user", &["plan"], &user);
    let plan = root.join("rust/gate/crates/plan/src/lib.rs");
    let was = std::fs::read_to_string(&plan).unwrap();
    std::fs::write(&plan, format!("{was}\n{lib}")).unwrap();
    commit(&root);
    edit(&root, "WIDE: bool = true;", "WIDE: bool = false;");
    let got = hit(&root, &["gate/crates/plan", "gate/crates/user"]);
    let held = ["lines", "plain", "precision", "raw", "shown", "width"];
    assert_eq!(got[0], held);
    let met: Vec<&String> = got[1].iter().filter(|t| *t != "through").collect();
    assert_eq!(met, held);
    assert!(got[1].iter().any(|t| t == "through"));
}

// Would catch an added line that opens as a diff's header does taken for the next file's name, the file's later changes lost.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_change_after_a_line_that_opens_with_plus_signs_is_its_own_file_s() {
    let root = shape();
    edit(&root, "//! x\n", "//! x\n// a\n++ none\n");
    edit(&root, "    x > 1\n", "    x > 2\n");
    let got = crate::rustc::kept::changed_lines(&root, "HEAD", &["rust".to_owned()]);
    assert_eq!(
        got.into_iter().collect::<Vec<_>>(),
        [(
            "rust/gate/crates/plan/src/lib.rs".to_owned(),
            [1, 2, 10].into()
        )]
    );
}

// The tests reached in each of the crates `dirs`, in turn, for a change against HEAD.
fn hit(root: &Path, dirs: &[&str]) -> Vec<Vec<String>> {
    let (_, each) = own_reached(root, &manifests(root, dirs), "HEAD").unwrap();
    each.into_iter()
        .map(|(_, tests)| tests.into_iter().filter(|t| t.1).map(|t| t.0).collect())
        .collect()
}

// A crate added to [`shape`]'s, or one of its own written over, building on the crates `deps` name beside it.
fn add(root: &Path, name: &str, deps: &[&str], lib: &str) {
    let dir = root.join(format!("rust/gate/crates/{name}"));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let deps: String = deps
        .iter()
        .map(|d| format!("{d} = {{ path = \"../{d}\" }}\n"))
        .collect();
    let manifest = format!("[package]\nname = \"{name}\"\n[dependencies]\n{deps}");
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(dir.join("src/lib.rs"), lib).unwrap();
}

// Two crates pass on a function of one name, the later one's a free function: a call of the earlier's method still meets it. Would
// catch the later's word that no method call names it standing for both.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_method_is_met_beside_another_crate_s_free_function_of_its_name() {
    let root = shape();
    let free = "pub fn tick() -> bool {\n    plan::tick_gate(2)\n}\n";
    add(&root, "loose", &["plan"], free);
    let user = "#[test]\nfn ticks() {\n    assert!(land::Land.tick());\n}\n";
    add(&root, "user", &["land", "loose"], user);
    commit(&root);
    edit(&root, "    x > 1\n", "    x > 2\n");
    let dirs = ["plan", "land", "loose", "user"].map(|d| format!("gate/crates/{d}"));
    let got = hit(&root, &dirs.each_ref().map(String::as_str));
    assert_eq!(got[3], ["ticks"]);
}

// Two crates whose tests name each other, as a dev-dependency lets them: the one closed first is closed again once the other passes
// more on. Would catch each crate closed once alone, in whatever order.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_crate_is_closed_again_where_one_it_names_passes_on_more_after_it() {
    let root = shape();
    let one =
        "pub fn a() -> u8 {\n    1\n}\n\n#[test]\nfn of_b() {\n    assert_eq!(two::b(), 2);\n}\n";
    let two =
        "pub fn b() -> u8 {\n    2\n}\n\n#[test]\nfn of_a() {\n    assert_eq!(one::a(), 1);\n}\n";
    add(&root, "one", &["two"], one);
    add(&root, "two", &["one"], two);
    commit(&root);
    add(
        &root,
        "two",
        &["one"],
        &two.replace("    2\n", "    1 + 1\n"),
    );
    let dirs = ["gate/crates/one", "gate/crates/two"];
    assert_eq!(hit(&root, &dirs), [vec!["of_b".to_owned()], vec![]]);
    add(&root, "two", &["one"], two);
    add(
        &root,
        "one",
        &["two"],
        &one.replace("    1\n", "    2 - 1\n"),
    );
    assert_eq!(hit(&root, &dirs), [vec![], vec!["of_a".to_owned()]]);
}

// S2443's fault: `two`'s tests run `one`'s by a `#[path]` on an inline module, and a pick named them, and two's own file loaded there, by
// where the files stand, so that the run met no test. Would catch such a test unnamed, named by its place, or, where both crates are of
// the run, picked in one of them alone.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_test_loaded_through_an_inline_module_s_path_is_picked_by_its_true_name() {
    let root = shape();
    let test =
        |name: &str, n: u8| format!("#[test]\nfn {name}() {{\n    assert_eq!({n}, {n});\n}}\n");
    add(&root, "one", &[], "#[cfg(test)]\nmod run;\n");
    let two = "#[cfg(test)]\nmod tests;\n";
    add(&root, "two", &["one"], two);
    let at = |file: &str| root.join("rust/gate/crates").join(file);
    std::fs::create_dir_all(at("one/src/run/tests")).unwrap();
    std::fs::create_dir_all(at("two/src/tests")).unwrap();
    let whole = "#[path = \"../../one/src/run\"]\nmod whole {\n    #[path = \"../../../two/src/tests/own.rs\"]\n    mod mine;\n    mod tests;\n}\n";
    for (file, text) in [
        ("one/src/run.rs", "mod tests;\n".to_owned()),
        ("one/src/run/tests.rs", "mod deep;\n".to_owned()),
        ("one/src/run/tests/deep.rs", test("far", 1)),
        ("two/src/tests.rs", whole.to_owned()),
        ("two/src/tests/own.rs", test("near", 1)),
    ] {
        std::fs::write(at(file), text).unwrap();
    }
    commit(&root);
    let dirs = ["gate/crates/one", "gate/crates/two"];
    std::fs::write(at("two/src/tests/own.rs"), test("near", 2)).unwrap();
    let near = vec!["tests::whole::mine::near".to_owned()];
    assert_eq!(hit(&root, &dirs), [vec![], near.clone()]);
    std::fs::write(at("one/src/run/tests/deep.rs"), test("far", 2)).unwrap();
    let both = [vec!["tests::whole::tests::deep::far".to_owned()], near].concat();
    let one = vec!["run::tests::deep::far".to_owned()];
    assert_eq!(
        hit(&root, &dirs),
        [one, {
            let mut both = both;
            both.sort();
            both
        }]
    );
}

// Would catch a table of functions, or one handed to another function, that no test of the function handed on is picked through: such a
// name is called where nobody reads it, so naming it counts as a call. A field, a variant and a variable bearing its name do not.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_function_handed_on_by_name_reaches_what_names_it() {
    let root = shape();
    let test = |name: &str, body: &str| {
        format!("    #[test]\n    fn {name}() {{\n        {body}\n    }}\n")
    };
    let tests = [
        test(
            "by_table",
            "assert!(super::TABLE.iter().all(|(_, f)| f(2)));",
        ),
        test("by_bare", "assert!(Some(2).is_some_and(super::given));"),
        test("by_import", "assert!(Some(2).is_some_and(brought));"),
        test(
            "by_type",
            "assert!(Some(2).map(super::Held::over).is_some());",
        ),
        test(
            "by_field",
            "assert!(super::field(&super::Held { held: 1 }));",
        ),
        test("by_variant", "assert!(super::kind(super::Kind::Held));"),
        test(
            "by_variable",
            "assert!(super::bound(1) && super::taken(true, &[true]));",
        ),
    ]
    .concat();
    let lib = format!(
        "//! x\nmod inner;\npub const TABLE: &[(&str, fn(u8) -> bool)] = &[(\"held\", inner::held)];\n\npub fn given(x: u8) -> bool {{\n    use inner::held;\n    Some(x).is_some_and(held)\n}}\n\npub struct Held {{\n    held: u8,\n}}\n\nimpl Held {{\n    pub fn over(x: u8) -> bool {{\n        inner::held(x)\n    }}\n}}\n\npub enum Kind {{\n    Held,\n}}\n\npub fn field(x: &Held) -> bool {{\n    x.held == 1\n}}\n\npub fn kind(x: Kind) -> bool {{\n    matches!(x, Kind::Held)\n}}\n\npub fn bound(x: u8) -> bool {{\n    let held = x == 1;\n    Some(held) == Some(true)\n}}\n\npub fn taken(held: bool, all: &[bool]) -> bool {{\n    Some(held).is_some() && all.iter().any(|held| *held)\n}}\n\n#[cfg(test)]\nmod tests {{\n    use super::inner::held as brought;\n\n{tests}}}\n"
    );
    add(&root, "plan", &[], &lib);
    let inner = root.join("rust/gate/crates/plan/src/inner.rs");
    std::fs::write(&inner, "pub fn held(x: u8) -> bool {\n    x > 1\n}\n").unwrap();
    // another crate's: through its path, and through a `use`
    let far = [
        test("by_path", "assert!(super::FAR[0](2));"),
        test("by_use", "assert!(super::near(2));"),
        test("by_neither", "assert!(super::own(1));"),
    ]
    .concat();
    add(
        &root,
        "land",
        &["plan"],
        &format!("//! x\nuse plan::given;\npub static FAR: [fn(u8) -> bool; 1] = [plan::given];\n\npub fn near(x: u8) -> bool {{\n    Some(x).is_some_and(given)\n}}\n\npub fn own(x: u8) -> bool {{\n    x == 1\n}}\n\n#[cfg(test)]\nmod tests {{\n{far}}}\n"),
    );
    commit(&root);
    std::fs::write(&inner, "pub fn held(x: u8) -> bool {\n    x > 2\n}\n").unwrap();
    let got = hit(&root, &["gate/crates/plan", "gate/crates/land"]);
    let named =
        |names: &[&str]| -> Vec<String> { names.iter().map(|n| format!("tests::{n}")).collect() };
    assert_eq!(
        got[0],
        named(&["by_bare", "by_import", "by_table", "by_type"])
    );
    assert_eq!(got[1], named(&["by_path", "by_use"]));
}

// Would catch a test that reads its own crate's source as text passed over when that source changes, as `record`'s verbs' test was
// (check-4720): by its own body, the path on the line below the macro too, by a constant, and in the crate built on this one through
// that constant. An edit of a comment changes the text as well; a macro named in a string or a comment, and another file's, compile none
// of it in.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_file_reaches_what_compiles_it_in_as_text() {
    let root = shape();
    let test = |name: &str, body: &str| {
        format!("    #[test]\n    fn {name}() {{\n        {body}\n    }}\n")
    };
    let tests = [
        test("by_text", "assert!(include_str!(\"verbs.rs\").len() > 1);"),
        test(
            "by_lines",
            "let text = include_bytes!(\n            \"../src/./verbs.rs\"\n        );\n        assert!(text.len() > 1);",
        ),
        test("by_constant", "assert!(super::SOURCE.len() > 1);"),
        test("by_another", "assert!(include_str!(\"other.rs\").is_empty());"),
        test(
            "by_word",
            "// include_str!(\"verbs.rs\")\n        assert!(\"include_str!(verbs.rs)\".len() > 1);",
        ),
    ]
    .concat();
    let lib = format!("//! x\nmod other;\nmod verbs;\npub const SOURCE: &str = include_str!(\"verbs.rs\");\n\n#[cfg(test)]\nmod tests {{\n{tests}}}\n");
    add(&root, "plan", &[], &lib);
    let far = [
        test("by_far", "assert!(plan::SOURCE.len() > 1);"),
        test("by_neither", "assert!(true);"),
    ]
    .concat();
    let far = format!("//! x\n#[cfg(test)]\nmod tests {{\n{far}}}\n");
    add(&root, "land", &["plan"], &far);
    let src = root.join("rust/gate/crates/plan/src");
    std::fs::write(src.join("other.rs"), "").unwrap();
    let verbs = "// the verbs\npub fn cli() -> u8 {\n    1\n}\n";
    std::fs::write(src.join("verbs.rs"), verbs).unwrap();
    commit(&root);
    let named = ["by_constant", "by_lines", "by_text"].map(|n| format!("tests::{n}"));
    for (from, to) in [("    1", "    2"), ("the verbs", "each verb")] {
        std::fs::write(src.join("verbs.rs"), verbs.replace(from, to)).unwrap();
        let got = hit(&root, &["gate/crates/plan", "gate/crates/land"]);
        assert_eq!(got[0], named, "{to}");
        assert_eq!(got[1], ["tests::by_far"], "{to}");
    }
}
