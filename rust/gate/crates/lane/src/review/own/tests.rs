//! The carry's filings (468 T117), red first: what it wrote committed alone on the tree's HEAD, another writer's uncommitted edit
//! of the same tasks.md left in the tree; one that does not lay on HEAD said; and a finding a task line already carries named, never
//! filed again (lane-125's f180: 468 T114, then repair r178's T116).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, repo, scratch};
use l7r_gate_reviews::reviews::tier_review::{self, Change};

const TASKS: &str = "- [ ] T01 a\n- [ ] T02 b\n- [ ] GM review\n";

/// A fix-up check of lane-125 leaving f2 open `stops: no`, recorded in `common`: its reply's file.
fn checked(common: &Path) -> std::path::PathBuf {
    let changes = [Change {
        commit: "aaa111".to_owned(),
        feature: "461".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review = "FINDING aaa | prose | dependent: no | occurred: no | x\n\
                  FINDING aaa | scope | dependent: no | occurred: no | no after figure\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-125", &changes, review).unwrap();
    let check = common.join("c1");
    let reply =
        "ANSWERED f1 | done\nOPEN f2 | stops: no | needs T106 live\nVERDICT: FINDINGS\nSTOPS: no\n";
    std::fs::write(&check, reply).unwrap();
    check
}

/// A tree holding feature 461's tasks.md and plan.md, committed (461, not 468: 477 T02 files 468's findings into 477).
fn tree(tag: &str) -> l7r_shared::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "specs/461-x/tasks.md", TASKS);
    put(&dir, "specs/461-x/plan.md", "## T01 a\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the feature"]);
    dir
}

/// A stand-in for task-add: its box before the GM's, its section at the plan's end.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the carry's filer, `fixed`'s `file`, answers a Result"
)]
fn file_box(tree: &Path, _: &str, title: &str) -> Result<String, String> {
    let tasks = tree.join("specs/461-x/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    let text = text.replace(
        "- [ ] GM review",
        &format!("- [ ] T09 {title}\n- [ ] GM review"),
    );
    std::fs::write(&tasks, text).unwrap();
    let plan = tree.join("specs/461-x/plan.md");
    let text = std::fs::read_to_string(&plan).unwrap();
    std::fs::write(&plan, format!("{text}\n## T09 its section\n")).unwrap();
    Ok("T09".to_owned())
}

#[test]
fn the_carry_s_filings_are_committed_alone_and_another_writer_s_edit_stays_in_the_tree() {
    let common = scratch("carry-own-common");
    let check = checked(&common);
    let dir = tree("carry-own");
    // the session's own edit of the same tasks.md, uncommitted, two lines above the carry's box
    put(
        &dir,
        "specs/461-x/tasks.md",
        &TASKS.replace("T01 a", "T01 a, edited"),
    );
    let (said, code) = super::super::fixed(
        (&common, &dir),
        "u",
        "lane-125",
        "fff999",
        &check,
        &file_box,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("  carried: f2 filed as 461 T09\n"), "{said}");
    let line = "  committed alone on the tree's HEAD as ";
    let ok = said.contains(line) && said.contains("make file-staged COMMITTED=1");
    assert!(ok, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/461-x/tasks.md"]);
    let ok = head.contains("- [ ] T09 the tier review of batch lane-125: finding f2");
    assert!(ok, "{head}");
    assert!(head.contains("- [ ] T01 a\n"), "{head}");
    assert!(git(&dir, &["show", "HEAD:specs/461-x/plan.md"]).contains("## T09 its section"));
    let subject = git(&dir, &["log", "-1", "--format=%s"]);
    let ok = subject.contains("the fix-up fff999's carried findings filed as 461 T09 (468 T117)");
    assert!(ok, "{subject}");
    // the edit stays the session's, uncommitted, and the index follows HEAD
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && !left.contains("+- [ ] T09");
    assert!(ok, "{left}");
    assert_eq!(git(&dir, &["diff", "--cached", "--name-only"]), "");
}

#[test]
fn a_filing_that_does_not_lay_on_head_is_left_written_and_said() {
    let common = scratch("carry-own-clash-common");
    let check = checked(&common);
    let dir = tree("carry-own-clash");
    let before = git(&dir, &["rev-parse", "HEAD"]);
    // the session rewrote the line the carry's box goes beside
    put(
        &dir,
        "specs/461-x/tasks.md",
        &TASKS.replace("GM review", "GM review, moved"),
    );
    let file = |t: &Path, _: &str, _: &str| {
        let tasks = t.join("specs/461-x/tasks.md");
        std::fs::write(
            &tasks,
            TASKS.replace("- [ ] GM review", "- [ ] T09 x\n- [ ] GM review, kept"),
        )
        .unwrap();
        Ok("T09".to_owned())
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    let line =
        "  NOT committed (specs/461-x/tasks.md: its lines do not lay cleanly onto HEAD's text";
    let ok = said.contains(line) && said.contains("make file-staged MSG=");
    assert!(ok, "{said}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), before);
    assert!(super::top(&common.join("nowhere")).is_none());
    let none = super::commit(
        &common,
        &super::Before(vec![("x".to_owned(), String::new())]),
        "m",
    );
    assert!(none.unwrap_err().contains("is in no repository"));
}

#[test]
fn a_finding_a_task_line_already_carries_is_named_and_deferred_never_filed_again() {
    let common = scratch("carry-named-common");
    let check = checked(&common);
    let dir = tree("carry-named");
    let line =
        "- [ ] T116 measure T106's after-figure once it runs on main (lane-125 review f2, scope)\n";
    put(&dir, "specs/461-x/tasks.md", &format!("{TASKS}{line}"));
    let head = git(&dir, &["rev-parse", "HEAD"]);
    // the filer, were it asked, would file T09: said beside the name, which it is not
    let (said, code) = super::super::fixed(
        (&common, &dir),
        "u",
        "lane-125",
        "fff999",
        &check,
        &file_box,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    let named = "  carried: f2 already carried as 461 T116 - named, not filed again (468 T117)\n";
    let ok = said.contains(named) && !said.contains("committed") && !said.contains("T09");
    assert!(ok, "{said}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
    let log = tier_review::read(&common);
    let deferred = log.iter().find(|l| l["event"] == "deferred").unwrap();
    assert_eq!(deferred["task"], "461 T116");
}

#[test]
fn a_feature_with_no_spec_directory_is_read_as_nothing_and_an_unchanged_file_commits_nothing() {
    let dir = tree("carry-own-unchanged");
    let mut before = super::Before::default();
    before.take(&dir, "999");
    assert!(before.0.is_empty());
    // read, then left as it was: nothing to commit, HEAD where it stood
    before.take(&dir, "461");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    assert_eq!(super::commit(&dir, &before, "m"), Ok(None));
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
}

#[test]
fn each_git_step_that_fails_is_said_never_committed() {
    let dir = tree("carry-own-fails");
    // a git that exits without reading its input: the feed's broken pipe is said
    let big = "x".repeat(1 << 20);
    let fed = super::git(&dir, &["rev-parse", "HEAD"], &big, None);
    assert!(fed.unwrap_err().starts_with("git rev-parse HEAD: "));
    // three sides with nowhere to be written
    let nowhere = dir.join("no/such/dir");
    let why = super::merged(&nowhere, "a", "b", "c").unwrap_err();
    assert!(why.contains("no/such/dir"), "{why}");
    let gitdir = dir.join(".git");
    let blob = git(&dir, &["rev-parse", "HEAD:specs/461-x/tasks.md"]);
    let blobs = [("specs/461-x/tasks.md", blob)];
    // a parent that is no commit (HEAD's tree): commit-tree refuses it
    let tree = git(&dir, &["rev-parse", "HEAD^{tree}"]);
    let why = super::on_head(&dir, &gitdir, &tree, &blobs, "m").unwrap_err();
    assert!(why.starts_with("git commit-tree"), "{why}");
    // HEAD moved past the commit's parent meanwhile: the swap refused, HEAD left where it stands
    let old = git(&dir, &["rev-parse", "HEAD"]);
    put(&dir, "moved.txt", "m\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "another writer"]);
    let now = git(&dir, &["rev-parse", "HEAD"]);
    let why = super::on_head(&dir, &gitdir, &old, &blobs, "m").unwrap_err();
    assert_eq!(why, "HEAD moved under the commit");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), now);
}

/// 468 T139, RED FIRST: lane-143 (2026-12-03 15:15Z) - the session's own uncommitted task box sat just before where the carry put its
/// own (tasks.md), and its own section ended the plan the carry appended to, so `git merge-file` called the carry's insertion a
/// conflict with the session's and the carry committed nothing, `DO=fixed` exiting 1. An insertion is laid onto HEAD beside the line
/// it was inserted before (or at HEAD's end), the session's lines staying in the tree, uncommitted.
#[test]
fn a_carry_inserted_beside_the_session_s_own_uncommitted_lines_is_committed_alone() {
    let common = scratch("carry-own-beside-common");
    let check = checked(&common);
    let dir = tree("carry-own-beside");
    let own_box = "- [ ] T08 the session's own\n";
    put(
        &dir,
        "specs/461-x/tasks.md",
        &TASKS.replace("- [ ] GM review", &format!("{own_box}- [ ] GM review")),
    );
    put(
        &dir,
        "specs/461-x/plan.md",
        "## T01 a\n\n## T08 the session's\n",
    );
    let (said, code) = super::super::fixed(
        (&common, &dir),
        "u",
        "lane-125",
        "fff999",
        &check,
        &file_box,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    let ok = said.contains("  committed alone on the tree's HEAD as ");
    assert!(ok, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    assert!(!head.contains("T08"), "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the session's lines stay in the tree, uncommitted, beside the carry's
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let own = left.contains("+- [ ] T08 the session's own");
    let ok = own && left.contains("+## T08 the session's") && !left.contains("+- [ ] T09");
    assert!(ok && !left.contains("+## T09"), "{left}");
}
