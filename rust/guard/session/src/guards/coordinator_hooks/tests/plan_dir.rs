// `COORDINATOR_ONLY_ORCHESTRATES.git_writes`, a feature's plan directory: a git write naming `specs/open/features/<f>/plan`, where the plan's
// rolled-over parts lie, is a spec write as a feature's directory is.

use super::{bash, put, refused, world};

// A git write naming a feature's `plan/` directory - a discard or a checkout from another revision - is a spec write, sent to
// spec-cycle, as `specs` and a feature's directory are; a feature's directory that holds no held file (`contracts/`) stays
// outside every rule.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes.
#[test]
fn a_git_write_of_a_features_plan_directory_is_a_spec_write() {
    let (_dir, clone) = world("git-plan-dir");
    put(&clone.join("specs/open/features/477-x/plan/01-a.md"), "x\n");
    put(
        &clone.join("specs/open/features/477-x/contracts/c.md"),
        "x\n",
    );
    for cmd in [
        "git checkout HEAD~1 -- specs/open/features/477-x/plan",
        "git checkout -- specs/open/features/477-x/plan",
    ] {
        let got = bash(&clone, cmd);
        let want = "BLOCKED: specs/open/features/477-x/plan - a spec or plan";
        assert!(refused(&got, want), "{cmd}: {got:?}");
        assert!(refused(&got, "spec-cycle"), "{cmd}");
    }
    assert!(bash(
        &clone,
        "git checkout -- specs/open/features/477-x/contracts"
    )
    .is_empty());
    // a feature under `specs/open/features/`: the directory named as it stands
    let open = "specs/open/features/478-y";
    put(&clone.join(open).join("plan/01-a.md"), "x\n");
    put(&clone.join(open).join("contracts/c.md"), "x\n");
    let got = bash(&clone, &format!("git checkout -- {open}/plan"));
    let want = format!("BLOCKED: {open}/plan - a spec or plan");
    assert!(refused(&got, &want), "{got:?}");
    assert!(bash(&clone, &format!("git checkout -- {open}/contracts")).is_empty());
}
