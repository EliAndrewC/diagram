// A TOOL'S COMMIT KEPT UNTIL `staging` HOLDS IT (526 T37). A ruling's row is committed on the coordinator's tree beside another commit
// that no filing can take, the session checks the tree out at `staging`, as it does many times a day, and a later filing of other work
// still brings the row onto `staging`, the commit that stopped the first filing left behind.
//
// A commit by hand that such a checkout leaves is kept by git's own hook and named by the next filing (S1981).

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_filing::file_staged::file_committed;
use karo_gate_reviews::reviews::clone_kept::{every, keep, under, LEFT};

use super::{World, STAGING};

// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_ruling_s_row_reaches_staging_past_a_stopped_filing_and_a_checkout() {
    let w = World::new("flow-ruling-kept");
    let c = &w.coordinator;
    let row = "specs/open/features/900-flow/arbiter.jsonl";
    let committed = |rel: &str, text: &str, subject: &str| {
        put(c, rel, text);
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", subject]);
    };
    let start = git(c, &["rev-parse", "HEAD"]);
    committed("docs/one.md", "the other writer's\n", "the other writer's");
    git(c, &["update-ref", STAGING, "HEAD"]);
    git(c, &["checkout", "-q", "--detach", &start]);
    committed("docs/one.md", "the coordinator's\n", "900: one");
    committed(row, "{}\n", "arbiter: the ruling on ask:x recorded");
    // the command was stopped before its filing ran
    keep(c, "HEAD").unwrap();
    git(c, &["checkout", "-q", "--detach", STAGING]);
    committed("docs/two.md", "two\n", "900: two");
    w.answered();
    let said = file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let at = |rel: &str| git(&w.root, &["show", &format!("{STAGING}:{rel}")]);
    assert_eq!(at(row), "{}");
    assert_eq!(at("docs/one.md"), "the other writer's");
    assert_eq!(at("docs/two.md"), "two");
    assert!(every(c).is_empty());
}

// Would catch the hook and the filing naming two places, so that a commit is kept where no filing looks.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept.
#[test]
fn a_hand_s_commit_a_checkout_leaves_is_kept_by_the_hook_and_named_by_the_next_filing() {
    let w = World::new("flow-left-kept");
    let c = &w.coordinator;
    put(c, "docs/plan.md", "a reviewed plan\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900: the plan"]);
    let left = git(c, &["rev-parse", "HEAD"]);
    git(c, &["checkout", "-q", "--detach", STAGING]);
    // git runs the hook in the tree after the checkout, with the old HEAD, the new one and 1
    let hook = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/git-hooks/post-checkout");
    let now = git(c, &["rev-parse", "HEAD"]);
    let ran = std::process::Command::new(hook)
        .args([left.as_str(), &now, "1"])
        .current_dir(c)
        .output()
        .unwrap();
    assert!(ran.status.success());
    assert_eq!(under(c, LEFT), [left.as_str()]);
    let said = file_committed(c, None);
    let named = format!("NOT filed: {left} (900: the plan)");
    assert!(said.stderr.contains(&named), "{}", said.stderr);
}
