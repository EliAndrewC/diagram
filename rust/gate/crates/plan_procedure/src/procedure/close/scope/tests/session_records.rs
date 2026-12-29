// The records a session, a hand-in or a triage writes beside a task's work: the ledger's rows, the reviewer's notes, a successor's.

use super::*;

// A ledger row as the tools write it, about task `task`.
fn ledger_row(task: &str) -> String {
    format!("| 2026-12-18 | spec-fidelity | MODE 4: PLAN REVIEW - task {task} | BLOCKED | BLOCKED, recorded | judgment | - | applied or filed as the plan-verdict record (make plan-verdict) records | 176 s | 147k in (101k cached) / 6.6k out |")
}

// `message` committed over `files`, each written whole.
pub(in super::super) fn commit(root: &std::path::Path, message: &str, files: &[(&str, &str)]) {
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
    let other = "specs/open/features/374-y/tasks.md";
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
        &[
            (note, "b\n"),
            ("specs/open/features/375-x/tasks.md", "- [ ] T06 fix\n"),
        ],
    );
    let about_note = refusals(&root, &dir, "T06", "X_Y");
    commit(
        &root,
        "375 T07 and 374 T76: task lines narrowed",
        &[(other, "b\n")],
    );
    let about_lines = refusals(&root, &dir, "T07", "X_Y");
    assert_eq!(
        (about_note, about_lines),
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
    git(&root, &["update-ref", "refs/karo/done/375-T10", "HEAD"]);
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
    let ledger = ".tooling/logs/review-ledger/2026-12-38.md";
    let fresh = ".tooling/logs/review-ledger/2026-12-39.md";
    let head = |n| karo_records::ledger::folder::head("2026-12", n);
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

// The records a conversion's own steps write, the research claims triage's among them, are in scope: the one list
// `karo_records::procedure` holds. Would catch a record a builder must write before its hand-in refused at the close-out.
#[test]
fn the_records_the_claims_triages_write_are_in_scope() {
    karo_project::testkit::shop();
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
        ".tooling/logs/shop-words.jsonl",
        ".tooling/logs/shop-skips.jsonl",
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
        ".tooling/logs/review-ledger/2026-12-50.md",
        ".tooling/logs/review-ledger/2026-12-51.md",
    );
    let part = |n, rows: &[&str]| {
        let head = karo_records::ledger::folder::head("2026-12", n);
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
    let dir = karo_os::tempdir::TempDir::new("scope-successor");
    let put = |path: &str, text: &str| {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put(
        "specs/open/features/449-x/spec.md",
        "# X\n\n**Successors**: 450\n",
    );
    let tasks = |home: &str, list: &str| {
        karo_gate_core::ci::fixtures::task_files(&dir.path().join(home), list)
    };
    tasks("specs/open/features/449-x", "- [ ] T1 one\n");
    tasks("specs/open/features/450-y", "- [ ] T1 its own\n");
    let next = super::super::successors(dir.path(), "449-x");
    assert_eq!(next, ["450-y"]);
    let takes = |path: &str| super::super::of_successor(&next, path);
    assert!(
        takes("specs/open/features/450-y/tasks.md") && takes("specs/open/features/450-y/plan.md")
    );
    assert!(takes("specs/open/features/450-y/tasks/01-t1-to-t9.md"));
    assert!(
        !takes("specs/open/features/450-y/spec.md") && !takes("specs/open/features/451-z/plan.md")
    );
}
