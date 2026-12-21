// The dependents' tests a change reaches (477 T326, `kept/reach.rs`, `dependents.rs`'s `tested`): 477 T311 changed the plan
// crate's tick scope and its builder's checks compiled the crates built on it, never ran their tests, so two of `land`'s went red on
// develop.

use std::cell::RefCell;

use super::*;
use crate::rustc::dependents;
use crate::rustc::kept::reached;
use crate::Reply;

// The live case's shape, committed: `plan`, `land` building on it with a test reaching its tick and one that does not, the gate's
// binary building on `land` with a test of its own, and `core`, building on neither.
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
    for args in [
        &["init", "-q"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-qm",
            "shape",
        ],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&*root)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    root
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

// Each dependent's reaching tests, by its directory under `rust/`, for a change of `plan` against HEAD.
fn reaching(root: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let named = manifests(root, &["gate/crates/plan"]);
    let theirs = manifests(root, &["gate/crates/land", "gate"]);
    let got = reached(root, &named, &theirs, "HEAD")?;
    Ok(got
        .each
        .into_iter()
        .map(|(m, t)| {
            let dir = m.parent().unwrap().strip_prefix(root.join("rust")).unwrap();
            (dir.display().to_string(), t)
        })
        .collect())
}

// `plan`'s private `held` changed: its public caller `tick_gate` crosses to `land`, met there as `plan::tick_gate(`; its own name
// never crosses, and `land`'s own `tick_gate`, called as `super::tick_gate(`, is not `plan`'s - so `land`'s own `held` and
// `tick_gate` and their tests stay unreached (the live runs' sweeps, 2026-12-09: `plan`'s private `answer` met as `land`'s own,
// then `plan`'s `cli` as every crate's own `super::cli(`).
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

// A bare call is the function its module sees (477 T327): `land`'s `side` has its own private `tick`, so its `sided`'s `tick()` is
// not `Land::tick` - by bare names `land`, `lane` and `task` took nearly every test on 477 T311's change through like-named helpers
// (`run`, `take`, `put`, `of`), and `Other::tick()` is `Other`'s. A method call, a `use` (a glob's too) and a path through `crate::`
// or `super::` still reach.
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

// A passed name is met by a bare call only where the caller's module imports it from the crate it crosses from (477 T337): `land`'s
// own `tick_gate` and its test stay unreached though `outer` imports `plan::tick_gate`, and an `as` or a glob of `plan` reaches - on
// 477 T311's live case every word of any `use` naming an upstream crate was met by every bare call of the crate, each function's own
// `fn cli(` among them, and `land` ran 353 tests, `lane` 559.
// A passed function is met by a path or an import naming where it is - a segment of its module path or its crate's name - so
// `plan::side::tick_gate(` is not `plan`'s root `tick_gate` (on the live case `arbiter`'s `cohort::cli(` met `plan`'s `cli`).
#[test]
fn a_passed_name_is_met_by_a_bare_call_only_through_its_module_s_own_import() {
    let root = shape();
    let plan = root.join("rust/gate/crates/plan/src/lib.rs");
    let text = std::fs::read_to_string(&plan).unwrap();
    let side = "pub mod side {\n    pub fn tick_gate() -> bool {\n        true\n    }\n}\n";
    std::fs::write(&plan, text + side).unwrap();
    for args in [&["add", "-A"][..], &["commit", "-qm", "side"]] {
        let mut git = Command::new("git");
        git.arg("-C")
            .arg(&*root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"]);
        assert!(git.args(args).status().unwrap().success());
    }
    let lib = root.join("rust/gate/crates/land/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, text.replacen("//! x\n", "//! x\npub mod outer;\n", 1)).unwrap();
    std::fs::write(
        root.join("rust/gate/crates/land/src/outer.rs"),
        "//! x\nuse plan::tick_gate;\n\npub fn imported() -> bool {\n    tick_gate(2)\n}\n\nmod aliased {\n    use plan::tick_gate as gate;\n\n    pub fn al() -> bool {\n        gate(3)\n    }\n}\n\nmod globbed {\n    use plan::*;\n\n    pub fn gl() -> bool {\n        tick_gate(4)\n    }\n}\n\nmod pathed {\n    use plan as p;\n\n    pub fn pa() -> bool {\n        p::tick_gate(5)\n    }\n}\n\npub fn sided() -> bool {\n    plan::side::tick_gate()\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t_imported() {\n        assert!(super::imported());\n    }\n\n    #[test]\n    fn t_aliased() {\n        assert!(super::aliased::al());\n    }\n\n    #[test]\n    fn t_globbed() {\n        assert!(super::globbed::gl());\n    }\n\n    #[test]\n    fn t_pathed() {\n        assert!(super::pathed::pa());\n    }\n\n    #[test]\n    fn t_sided() {\n        assert!(super::sided());\n    }\n}\n",
    )
    .unwrap();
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

#[test]
fn a_changed_item_reaches_by_its_name_and_a_test_or_use_line_reaches_nothing() {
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
    let named = manifests(&root, &["gate/crates/plan"]);
    let got = reached(&root, &named, &[], "HEAD").unwrap();
    assert_eq!(got.changed, ["WIDE"]);
}

#[test]
fn an_attribute_s_change_is_its_item_s_and_a_new_file_is_changed_whole() {
    let root = shape();
    edit(&root, "fn held(", "#[inline]\nfn held(");
    std::fs::write(
        root.join("rust/gate/crates/plan/src/more.rs"),
        "pub fn more() -> u8 {\n    2\n}\n",
    )
    .unwrap();
    let named = manifests(&root, &["gate/crates/plan"]);
    let got = reached(&root, &named, &[], "HEAD").unwrap();
    assert_eq!(got.changed, ["held", "more"]);
}

#[test]
fn a_changed_line_no_rule_names_makes_every_dependent_whole() {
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

// A file under `src/` that is no Rust source (a text a test includes) is no module's: what it reaches cannot be told.
#[test]
fn a_changed_data_file_makes_every_dependent_whole() {
    let root = shape();
    std::fs::write(root.join("rust/gate/crates/plan/src/data.txt"), "x\n").unwrap();
    assert_eq!(
        reaching(&root),
        Err("rust/gate/crates/plan/src/data.txt:1".to_owned())
    );
}

#[test]
fn a_deleted_file_a_test_module_s_use_line_reach_nothing_and_a_last_attribute_names_nothing() {
    let root = shape();
    std::fs::write(
        root.join("rust/gate/crates/plan/src/gone.rs"),
        "pub fn gone() {}\n",
    )
    .unwrap();
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "gone",
        ],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&*root)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    std::fs::remove_file(root.join("rust/gate/crates/plan/src/gone.rs")).unwrap();
    edit(
        &root,
        "mod tests {\n",
        "mod tests {\n    use super::held;\n",
    );
    let named = manifests(&root, &["gate/crates/plan"]);
    let got = reached(&root, &named, &[], "HEAD").unwrap();
    assert!(got.changed.is_empty(), "{:?}", got.changed);
    // an attribute at the file's end names no item: what it reaches cannot be told
    edit(&root, "}\n}\n", "}\n}\n#[inline]\n");
    assert_eq!(
        reaching(&root),
        Err("rust/gate/crates/plan/src/lib.rs:24".to_owned())
    );
}

#[test]
fn the_command_line_answers_a_crate_nothing_builds_on_with_no_run() {
    let args: Vec<String> = ["test", "--dependents", "--crate", "rust/mode_a"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let done = crate::rustc::cli(&args);
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (
            0,
            "rust-checks: test - no crate builds on rust/mode_a, no other crate's test to run (477 T326)\n"
        )
    );
}

// The world a test's `part` gives: the named filters over a fresh test world (the recording `then` runs nothing).
pub(super) fn part_of(root: &Path) -> impl Fn(Vec<String>) -> World + '_ {
    move |only| World {
        root: l7r_base::env::Rooted::with(root, &[]),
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
        make: "builder-checks".to_owned(),
        slots: super::super::slot::Slots::off(),
        small: super::super::slot::Slots::off(),
        critical: super::super::slot::Slots::off(),
        target: PathBuf::new(),
        only,
        each: BTreeMap::new(),
        own: None,
        cover_next: false,
        tmpfs: super::super::tmpfs::Tmpfs::off(),
    }
}

// One run `tested` asked of its `then`: each crate's filters, in the crates' order, and its words.
type Ran = (Vec<Vec<String>>, Vec<String>);

// `tested` over the shape with a `then` recording each run's filter and words, `code` its answer.
fn run_tested(root: &Path, code: i32) -> (Reply, Vec<Ran>) {
    let world = world_with(root, "exit 0");
    let ran = RefCell::new(Vec::new());
    let then = |w: &World, a: &[String]| {
        ran.borrow_mut()
            .push((w.each.values().cloned().collect(), a.to_vec()));
        Reply {
            stdout: format!("ran\n{}", super::super::only::noted(w)),
            stderr: if code == 0 {
                String::new()
            } else {
                "red\n".to_owned()
            },
            code,
        }
    };
    let args: Vec<String> = ["test", "--dependents", "--crate", "rust/gate/crates/plan"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let done = dependents::tested(&world, &args, &part_of(root), &then);
    (done, ran.into_inner())
}

#[test]
fn a_dependents_test_run_filters_each_reached_crate_to_its_reaching_tests() {
    let root = shape();
    edit(&root, "    x > 1\n", "    x > 2\n");
    let (done, ran) = run_tested(&root, 0);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let land = "rust/gate/crates/land".to_owned();
    assert_eq!(
        ran,
        [(
            vec![vec!["tests::a_tick_refuses".to_owned()]],
            vec!["test".to_owned(), "--crate".to_owned(), land]
        )]
    );
    assert_eq!(done.stdout, "rust-checks: test over the 2 crate(s) built on rust/gate/crates/plan, their tests reaching what changed since the tree's own start, else develop's merge base (477 T326, 490 T43): held\nrust-checks: test on rust/gate: none of its tests reaches the change\nrust-checks: test on rust/gate/crates/land: 1 test(s) reach the change - tests::a_tick_refuses\nran\n");
}

#[test]
fn a_red_reached_test_fails_the_run_and_an_unnamed_line_runs_every_dependent_whole() {
    let root = shape();
    edit(&root, "    x > 1\n", "    x > 2\n");
    let (done, _) = run_tested(&root, 1);
    assert_eq!((done.code, done.stderr.as_str()), (1, "red\n"));
    edit(
        &root,
        "\n#[cfg(test)]\n",
        "\nstd::thread_local!();\n\n#[cfg(test)]\n",
    );
    let (done, ran) = run_tested(&root, 0);
    assert_eq!(
        ran,
        [(
            vec![vec![], vec![]],
            ["test", "--crate", "rust/gate rust/gate/crates/land"]
                .iter()
                .map(|s| (*s).to_owned())
                .collect()
        )]
    );
    assert!(done.stdout.starts_with("rust-checks: test over the 2 crate(s) built on rust/gate/crates/plan, whole (477 T326): rust/gate/crates/plan/src/lib.rs:16 changed outside every function and item, so what it reaches cannot be told\n"), "{}", done.stdout);
}

#[test]
fn no_change_and_no_dependent_run_nothing() {
    let root = shape();
    let (done, ran) = run_tested(&root, 0);
    assert!(ran.is_empty());
    assert!(
        done.stdout
            .contains("(477 T326, 490 T43): nothing a test can see\n"),
        "{}",
        done.stdout
    );
    let world = world_with(&root, "exit 0");
    let args: Vec<String> = ["test", "--dependents", "--crate", "rust/gate/crates/core"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let never = |_: &World, _: &[String]| -> Reply { unreachable!() };
    let done = dependents::tested(&world, &args, &part_of(&root), &never);
    assert_eq!(
        done.stdout,
        "rust-checks: test - no crate builds on rust/gate/crates/core, no other crate's test to run (477 T326)\n"
    );
    // asked nested, through the dispatch, it is a usage error
    let nested = dispatch(&world, &args);
    assert_eq!(nested.code, 2, "{}", nested.stdout);
}

// The command line's `test --dependents` over a scratch tree: the reached crate's run is filtered to its reaching test, through the
// run's lock and dispatch.
#[test]
fn the_command_line_runs_a_reached_crate_filtered_to_its_reaching_test() {
    let root = shape();
    edit(&root, "    x > 1\n", "    x > 2\n");
    let target = scratch("rustc-reach-cli");
    let cargo = fake_cargo(&target, "exit 0");
    let here = || World {
        cargo: cargo.clone(),
        path_dir: target.to_path_buf(),
        target: target.to_path_buf(),
        ..part_of(&root)(Vec::new())
    };
    let taker = super::runlock::taker(std::process::id().into(), 60_000);
    let args: Vec<String> = ["test", "--dependents", "--crate", "rust/gate/crates/plan"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let done = crate::rustc::checks(&args, "test", &here, &taker);
    assert!(done.stdout.contains("rust-checks: test on rust/gate/crates/land: 1 test(s) reach the change - tests::a_tick_refuses\n"), "{}", done.stdout);
}

#[test]
fn a_run_s_line_names_three_and_how_many_more() {
    let names: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(dependents::first_three(&names), "a b c and 2 more");
    assert_eq!(dependents::first_three(&names[..2]), "a b");
}

// A pure deletion (a hunk of no new lines) names the lines either side of it, a blank one naming nothing.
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
    let mut git = Command::new("git");
    git.arg("-C").arg(&*root);
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
    git.args(["-c", "core.hooksPath=/dev/null", "commit", "-qam", "text"]);
    assert!(git.status().unwrap().success());
    edit(&root, from, to);
    let named = manifests(&root, &["gate/crates/plan"]);
    reached(&root, &named, &[], "HEAD").map(|got| got.changed)
}

// 489 T79: 143 of T70's 275 replayed changes held a line the selector could not name, most the middle of a `use` of several lines -
// or named the item above the `use`, which did not change.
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

// An attribute above a macro's block is the one item's the block declares (`thread_local!`, 31 of the replayed changes); of a block
// declaring several, which changed cannot be told.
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

// THE DEPENDENTS THE TESTS' STEP BUILDS ANYWAY (501 T06, `dependents.rs`'s `untested`): `check --dependents` compiles only those
// no test of which reaches the change - `land`, whose `a_tick_refuses` reaches `plan`'s changed `held`, is left to
// `test --dependents`' build, and the gate's binary, which none of its tests reaches, is checked; where the change cannot be
// followed every dependent is test-built whole, so none is checked; and with no change both are, as before.
#[test]
fn a_dependents_check_leaves_the_crates_their_tests_step_builds() {
    let checked = |world: &World| -> Vec<String> {
        calls(world)
            .into_iter()
            .filter(|c| c.starts_with("check "))
            .flat_map(|c| {
                c.split("/rust/")
                    .skip(1)
                    .map(|m| m.split_whitespace().next().unwrap_or(m))
                    .map(|m| m.trim_end_matches("/Cargo.toml").to_owned())
                    .collect::<Vec<_>>()
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let args: Vec<String> = ["check", "--dependents", "--crate", "rust/gate/crates/plan"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let root = shape();
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &args);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(checked(&world), ["gate", "gate/crates/land"]);
    assert!(!done.stdout.contains("left to test"), "{}", done.stdout);

    edit(&root, "    x > 1\n", "    x > 2\n");
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &args);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(checked(&world), ["gate"]);
    assert!(done.stdout.starts_with("rust-checks: check - 1 crate(s) whose tests reach the change left to test --dependents, whose test build compiles every target of each (501 T06): rust/gate/crates/land\nrust-checks: check over the 1 crate(s) built on rust/gate/crates/plan (477 T281): rust/gate\n"), "{}", done.stdout);

    edit(
        &root,
        "\n#[cfg(test)]\n",
        "\nstd::thread_local!();\n\n#[cfg(test)]\n",
    );
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &args);
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (0, "rust-checks: check - 2 crate(s) whose tests reach the change left to test --dependents, whose test build compiles every target of each (501 T06): rust/gate rust/gate/crates/land\n"),
        "{}",
        done.stderr
    );
    assert!(checked(&world).is_empty(), "{:?}", calls(&world));
}
