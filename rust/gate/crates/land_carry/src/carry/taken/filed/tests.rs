// A task filing whose every change the tip holds, its boxes by id and words and its plan lines, is held, so its replay skips it. A
// filing with other words or with code, one that removes a box the tip keeps, and one that adds no box are not.

use std::path::Path;

use crate::held::repo;
use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::TASKS;

use super::{held, open_plan_at};

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
const PLAN_MD: &str = "specs/open/features/451-x/plan.md";

// The sha of a commit on `base` that writes `tasks` and `plan`, each left as it stands where it is `None`. HEAD is left at `base`.
fn filing(root: &Path, base: &str, tasks: Option<&str>, plan: Option<&str>) -> String {
    git(root, &["checkout", "-q", "--detach", base]);
    if let Some(t) = tasks {
        put(root, TASKS_MD, t);
    }
    if let Some(p) = plan {
        put(root, PLAN_MD, p);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a filing"]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", base]);
    sha
}

// Asserts FILING_REPLAYED_NEVER_MERGED.held_commit_skipped.
#[test]
fn a_filing_the_tip_holds_by_content_is_held_and_no_other_is() {
    let (_dir, root) = repo("filed-held");
    put(&root, PLAN_MD, "# Plan\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a plan"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let boxed = format!("{TASKS}- [ ] T10 ten\n");
    let planned = "# Plan\n\n### T10 (ten)\n";
    let tip = filing(&root, &base, Some(&boxed), Some(planned));
    assert_eq!(
        open_plan_at(&root, &tip, "specs/open/features/451-x/"),
        planned
    );
    // the same box and stub, filed again: held
    let again = filing(&root, &base, Some(&boxed), Some(planned));
    assert_eq!(held(&root, &again, &tip), Ok(true));
    // a rev lacking the box: not held
    assert_eq!(held(&root, &again, &base), Ok(false));
    // the box under other words, or a plan line the tip lacks: not held
    let other = filing(
        &root,
        &base,
        Some(&format!("{TASKS}- [ ] T10 other\n")),
        None,
    );
    assert_eq!(held(&root, &other, &tip), Ok(false));
    let stub = filing(
        &root,
        &base,
        Some(&boxed),
        Some("# Plan\n\n### T10 (other)\n"),
    );
    assert_eq!(held(&root, &stub, &tip), Ok(false));
    // nor where the plan line the tip lacks opens as a diff's header does
    let plus = format!("{planned}++ a line\n");
    let plus = filing(&root, &base, Some(&boxed), Some(&plus));
    assert_eq!(held(&root, &plus, &tip), Ok(false));
    // a box removed that the tip still holds: not held
    let removed = filing(
        &root,
        &base,
        Some(&TASKS.replace("- [ ] T9 nine\n", "")),
        None,
    );
    assert_eq!(held(&root, &removed, &tip), Ok(false));
    // a plan line alone, no box added: not a filing
    let plan_only = filing(&root, &base, None, Some(planned));
    assert_eq!(held(&root, &plan_only, &tip), Ok(false));
    // code: never a filing
    git(&root, &["checkout", "-q", "--detach", &base]);
    put(&root, "rust/lib.rs", "fn b() {}\n");
    git(&root, &["commit", "-qam", "code"]);
    let code = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(held(&root, &code, &tip), Ok(false));
}
