// A MEND OF A RED PROMOTION, recorded by `make promotion-mend`: a batch that holds it and goes red leaves it owed, and the batch that takes
// it to `develop` closes it. On 2026-12-28 four mends that waited on `staging` were taken for the end of a standstill.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_lane_tier::mend::{cli, Ask};
use karo_lane::owed_due::mend::standing;

use super::promotion::onto_staging;
use super::{World, DEVELOP};

// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn a_mend_stays_owed_through_a_red_batch_and_is_closed_by_the_batch_that_passes_with_it() {
    let w = World::new("flow-promotion-mend");
    let bad = ["notes/one.txt", "notes/two.txt"];
    let red = |tree: &Path, _: &str| i32::from(bad.iter().any(|f| tree.join(f).exists()));
    onto_staging(&w, &[bad[0]], "a change that is red");
    w.promote_by(&red);
    onto_staging(&w, &[bad[1]], "another that is red");
    let mend = onto_staging(&w, &["notes/mend.txt"], "the mend");
    let answers =
        "1. rust-test, of the batch\n2. yes, in the batch\n3. rust-test green\n4. no, slower\n";
    std::fs::write(w.root.join("answers.txt"), answers).unwrap();
    let ask = Ask {
        change: mend.clone(),
        batches: "check-1".to_owned(),
        answers: "answers.txt".to_owned(),
    };
    let said = cli(&w.common, &w.root, &ask, 100);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let owed = || standing(&w.common).into_iter().map(|(_, c)| c);

    // the batch with the mend is red by the other change, which is ejected, and the batch cut again without it passes
    let runs = std::cell::RefCell::new(Vec::new());
    let watched = |tree: &Path, target: &str| {
        let code = red(tree, target);
        runs.borrow_mut().push((code, owed().count()));
        code
    };
    assert!(w.promote_by(&watched));
    let runs = runs.into_inner();
    assert!(runs.contains(&(1, 1)) && runs.last() == Some(&(0, 1)));
    let on = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(on.contains("notes/mend.txt"), "{on}");
    assert_eq!(owed().count(), 0);
    let list = std::fs::read_to_string(w.common.join(karo_lane::owed_due::FILE)).unwrap();
    assert!(list.contains("passed with it"), "{list}");
}
