// The plan driver, run by a real `git merge` for what git hands it, and on its own for each file it leaves to git.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_base::testkit::repo;

use super::{driver, USAGE};

const PLAN: &str = "specs/501-x/plan.md";

// A task's unfilled stub, cut to its headings and a line of each block: alike for every task but for the id.
fn stub(id: &str) -> String {
    format!(
        "### {id} (<why: the finding or measurement that files it>)\n\n- **Approach**: <what changes>.\n\n\
         ### {id} Approach (checklist part A)\n\n1. **The goal.** <the place>\n\n**Performance work?** <no>\n\n"
    )
}

fn commit(root: &Path, plan: &str) {
    put(root, PLAN, plan);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a plan"]);
}

// A repository whose branch `theirs` turned the plan `base` into `theirs` and whose branch checked out turned it into `ours`; and the sha
// of `theirs`.
fn sides(tag: &str, base: &str, ours: &str, theirs: &str) -> (TempDir, PathBuf, String) {
    let (dir, root) = repo(tag);
    commit(&root, base);
    git(&root, &["checkout", "-q", "-b", "theirs"]);
    commit(&root, theirs);
    git(&root, &["checkout", "-q", "-"]);
    commit(&root, ours);
    let sha = git(&root, &["rev-parse", "theirs"]).trim().to_owned();
    (dir, root, sha)
}

// The driver on `texts` (base, ours, theirs) in `root`, git naming `heads` as merged in: its exit, its words, and `%A` after.
fn drive(root: &Path, texts: [&str; 3], heads: &[&str]) -> (i32, String, String) {
    for (name, text) in ["o", "a", "b"].iter().zip(texts) {
        put(root, name, text);
    }
    let args = ["o", "a", "b", PLAN].map(str::to_owned);
    let mut env = heads.iter().map(|h| format!("GITHEAD_{h}"));
    let got = driver(&args, root, &mut env);
    let after = std::fs::read_to_string(root.join("a")).unwrap();
    (got.code, got.stderr, after)
}

#[test]
fn git_s_own_merge_gives_two_stubs_one_body_and_the_driver_gives_each_its_own() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let (ours, theirs) = (base.clone() + &stub("T31"), base.clone() + &stub("T29"));
    let (_dir, root, sha) = sides("plan-driver-two", &base, &ours, &theirs);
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

#[test]
fn git_names_the_commit_merged_in_to_a_driver_of_its_merge_alone() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let (ours, theirs) = (base.clone() + &stub("T31"), base.clone() + &stub("T29"));
    let (_dir, root, sha) = sides("plan-driver-env", &base, &ours, &theirs);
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

#[test]
fn what_the_driver_does_not_settle_is_left_to_git_untouched() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let filled = |words: &str| base.replace("<what changes>", words);
    let (ours, theirs) = (filled("ours"), filled("theirs"));
    let (_dir, root, sha) = sides("plan-driver-left", &base, &ours, &theirs);
    let left = |texts: [&str; 3], heads: &[&str], why: &str| {
        let (code, said, after) = drive(&root, texts, heads);
        assert_eq!((code, after.as_str()), (1, texts[1]));
        let opening = format!("land --merge-plan: {PLAN} left to git's merge - {why}");
        assert!(said.starts_with(&opening), "{said}");
    };
    // one section filled on both sides, differently
    left(
        [&base, &ours, &theirs],
        &[&sha],
        "both sides changed the section `### T30 (",
    );
    // a pick's driver, and an octopus's
    left([&base, &ours, &base], &[], "git names 0 commits merged in");
    left(
        [&base, &ours, &base],
        &[&sha, "b"],
        "git names 2 commits merged in",
    );
    // a virtual base holding its own bases' conflict
    let virtual_base = format!("<<<<<<< one\n{base}");
    left(
        [&virtual_base, &ours, &base],
        &[&sha],
        "the merge has 1 merge bases, or its base a conflict",
    );
}

#[test]
fn a_section_theirs_archived_and_ours_changed_is_left_to_the_archive_s_rule() {
    let base = format!("# Plan\n\n{}{}", stub("T29"), stub("T30"));
    let ours = base.replacen("<what changes>", "ours", 1);
    let theirs = format!("# Plan\n\n{}", stub("T30"));
    let (_dir, root, _) = sides("plan-driver-archived", &base, &ours, &theirs);
    git(&root, &["checkout", "-q", "theirs"]);
    put(
        &root,
        "specs/501-x/archive/plan-done/001-T29-T29.md",
        &stub("T29"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T29 ticked"]);
    let sha = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&root, &["checkout", "-q", "-"]);
    let (code, said, after) = drive(&root, [&base, &ours, &theirs], &[&sha]);
    assert_eq!((code, after.as_str()), (1, ours.as_str()));
    assert!(said.contains("one side archived `### T29 (<why"), "{said}");
}

#[test]
fn a_wrong_call_and_a_side_that_cannot_be_read_are_refused() {
    let (_dir, root) = repo("plan-driver-call");
    let got = driver(&[], &root, &mut std::iter::empty());
    assert_eq!((got.code, got.stderr), (2, format!("{USAGE}\n")));
    let args = ["o", "a", "b", PLAN].map(str::to_owned);
    let got = driver(&args, &root, &mut ["GITHEAD_x".to_owned()].into_iter());
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("left to git's merge - o: "),
        "{}",
        got.stderr
    );
}
