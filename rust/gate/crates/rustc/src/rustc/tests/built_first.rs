// A promotion's test programs that stand built, run before its first build has ended (`side.rs`).

use super::joined::{run_as, two_families};
use super::*;

// Catches a test program that stands built left waiting for a build, its own family's or one before it: the one build of the second run
// here ends only once that program has run. It is red both times, so a red there must stop no build and still be the run's.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_program_that_stands_built_is_tested_while_the_first_build_goes_on() {
    for (stands, at) in [
        ("lane", "rust/gate/crates/lane"),
        ("hooks", "rust/guard/crates/hooks"),
    ] {
        let (root, world) = two_families();
        let exe = world.target.join(format!("{stands}-lib"));
        fakes::binary(&exe, "red", |_| fakes::says(101, "boom\n"));
        let land = "rust/gate/crates/land";
        // `lane` with its own family alone, the run of one group
        let args = own(&["test", "--crate", land, "--crate", at]);
        let run = || run_as(&root, &world, (false, 1), (&args, "test --no-run"));
        assert_eq!(run().0.code, 1);
        let lib = root.join(land).join("src/lib.rs");
        let was = std::fs::read_to_string(&lib).unwrap();
        std::fs::write(&lib, format!("{was}pub fn more() {{}}\n")).unwrap();
        test_binary(&world.target.join("land-lib"), "land, built again");
        std::fs::write(world.target.join("calls"), "").unwrap();
        let held = format!("crates/land {stands}-lib");
        std::fs::write(world.target.join("held"), held).unwrap();
        let (done, builds, exes) = run();
        assert_eq!(builds, [stands, "land"], "{}", done.stderr);
        let mut both = ["land-lib".to_owned(), format!("{stands}-lib")];
        both.sort();
        assert_eq!(exes, both);
        assert_eq!(done.code, 1);
        let why = format!("test FAILED on {at}\nboom");
        assert!(done.stderr.contains(&why), "{}", done.stderr);
        assert!(done.stderr.contains("1 crate(s) failed test"));
        // said in the crates' own order, whichever was asked first
        assert!(done.stdout.contains("test on rust/gate/crates/land: "));
    }
}
