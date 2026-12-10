//! The carry's filings (468 T117), red first: what it wrote committed alone on the tree's HEAD, another writer's uncommitted edit
//! of the same tasks.md left in the tree; one that does not lay on HEAD said; and a finding a task line already carries named, never
//! filed again (lane-125's f180: 468 T114, then repair r178's T116).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, repo, scratch};
use l7r_gate_reviews::reviews::tier_review::{self, Change};
use l7r_gate_task::task_add::wrote::{Moved, Wrote};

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

/// A stand-in for task-add: its box before the GM's, its section at the plan's end, each text it put in named.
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
    let tasks = tree.join("specs/461-x/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    let boxed = format!("- [ ] T09 {title}\n");
    let text = text.replace("- [ ] GM review", &format!("{boxed}- [ ] GM review"));
    std::fs::write(&tasks, text).unwrap();
    let plan = tree.join("specs/461-x/plan.md");
    let text = std::fs::read_to_string(&plan).unwrap();
    let section = "\n## T09 its section\n".to_owned();
    std::fs::write(&plan, format!("{text}{section}")).unwrap();
    Ok(crate::review::Filed {
        id: "T09".to_owned(),
        wrote: Wrote {
            inserted: vec![(tasks, boxed), (plan, section)],
            moved: Vec::new(),
        },
    })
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
    let file = |t: &Path, _: &str, _: &str, _: &[String]| {
        let tasks = t.join("specs/461-x/tasks.md");
        std::fs::write(
            &tasks,
            TASKS.replace("- [ ] GM review", "- [ ] T09 x\n- [ ] GM review, kept"),
        )
        .unwrap();
        Ok(crate::review::Filed {
            id: "T09".to_owned(),
            wrote: Wrote {
                inserted: vec![(tasks, "- [ ] T09 x\n".to_owned())],
                moved: Vec::new(),
            },
        })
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
    let mut wrote = super::Wrote::default();
    wrote.files.push(("x".to_owned(), vec![String::new()]));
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
fn a_file_astray_or_a_text_gone_commits_nothing_and_none_written_commits_nothing() {
    let dir = tree("carry-own-unchanged");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    // nothing written: nothing to commit, HEAD where it stood
    assert_eq!(super::commit(&dir, &super::Wrote::default(), "m"), Ok(None));
    // a file outside the tree's top, and a tree in no repository: each said, nothing committed
    let elsewhere = scratch("carry-own-elsewhere");
    let mut wrote = super::Wrote::default();
    wrote.add(&dir, &elsewhere.join("tasks.md"), "x\n".to_owned());
    wrote.add(
        &elsewhere.join("nowhere"),
        &dir.join("specs/461-x/tasks.md"),
        "x\n".to_owned(),
    );
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let ok = why.contains("tasks.md is not under the top of ") && why.contains("; ");
    assert!(ok, "{why}");
    // two texts of one file, one no longer in it as written: said, nothing committed
    let mut wrote = super::Wrote::default();
    let tasks = dir.join("specs/461-x/tasks.md");
    wrote.add(&dir, &tasks, "- [ ] T01 a\n".to_owned());
    wrote.add(&dir, &tasks, "- [ ] T09 gone\n".to_owned());
    let why = super::commit(&dir, &wrote, "m").unwrap_err();
    let gone = why.starts_with("specs/461-x/tasks.md: the carry's lines are no longer in it");
    assert!(gone, "{why}");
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
    let blobs = [("specs/461-x/tasks.md", Some(blob))];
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

/// 477 T132, RED FIRST: lane-281's record (d2eb2b8d64, 2026-12-07) committed a running spec-cycle's edits of 481's plan.md and
/// tasks.md - D12's line rewritten, a history line added, T19's box taken out - made while the carry filed, after it read the files:
/// it committed the files' whole change since that read. Only the carry's own lines are committed; the other writer's, made mid-carry
/// (here inside the filing, beside the carry's box), stay in the tree, uncommitted.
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
        put(t, "specs/461-x/tasks.md", &tasks);
        put(t, "specs/461-x/plan.md", "## T01 a\n\n- a history line\n");
        file_box(t, feature, title, &[])
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    let committed = said.contains("  committed alone on the tree's HEAD as ");
    assert!(committed, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    let ok = head.starts_with(want) && head.ends_with("\n- [ ] GM review");
    assert!(ok, "{head}");
    let plan = git(&dir, &["show", "HEAD:specs/461-x/plan.md"]);
    assert_eq!(plan, "## T01 a\n\n## T09 its section");
    // the other writer's edits stay in the tree, uncommitted
    let left = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = left.contains("+- [ ] T01 a, edited") && left.contains("-- [ ] T02 b");
    let ours = left.contains("+- [ ] T09") || left.contains("+## T09");
    assert!(ok && left.contains("+- a history line") && !ours, "{left}");
}

/// 477 T211, RED FIRST: the tier review's carry committed 033bea7298 on the clone's HEAD while a `make file-staged` ran there, and the
/// next filing left it on no ref. The carry's commit waits on the tree's commit lock a filing holds.
#[test]
fn the_carry_s_commit_waits_on_the_tree_s_commit_lock() {
    let common = scratch("carry-own-locked-common");
    let check = checked(&common);
    let dir = tree("carry-own-locked");
    let filing =
        l7r_gate_reviews::reviews::clone_lock::held(&dir, "make file-staged", 0.0).unwrap();
    let start = std::time::Instant::now();
    let held = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        drop(filing);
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
    let waited = start.elapsed();
    assert!(waited.as_millis() >= 400, "{waited:?}");
    held.join().unwrap();
}

/// 484 T62, RED FIRST (lane-345's tier review, finding f417 on 4aa1b11cb5): a filing's first step archives the finished text (484
/// T59) - a ticked box out of tasks.md into tasks-done.md, a flat record folded away - and the carry committed only the box and
/// section, leaving those moves uncommitted in the coordinator's tree. Each move is committed with the filing; another writer's
/// edit of the same tasks.md stays in the tree, uncommitted.
#[test]
fn what_the_filing_s_archive_step_moved_is_committed_with_it() {
    let common = scratch("carry-own-archived-common");
    let check = checked(&common);
    let dir = tree("carry-own-archived");
    put(
        &dir,
        "specs/461-x/tasks.md",
        &format!("{TASKS}- [x] T03 done\n"),
    );
    put(&dir, "specs/461-x/archive/flat.md", "folded\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "a ticked box, a flat record"]);
    // the session's own edit of the same tasks.md, uncommitted
    let edited = format!(
        "{}- [x] T03 done\n",
        TASKS.replace("T01 a", "T01 a, edited")
    );
    put(&dir, "specs/461-x/tasks.md", &edited);
    let file = |t: &Path, feature: &str, title: &str, _: &[String]| {
        let d = t.join("specs/461-x");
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
        filed.wrote.moved = vec![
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
        Ok(filed)
    };
    let (said, code) =
        super::super::fixed((&common, &dir), "u", "lane-125", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    let ok = said.contains("  committed alone on the tree's HEAD as ");
    assert!(ok, "{said}");
    let head = git(&dir, &["show", "HEAD:specs/461-x/tasks.md"]);
    let want = "- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 the tier review of batch lane-125: finding f2";
    assert!(head.starts_with(want) && !head.contains("T03"), "{head}");
    assert_eq!(
        git(&dir, &["show", "HEAD:specs/461-x/tasks-done.md"]),
        "- [x] T03 done"
    );
    let tracked = git(
        &dir,
        &["ls-tree", "-r", "--name-only", "HEAD", "--", "specs"],
    );
    assert!(!tracked.contains("flat.md"), "{tracked}");
    // the session's edit alone stays in the tree, uncommitted, and the index follows HEAD
    let left = git(&dir, &["status", "--porcelain", "--", "specs"]);
    assert_eq!(left, "M specs/461-x/tasks.md");
    let diff = git(&dir, &["diff", "HEAD", "--", "specs"]);
    let ok = diff.contains("+- [ ] T01 a, edited") && !diff.contains("T03");
    assert!(ok, "{diff}");
    assert_eq!(git(&dir, &["diff", "--cached", "--name-only"]), "");
}

/// 484 T62: a move that does not lay on HEAD's text, or one outside the tree's top, commits nothing and says so.
#[test]
fn a_move_that_does_not_lay_or_lies_astray_commits_nothing() {
    let dir = tree("carry-own-move-clash");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    let tasks = dir.join("specs/461-x/tasks.md");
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
    let ok = why.starts_with("specs/461-x/tasks.md: its lines do not lay cleanly");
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

/// 484 T64, RED FIRST (lane-348's tier review, finding f418 on 2691f3d889): a filing REFUSED after its archive step ran (484 T59)
/// still moved a ticked box out of tasks.md into tasks-done.md; the carry took the moves from a kept filing alone, so the refusal's
/// stayed uncommitted in the coordinator's tree, and no later filing could name them (its records before and after match). The
/// refusal's moves are committed, the finding still said NOT filed, red.
#[test]
fn a_refused_filing_s_archive_moves_are_committed_all_the_same() {
    let common = scratch("carry-own-refused-common");
    let check = checked(&common);
    let dir = tree("carry-own-refused");
    put(
        &dir,
        "specs/461-x/tasks.md",
        &format!("{TASKS}- [x] T03 done\n"),
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "a ticked box"]);
    let file = |t: &Path,
                _: &str,
                _: &str,
                _: &[String]|
     -> Result<crate::review::Filed, crate::review::Refused> {
        let d = t.join("specs/461-x");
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
        git(&dir, &["show", "HEAD:specs/461-x/tasks.md"]),
        TASKS.trim_end()
    );
    assert_eq!(
        git(&dir, &["show", "HEAD:specs/461-x/tasks-done.md"]),
        "- [x] T03 done"
    );
    assert_eq!(git(&dir, &["status", "--porcelain", "--", "specs"]), "");
    let subject = git(&dir, &["log", "-1", "--format=%s"]);
    let ok = subject
        .ends_with("filed as none, a refused filing's archive moves alone (484 T64) (468 T117)");
    assert!(ok, "{subject}");
}

/// 484 T64 (f418): a `task-add` reply naming no id is a refusal, its words and what its archive step moved kept for the commit.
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
        inserted: Vec::new(),
        moved: moved.clone(),
    };
    let why = super::super::filing_of(&refused, wrote).unwrap_err();
    assert_eq!(why.why, "task-add: refused, nothing written");
    assert_eq!(why.moved, moved);
}
