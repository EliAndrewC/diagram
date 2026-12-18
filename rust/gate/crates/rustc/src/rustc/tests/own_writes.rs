// The checks' own rewrites said to the kept output (489 T86): a stub `last-run.sh` whose `--state` is the files' own text.

use super::super::own_writes::{own, STATE};
use super::{dispatch, fmtfile::fake_rustfmt, two_crates, world_with};
use l7r_gate_core::ci::fixtures::git;

const STUB: &str = "[ \"$1\" = --state ] && cat rust/a/src/lib.rs rust/b/src/lib.rs | cksum\n";

#[test]
fn a_rewrite_of_the_checks_own_is_followed_and_an_edit_between_two_is_not() {
    let (root, ..) = two_crates();
    let (lib, file) = (root.join("rust/a/src/lib.rs"), root.join("state"));
    let write = |text: &str| std::fs::write(&lib, text).unwrap();
    let mut world = world_with(&root, "exit 0");
    // outside a stand-in's run nothing is asked or written
    assert_eq!(own(&world, || 7), 7);
    assert!(!file.exists());
    world.root = l7r_shared::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let said = || std::fs::read_to_string(&file).unwrap_or_default();
    // no script to ask: nothing is vouched for
    std::fs::write(&file, "x").unwrap();
    own(&world, || ());
    assert_eq!(said(), "");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join("scripts/gates/last-run.sh"), STUB).unwrap();
    let now = || super::super::own_writes::state(&world);
    std::fs::write(&file, now()).unwrap();
    own(&world, || write("fn one() {}\n"));
    own(&world, || write("fn two() {}\n"));
    assert_eq!(said(), now());
    // a builder's edit, then the checks' next rewrite: the file answers to nothing, and stays so
    write("fn edited() {}\n");
    own(&world, || write("fn three() {}\n"));
    own(&world, || ());
    assert_eq!(said(), "");
}

#[test]
fn the_builder_s_format_and_the_lint_s_fix_are_followed() {
    for (args, fmt) in [
        (["format", "--changed", "--crate", "rust/a"], "exit 0"),
        (
            ["lint", "--fix", "--crate", "rust/a"],
            "case \"$1\" in fmt) echo 'fn f() {}' > rust/a/src/lib.rs;; esac\nexit 0",
        ),
    ] {
        let (root, ..) = two_crates();
        git(&root, &["init", "-q"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let lib = root.join("rust/a/src/lib.rs");
        std::fs::write(&lib, "fn  f( ) {}\n").unwrap();
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        std::fs::write(root.join("scripts/gates/last-run.sh"), STUB).unwrap();
        let fmt = fmt.replace("rust/a/src/lib.rs", lib.to_str().unwrap());
        let mut world = world_with(&root, &fmt);
        fake_rustfmt(&world);
        let file = root.join("state");
        world.root = l7r_shared::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
        let began = super::super::own_writes::state(&world);
        std::fs::write(&file, &began).unwrap();
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let done = dispatch(&world, &args);
        assert_eq!(done.code, 0, "{}", done.stderr);
        let said = std::fs::read_to_string(&file).unwrap();
        assert_ne!(said, began);
        assert_eq!(said, super::super::own_writes::state(&world));
    }
}
