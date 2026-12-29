// A [blocking] hand-in goes onto `staging` and no further, tooling alone or not: `main` takes it by the promotion's own direct route
// (`promotion.rs`), and the builder waits on no landing.

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, FEATURE, MSG, SPEC, STAGING};

// Would catch a hand-in that runs a landing on `main` with its builder waiting.
#[test]
fn a_blocking_hand_in_of_tooling_alone_waits_for_the_promotion() {
    let w = World::new("flow-direct-tooling");
    let own = w
        .tree
        .join(karo_gate_core::ci::fixtures::task_file(SPEC, "T01"));
    karo_records::features::task_view::set_field(&own, "blocking", "yes").unwrap();
    // the landing's script, which would say so if it ran
    let ran = w.root.join("landed-by-the-hand-in");
    let script = format!("#!/bin/bash\ntouch {}\n", ran.display());
    put(&w.root, "scripts/land-tooling.sh", &script);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "T01 blocking"]);
    let base = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &base]);
    put(&w.tree, "scripts/x.sh", "fixed\n");
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => MSG.to_owned(),
        _ => String::new(),
    };
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    handed(&said);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{STAGING}^")]), base);
    assert!(!ran.exists(), "{}", said.stdout);
}
