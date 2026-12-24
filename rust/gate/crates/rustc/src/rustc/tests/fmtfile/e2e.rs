// The start of rustfmt itself, on a real process (491 D4). No description stands in for it: that its input reaches it, that its output and its
// failure come back, and that a file which is no program is said, are what `fmtfile.rs` does with the child it starts.

use super::super::{dispatch, two_crates, world_with};
use super::{read, words, World};

// `fakes::rustfmt` as a script, for a run whose subject is a real start.
pub(in crate::rustc::tests) fn scripted_rustfmt(world: &World) {
    crate::write_executable(
        &world.path_dir.join("rustfmt"),
        "#!/bin/sh\nin=$(cat)\ncase \"$in\" in *BROKEN*) echo \"$PWD $*: unclosed delimiter\" >&2; exit 1;; esac\nprintf '%s\\n' \"$in\" | tr -s ' '\n",
    );
}

#[test]
fn the_real_start_reads_what_rustfmt_says_and_names_one_that_cannot_start() {
    let (root, a, _) = two_crates();
    let src = std::fs::canonicalize(a.parent().unwrap().join("src")).unwrap();
    let world = world_with(&root, "exit 0");
    scripted_rustfmt(&world);
    let format = || dispatch(&world, &words(&["format", "--file", "rust/a/src/lib.rs"]));
    let write = |text: &str| std::fs::write(src.join("lib.rs"), text).unwrap();
    write("fn  f( ) {}\n");
    assert_eq!(format().code, 0);
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "fn f( ) {}\n");
    write("fn  f( { BROKEN\n");
    let red = format();
    assert_eq!(red.code, 1);
    let said = format!("{} --edition 2015: unclosed delimiter\n", src.display());
    assert!(red.stderr.contains(&said), "{}", red.stderr);
    // the toolchain's rustfmt there but not a program
    std::fs::write(world.path_dir.join("rustfmt"), "not a program").unwrap();
    let none = format();
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("cannot start rustfmt"));
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "fn  f( { BROKEN\n");
}
