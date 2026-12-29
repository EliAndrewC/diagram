// The plan driver under the real git, since what is asked is git's own: what its merge makes of two stubs, and what it hands a driver.

use std::process::Command;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::repo;

use super::{drive, sides_in, stub, PLAN};

// Asserts PLAN_MERGED_BY_SECTION.sections_kept_whole.
#[test]
fn git_s_own_merge_gives_two_stubs_one_body_and_the_driver_gives_each_its_own() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let (ours, theirs) = (base.clone() + &stub("T31"), base.clone() + &stub("T29"));
    let (_dir, root, sha) = sides_in(repo("plan-driver-two"), &base, &ours, &theirs);
    // what a person met: conflicts around the headings alone, so that both sides kept of each leave one body
    let out = Command::new("git")
        .args(["merge-tree", "--write-tree", "HEAD", "theirs"])
        .current_dir(&root)
        .output()
        .unwrap();
    let tree = String::from_utf8(out.stdout).unwrap();
    let tree = tree.lines().next().unwrap();
    let kept: String = git(&root, &["show", &format!("{tree}:{PLAN}")])
        .lines()
        .filter(|l| {
            !["<<<<<<<", "=======", ">>>>>>>"]
                .iter()
                .any(|m| l.starts_with(m))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(kept.matches("### T").count(), 6, "{kept}");
    assert_eq!(kept.matches("1. **The goal.**").count(), 2, "{kept}");
    // the driver
    let (code, said, after) = drive(&root, [&base, &ours, &theirs], &[&sha]);
    assert_eq!((code, said.as_str()), (0, ""));
    let want = base + &stub("T31") + &stub("T29");
    assert_eq!(after.trim_end(), want.trim_end());
}

// Asserts PLAN_MERGED_BY_SECTION.git_merge_alone.
#[test]
fn git_names_the_commit_merged_in_to_a_driver_of_its_merge_alone() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let (ours, theirs) = (base.clone() + &stub("T31"), base.clone() + &stub("T29"));
    let (_dir, root, sha) = sides_in(repo("plan-driver-env"), &base, &ours, &theirs);
    put(&root, ".git/info/attributes", "plan.md merge=plan\n");
    let record = "env | grep ^GITHEAD_ > .git/said; false";
    git(&root, &["config", "merge.plan.driver", record]);
    let run = |args: &[&str]| {
        let done = Command::new("git").args(args).current_dir(&root).output();
        assert!(!done.unwrap().status.success(), "{args:?}");
        std::fs::read_to_string(root.join(".git/said")).unwrap()
    };
    assert_eq!(run(&["merge", "theirs"]), format!("GITHEAD_{sha}=theirs\n"));
    git(&root, &["merge", "--abort"]);
    assert_eq!(run(&["cherry-pick", "theirs"]), "");
    git(&root, &["cherry-pick", "--abort"]);
    assert_eq!(run(&["merge-tree", "--write-tree", "HEAD", "theirs"]), "");
}
