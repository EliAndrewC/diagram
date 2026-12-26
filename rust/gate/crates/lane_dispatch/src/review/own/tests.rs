// The carry's filings: what it wrote committed alone on the tree's HEAD, another writer's uncommitted edit of the same tasks.md left
// in the tree; one that does not lay on HEAD said; and a finding a task line already carries named, never filed again.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, scratch};
use l7r_gate_reviews::reviews::tier_review::{self, Change};
use l7r_gate_task_add::task_add::wrote::{Moved, Wrote};
use l7r_gate_task_tree::told::{repo, Told};

const TASKS: &str = "- [ ] T01 a\n- [ ] T02 b\n- [ ] GM review\n";

// A fix-up check leaving f2 open `stops: no`, recorded in `common`: its reply's file.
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

// A tree holding feature 461's tasks.md and plan.md, committed. Not feature 468's, whose findings are filed into another feature
// (`follow_ups.rs`).
fn tree(tag: &str) -> Told {
    let dir = repo(tag);
    featured(&dir);
    dir
}

// That feature committed in the repository `dir`.
fn featured(dir: &Path) {
    put(dir, "specs/open/features/461-x/tasks.md", TASKS);
    put(dir, "specs/open/features/461-x/plan.md", "## T01 a\n");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "the feature"]);
}

// The file at `path` written as `after`, named as a filing names a change.
fn change(path: &Path, after: String) -> Moved {
    let before = std::fs::read_to_string(path).ok();
    std::fs::write(path, &after).unwrap();
    Moved {
        path: path.to_path_buf(),
        before,
        after: Some(after),
    }
}

// A stand-in for task-add that changes two files another writer may be editing: a box before the GM's, a section at the plan's end.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the carry's filer, `fixed`'s `file`, answers a Result"
)]
fn file_box(
    tree: &Path,
    _: &str,
    title: &str,
    _: &[String],
) -> Result<crate::review::Filed, crate::review::Refused> {
    let tasks = tree.join("specs/open/features/461-x/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    let boxed = text.replace(
        "- [ ] GM review",
        &format!("- [ ] T09 {title}\n- [ ] GM review"),
    );
    let plan = tree.join("specs/open/features/461-x/plan.md");
    let text = std::fs::read_to_string(&plan).unwrap();
    let section = format!("{text}\n## T09 its section\n");
    Ok(crate::review::Filed {
        id: "T09".to_owned(),
        wrote: Wrote {
            moved: vec![change(&tasks, boxed), change(&plan, section)],
        },
    })
}

#[test]
fn the_carry_s_filings_are_committed_alone_and_another_writer_s_edit_stays_in_the_tree() {
    committed_alone(&tree("carry-own"));
}

// That case, in the repository `dir` of [`tree`]'s feature.
fn committed_alone(dir: &Path) {
    let common = scratch("carry-own-common");
    let check = checked(&common);
    // the session's own edit of the same tasks.md, uncommitted, two lines above the carry's box
    put(
        dir,
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("T01 a", "T01 a, edited"),
    );
    let (said, code) =
        super::super::fixed((&common, dir), "u", "lane-125", "fff999", &check, &file_box).unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("  carried: f2 filed as 461 T09\n"), "{said}");
    let line = "  committed alone on the tree's HEAD as ";
    let ok = said.contains(line) && said.contains("make file-staged COMMITTED=1");
    assert!(ok, "{said}");
    let head = git(dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let ok = head.contains("- [ ] T09 the tier review of batch lane-125: finding f2");
    assert!(ok, "{head}");
    assert!(head.contains("- [ ] T01 a\n"), "{head}");
    assert!(
        git(dir, &["show", "HEAD:specs/open/features/461-x/plan.md"])
            .contains("## T09 its section")
    );
    let subject = git(dir, &["log", "-1", "--format=%s"]);
    let ok = subject.contains("the fix-up fff999's carried findings filed as 461 T09 (468 T117)");
    assert!(ok, "{subject}");
    // the edit stays the session's, uncommitted, and the index follows HEAD
    let left = git(dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && !left.contains("+- [ ] T09");
    assert!(ok, "{left}");
    assert_eq!(git(dir, &["diff", "--cached", "--name-only"]), "");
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
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("GM review", "GM review, moved"),
    );
    let file = |t: &Path, _: &str, _: &str, _: &[String]| {
        let kept = TASKS.replace("- [ ] GM review", "- [ ] T09 x\n- [ ] GM review, kept");
        Ok(crate::review::Filed {
            id: "T09".to_owned(),
            wrote: Wrote {
                moved: vec![change(&t.join("specs/open/features/461-x/tasks.md"), kept)],
            },
        })
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    let line =
        "  NOT committed (specs/open/features/461-x/tasks.md: its lines do not lay cleanly onto HEAD's text";
    let ok = said.contains(line) && said.contains("make file-staged MSG=");
    assert!(ok, "{said}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), before);
    assert!(super::top(&common.join("nowhere")).is_none());
    let mut wrote = super::Wrote::default();
    wrote
        .moves
        .push(("x".to_owned(), vec![(None, Some(String::new()))]));
    let none = super::commit(&common, &wrote, "m");
    assert!(none.unwrap_err().contains("is in no repository"));
}

#[test]
fn a_finding_a_task_line_already_carries_is_named_and_deferred_never_filed_again() {
    let common = scratch("carry-named-common");
    let check = checked(&common);
    let dir = tree("carry-named");
    let line =
        "- [ ] T116 measure T106's after-figure once it runs on main (lane-125 review f2, scope)\n";
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &format!("{TASKS}{line}"),
    );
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
fn a_file_astray_commits_nothing_and_none_written_commits_nothing() {
    let dir = tree("carry-own-unchanged");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    // nothing written: nothing to commit, HEAD where it stood
    assert_eq!(super::commit(&dir, &super::Wrote::default(), "m"), Ok(None));
    // a file outside the tree's top, and a tree in no repository: each said, nothing committed
    let elsewhere = scratch("carry-own-elsewhere");
    let mut wrote = super::Wrote::default();
    let new = |path| Moved {
        path,
        before: None,
        after: Some("x\n".to_owned()),
    };
    wrote.moved(&dir, new(elsewhere.join("tasks.md")));
    let tasks = dir.join("specs/open/features/461-x/tasks.md");
    wrote.moved(&elsewhere.join("nowhere"), new(tasks));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let ok = why.contains("tasks.md is not under the top of ") && why.contains("; ");
    assert!(ok, "{why}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
}

#[test]
fn each_git_step_that_fails_is_said_never_committed() {
    let dir = tree("carry-own-fails");
    // git's own words are said where it fails
    let none = super::git(&dir, &["rev-parse", "--verify", "none"], "", None);
    assert!(none
        .unwrap_err()
        .starts_with("git rev-parse --verify none: fatal: "));
    // three sides with nowhere to be written
    let nowhere = dir.join("no/such/dir");
    let why = super::merged(&nowhere, "a", "b", "c").unwrap_err();
    assert!(why.contains("no/such/dir"), "{why}");
    let gitdir = dir.join(".git");
    let blob = git(
        &dir,
        &["rev-parse", "HEAD:specs/open/features/461-x/tasks.md"],
    );
    let blobs = [("specs/open/features/461-x/tasks.md", Some(blob))];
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

// The session's own uncommitted task box sits just before where the carry puts its own in tasks.md, and its own section ends the plan
// the carry appends to. `git merge-file` alone calls the carry's insertion a conflict with the session's there. An insertion is laid
// onto HEAD beside the line it was inserted before (or at HEAD's end), the session's lines staying in the tree, uncommitted.
#[test]
fn a_carry_inserted_beside_the_session_s_own_uncommitted_lines_is_committed_alone() {
    let common = scratch("carry-own-beside-common");
    let check = checked(&common);
    let dir = tree("carry-own-beside");
    let own_box = "- [ ] T08 the session's own\n";
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &TASKS.replace("- [ ] GM review", &format!("{own_box}- [ ] GM review")),
    );
    put(
        &dir,
        "specs/open/features/461-x/plan.md",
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
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    assert!(!head.contains("T08"), "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/open/features/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the session's lines stay in the tree, uncommitted, beside the carry's
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let own = left.contains("+- [ ] T08 the session's own");
    let ok = own && left.contains("+## T08 the session's") && !left.contains("+- [ ] T09");
    assert!(ok && !left.contains("+## T09"), "{left}");
}

// Only the carry's own lines are committed. Another writer's edits made while it files, after it read the files (here inside the filing,
// beside the carry's box: a line rewritten, one added, a box taken out), stay in the tree, uncommitted.
#[test]
fn another_writer_s_edits_made_while_the_carry_files_stay_out_of_its_commit() {
    let common = scratch("carry-own-midway-common");
    let check = checked(&common);
    let dir = tree("carry-own-midway");
    let file = |t: &Path, feature: &str, title: &str, _: &[String]| {
        // the other writer, between the carry's read and its commit: a line rewritten, the box beside the carry's taken out, a line added
        let tasks = TASKS
            .replace("T01 a", "T01 a, edited")
            .replace("- [ ] T02 b\n", "");
        put(t, "specs/open/features/461-x/tasks.md", &tasks);
        put(
            t,
            "specs/open/features/461-x/plan.md",
            "## T01 a\n\n- a history line\n",
        );
        file_box(t, feature, title, &[])
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    let committed = said.contains("  committed alone on the tree's HEAD as ");
    assert!(committed, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/open/features/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the other writer's edits stay in the tree, uncommitted
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && left.contains("-- [ ] T02 b");
    let ours = left.contains("+- [ ] T09") || left.contains("+## T09");
    assert!(ok && left.contains("+- a history line") && !ours, "{left}");
}

// The carry's commit waits on the tree's commit lock, which a filing holds: made on the clone's HEAD while a `make file-staged` ran
// there, it would be left on no ref by the next filing.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time.
#[test]
fn the_carry_s_commit_waits_on_the_tree_s_commit_lock() {
    let common = scratch("carry-own-locked-common");
    let check = checked(&common);
    let dir = tree("carry-own-locked");
    // the lock held for two asks; as it is let go, the carry has committed nothing
    let (root, before) = (dir.path().to_path_buf(), git(&dir, &["rev-parse", "HEAD"]));
    let (free, freed) = std::sync::mpsc::channel();
    dir.held_lock(0, 2, move || {
        free.send(git(&root, &["rev-parse", "HEAD"])).unwrap();
    });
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
    assert_eq!(freed.try_recv().unwrap(), before);
    assert_ne!(git(&dir, &["rev-parse", "HEAD"]), before);
}

// Records a filing changed whole (here as an archive step would: a ticked box out of tasks.md into tasks-done.md, a flat record folded
// away) are committed with it, or they would stay uncommitted in the coordinator's tree; another writer's edit of the same tasks.md
// stays in the tree, uncommitted.
#[test]
fn what_the_filing_s_archive_step_moved_is_committed_with_it() {
    let common = scratch("carry-own-archived-common");
    let check = checked(&common);
    let dir = tree("carry-own-archived");
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &format!("{TASKS}- [x] T03 done\n"),
    );
    put(
        &dir,
        "specs/open/features/461-x/archive/flat.md",
        "folded\n",
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "a ticked box, a flat record"]);
    // the session's own edit of the same tasks.md, uncommitted
    let edited = format!(
        "{}- [x] T03 done\n",
        TASKS.replace("T01 a", "T01 a, edited")
    );
    put(&dir, "specs/open/features/461-x/tasks.md", &edited);
    let file = |t: &Path, feature: &str, title: &str, _: &[String]| {
        let d = t.join("specs/open/features/461-x");
        let (tasks, done, flat) = (
            d.join("tasks.md"),
            d.join("tasks-done.md"),
            d.join("archive/flat.md"),
        );
        let before = std::fs::read_to_string(&tasks).unwrap();
        let after = before.replace("- [x] T03 done\n", "");
        std::fs::write(&tasks, &after).unwrap();
        std::fs::write(&done, "- [x] T03 done\n").unwrap();
        std::fs::remove_file(&flat).unwrap();
        let mut filed = file_box(t, feature, title, &[])?;
        let archived = [
            Moved {
                path: tasks,
                before: Some(before),
                after: Some(after),
            },
            Moved {
                path: done,
                before: None,
                after: Some("- [x] T03 done\n".to_owned()),
            },
            Moved {
                path: flat,
                before: Some("folded\n".to_owned()),
                after: None,
            },
        ];
        filed.wrote.moved.splice(0..0, archived);
        Ok(filed)
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    let ok = said.contains("  committed alone on the tree's HEAD as ");
    assert!(ok, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    assert!(head.starts_with(want) && !head.contains("T03"), "{head}");
    assert_eq!(
        git(
            &dir,
            &["show", "HEAD:specs/open/features/461-x/tasks-done.md"]
        ),
        "- [x] T03 done"
    );
    let tracked = git(
        &dir,
        &["ls-tree", "-r", "--name-only", "HEAD", "--", "specs"],
    );
    assert!(!tracked.contains("flat.md"), "{tracked}");
    // the session's edit alone stays in the tree, uncommitted, and the index follows HEAD
    let left = git(&dir, &["status", "--porcelain", "--", "specs"]);
    assert_eq!(left, "M specs/open/features/461-x/tasks.md");
    let diff = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = diff.contains("+- [ ] T01 a, edited") && !diff.contains("T03");
    assert!(ok, "{diff}");
    assert_eq!(git(&dir, &["diff", "--cached", "--name-only"]), "");
}

// A move that does not lay on HEAD's text, or one outside the tree's top, commits nothing and says so.
#[test]
fn a_move_that_does_not_lay_or_lies_astray_commits_nothing() {
    let dir = tree("carry-own-move-clash");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    let tasks = dir.join("specs/open/features/461-x/tasks.md");
    let mut wrote = super::Wrote::default();
    let rewrite = |path| Moved {
        path,
        before: Some("x\n".to_owned()),
        after: Some("y\n".to_owned()),
    };
    // a second change of the same record joins the first's entry
    wrote.moved(&dir, rewrite(tasks.clone()));
    wrote.moved(&dir, rewrite(tasks));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let ok = why.starts_with("specs/open/features/461-x/tasks.md: its lines do not lay cleanly");
    assert!(ok, "{why}");
    let mut wrote = super::Wrote::default();
    wrote.moved(
        &dir,
        rewrite(scratch("carry-own-move-elsewhere").join("tasks.md")),
    );
    wrote.moved(&dir, rewrite(std::path::PathBuf::new()));
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    assert_eq!(why.matches("is not under the top of ").count(), 2, "{why}");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
}

// A filing REFUSED after it had changed records whole (here a ticked box out of tasks.md into tasks-done.md): no later filing names
// those records again, so they are committed, the finding still said NOT filed, red.
#[test]
fn a_refused_filing_s_archive_moves_are_committed_all_the_same() {
    let common = scratch("carry-own-refused-common");
    let check = checked(&common);
    let dir = tree("carry-own-refused");
    put(
        &dir,
        "specs/open/features/461-x/tasks.md",
        &format!("{TASKS}- [x] T03 done\n"),
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "a ticked box"]);
    let file = |t: &Path,
                _: &str,
                _: &str,
                _: &[String]|
     -> Result<crate::review::Filed, crate::review::Refused> {
        let d = t.join("specs/open/features/461-x");
        let (tasks, done) = (d.join("tasks.md"), d.join("tasks-done.md"));
        let before = std::fs::read_to_string(&tasks).unwrap();
        let after = before.replace("- [x] T03 done\n", "");
        std::fs::write(&tasks, &after).unwrap();
        std::fs::write(&done, "- [x] T03 done\n").unwrap();
        Err(crate::review::Refused {
            why: "task-add: refused, nothing written - quick".to_owned(),
            moved: vec![
                Moved {
                    path: tasks,
                    before: Some(before),
                    after: Some(after),
                },
                Moved {
                    path: done,
                    before: None,
                    after: Some("- [x] T03 done\n".to_owned()),
                },
            ],
        })
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 1, "{said}");
    let ok = said.contains("  carried: f2 NOT filed (task-add: refused");
    assert!(ok, "{said}");
    let ok = said.contains("  committed alone on the tree's HEAD as ");
    assert!(ok, "{said}");
    assert_eq!(
        git(&dir, &["show", "HEAD:specs/open/features/461-x/tasks.md"]),
        TASKS.trim_end()
    );
    assert_eq!(
        git(
            &dir,
            &["show", "HEAD:specs/open/features/461-x/tasks-done.md"]
        ),
        "- [x] T03 done"
    );
    assert_eq!(git(&dir, &["status", "--porcelain", "--", "specs"]), "");
    let subject = git(&dir, &["log", "-1", "--format=%s"]);
    let ok = subject
        .ends_with("filed as none, a refused filing's archive moves alone (484 T64) (468 T117)");
    assert!(ok, "{subject}");
}

// A `task-add` reply naming no id is a refusal, its words and the records it had changed kept for the commit.
#[test]
fn a_reply_naming_no_id_is_a_refusal_keeping_its_archive_moves() {
    let refused = l7r_gate_core::Reply {
        stdout: String::new(),
        stderr: "task-add: refused, nothing written\n".to_owned(),
        code: 2,
    };
    let moved = vec![Moved {
        path: std::path::PathBuf::from("tasks-done.md"),
        before: None,
        after: Some("- [x] T3 done\n".to_owned()),
    }];
    let wrote = Wrote {
        moved: moved.clone(),
    };
    let why = super::super::filing_of(&refused, wrote).unwrap_err();
    assert_eq!(why.why, "task-add: refused, nothing written");
    assert_eq!(why.moved, moved);
}

mod e2e;
