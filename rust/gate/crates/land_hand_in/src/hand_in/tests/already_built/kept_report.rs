// A feature's last box found already built, where the feature holds its report already.

use l7r_gate_core::ci::fixtures::git;
use l7r_text::builder_pool::Base;

use super::{commit, has, last_box, ran, tip, world, STAGING};

// A report.md that already stands is the feature's own and is kept, as a hand-in's own ticks keep it, and the reply claims no writing.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn the_last_box_s_tick_keeps_a_report_that_stands() {
    let (_dir, root, tree) = world("built-last-report");
    last_box(&root);
    let file = "specs/open/features/9001-x/report.md";
    commit(&root, "9001's report", &[(file, "# the session's own\n")]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(&said.stdout, "the feature's last box, its report kept");
    let shown = format!("{}:specs/closed/features/9001-x/report.md", tip(&root));
    assert_eq!(git(&root, &["show", &shown]), "# the session's own");
}
