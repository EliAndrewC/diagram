// A library a crate's own build compiled again after its family's joined build (`kept/twice.rs`).

use std::sync::{Arc, Mutex};

use serde_json::json;

use super::joined::shape;
use super::*;

const BASE: &str = "path+file:///w/shared/base#karo_base@0.1.0";
const LANE: &str = "path+file:///w/shared/lane#0.1.0";

// A build's word for the package `id` built with `features`.
fn built(id: &str, features: &[&str], fresh: bool) -> String {
    json!({"reason": "compiler-artifact", "package_id": id, "manifest_path": "/w/x/Cargo.toml", "features": features,
        "profile": {"test": false}, "fresh": fresh})
    .to_string()
        + "\n"
}

// What a run of `cmd` over two crates of a family and one of another said at once, where the joined build names `joined` too and each
// crate's own names `own`.
fn said(cmd: &str, joined: &str, own: &str) -> Vec<String> {
    let (_root, world) = shape();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let to = lines.clone();
    std::fs::write(world.target.join("also-joined"), joined).unwrap();
    std::fs::write(world.target.join("also-own"), own).unwrap();
    let world = world.map(|w| World {
        at_once: Box::new(move |l| to.lock().unwrap().push(l.to_owned())),
        ..w
    });
    let crates = ["land", "lane"].map(|c| format!("rust/gate/crates/{c}"));
    let named = [&crates[..], &["rust/guard".to_owned()]].concat();
    let done = answer(&world, cmd, &named, false);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    let lines = lines.lock().unwrap();
    lines
        .iter()
        .filter(|l| l.contains("karo_base"))
        .cloned()
        .collect()
}

// Catches a joined build whose features each crate's own does not have: every crate above the library is compiled again and the run
// shows only the minutes.
// Asserts RUST_BUILD_SETTINGS.one_feature_set.
#[test]
fn a_library_a_crate_s_own_build_compiles_again_is_named_with_the_features_that_differ() {
    let joined = built(BASE, &["test-env", "testkit"], false) + &built(LANE, &[], false);
    let own = built(BASE, &["testkit", "more"], false) + &built(LANE, &[], false);
    for cmd in ["test", "check"] {
        let lines = said(cmd, &joined, &own);
        // the guard, alone in its family, had no joined build before it
        assert_eq!(lines.len(), 2, "{lines:#?}");
        assert!(lines[0].starts_with("BUILT TWICE: rust/gate/crates/land's own build compiled "));
        assert!(lines[0].contains("again after the joined build: karo_base (`test-env` in the joined build alone, `more` in its own alone), and what is built on it."));
    }
}

// Catches a line on a run that is as it should be: what the joined build left fresh.
// Asserts RUST_BUILD_SETTINGS.one_feature_set.
#[test]
fn a_library_found_built_is_not_named() {
    let joined = built(BASE, &["testkit"], false);
    assert_eq!(
        said("test", &joined, &built(BASE, &["testkit"], true)),
        Vec::<String>::new()
    );
}
