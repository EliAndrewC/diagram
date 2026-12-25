// The close-out holds the task's hand-in diff to the opening check's scope: the ident's directory and the make targets' records by
// path, any other file only where declared or citing and changing comment lines alone.

use std::fmt::Write as _;

use std::path::Path;

use super::super::super::tests::{ended, feature_at, git, repo, told, unreadable};
use super::{carries, cites, commits_of, moved, out_of_scope, refusals, Scope};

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
        "specs/485-f/tasks.md",
        "specs/485-f/plan.md",
        "specs/485-f/plan-review.json",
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
    for path in ["gone.rs", "specs/999-g/tasks.md", "specs/485-f/spec.md"] {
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

// The close-out takes by path the one list the opening check reads (`l7r_records::procedure::conversion_records`), and another
// feature's records stay out.
#[test]
fn the_records_in_scope_by_path_are_the_shared_list() {
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    for at in ["specs", "specs/open/features", "specs/closed/features"] {
        for r in l7r_records::procedure::conversion_records(&format!("{at}/485-f")) {
            assert!(scope.by_path(&r), "{r}");
        }
        for r in l7r_records::procedure::conversion_records(&format!("{at}/999-g")) {
            assert!(r.starts_with("docs/") || !scope.by_path(&r), "{r}");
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
        "specs/485-f/plan/03-t15.md",
        "specs/485-f/plan/decisions-01-d1-to-d4.md",
        "specs/485-f/tasks/01-t1-to-t9.md",
        "specs/485-f/plan-done.md",
        "specs/485-f/tasks-done.md",
        "specs/485-f/archive/plan/01-t1.md",
    ] {
        assert!(scope.by_path(r), "{r}");
    }
    for r in [
        "specs/999-g/plan/03-t15.md",
        "specs/485-f/planned.md",
        "specs/485-f/spec.md",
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
    assert!(scope.by_path("specs/485-f/arbiter.jsonl"));
    assert!(!scope.by_path("specs/999-g/arbiter.jsonl"));
}

#[test]
fn citations_are_read_whole() {
    assert!(cites("x\n// PROCESS: `A_B`, `X_Y` - r\n", "X_Y"));
    assert!(!cites("// PROCESS: `X_Y_TOO`\n", "X_Y"));
    assert!(!cites("X_Y\n", "X_Y"));
}

// End to end over git: the hand-in refs read, each commit's diff against its parent, the queue's declared files, the refusals.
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
    git(&root, &["commit", "-qam", "375 T06"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T06", "HEAD"]);
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/d.rs is outside");
    assert!(ok, "{got:?}");
    // declared in the queue entry, d.rs is in scope, and its code change is refused as more than comment lines
    std::fs::write(
        dir.join(l7r_base::names::QUEUE_FILE),
        "T06 fix crates=- files=docs/process/X_Y,rust/d.rs\n",
    )
    .unwrap();
    let got = refusals(&root, &dir, "T06", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/d.rs changes more than comments");
    assert!(ok, "{got:?}");
    // a ref whose commit has no parent: its diff cannot be read
    git(&root, &["checkout", "-q", "--orphan", "lone"]);
    git(&root, &["commit", "-qm", "lone"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T07", "HEAD"]);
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
    git(&root, &["update-ref", "refs/l7r/done/374-T60", &by_ref]);
    let read = commits_of(&root, "375", "T06").unwrap();
    assert!(read.contains(&by_ref), "{read:?}");
}

// A carry settles the hand-in's ref away, so the close-out reads the commits that carry the task, each whose subject opens
// `<number> <task>`; its queue entry's line (`make queue-add`'s write) is in scope by path. Another task's commit (`375 T060`) is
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
    std::fs::write(
        dir.join(l7r_base::names::QUEUE_FILE),
        "T06 fix crates=- files=docs/process/X_Y\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06: queued with its scope"]);
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    std::fs::write(
        root.join("rust/c.rs"),
        "// PROCESS: `X_Y` - reworded\nfn f() {}\n",
    )
    .unwrap();
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
    std::fs::write(root.join("rust/d.rs"), "fn g() { 1; }\n").unwrap();
    git(&root, &["commit", "-qam", "375 T060: another task's code"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    std::fs::write(root.join("rust/d.rs"), "fn g() { 2; }\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06 (fix round 1): code"]);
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
    let ledger = "docs/records/review-ledger/2026-12-37.md";
    std::fs::create_dir_all(root.join("docs/records/review-ledger")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join(ledger), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/X_Y/why.md"), "b\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
    std::fs::write(root.join(ledger), "b\n").unwrap();
    git(
        &root,
        &["commit", "-qam", "375 T06's pre-brief format runs"],
    );
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    std::fs::write(root.join(ledger), "c\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06: a ledger row"]);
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
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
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
    git(&root, &["commit", "-qam", "between"]);
    std::fs::write(root.join("a"), "c\n").unwrap();
    git(&root, &["commit", "-qam", "375 T08: converted"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T08", "HEAD"]);
    unreadable("rev-list");
    let got = refusals(&root, &dir, "T08", "X_Y");
    let ok = got.len() == 1 && got[0].contains("(git rev-list failed in");
    assert!(ok, "{got:?}");
}

// A conversion's new citation forces the citation baseline's row of that setting out (`check process-idents` refuses a cited
// setting still listed, its fix `--prune`), so a baseline change made of row removals alone, each row's file citing the ident at
// the commit, is the conversion's own. A row of a file not citing it, or a row added, is refused.
#[test]
fn the_baseline_s_pruned_rows_of_the_ident_s_citing_files_are_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join("rust/w.rs"), "const CEIL: u64 = 5;\n").unwrap();
    std::fs::write(root.join("rust/o.rs"), "const OTHER: u64 = 5;\n").unwrap();
    let baseline = "docs/settings/process-citation-baseline.jsonl";
    let w = r#"{"file":"rust/w.rs","name":"CEIL","kind":"const","init":"5"}"#;
    let o = r#"{"file":"rust/o.rs","name":"OTHER","kind":"const","init":"5"}"#;
    std::fs::write(root.join(baseline), format!("{w}\n{o}\n")).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    std::fs::write(
        root.join("rust/w.rs"),
        "// PROCESS: `X_Y`\nconst CEIL: u64 = 5;\n",
    )
    .unwrap();
    std::fs::write(root.join(baseline), format!("{o}\n")).unwrap();
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    // a row of a file that cites no X_Y pruned too, and a row added: neither is the conversion's prune
    git(&root, &["checkout", "-q", "--detach", "develop"]);
    std::fs::write(
        root.join("rust/w.rs"),
        "// PROCESS: `X_Y`\nconst CEIL: u64 = 5;\n",
    )
    .unwrap();
    std::fs::write(root.join(baseline), "").unwrap();
    git(&root, &["commit", "-qam", "375 T07: X_Y converted"]);
    std::fs::write(root.join(baseline), "{\"file\":\"rust/n.rs\"}\n").unwrap();
    git(&root, &["commit", "-qam", "375 T08: X_Y converted"]);
    for (task, row) in [("T07", o), ("T08", "{\"file\":\"rust/n.rs\"}")] {
        let got = refusals(&root, &dir, task, "X_Y");
        let ok = got.len() == 1
            && got[0].starts_with(&format!("{baseline} changes more than the prune's removal"))
            && got[0].contains(row);
        assert!(ok, "{got:?}");
    }
}

// A removed row naming a file gone at the commit is the prune's where a setting of its name and initializer stands cited under the
// ident in another file there. One whose moved setting cites another ident is refused, though its file cites the ident elsewhere,
// as is a changed initializer.
#[test]
fn a_pruned_row_of_a_moved_file_is_read_where_its_setting_stands_now() {
    let baseline = "docs/settings/process-citation-baseline.jsonl";
    let declared = vec!["rust/new/w.rs".to_owned(), "gone.rs".to_owned()];
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &declared,
    };
    // each case writes its marker `CITES:`, so this file holds no citation of its own for the real tree's check to read
    let check = |kind: &str, name: &str, init: &str, text: &str| {
        let row =
            serde_json::json!({"file": "rust/old/w.rs", "name": name, "kind": kind, "init": init});
        let at = |p: &str| (p == "rust/new/w.rs").then(|| text.replace("CITES", "PROCESS"));
        out_of_scope(&section(baseline, &[], &[&row.to_string()]), &scope, &at)
    };
    for (kind, name, init, text) in [
        ("rust", "HEAD_LINES", "40", "// CITES: `X_Y.head`\n// more words\n#[allow(x)]\npub const HEAD_LINES: usize = 40;\n"),
        ("rust", "run.STEP", "[1, 2]", "fn run() {\n    // CITES: X_Y\n    static STEP: [u8; 2] = [\n        1, // one\n        2\n    ];\n}\n"),
        ("rust", "N", "4", "const N: u8 = 4; // CITES: X_Y\n"),
        ("knob", "WAIT", "30", "# CITES: X_Y\nexport WAIT=30\n"),
        ("knob", "WAIT", "30", "# CITES: X_Y\nWAIT ?= 30 # seconds\n"),
        ("default", "WAIT", "30", "# CITES: X_Y\nsleep \"${WAIT:-30}\"\n"),
    ] {
        let got = check(kind, name, init, text);
        assert!(got.is_empty(), "{text}: {got:?}");
    }
    for (kind, init, text) in [
        // the moved setting cites another ident, its file the ident elsewhere
        (
            "rust",
            "40",
            "// CITES: X_Y\nfn f() {}\n\n// CITES: Z_W\nconst WAIT: usize = 40;\n",
        ),
        ("rust", "40", "// CITES: X_Y\nconst WAIT: usize = 41;\n"),
        ("rust", "40", "// CITES: X_Y\nconst WAIT: usize = 400;\n"),
        ("rust", "40", "// CITES: X_Y\nconst MY_WAIT: usize = 40;\n"),
        ("rust", "40", "// CITES: X_Y\nf(WAIT);\n"),
        ("knob", "30", "# CITES: X_Y\nWAIT=300\n"),
        ("knob", "30", "# CITES: X_Y\necho $WAIT\n"),
        ("default", "30", "# CITES: X_Y\nsleep ${WAIT:-31}\n"),
        ("checklist", "30", "# CITES: X_Y\nWAIT=30\n"),
    ] {
        let got = check(kind, "WAIT", init, text);
        let ok = got.len() == 1 && got[0].contains("changes more than the prune's removal");
        assert!(ok, "{text}: {got:?}");
    }
}

// The same end to end: the file moved before the conversion, its setting then cited and its stale row pruned in the task's commit.
#[test]
fn a_moved_file_s_pruned_row_passes_the_close_out_of_the_commit() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let baseline = "docs/settings/process-citation-baseline.jsonl";
    let row = r#"{"file":"rust/old.rs","name":"CEIL","kind":"rust","init":"5"}"#;
    for d in ["docs/settings", "rust/new"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(root.join("rust/new/w.rs"), "const CEIL: u64 = 5;\n").unwrap();
    std::fs::write(root.join(baseline), format!("{row}\n")).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    for (task, ident, refused) in [("T06", "X_Y", 0), ("T07", "Z_W", 2)] {
        git(&root, &["checkout", "-q", "--detach", "develop"]);
        let cited = format!("// PROCESS: {ident}\nconst CEIL: u64 = 5;\n");
        std::fs::write(root.join("rust/new/w.rs"), cited).unwrap();
        std::fs::write(root.join(baseline), "").unwrap();
        git(
            &root,
            &["commit", "-qam", &format!("375 {task}: X_Y converted")],
        );
        let got = refusals(&root, &dir, task, "X_Y");
        assert_eq!(got.len(), refused, "{ident}: {got:?}");
    }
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
    std::fs::write(root.join("Makefile"), "# PROCESS: X_Y\na:\n\ttrue\n").unwrap();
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
    ] {
        git(&root, &["checkout", "-q", "--detach", "develop"]);
        std::fs::write(root.join("Makefile"), makefile).unwrap();
        std::fs::write(root.join(page), "<p>2 documented</p>\n").unwrap();
        let subject = format!("375 {task}: X_Y converted");
        git(&root, &["commit", "-qam", &subject]);
        let got = refusals(&root, &dir, task, "X_Y");
        let ok = refused.map_or(got.is_empty(), |p| got.len() == 1 && got[0].starts_with(p));
        assert!(ok, "{task}: {got:?}");
    }
}

// The regeneration's stand-in: `<script> check process-idents --refs <IDENT> <tree>` writes what `text` gives for the ident as its
// refs.json, as `make process-refs` writes the real one.
fn regenerating(text: impl Fn(&str) -> String + 'static) {
    told(move |cmd| {
        let words: Vec<&str> = cmd.get_args().filter_map(|a| a.to_str()).collect();
        let ["check", "process-idents", "--refs", ident, tree] = words[..] else {
            return None;
        };
        let refs = format!("docs/process/{ident}/refs.json");
        std::fs::write(Path::new(tree).join(refs), text(ident)).unwrap();
        Some(ended(0, "", ""))
    });
}

// A conversion that moves citations between idents moves another ident's `refs.json`, which the hand-in regenerates as `make
// process-refs` writes it. That file is in scope where its bytes at the commit are what the regeneration writes there, read in a
// clean checkout of the commit. A hand edit is refused, the checkout removed either way.
#[test]
fn another_ident_s_refs_as_regenerated_is_in_scope_and_a_hand_edit_is_not() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("docs/process/OTHER")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    let refs = "docs/process/OTHER/refs.json";
    std::fs::write(root.join(refs), "old\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    regenerating(|ident| format!("regenerated {ident}\n"));
    std::fs::write(root.join(refs), "regenerated OTHER\n").unwrap();
    git(
        &root,
        &["commit", "-qm", "375 T06: X_Y converted", "--", refs],
    );
    // what a command built in the checkout, under its name in the build cache, goes with it
    let aside = format!(
        "/l7r-close-refs-{}/scripts/gates/l7r-gate.sh",
        std::process::id()
    );
    let built = l7r_base::tool::gate_binary_in(std::path::Path::new(&aside), None).unwrap();
    std::fs::create_dir_all(&built).unwrap();
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    assert!(!built.exists());
    std::fs::write(root.join(refs), "a hand edit\n").unwrap();
    git(
        &root,
        &["commit", "-qm", "375 T07: X_Y converted", "--", refs],
    );
    let got = refusals(&root, &dir, "T07", "X_Y");
    let ok = got.len() == 1
        && got[0].starts_with(&format!(
            "{refs} is not what make process-refs IDENT=OTHER writes"
        ));
    assert!(ok, "{got:?}");
    assert_eq!(git(&root, &["worktree", "list"]).lines().count(), 1);
}

// A conversion can hand in another ident's `refs.json` that lacks the line of a `refs.json` written after it, a later commit
// regenerating the list, while the close-out judges it at the task's commit. It is in scope once a later commit's copy holds the
// line; a hand edit - a line added, one of another file missing, one the commit took out - is not.
#[test]
fn a_list_short_of_a_refs_line_a_later_commit_regenerated_is_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/OTHER")).unwrap();
    let refs = "docs/process/OTHER/refs.json";
    let named = |files: &[&str]| {
        let refs = serde_json::json!({"citations": [], "named_by": files, "names": []});
        serde_json::to_string_pretty(&refs).unwrap() + "\n"
    };
    let (a, new, b) = ("docs/a.md", "docs/process/X_Y/refs.json", "docs/z.md");
    let whole = named(&[a, new, b]);
    let commit = |subject: &str, text: &str| {
        std::fs::write(root.join(refs), text).unwrap();
        git(&root, &["add", "--", refs]);
        git(&root, &["commit", "-qm", subject, "--", refs]);
    };
    commit("base", &named(&[a]));
    git(&root, &["branch", "develop"]);
    // the whole list, whatever the commit holds
    let list = whole.clone();
    regenerating(move |_| list.clone());
    let ask = |task: &str| refusals(&root, &dir, task, "X_Y").len();
    // short of the line, and no later commit: refused; a later commit that leaves it short: refused still
    commit("375 T06: X_Y converted", &named(&[a, b]));
    assert_eq!(ask("T06"), 1);
    commit("a later change", &named(&[b]));
    assert_eq!(ask("T06"), 1);
    commit("regenerated by make file-staged", &whole);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    // each hand edit, a later commit regenerating it all the same
    for (task, text) in [
        ("T07", named(&["docs/by-hand.md", a, b])),
        ("T08", named(&[a, new])),
        ("T09", named(&[a, b])),
        ("T10", named(&[a, b]).replace("  ", " ")),
        ("T11", "by hand\n".to_owned()),
    ] {
        commit(&format!("375 {task}: X_Y converted"), &text);
        commit("regenerated by make file-staged", &whole);
        assert_eq!(ask(task), 1, "{task}");
    }
    // short of the line and edited by hand beside it, the list it was made on short of the line too, so no line was taken out
    commit("a list short of the line", &named(&[a]));
    commit("375 T12: X_Y converted", &named(&["docs/by-hand.md", a, b]));
    commit("regenerated by make file-staged", &whole);
    assert_eq!(ask("T12"), 1);
    assert_eq!(git(&root, &["worktree", "list"]).lines().count(), 1);
}

// A binary change of the baseline is no prune; a blank removed line is passed over; another ident's refs.json with no regeneration
// asked is refused, the task's own in scope by path.
#[test]
fn a_binary_baseline_is_no_prune_and_a_blank_line_is_passed_over() {
    // these paths read no file: one reader for them all, asked once here so its line is reached
    let none = |_: &str| None;
    assert_eq!(none("x"), None);
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    let baseline = "docs/settings/process-citation-baseline.jsonl";
    let binary = format!(
        "diff --git a/{baseline} b/{baseline}\nBinary files a/{baseline} and b/{baseline} differ\n"
    );
    let got = out_of_scope(&binary, &scope, &none);
    let ok = got.len() == 1 && got[0].contains("(`a binary change`)");
    assert!(ok, "{got:?}");
    assert!(out_of_scope(&section(baseline, &[], &["  "]), &scope, &none).is_empty());
    assert!(out_of_scope(
        &section("docs/process/X_Y/refs.json", &["x"], &[]),
        &scope,
        &none
    )
    .is_empty());
    let got = out_of_scope(
        &section("docs/process/Z/refs.json", &["x"], &[]),
        &scope,
        &none,
    );
    assert!(got.len() == 1 && got[0].contains("IDENT=Z"), "{got:?}");
}

// The queue entry does not list a conversion's citing files and their tests, so the close-out builds them from the commit and its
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
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    write("rust/c/tests.rs", "// drives X_Y.rule\nfn t() { 1; }\n");
    write("rust/far.rs", "// said\nfn h() {}\n");
    git(&root, &["commit", "-qam", "375 T06 (fix round 1): code"]);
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

// A ledger row as the tools write it, about task `task`.
fn ledger_row(task: &str) -> String {
    format!("| 2026-12-18 | spec-fidelity | MODE 4: PLAN REVIEW - task {task} | BLOCKED | BLOCKED, recorded | judgment | - | applied or filed as the plan-verdict record (make plan-verdict) records | 176 s | 147k in (101k cached) / 6.6k out |")
}

// `message` committed over `files`, each written whole.
fn commit(root: &std::path::Path, message: &str, files: &[(&str, &str)]) {
    for (rel, text) in files {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", message]);
}

// A session's commit whose subject opens with the task, with no hand-in ref and no hand-in's mark, is about the task where it
// changes specs or reviewer notes. What else it changes is read as a hand-in's is, and so is the same change in a hand-in, known by
// its mark or by its ref.
#[test]
fn a_session_commit_s_specs_and_reviewer_notes_are_not_the_task_s_work() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let other = "specs/374-y/queue.txt";
    let note = "docs/process/reviewer-notes/part-17.md";
    let base = [
        ("docs/process/X_Y/why.md", "a\n"),
        (other, "a\n"),
        (note, "a\n"),
        ("rust/d.rs", "fn g() {}\n"),
    ];
    commit(&root, "base", &base);
    git(&root, &["branch", "develop"]);
    commit(
        &root,
        "375 T06: its held paths narrowed; RN-209: why",
        &[(note, "b\n"), ("specs/375-x/queue.txt", "T06 fix\n")],
    );
    let about_note = refusals(&root, &dir, "T06", "X_Y");
    commit(
        &root,
        "375 T07 and 374 T76: queue entries narrowed",
        &[(other, "b\n")],
    );
    let about_queue = refusals(&root, &dir, "T07", "X_Y");
    assert_eq!(
        (about_note, about_queue),
        (Vec::<String>::new(), Vec::<String>::new())
    );
    // a session's commit with code beside its records: the code alone is refused
    commit(
        &root,
        "375 T08: entries and code",
        &[(other, "c\n"), ("rust/d.rs", "fn g() { 1; }\n")],
    );
    let got = refusals(&root, &dir, "T08", "X_Y");
    let ok = got.len() == 1 && got[0].starts_with("rust/d.rs is outside");
    assert!(ok, "{got:?}");
    // a hand-in, known by its mark once its ref is settled, or by its ref: read whole
    let marked = "375 T09: converted\n\nLedger-rows: written by the hand-in (486 T09)\n";
    commit(&root, marked, &[(other, "d\n")]);
    commit(&root, "375 T10: converted", &[(other, "e\n")]);
    git(&root, &["update-ref", "refs/l7r/done/375-T10", "HEAD"]);
    for task in ["T09", "T10"] {
        let got = refusals(&root, &dir, task, "X_Y");
        let out = format!("{other} is outside");
        assert!(got.iter().any(|w| w.starts_with(&out)), "{task}: {got:?}");
    }
}

// The rows a hand-in writes into the review ledger, another task's too, are the tools' writes, as is a new month file's opening
// with them; a row reworded, removed or short of a cell, or prose, is not.
#[test]
fn the_ledger_rows_a_hand_in_writes_are_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let ledger = "docs/records/review-ledger/2026-12-38.md";
    let fresh = "docs/records/review-ledger/2026-12-39.md";
    let head = |n| l7r_records::ledger::folder::head("2026-12", n);
    let (a, b) = (ledger_row("T85"), ledger_row("T86"));
    let one = format!("{}{a}\n", head(38));
    let two = format!("{one}{b}\n");
    commit(&root, "base", &[(ledger, &one)]);
    let marked = "375 T06: X_Y converted\n\nLedger-rows: written by the hand-in (486 T09)\n";
    let opened = format!("{}{b}\n", head(39));
    commit(&root, marked, &[(ledger, &two), (fresh, &opened)]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    let reworded = two.replace("T85", "T84");
    let short = format!("{two}| 2026-12-18 | spec-fidelity | x |\n");
    let prose = format!("{two}said by hand\n");
    for (task, text, line) in [
        ("T07", &reworded, a.as_str()),
        ("T08", &short, "| 2026-12-18 | spec-fidelity | x |"),
        ("T09", &prose, "said by hand"),
        ("T10", &one, b.as_str()),
    ] {
        commit(&root, "between", &[(ledger, &two), ("n", task)]);
        commit(&root, &format!("375 {task}: converted"), &[(ledger, text)]);
        let got = refusals(&root, &dir, task, "X_Y");
        let ok = got.len() == 1 && got[0].starts_with(ledger) && got[0].contains(line);
        assert!(ok, "{task}: {got:?}");
    }
    let binary = format!(
        "diff --git a/{ledger} b/{ledger}\nBinary files a/{ledger} and b/{ledger} differ\ndiff --git a/x b/x\nBinary files a/x and b/x differ\n"
    );
    let scope = Scope {
        ident: "X_Y",
        feature: "375-x",
        declared: &[],
    };
    let got = out_of_scope(&binary, &scope, &|p| (p == "x").then(String::new));
    let ok = got.len() == 2
        && got[0].contains("(`a binary change`)")
        && got[1].starts_with("x is outside");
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
        ("hooks/l7r-hook", "#!/bin/sh -e\n"),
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
        let read = l7r_gate_comments::comment_form::only::comments_only(path, was, now);
        assert_eq!(read, *comment, "{path}");
        let got = refusals(&root, &dir, &task, "X_Y");
        assert_eq!(got.is_empty(), *comment, "{path}: {got:?}");
    }
}

// The records a conversion's own steps write, the research claims triage's among them, are in scope: the one list
// `l7r_records::procedure` holds. Would catch a record a builder must write before its hand-in refused at the close-out.
#[test]
fn the_records_the_claims_triages_write_are_in_scope() {
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    for r in [
        "docs/process/claims-index.json",
        "docs/process/claims-blocks.json",
        "docs/generated/claims-index.json",
        "docs/generated/claims-pages.json",
        "docs/records/claims-section-words.jsonl",
        "docs/records/claims-triage-skips.jsonl",
    ] {
        assert!(scope.by_path(r), "{r}");
    }
    assert!(!scope.by_path("docs/generated/make-targets.html"));
}

// Rows moved whole from one month file of the review ledger to another in one commit, as where a merge left a part over the
// md-size bar, are the tools' rows still; a row that goes and stands nowhere, and one moved and reworded, are not.
#[test]
fn a_ledger_row_moved_whole_to_another_month_file_is_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let (full, next) = (
        "docs/records/review-ledger/2026-12-50.md",
        "docs/records/review-ledger/2026-12-51.md",
    );
    let part = |n, rows: &[&str]| {
        let head = l7r_records::ledger::folder::head("2026-12", n);
        rows.iter().fold(head, |t, r| t + r + "\n")
    };
    let (a, b) = (ledger_row("T85"), ledger_row("T86"));
    let c = ledger_row("T87");
    let before = [(full, part(50, &[&a, &b])), (next, part(51, &[]))];
    for (task, taken, given) in [
        ("T06", part(50, &[&a]), part(51, &[&b])),
        ("T07", part(50, &[&a]), part(51, &[])),
        ("T08", part(50, &[&a]), part(51, &[&c])),
    ] {
        let was: Vec<(&str, &str)> = before.iter().map(|(p, t)| (*p, t.as_str())).collect();
        commit(&root, "between", &[&was[..], &[("n", task)]].concat());
        commit(
            &root,
            &format!("375 {task}: converted"),
            &[(full, &taken), (next, &given)],
        );
        let got = refusals(&root, &dir, task, "X_Y");
        if task == "T06" {
            assert_eq!(got, Vec::<String>::new());
        } else {
            let ok = got.len() == 1 && got[0].starts_with(full);
            assert!(ok, "{task}: {got:?}");
        }
    }
}

// A finding filed in the successor of a feature at its cap writes the successor's plan as well as its tasks: each is in scope as the
// feature's own is, and its spec and another feature's records are not.
#[test]
fn a_full_feature_s_successor_s_records_are_in_scope() {
    let dir = l7r_base::tempdir::TempDir::new("scope-successor");
    let put = |path: &str, text: &str| {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put("specs/449-x/spec.md", "# X\n\n**Successors**: 450\n");
    put("specs/449-x/tasks.md", "- [ ] T1 one\n");
    put("specs/450-y/tasks.md", "- [ ] T1 its own\n");
    let next = super::successors(dir.path(), "449-x");
    assert_eq!(next, ["450-y"]);
    let takes = |path: &str| super::of_successor(&next, path);
    assert!(takes("specs/450-y/tasks.md") && takes("specs/450-y/plan.md"));
    assert!(takes("specs/450-y/tasks/01-t1-to-t9.md"));
    assert!(!takes("specs/450-y/spec.md") && !takes("specs/451-z/plan.md"));
}

mod told;

// Catches a standalone conversion's commit unread, its subject opening with its id alone, and its queue file out of scope.
#[test]
fn a_standalone_conversion_s_commits_and_queue_file_are_its_own() {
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
    let queue = l7r_base::names::QUEUE_FILE;
    assert!(scope.by_path(&format!("specs/open/standalone-tasks/{queue}")));
    assert!(!scope.by_path(&format!("specs/open/features/485-f/{queue}")));
}
