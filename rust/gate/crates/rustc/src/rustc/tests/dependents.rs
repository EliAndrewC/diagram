// The crates built on a changed crate (`dependents.rs`), whose tests that reach the change `test --dependents` runs.

use l7r_base::tempdir::TempDir;

use super::{calls, dispatch, scratch, world_with};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// The shape of the case: `guard/shared`, the guard building on it, a gate crate building on it from another family (`task`), the
// gate's binary building on `task` alone, and a gate crate building on none of them (`core`).
fn families() -> TempDir {
    let root = scratch("rustc-dependents");
    let make = |dir: &str, deps: &str| {
        std::fs::create_dir_all(root.join(format!("rust/{dir}/src"))).unwrap();
        let manifest = format!(
            "[package]\nname = \"{}\"\n[dependencies]\n{deps}",
            dir.replace('/', "_")
        );
        std::fs::write(root.join(format!("rust/{dir}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/src/lib.rs")), "//! x\n").unwrap();
    };
    make("guard/shared", "");
    make("guard", "l7r_shared = { path = \"shared\" }\n");
    make(
        "gate/crates/task",
        "l7r_shared = { path = \"../../../guard/shared\" }\n",
    );
    make("gate/crates/core", "");
    make("gate", "task = { path = \"crates/task\" }\n");
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    root
}

// The crates picked for `named`: every crate built on it, the gate's binary through `task` alone, across families; never a named
// crate itself, whose own tests run, nor `core`, which builds on none of them.
#[test]
fn the_crates_built_on_the_named_ones_are_picked_and_never_a_named_one() {
    let root = families();
    let of = |named: &[&str]| super::super::dependents::of(&root, &words(named));
    let mut found = of(&["rust/guard/shared"]);
    found.sort();
    assert_eq!(found, ["rust/gate", "rust/gate/crates/task", "rust/guard"]);
    let mut found = of(&["rust/guard/shared", "rust/gate/crates/task"]);
    found.sort();
    assert_eq!(found, ["rust/gate", "rust/guard"]);
    assert!(of(&["rust/gate/crates/core"]).is_empty());
}

// No run compiles the dependents alone, and a nested `test --dependents` is refused before any cargo call.
#[test]
fn the_dependents_are_never_checked_alone_and_a_nested_test_of_them_is_refused() {
    let root = families();
    let world = world_with(&root, "exit 0");
    for cmd in ["check", "test"] {
        let done = dispatch(
            &world,
            &words(&[cmd, "--dependents", "--crate", "rust/guard/shared"]),
        );
        assert_eq!(done.code, 2, "{}{}", done.stdout, done.stderr);
    }
    assert!(calls(&world).is_empty(), "{:?}", calls(&world));
}

// An edit of a crate `l7r-rust` builds on is run by develop's kept build in a builder's tree, so the real tree's dependents of each such
// crate name `l7r-rust`'s own: its tests that reach the edit are compiled and run over it by this step.
#[test]
fn a_shared_crate_s_dependents_name_the_checks_own_crate() {
    for shared in ["base", "lane", "queue", "records"] {
        let named = [format!("rust/guard/shared/{shared}")];
        let found = super::super::dependents::of(&crate::top(), &named);
        assert!(found.contains(&"rust/gate/crates/rustc".to_owned()));
    }
}
