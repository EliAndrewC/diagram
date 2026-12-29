// A pool tree handed in, parked and handed out again keeps the times its last build read its sources at, on real git: the hand-in's note
// is what the next handout puts back by.

use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::{builder_tree, world};

use super::hand_in::filed;
use super::{handed, World, FEATURE, MSG, STAGING};

fn time(path: &Path) -> SystemTime {
    path.metadata().unwrap().modified().unwrap()
}

// Would catch a note that a step between the hand-in and the next handout drops or takes again from a parked tree, and a real git whose
// words the module does not read.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_source_handed_in_has_its_build_s_time_at_the_next_handout() {
    let w = World::new("flow-built-times");
    filed(&w, &[("rust/later.rs", "fn later() {}\n")]);
    let (own, later) = (w.tree.join("rust/own.rs"), w.tree.join("rust/later.rs"));
    put(&w.tree, "rust/own.rs", "fn own() {}\n");
    let old = SystemTime::now() - Duration::from_secs(3600);
    let file = File::options().append(true).open(&own).unwrap();
    file.set_modified(old).unwrap();
    let home = w.home();
    let cache = home.join(".cache/l7r-cargo-target");
    put(&cache, "t01/debug/.cargo-lock", "");
    let var = |name: &str| match name {
        "MSG" => MSG.to_owned(),
        "HOME" => home.to_string_lossy().into_owned(),
        _ => String::new(),
    };
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    handed(&karo_gate_land::hand_in_with(&args, &w.tree, &var));
    // parked at a commit without the work
    assert!(!own.exists());

    let env = builder_tree::Env {
        cache,
        ..world::env(w.root.parent().unwrap())
    };
    let words = world::words(&["take", "T02", FEATURE, "at=staging"]);
    handed(&builder_tree::run(&words, &w.coordinator, &env));
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), w.tip(STAGING));
    assert_eq!(time(&own), old);
    assert!(time(&later) > old);
}
