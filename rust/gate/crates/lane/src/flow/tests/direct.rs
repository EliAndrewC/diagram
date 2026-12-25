// A [blocking] hand-in lands on main at once only where it is tooling alone. One that moves code into `scripts/` takes that code from
// where it stood, so it stays on `staging` for the promotion and its gate.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, FEATURE, MSG, SPEC, STAGING};

#[test]
fn a_blocking_hand_in_that_moves_code_into_tooling_waits_for_the_promotion() {
    let w = World::new("flow-direct-moved");
    let rel = format!("{SPEC}/tasks.md");
    let tasks = std::fs::read_to_string(w.tree.join(&rel)).unwrap();
    let tagged = tasks.replacen("- [ ] T01 ", "- [ ] T01 [blocking] ", 1);
    put(&w.tree, &rel, &tagged);
    put(&w.tree, "rust/x.rs", "fn f() {}\n");
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "the code, T01 blocking"]);
    let base = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &base]);
    std::fs::remove_file(w.tree.join("rust/x.rs")).unwrap();
    put(&w.tree, "scripts/x.rs", "fn f() {}\n");
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => MSG.to_owned(),
        _ => String::new(),
    };
    let said = l7r_gate_land::hand_in_with(&args, &w.tree, &var);
    handed(&said);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{STAGING}^")]), base);
    assert!(!said.stdout.contains("tooling only"), "{}", said.stdout);
}
