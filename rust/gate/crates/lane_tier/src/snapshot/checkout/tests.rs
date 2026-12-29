// The main checkout set to follow `develop`: the coordinator's own script, asked in the coordinator's tree, at each move of `develop`.

use karo_gate_core::ci::fixtures::put;
use karo_gate_land_base::testkit::{coordinator, held};

use super::SCRIPT;

// Every production move of `develop` calls `snapshot::tools`, so a move that forgot the checkout would show here; a script that fails
// stops nothing.
// Asserts SYNC_IN_LOCK_BOUNDED.checkout_follows_develop.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_move_of_develop_asks_the_coordinator_s_script_to_follow() {
    let (_dir, root) = held::repo("checkout-follow");
    coordinator(&root);
    let common = root.join(".git");
    crate::snapshot::tools(&common);
    put(&root, SCRIPT, "echo \"$* $PWD\" >> .git/asked\nexit 1\n");
    crate::snapshot::tools(&common);
    let clone = karo_text::layout::Layout::from_common(&common).coordinator();
    let asked = std::fs::read_to_string(common.join("asked")).unwrap_or_default();
    assert_eq!(asked, format!("follow {}\n", clone.display()));
    // a project that holds none of our scripts: the running build's, in the same tree
    std::fs::remove_file(clone.join(SCRIPT)).unwrap();
    let kept = common.join("kept");
    put(&kept, SCRIPT, "echo \"kept $PWD\" > .git/asked\n");
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    super::follow(&common);
    let asked = std::fs::read_to_string(common.join("asked")).unwrap();
    assert_eq!(asked, format!("kept {}\n", clone.display()));
}
