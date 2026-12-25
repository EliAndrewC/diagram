// The main checkout set to follow `develop`: the coordinator's own script, asked in the coordinator's tree, at each move of `develop`.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_land_base::testkit::{coordinator, held};

use super::SCRIPT;

// Every production move of `develop` calls `snapshot::tools`, so a move that forgot the checkout would show here; a script that fails
// stops nothing.
// Asserts SYNC_IN_LOCK_BOUNDED.checkout_follows_develop.
#[test]
fn a_move_of_develop_asks_the_coordinator_s_script_to_follow() {
    let (_dir, root) = held::repo("checkout-follow");
    coordinator(&root);
    let common = root.join(".git");
    crate::snapshot::tools(&common);
    put(&root, SCRIPT, "echo \"$* $PWD\" >> .git/asked\nexit 1\n");
    crate::snapshot::tools(&common);
    let clone = l7r_base::layout::Layout::from_common(&common).coordinator();
    let asked = std::fs::read_to_string(common.join("asked")).unwrap_or_default();
    assert_eq!(asked, format!("follow {}\n", clone.display()));
}
