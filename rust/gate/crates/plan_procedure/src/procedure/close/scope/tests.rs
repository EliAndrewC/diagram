// The close-out holds the task's hand-in diff to the opening check's scope: the ident's directory and the make targets' records by
// path, any other file only where declared or citing and changing comment lines alone.

use karo_gate_core::ci::fixtures::task_files;
use std::fmt::Write as _;

use std::path::Path;

use super::super::super::tests::{ended, feature_at, git, repo, told, unreadable};
use super::{carries, cites, commits_of, moved, out_of_scope, refusals, Scope};

mod pruned;
mod regenerated;
pub(super) mod session_records;
use session_records::commit;

// A `git diff -U0` section of `path` adding `added` and removing `removed`.
fn section(path: &str, added: &[&str], removed: &[&str]) -> String {
    let mut s = format!("diff --git a/{path} b/{path}\nindex 1..2 100644\n--- a/{path}\n+++ b/{path}\n@@ -1 +1 @@\n");
    for r in removed {
        writeln!(s, "-{r}").unwrap();
    }
    for a in added {
        writeln!(s, "+{a}").unwrap();
    }
    s
}

#[test]
fn the_scope_by_path_comment_lines_and_citation() {
    let declared = vec!["scripts/x.sh".to_owned(), "rust/decl/".to_owned()];
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &declared,
    };
    let citing = |p: &str| (p != "gone.rs").then(|| format!("// PROCESS: `X_Y` - {p}\n"));
    let check = |diff: &str| out_of_scope(diff, &scope, &citing);
    // in scope by path: the ident's directory and every record a make target writes, whatever they change
    let by_path = [
        "docs/process/X_Y/why.md",
        "specs/open/features/485-f/tasks.md",
        "specs/open/features/485-f/plan.md",
        "specs/open/features/485-f/arbiter.jsonl",
        "docs/process/claims-index.json",
        "docs/process/claims-blocks.json",
    ]
    .map(|p| section(p, &["code();"], &["old"]))
    .concat();
    assert!(check(&by_path).is_empty());
    // comment lines alone, in each kind of file, a blank line among them
    let comments = [
        section(
            "rust/a.rs",
            &["// PROCESS: `X_Y` - new", "   "],
            &["// old"],
        ),
        section("scripts/x.sh", &["# said"], &[]),
        section("Makefile", &["# said"], &[]),
        section("tools/t.py", &["# said"], &[]),
        section("tools/r.mk", &["# said"], &[]),
        section("rust/Cargo.toml", &["# PROCESS: `X_Y`"], &[]),
        section(".github/w.yml", &["# said"], &[]),
        section("docs/d.md", &["<!-- PROCESS: X_Y -->"], &[]),
        section("rust/decl/b.rs", &["// declared"], &[]),
    ]
    .concat();
    assert!(check(&comments).is_empty(), "{:?}", check(&comments));
    // a code line, a file kind with no comment form, a binary change: each more than comment lines
    for (diff, path) in [
        (
            section("rust/a.rs", &["// c", "let x = 1;"], &[]),
            "rust/a.rs",
        ),
        (section("conf/a.json", &["# c"], &[]), "conf/a.json"),
        (
            "diff --git a/img/a.rs b/img/a.rs\nBinary files a/img/a.rs and b/img/a.rs differ\n"
                .to_owned(),
            "img/a.rs",
        ),
    ] {
        let got = check(&diff);
        let ok =
            got.len() == 1 && got[0].starts_with(&format!("{path} changes more than comments"));
        assert!(ok, "{got:?}");
    }
    // a file neither declared nor citing (here, gone at the commit), and another feature's records
    for path in [
        "gone.rs",
        "specs/open/features/999-g/tasks.md",
        "specs/open/features/485-f/spec.md",
    ] {
        let scope = Scope {
            ident: "X_Y",
            feature: "485-f",
            declared: &[],
        };
        let got = out_of_scope(&section(path, &["// c"], &[]), &scope, &|p| {
            (p == "x").then(String::new)
        });
        let ok =
            got.len() == 1 && got[0].starts_with(&format!("{path} is outside docs/process/X_Y/"));
        assert!(ok, "{got:?}");
    }
    // a line before any file is skipped
    assert!(check("stray\n").is_empty());
}

// The close-out takes by path the one list the opening check reads (`karo_records::procedure::conversion_records`), and another
// feature's records stay out.
#[test]
fn the_records_in_scope_by_path_are_the_shared_list() {
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    for at in ["specs", "specs/open/features", "specs/closed/features"] {
        for r in karo_records::procedure::conversion_records(&format!("{at}/485-f")) {
            assert!(scope.by_path(&r), "{r}");
        }
        for r in karo_records::procedure::conversion_records(&format!("{at}/999-g")) {
            let shared = r.starts_with("docs/") || karo_text::logs_dir::holds(&r);
            assert!(shared || !scope.by_path(&r), "{r}");
        }
    }
}

// What `make task-add` writes beyond tasks.md and plan.md, its roll-over's `plan/` and `tasks/` parts and its archive step's flat
// tails and `archive/` parts, is a make target's write, in scope by its path. A part of another feature, or a file beside the
// parts' directories, is not.
#[test]
fn the_filing_s_rolled_parts_and_archive_are_in_scope_by_path() {
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    for r in [
        "specs/open/features/485-f/plan/03-t15.md",
        "specs/open/features/485-f/plan/decisions-01-d1-to-d4.md",
        "specs/open/features/485-f/tasks/01-t1-to-t9.md",
        "specs/open/features/485-f/plan-done.md",
        "specs/open/features/485-f/tasks-done.md",
        "specs/open/features/485-f/archive/plan/01-t1.md",
        // a finding filed as a standalone task, as the refusal of a full feature says to
        "specs/open/standalone-tasks/S12.md",
    ] {
        assert!(scope.by_path(r), "{r}");
    }
    for r in [
        "specs/open/features/999-g/plan/03-t15.md",
        "specs/open/features/485-f/planned.md",
        "specs/open/features/485-f/spec.md",
    ] {
        assert!(!scope.by_path(r), "{r}");
    }
}

// The feature's `arbiter.jsonl`, where `make arbiter-ruled` records the close-out's own asks, is a make target's write, in scope by
// its path without a ruling; another feature's is not.
#[test]
fn the_feature_s_arbiter_rulings_are_in_scope_by_path() {
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    assert!(scope.by_path("specs/open/features/485-f/arbiter.jsonl"));
    assert!(!scope.by_path("specs/open/features/999-g/arbiter.jsonl"));
}

#[test]
fn citations_are_read_whole() {
    assert!(cites("x\n// PROCESS: `A_B`, `X_Y` - r\n", "X_Y"));
    assert!(!cites("// PROCESS: `X_Y_TOO`\n", "X_Y"));
    assert!(!cites("X_Y\n", "X_Y"));
}

// End to end over git: the hand-in refs read, each commit's diff against its parent, the refusals.
#[test]
fn the_hand_in_diff_read_from_its_refs() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join("rust/c.rs"), "// PROCESS: `X_Y`\nfn f() {}\n").unwrap();
    std::fs::write(root.join("rust/d.rs"), "fn g() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    assert!(refusals(&root, &dir, "T06", "X_Y")[0].starts_with("no commit carries 375-T06"));
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    std::fs::write(
        root.join("rust/c.rs"),
        "// PROCESS: `X_Y` - reworded\nfn f() {}\n",
    )
    .unwrap();
    std::fs::write(root.join("rust/d.rs"), "fn g() { 1; }\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06"]);
    git(&root, &["update-ref", "refs/karo/done/375-T06", "HEAD"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/d.rs is outside");
    assert!(ok, "{got:?}");
    // a ref whose commit has no parent: its diff cannot be read
    git(&root, &["checkout", "-q", "--orphan", "lone"]);
    git(&root, &["commit", "-qm", "lone"]);
    git(&root, &["update-ref", "refs/karo/done/375-T07", "HEAD"]);
    let got = refusals(&root, &dir, "T07", "X_Y");
    let ok = got.len() == 1 && got[0].contains("could not be read");
    assert!(ok, "{got:?}");
    // the refs not readable
    unreadable("for-each-ref");
    assert!(refusals(&root, &dir, "T06", "X_Y")[0].starts_with("the task's diff could not be read"));
}

// A conversion handed in under the id it had before a move is read by both: a commit's subject and a hand-in ref, each naming the old one.
#[test]
fn a_moved_task_s_commits_are_read_under_its_old_id_too() {
    let root = repo();
    std::fs::create_dir_all(root.join("specs")).unwrap();
    std::fs::write(root.join(moved::MAP), "374 T60\t375 T06\t2026-12-18\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let made = |subject: &str| {
        std::fs::write(root.join("work.md"), format!("{subject}\n")).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", subject]);
        git(&root, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    made("374 T600: another task's");
    let old = made("374 T60: handed in before the move");
    let new = made("375 T06: a fix round after it");
    assert_eq!(
        commits_of(&root, "375", "T06").unwrap(),
        [new.clone(), old.clone()]
    );
    let by_ref = made("a subject naming no task");
    git(&root, &["update-ref", "refs/karo/done/374-T60", &by_ref]);
    let read = commits_of(&root, "375", "T06").unwrap();
    assert!(read.contains(&by_ref), "{read:?}");
}

// Catches a moved task's older commit held to the records of its present home: `495 T97`'s conversion, handed in before the task
// became standalone S1010, was refused for feature 495's own plan.md and tasks.md. Each commit has the records of the home its own
// subject names, the ref's where it names none, so another feature's are refused still, and a new commit's of the old home.
#[test]
fn a_moved_task_s_commit_is_held_to_the_records_of_the_home_it_was_made_under() {
    let root = repo();
    let old = feature_at(&root, None, "495-old");
    feature_at(&root, None, "496-other");
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let map = "495 T97\tS10\t2026-12-25\n495 T98\tS11\t2026-12-25\n495 T99\tS12\t2026-12-25\n494 T5\tS13\t2026-12-25\n";
    std::fs::write(root.join(moved::MAP), map).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    // a hand-in's commit, its mark among its trailers, so that no spec is passed over as a session's paperwork
    let made = |subject: &str, path: &str| {
        std::fs::write(root.join(path), format!("{subject}\n")).unwrap();
        git(&root, &["add", "-A"]);
        let mark = karo_gate_plan::plan::HAND_IN_MARK;
        git(&root, &["commit", "-qm", subject, "-m", mark]);
    };
    let refused = |task: &str| refusals(&root, &home, task, "X_Y");
    let names = |got: &[String], path: &str| got.len() == 1 && got[0].starts_with(path);

    made("495 T97: converted", "specs/open/features/495-old/plan.md");
    made("S10: its close-out", "specs/open/standalone-tasks/S10.md");
    assert_eq!(refused("S10"), Vec::<String>::new());
    // the old home once closed is found where it stands, its records as the commit wrote them
    std::fs::create_dir_all(root.join("specs/closed/features")).unwrap();
    std::fs::rename(&old, root.join("specs/closed/features/495-old")).unwrap();
    assert_eq!(refused("S10"), Vec::<String>::new());
    std::fs::rename(root.join("specs/closed/features/495-old"), &old).unwrap();

    made(
        "495 T97 (fix round 1): more",
        "specs/open/features/496-other/plan.md",
    );
    let got = refused("S10");
    assert!(names(
        &got,
        "specs/open/features/496-other/plan.md is outside"
    ),);

    // made after the move: the old home's records are no longer its own
    made("S11: converted", "specs/open/features/495-old/tasks.md");
    let got = refused("S11");
    assert!(names(
        &got,
        "specs/open/features/495-old/tasks.md is outside"
    ),);

    // read from the ref of its old id: the ref's home, and the present one for a commit on it whose subject names the new id
    made(
        "a subject naming no task",
        "specs/open/features/495-old/plan.md",
    );
    git(&root, &["update-ref", "refs/karo/done/495-T99", "HEAD"]);
    assert_eq!(refused("S12"), Vec::<String>::new());
    made("S12: a fix round", "specs/open/features/495-old/tasks.md");
    git(&root, &["update-ref", "refs/karo/done/495-T99", "HEAD"]);
    let got = refused("S12");
    assert!(names(
        &got,
        "specs/open/features/495-old/tasks.md is outside"
    ),);

    // an old home the tree holds no more: refused, never passed unread
    std::fs::create_dir_all(root.join("specs/open/features/494-gone")).unwrap();
    made("494 T5: converted", "specs/open/features/494-gone/plan.md");
    std::fs::remove_dir_all(root.join("specs/open/features/494-gone")).unwrap();
    let got = refused("S13");
    assert!(names(
        &got,
        "specs/open/features/494-gone/plan.md is outside"
    ),);
}

// A carry settles the hand-in's ref away, so the close-out reads the commits that carry the task, each whose subject opens
// `<number> <task>`; its feature's task lines are in scope by path. Another task's commit (`375 T060`) is
// not read.
#[test]
fn the_task_s_commits_read_by_their_subjects_when_no_ref_stands() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join("rust/c.rs"), "// PROCESS: `X_Y`\nfn f() {}\n").unwrap();
    std::fs::write(root.join("rust/d.rs"), "fn g() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let none = refusals(&root, &dir, "T06", "X_Y");
    assert!(none[0].starts_with("no commit carries 375-T06"), "{none:?}");
    task_files(&dir, "- [ ] T06 convert `X_Y`\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: its line reworded"]);
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    std::fs::write(
        root.join("rust/c.rs"),
        "// PROCESS: `X_Y` - reworded\nfn f() {}\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: X_Y converted"]);
    std::fs::write(root.join("rust/d.rs"), "fn g() { 1; }\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T060: another task's code"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    std::fs::write(root.join("rust/d.rs"), "fn g() { 2; }\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06 (fix round 1): code"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/d.rs is outside");
    assert!(ok, "{got:?}");
    // a ref git cannot resolve: the commits are not read, and that is said, never read as none
    unreadable("log");
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1 && got[0].contains("git log --all failed");
    assert!(ok, "{got:?}");
}

#[test]
fn a_subject_carries_its_own_task_alone() {
    assert!(carries("483 T59: converted", "483", "T59"));
    assert!(carries("483 T59 (fix round 1): x", "483", "T59"));
    assert!(carries("483 T59", "483", "T59"));
    assert!(!carries("483 T590: x", "483", "T59"));
    assert!(!carries("484 T59: x", "483", "T59"));
    assert!(!carries("x 483 T59", "483", "T59"));
    // a standalone task's id stands alone, and a feature's never does
    assert!(carries("S1010: converted", "standalone", "S1010"));
    assert!(carries(
        "standalone S1010: its close-out's rows",
        "standalone",
        "S1010"
    ));
    assert!(!carries("S10100: x", "standalone", "S1010"));
    assert!(!carries("S1010 filed from x", "standalone", "S1010"));
    assert!(!carries("T59: x", "483", "T59"));
}

// A session's commit about a task, its subject the task's possessive or its filing, is no commit of the task's, so the
// review-ledger rows it writes refuse no close-out; the task's own commit with the same file in it is still refused.
#[test]
fn a_session_commit_about_a_task_is_not_the_task_s_own() {
    let about = [
        "490 T01's pre-brief format runs 1-3 on REVIEWER_CALIBRATION",
        "490 T01\u{2019}s parked work, kept by a handout of its tree",
        "490 T01 filed from the coordinator's tree",
        "490 T01 filed",
        "file-staged: 490 T01 filed",
    ];
    let own = [
        "490 T01, T02: both",
        "490 T01 repair r619: the verdict put back",
        "490 T01 handed in by hand",
        "490 T01 filedrop reworked",
    ];
    let wrong: Vec<&str> = (about.into_iter().filter(|s| carries(s, "490", "T01")))
        .chain(own.into_iter().filter(|s| !carries(s, "490", "T01")))
        .collect();
    assert_eq!(wrong, Vec::<&str>::new());

    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    let ledger = ".tooling/logs/review-ledger/2026-12-37.md";
    std::fs::create_dir_all(root.join(".tooling/logs/review-ledger")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join(ledger), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: X_Y converted"]);
    std::fs::write(root.join(ledger), "b\n").unwrap();
    git(
        &root,
        &["commit", "-qam", "375 T06's pre-brief format runs"],
    );
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    std::fs::write(root.join(ledger), "c\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: a ledger row"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1
        && got[0].starts_with(&format!("{ledger} changes more than whole rows added"));
    assert!(ok, "{got:?}");
}

// A hand-in ref is read for the task's own commits, from where it left the integration branches (`staging`, `develop`,
// `origin/main`), never its tip against its first parent: a task branch can stand at a merge that took the main line in, whose diff
// from its first parent is other tasks' work. A merge on the branch is no commit of the task, and the hand-in on top of it is read
// alone.
#[test]
fn a_task_branch_is_read_from_where_it_left_the_integration_branches() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    // another task's code reaches origin/main, and the handout's base takes it in as a merge
    git(&root, &["checkout", "-q", "-b", "other"]);
    std::fs::write(root.join("rust/land.rs"), "fn other_lane() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "486 r530: another lane's code"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["checkout", "-q", "-b", "task/375-T06", "develop"]);
    git(
        &root,
        &["merge", "-q", "--no-ff", "-m", "take main", "other"],
    );
    git(&root, &["checkout", "-q", "--detach", "develop"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    let none = got.len() == 1 && got[0].starts_with("no commit carries 375-T06");
    assert!(none, "{got:?}");
    // the hand-in kept on the branch over that merge: its own files read, the merge's not
    git(&root, &["checkout", "-q", "task/375-T06"]);
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: X_Y converted"]);
    git(&root, &["checkout", "-q", "--detach", "develop"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
}

// A hand-in ref whose own commits git cannot walk (a parent's object gone) is said, never read as none.
#[test]
fn a_hand_in_whose_commits_cannot_be_walked_is_said() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::write(root.join("a"), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    std::fs::write(root.join("a"), "b\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "between"]);
    std::fs::write(root.join("a"), "c\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T08: converted"]);
    git(&root, &["update-ref", "refs/karo/done/375-T08", "HEAD"]);
    unreadable("rev-list");
    let got = refusals(&root, &dir, "T08", "X_Y");
    let ok = got.len() == 1 && got[0].contains("(git rev-list failed in");
    assert!(ok, "{got:?}");
}

// The page the hand-in writes again beside a change of the Makefile passes the close-out of that commit and of no other: with the
// Makefile left alone it is a hand edit, and the Makefile's own change is still held to comments. Would catch a conversion citing its
// ident in the Makefile that no close-out can record.
#[test]
fn the_make_targets_page_is_in_scope_beside_the_makefile_alone() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let page = "docs/generated/make-targets.html";
    std::fs::create_dir_all(root.join("docs/generated")).unwrap();
    std::fs::write(root.join(page), "<p>1 documented</p>\n").unwrap();
    std::fs::create_dir_all(root.join("scripts/make")).unwrap();
    for file in ["Makefile", "scripts/make/x.mk"] {
        std::fs::write(root.join(file), "# PROCESS: X_Y\na:\n\ttrue\n").unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    let (was, cited) = (
        "# PROCESS: X_Y\na:\n\ttrue\n",
        "# PROCESS: X_Y.rule\na:\n\ttrue\n",
    );
    for (task, makefile, refused) in [
        ("T06", cited, None),
        ("T07", was, Some(page)),
        ("T08", "# PROCESS: X_Y\na:\n\tfalse\n", Some("Makefile")),
        // a comment of a file the Makefile includes changes the page as the Makefile's does (S1813)
        ("T09", cited, None),
    ] {
        git(&root, &["checkout", "-q", "--detach", "develop"]);
        let file = ["Makefile", "scripts/make/x.mk"][usize::from(task == "T09")];
        std::fs::write(root.join(file), makefile).unwrap();
        std::fs::write(root.join(page), "<p>2 documented</p>\n").unwrap();
        let subject = format!("375 {task}: X_Y converted");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", &subject]);
        let got = refusals(&root, &dir, task, "X_Y");
        let ok = refused.map_or(got.is_empty(), |p| got.len() == 1 && got[0].starts_with(p));
        assert!(ok, "{task}: {got:?}");
    }
}

// Nothing lists a conversion's citing files and their tests, so the close-out builds them from the commit and its
// parent. A comment naming a rule in a citing file's test and a citation taken out are the conversion's; a code line in either, or
// a comment in a file of neither, is refused.
#[test]
fn the_citing_files_and_their_tests_at_the_commit_and_its_parent_are_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let write = |rel: &str, text: &str| {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    write("docs/process/X_Y/why.md", "a\n");
    write("rust/c.rs", "// PROCESS: `X_Y`\nfn f() {}\n");
    write("rust/c/tests.rs", "fn t() {}\n");
    write("rust/gone.rs", "// PROCESS: X_Y.rule\nfn g() {}\n");
    write("rust/far.rs", "fn h() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    write("rust/c/tests.rs", "// drives X_Y.rule\nfn t() {}\n");
    write("rust/gone.rs", "fn g() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: X_Y converted"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    write("rust/c/tests.rs", "// drives X_Y.rule\nfn t() { 1; }\n");
    write("rust/far.rs", "// said\nfn h() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06 (fix round 1): code"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    assert_eq!(got.len(), 2, "{got:?}");
    let code = got[0].starts_with("rust/c/tests.rs changes more than comments");
    let far = got[1].starts_with("rust/far.rs is outside");
    assert!(code && far, "{got:?}");
}

// A test that states the decision's rule in an `Asserts` line alone, with no `PROCESS:` line and no citing file it tests, is the
// conversion's where its comments alone change, the line added or taken out. A code line beside it, or another decision's `Asserts`
// line, is refused.
#[test]
fn a_test_citing_the_ident_in_an_asserts_line_is_in_scope_by_its_comments_alone() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let base = [
        ("docs/process/X_Y/why.md", "a\n"),
        ("rust/a/tests.rs", "// Asserts Z.one.\nfn t() {}\n"),
        ("rust/b/tests.rs", "// Asserts X_Y.old.\nfn t() {}\n"),
    ];
    commit(&root, "base", &base);
    git(&root, &["branch", "develop"]);
    let both = "// Asserts Z.one and X_Y.two.\nfn t() {}\n";
    let work = [
        ("rust/a/tests.rs", both),
        ("rust/b/tests.rs", "fn t() {}\n"),
    ];
    commit(&root, "375 T06: X_Y converted", &work);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    let code = both.replace("{}", "{ 1; }");
    commit(&root, "375 T07: converted", &[("rust/a/tests.rs", &code)]);
    let got = refusals(&root, &dir, "T07", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/a/tests.rs changes more than comments");
    assert!(ok, "{got:?}");
    let other = "// Asserts Z.one and X_Y_TOO.two.\nfn t() {}\n";
    commit(&root, "375 T08: converted", &[("rust/c/tests.rs", other)]);
    let got = refusals(&root, &dir, "T08", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/c/tests.rs is outside");
    assert!(ok, "{got:?}");
}

// A script with no extension is read by its `#!` line, so that comment lines alone in a git hook pass as such.
#[test]
fn a_script_with_no_extension_takes_comment_lines_by_its_first_line() {
    let files = [
        (
            "git-hooks/pre-commit",
            "#!/usr/bin/env bash\n# PROCESS: `X_Y`\n",
        ),
        ("hooks/karo-hook", "#!/bin/sh -e\n"),
        ("hooks/dashed", "#! /usr/bin/env -S python3 -u\n"),
        ("hooks/versioned", "#!/usr/bin/python3.12\n"),
        ("hooks/node", "#!/usr/bin/env node\n"),
        ("hooks/bare", "#!\n"),
        ("LICENSE", "# a text\n"),
        ("tools/x.sh", "#!/bin/sh\n"),
        ("conf/a.json", "#!/bin/sh\n"),
    ];
    let declared: Vec<String> = files.iter().map(|(p, _)| (*p).to_owned()).collect();
    let scope = Scope {
        ident: "X_Y",
        feature: "495-f",
        declared: &declared,
    };
    let text = |p: &str| {
        let found = files.iter().find(|(f, _)| *f == p);
        found.map(|(_, t)| (*t).to_owned())
    };
    let refused = |added: &[&str]| -> Vec<&str> {
        let wrong =
            |p: &&str| !out_of_scope(&section(p, added, &["# old"]), &scope, &text).is_empty();
        files.iter().map(|(p, _)| *p).filter(wrong).collect()
    };
    let no_form = ["hooks/node", "hooks/bare", "LICENSE", "conf/a.json"];
    assert_eq!(refused(&["# PROCESS: `X_Y`", ""]), no_form);
    // a code line among them, and the `#!` line itself, which names what runs the file
    assert_eq!(refused(&["# said", "exit 0"]), declared);
    assert_eq!(refused(&["#!/bin/sh"]), declared);
}

// ONE READING: whatever a light tree's hand-in takes as a comment (`comment_form::only`), the close-out takes, and what the one reads
// as code the other refuses. Would catch a conversion handed in and then refused at its close-out, or code passed as a comment.
#[test]
fn a_citing_file_s_change_is_a_comment_where_a_light_tree_s_hand_in_takes_it_as_one() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let rs = "// PROCESS: `X_Y`\nfn f() {}\nconst S: &str = \"\n\";\n";
    let sh = "# PROCESS: `X_Y`\na \\\n  b\n";
    let changes = [
        // a comment after code, one between marks, and a blank line beside a comment
        ("a.rs", rs, rs.replace("{}", "{} // why"), true),
        ("b.rs", rs, rs.replace("fn f", "/* why */ fn f"), true),
        ("c.sh", sh, format!("{sh}\n# why\n"), true),
        // a `//` line in a string is the string's, and a `#` line in a continued command is the command's
        ("d.rs", rs, rs.replace("\"\n", "\"\n// x\n"), false),
        ("e.sh", sh, sh.replace("  b", "# x\n  b"), false),
    ];
    let base: Vec<(&str, &str)> = changes.iter().map(|(p, was, ..)| (*p, *was)).collect();
    commit(&root, "base", &base);
    git(&root, &["branch", "develop"]);
    for (i, (path, was, now, comment)) in changes.iter().enumerate() {
        let task = format!("T{}", 10 + i);
        commit(&root, &format!("375 {task}: converted"), &[(path, now)]);
        let read = karo_gate_comments::comment_form::only::comments_only(path, was, now);
        assert_eq!(read, *comment, "{path}");
        let got = refusals(&root, &dir, &task, "X_Y");
        assert_eq!(got.is_empty(), *comment, "{path}: {got:?}");
    }
}

mod told;

// Catches a standalone conversion's commit unread, its subject opening with its id alone, and its task lines out of scope.
#[test]
fn a_standalone_conversion_s_commits_and_task_lines_are_its_own() {
    let root = repo();
    let made = |subject: &str| {
        git(&root, &["commit", "-q", "--allow-empty", "-m", subject]);
        git(&root, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    let own = made("S10: X_Y converted");
    let rows = made("standalone S10: its close-out's rows");
    made("S100: another");
    let read = commits_of(&root, "standalone", "S10").unwrap();
    assert_eq!(read, [rows, own]);
    let scope = Scope {
        ident: "X_Y",
        feature: "standalone-tasks",
        declared: &[],
    };
    assert!(scope.by_path("specs/open/standalone-tasks/tasks.md"));
    assert!(!scope.by_path("specs/open/features/485-f/tasks.md"));
}
