// THE TOOLING'S OWN CARRIES (483 T63): a merge of `staging` or `develop` into the coordinator's tree - the merge a tool's stop
// names, or a fast-forward to a tip - passes with no `CARRY_HERE_OK`, a carry of any other revision is still refused; a write of
// files a merge left conflicted passes with no `COORDINATOR_EDIT_OK`, a write of any other held file beside them is still refused.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;

use super::{ask, bash, call_of, edit, event, put, refused, Call};
use l7r_base::tempdir::TempDir;

const PLAN: &str = "specs/461-lane/plan.md";
const CODE: &str = "rust/guard/src/lib.rs";

// Asserts COORDINATOR_ONLY_ORCHESTRATES.tip_takes.
#[test]
fn a_merge_of_staging_or_develop_takes_a_tip_and_passes_with_no_escape() {
    let (_dir, clone) = super::world("tip-take");
    for take in [
        "git merge --no-edit staging",
        "git merge --ff-only refs/heads/staging",
        "git merge -q --no-edit -m \"a b\" develop",
        "git merge heads/develop staging",
    ] {
        let named = format!("git -C {} {}", clone.display(), &take[4..]);
        assert!(bash(&clone, take).is_empty(), "{take}");
        assert!(bash(&clone, &named).is_empty(), "{named}");
    }
    // any other revision, or a tip beside one, is a carry still
    for carry in [
        "git merge --no-edit task/461-T1",
        "git merge --ff-only origin/main",
        "git merge staging task/461-T1",
        "git merge refs/heads/staging-old",
        "git cherry-pick staging",
        "git merge --ff-only staging && git merge --no-edit task/461-T1",
    ] {
        assert!(refused(&bash(&clone, carry), "BLOCKED: git "), "{carry}");
    }
}

fn git(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

// A coordinator's tree that is a real repository with a builder pool, a merge stopped on `PLAN` and `CODE` (both sides changed
// them), `scripts/x.sh` merged clean.
fn conflicted(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-coordinator-{tag}"));
    let clone = dir.path().canonicalize().unwrap().join("coord");
    std::fs::create_dir_all(&clone).unwrap();
    assert!(git(&clone, &["init", "-q", "-b", "main"]));
    let pool = json!({"trees": [{"tree": dir.path().join("b1"), "feature": "461", "tasks": ["T1"], "since": ""}]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    let write = |text: &str| {
        for f in [PLAN, CODE] {
            put(&clone.join(f), text);
        }
    };
    write("base\n");
    put(&clone.join("scripts/x.sh"), "x\n");
    assert!(git(&clone, &["add", "-A"]) && git(&clone, &["commit", "-qm", "base"]));
    assert!(git(&clone, &["checkout", "-qb", "staging"]));
    write("theirs\n");
    assert!(git(&clone, &["commit", "-qam", "theirs"]));
    assert!(git(&clone, &["checkout", "-q", "main"]));
    write("ours\n");
    assert!(git(&clone, &["commit", "-qam", "ours"]));
    assert!(!git(&clone, &["merge", "--no-edit", "staging"]));
    (dir, clone)
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs.
#[test]
fn a_write_of_a_merges_conflicted_files_passes_and_of_any_other_held_file_is_refused() {
    let (_dir, clone) = conflicted("conflict-repair");
    // the Edit and Write tools on a conflicted plan or code file
    assert!(edit(&clone, PLAN).is_empty());
    assert!(edit(&clone, CODE).is_empty());
    let input = json!({"file_path": clone.join(PLAN), "content": "y"});
    assert!(ask(&event("Write", &input, &clone), &clone, 1000.0).is_empty());
    // the shell, one file or both, by a redirect or git's side of the conflict
    for repair in [
        format!("printf 'y\\n' > {PLAN}"),
        format!("git checkout --theirs -- {PLAN} {CODE}"),
        format!("sed -i '/^<<<</d' {PLAN} {CODE}"),
    ] {
        assert!(bash(&clone, &repair).is_empty(), "{repair}");
        // with the token it needs not, the same call is a repair in the log, no escape (483 T65)
        let said = format!("COORDINATOR_EDIT_OK=\"two words\" {repair}");
        let call = call_of(&said, &clone.to_string_lossy(), "", &clone);
        assert!(matches!(call, Call::Repair(_)), "{said}");
    }
    // a held file the merge left clean, alone or beside a conflicted one, is refused as before
    assert!(refused(
        &edit(&clone, "scripts/x.sh"),
        "BLOCKED: scripts/x.sh"
    ));
    let beside = format!("sed -i 's/a/b/' {PLAN} scripts/x.sh");
    assert!(refused(&bash(&clone, &beside), "BLOCKED: "));
    // with the conflict resolved, the plan is held again
    assert!(git(&clone, &["checkout", "--theirs", "--", PLAN, CODE]));
    assert!(git(&clone, &["add", PLAN, CODE]));
    assert!(refused(
        &edit(&clone, PLAN),
        "BLOCKED: specs/461-lane/plan.md"
    ));
}

// 483 T63: no file is no conflict repair, whatever the tree holds.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs.
#[test]
fn no_file_is_no_conflict_repair() {
    let d = TempDir::new("takes-none");
    assert!(!super::super::takes::repaired(&[], &d));
}
