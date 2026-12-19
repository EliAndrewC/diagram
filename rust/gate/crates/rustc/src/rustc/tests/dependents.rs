// The crates built on a changed crate, compiled (477 T281, `dependents.rs`): 477 T265 changed a function of `rust/guard/shared`
// that `rust/gate/crates/task` calls, its builder's checks ran the changed crate alone, and the E0308 reached staging.

use std::path::Path;

use l7r_base::tempdir::TempDir;

use super::{calls, dispatch, scratch, world_with};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// The live case's shape: `guard/shared`, the guard building on it, a gate crate building on it from another family (`task`), the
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

// The fake cargo: `task`'s compile fails as T265's caller did, every other passes.
const CALLER_BROKEN: &str = "case \"$*\" in *gate/crates/task/Cargo.toml*) echo 'error[E0308]: mismatched types' >&2; exit 101;; esac\nexit 0";

// The crate directories the fake cargo was asked to check, in order.
fn checked(world: &super::World, root: &Path) -> Vec<String> {
    let at = format!("{}/rust/", root.display());
    calls(world)
        .iter()
        .filter(|c| c.starts_with("check "))
        .filter_map(|c| {
            c.split_once(&at)
                .map(|(_, m)| m.trim_end_matches("/Cargo.toml").to_owned())
        })
        .collect()
}

#[test]
fn a_shared_signature_s_caller_in_another_family_fails_the_run() {
    let root = families();
    let world = world_with(&root, CALLER_BROKEN);
    let done = dispatch(
        &world,
        &words(&["check", "--dependents", "--crate", "rust/guard/shared"]),
    );
    assert_eq!(done.code, 1, "{}{}", done.stdout, done.stderr);
    assert!(
        done.stderr
            .contains("check FAILED on rust/gate/crates/task"),
        "{}",
        done.stderr
    );
    assert!(done.stderr.contains("E0308"), "{}", done.stderr);
    let mut got = checked(&world, &root);
    got.sort();
    // every crate built on it, the gate's binary through task alone; never the changed crate itself, which its tests build, nor core
    assert_eq!(got, ["gate", "gate/crates/task", "guard"]);
    let mut compiled = calls(&world)
        .into_iter()
        .filter(|c| c.contains("--manifest-path"));
    assert!(
        compiled.all(|c| c.starts_with("check --all-targets")),
        "{:?}",
        calls(&world)
    );
    assert!(
        done.stdout
            .contains("3 crate(s) built on rust/guard/shared"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_crate_nothing_builds_on_checks_nothing() {
    let root = families();
    let world = world_with(&root, CALLER_BROKEN);
    let done = dispatch(
        &world,
        &words(&["check", "--dependents", "--crate", "rust/gate/crates/core"]),
    );
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert!(
        done.stdout
            .contains("no crate builds on rust/gate/crates/core"),
        "{}",
        done.stdout
    );
    // never every crate, as a `--crate` list left empty would ask
    assert!(checked(&world, &root).is_empty(), "{:?}", calls(&world));
}

#[test]
fn a_named_crate_is_not_checked_again() {
    let root = families();
    let world = world_with(&root, CALLER_BROKEN);
    let named = "rust/guard/shared rust/gate/crates/task";
    let done = dispatch(&world, &words(&["check", "--dependents", "--crate", named]));
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    let mut got = checked(&world, &root);
    got.sort();
    assert_eq!(got, ["gate", "guard"]);
}

#[test]
fn the_flag_is_a_check_s_alone() {
    let root = families();
    let world = world_with(&root, "exit 0");
    let done = dispatch(
        &world,
        &words(&["test", "--dependents", "--crate", "rust/guard/shared"]),
    );
    assert_eq!(done.code, 2, "{}{}", done.stdout, done.stderr);
    assert!(checked(&world, &root).is_empty(), "{:?}", calls(&world));
}

// An edit of a crate `l7r-rust` builds on is run by develop's kept build in a builder's tree (489 T66), so the real tree's dependents
// of each such crate name l7r-rust's own: its compile over the edit is this step's.
#[test]
fn a_shared_crate_s_dependents_name_the_checks_own_crate() {
    for shared in ["base", "lane", "queue", "records"] {
        let named = [format!("rust/guard/shared/{shared}")];
        let found = super::super::dependents::of(&crate::top(), &named);
        assert!(found.contains(&"rust/gate/crates/rustc".to_owned()));
    }
}
