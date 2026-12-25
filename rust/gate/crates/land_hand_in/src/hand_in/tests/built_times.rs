// The work's sources keep the times the builder's last build read them at, across the checkouts that take the work out of its tree and
// put it back on the hand-in's base.

use std::cell::Cell;
use std::fs::File;
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::put;

use super::super::{run_named, Asked, Named};
use super::{landed, pool, pushed, with_origin};

// Would catch a hand-in that leaves the sources of the work newer than the build made of them.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn the_work_s_sources_have_their_times_again_on_the_new_base() {
    let (dir, root, tree) = pool("hand-in-built-times");
    with_origin(&dir, &root);
    pushed(&root, "main's", &[("rust/later.rs", "fn later() {}\n")]);
    put(&tree, "rust/own.rs", "fn own() {}\n");
    let old = SystemTime::now() - Duration::from_secs(3600);
    let own = tree.join("rust/own.rs");
    let file = File::options().append(true).open(&own).unwrap();
    file.set_modified(old).unwrap();
    put(&dir, ".cache/l7r-cargo-target/t01/build.log", "");
    let home = dir.to_string_lossy().into_owned();
    let named = Named {
        home: &home,
        ..Named::default()
    };
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_base::builder_pool::hand_in_base(Some("origin"));
    let words = ("9001 T01: the work", "");
    // asked with the work applied on the new base, before the tree is freed and parked
    let applied = Cell::new(None);
    let pass = |_: &Asked| {
        let time = own.metadata().unwrap().modified().unwrap();
        applied.set(Some((tree.join("rust/later.rs").exists(), time)));
        Vec::new()
    };
    landed(&run_named(&args, &tree, words, named, &base, &pass));
    assert_eq!(applied.get(), Some((true, old)));
}
