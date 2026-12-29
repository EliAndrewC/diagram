// A CHECK RED ON `develop` TOO HOLDS NO WORK, THROUGH THE FLOW: T01's hand-in is promoted with the finding that `develop` had before it, one
// repair of `develop` is filed, and the hand-in after it goes on while that repair is open. Catches work that waits for a fault it did not
// bring.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::order::{staged, MAKEFILE};
use super::{handed, World, DEVELOP, WORK};

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_hand_in_red_only_where_develop_is_reaches_develop_and_so_does_the_next() {
    let w = World::new("flow-order-shared");
    let makefile = staged(&w, &[("Makefile", MAKEFILE)], "900: the checks");
    git(&w.root, &["update-ref", DEVELOP, &makefile]);
    handed(&w.hand_in());
    let checks = ["compile", "quick"].map(str::to_owned);
    let red = |_: &Path, target: &str| {
        let red = target == "quick";
        (i32::from(red), "quick: a finding\n".repeat(red.into()))
    };
    w.promote_checks(&checks, &red);
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{WORK}")]);
    let next = staged(&w, &[("notes/next.txt", "x\n")], "901: the next one");
    w.promote_checks(&checks, &red);
    git(&w.root, &["merge-base", "--is-ancestor", &next, DEVELOP]);
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].why, "develop");
}
