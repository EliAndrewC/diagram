// Main merged onto a commit (`develop`'s tip here) on a scratch repository: held where `develop` holds main, merged by the taking's
// rules where it does not - no branch moved - and a conflict aborted with nothing filed.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::lane_log::write;

use super::super::super::branches::DEVELOP;
use super::super::super::unfinished::tests::{repo, TASKS};
use super::{merge_onto, Based};

const MAIN_REF: &str = "refs/remotes/origin/main";
const TASKS_MD: &str = "specs/451-x/tasks.md";

// `origin/main` merged onto `onto` in `tree`.
fn merged(tree: &Path, onto: &str) -> Result<Based, String> {
    merge_onto(tree, MAIN_REF, onto)
}

// The merge commit `origin/main` onto `develop` makes in `tree` and what the rules resolved; none where no merge is made.
fn made(tree: &Path) -> Option<(String, Vec<String>)> {
    match merged(tree, DEVELOP) {
        Ok(Based::Merged { base, resolved }) => Some((base, resolved)),
        _ => None,
    }
}

// The clone (`origin/main` and `develop` at its HEAD) and a tool-owned tree detached beside it.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "the world"]);
    git(&root, &["update-ref", MAIN_REF, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let tree = dir.join("tool");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    (dir, root, tree)
}

// A commit of `files` in `tree` on what it stands at, `to` moved to it: its sha.
fn commit_to(tree: &Path, at: &str, files: &[(&str, &str)], to: &str) -> String {
    git(tree, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", &format!("a commit to {to}")]);
    git(tree, &["update-ref", to, "HEAD"]);
    git(tree, &["rev-parse", "HEAD"])
}

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

#[test]
fn a_develop_that_holds_main_is_the_base_itself_and_nothing_is_made() {
    let (_dir, root, tree) = world("base-held");
    let develop = commit_to(&tree, DEVELOP, &[("rust/ran.rs", "fn ran() {}\n")], DEVELOP);
    git(&tree, &["checkout", "-q", "--detach", MAIN_REF]);
    assert_eq!(
        merged(&tree, DEVELOP),
        Ok(Based::Held {
            base: develop.clone()
        })
    );
    assert_eq!(made(&tree), None);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
}

#[test]
fn main_ahead_is_merged_onto_develop_by_the_carrys_rules_and_no_branch_moves() {
    let (_dir, root, tree) = world("base-merged");
    let develop = commit_to(
        &tree,
        DEVELOP,
        &[
            (TASKS_MD, &with_line("T7")),
            ("rust/ran.rs", "fn ran() {}\n"),
        ],
        DEVELOP,
    );
    let main = commit_to(&tree, MAIN_REF, &[(TASKS_MD, &with_line("T8"))], MAIN_REF);
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let (base, resolved) = made(&tree).unwrap();
    // a merge commit, develop its first parent and main its second; develop and main where they stood
    assert_eq!(
        git(&root, &["rev-list", "--parents", "-n1", &base]),
        format!("{base} {develop} {main}")
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
    assert_eq!(git(&root, &["rev-parse", MAIN_REF]), main);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert_eq!(resolved, [format!("{TASKS_MD} (both sides' list lines)")]);
    let tasks = std::fs::read_to_string(tree.join(TASKS_MD)).unwrap();
    assert!(tasks.contains("- none: T7 - tooling only\n- none: T8 - tooling only\n"));
    assert!(tree.join("rust/ran.rs").exists());
    assert!(git(&root, &["log", "-1", "--format=%s", &base]).contains("merged into develop"));
}

#[test]
fn a_conflict_is_aborted_nothing_filed_and_a_dirty_tree_or_a_missing_ref_refused() {
    let (_dir, root, tree) = world("base-conflict");
    let develop = commit_to(
        &tree,
        DEVELOP,
        &[("rust/lib.rs", "fn a() { ran() }\n")],
        DEVELOP,
    );
    commit_to(
        &tree,
        MAIN_REF,
        &[("rust/lib.rs", "fn a() { filed() }\n")],
        MAIN_REF,
    );
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let stopped = merged(&tree, DEVELOP);
    let names = |f: &[String]| f.len() == 1 && f[0].starts_with("rust/lib.rs");
    assert!(matches!(&stopped, Ok(Based::Conflict { files }) if names(files)));
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert!(write::repairs(&root.join(".git")).is_empty());
    // refused: a ref naming nothing, a tree with changes
    assert_eq!(
        merged(&tree, "refs/heads/nowhere"),
        Err("refs/heads/nowhere names no commit".to_owned())
    );
    put(&tree, "rust/lib.rs", "changed\n");
    let dirty = merged(&tree, DEVELOP).unwrap_err();
    assert!(dirty.contains("is not clean"), "{dirty}");
}

#[test]
fn a_clean_merge_names_nothing_resolved_and_a_missing_main_or_a_refused_checkout_is_refused() {
    let (_dir, root, tree) = world("base-clean");
    let develop = commit_to(&tree, DEVELOP, &[("rust/ran.rs", "fn ran() {}\n")], DEVELOP);
    commit_to(
        &tree,
        MAIN_REF,
        &[("rust/filed.rs", "fn filed() {}\n")],
        MAIN_REF,
    );
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let (base, resolved) = made(&tree).unwrap();
    assert!(resolved.is_empty(), "{resolved:?}");
    // develop holds main once it stands at that merge: a checkout git refuses is said with its words
    git(&root, &["update-ref", DEVELOP, &base]);
    let lock = root.join(".git/worktrees/tool/index.lock");
    std::fs::write(&lock, "").unwrap();
    let why = merged(&tree, DEVELOP).unwrap_err();
    let opens = format!("git checkout --detach {} failed in ", &base[..10]);
    let said = why.starts_with(&opens) && why.contains("index.lock");
    assert!(said, "{why}");
    std::fs::remove_file(&lock).unwrap();
    git(&root, &["update-ref", "-d", MAIN_REF]);
    assert_eq!(
        merged(&tree, DEVELOP),
        Err(format!("{MAIN_REF} names no commit"))
    );
}

const FEATURE: &str = "specs/461-x";

// Each task in `ticks` archived by its own tick on the commit `at` names - its tasks-done.md tail folded into a part, as the tick's
// archive step folds it ([`l7r_records::features::archive::fold`]) - committed and `to` moved there: its sha.
fn ticked(tree: &Path, at: &str, ticks: &[&str], to: &str) -> String {
    git(tree, &["checkout", "-q", "--detach", at]);
    let d = tree.join(FEATURE);
    for t in ticks {
        put(
            &d,
            "tasks-done.md",
            &format!("# 461-x - the ticked tasks\n\n- [x] {t} ticked\n"),
        );
        l7r_records::features::archive::fold(&d, true).unwrap();
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", &format!("a tick to {to}")]);
    git(tree, &["update-ref", to, "HEAD"]);
    git(tree, &["rev-parse", "HEAD"])
}

// 464 T133's case: the lane's tick on main archived 461 T240 and T193 as tasks-done parts 093 and 094 while the coordinator's tick of
// T92 on staging made its own 093 - the parts' files apart, the index and the note both conflicting - so origin/main would not
// merge onto develop and no tree was handed out (2026-11-30; the session's hand resolution 2901fef6cb renumbered T92's part 095).
// Here at parts 003 and 004 against 003: main's numbers kept, develop's part renumbered after them, both indexes in one.
#[test]
fn two_ticks_numbering_their_archive_parts_alike_merge_with_the_later_sides_part_renumbered() {
    let (_dir, root, tree) = world("base-archive");
    let at = ticked(&tree, DEVELOP, &["T1", "T2"], DEVELOP);
    git(&root, &["update-ref", MAIN_REF, &at]);
    let develop = ticked(&tree, DEVELOP, &["T92"], DEVELOP);
    ticked(&tree, MAIN_REF, &["T240", "T193"], MAIN_REF);
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let (_, resolved) = made(&tree).unwrap();
    let part = |n: &str| tree.join(FEATURE).join("archive/tasks-done").join(n);
    assert!(!part("003-T92-T92.md").exists());
    let moved = std::fs::read_to_string(part("005-T92-T92.md")).unwrap();
    assert!(moved.starts_with("# 461-x - tasks-done.md, part 5 (T92 to T92)"));
    assert!(moved.contains("- [x] T92 ticked\n"));
    let index: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(tree.join(FEATURE).join("archive/index.json")).unwrap(),
    )
    .unwrap();
    let parts = &index["parts"]["tasks-done.md"];
    assert_eq!(
        parts,
        &serde_json::json!([
            "tasks-done/001-T1-T1.md",
            "tasks-done/002-T2-T2.md",
            "tasks-done/003-T240-T240.md",
            "tasks-done/004-T193-T193.md",
            "tasks-done/005-T92-T92.md"
        ])
    );
    let tasks = &index["tasks"]["tasks-done.md"];
    assert_eq!(
        tasks["T92"],
        serde_json::json!(["tasks-done/005-T92-T92.md"])
    );
    assert_eq!(
        tasks["T240"],
        serde_json::json!(["tasks-done/003-T240-T240.md"])
    );
    let note = std::fs::read_to_string(tree.join(FEATURE).join("archive/INDEX.md")).unwrap();
    // the note's row a record (477 T214): its part count, bytes, first and last part - the renumbered part its last
    let row = note
        .lines()
        .find(|l| l.starts_with("| tasks-done.md | 5 | "))
        .unwrap();
    let ends = "| `tasks-done/001-T1-T1.md` | `tasks-done/005-T92-T92.md` |";
    assert!(row.ends_with(ends), "{row}");
    assert!(!note.contains("003-T92"));
    let index = |r: &String| r.contains("archive/index.json (the archive's merge");
    assert!(resolved.iter().any(index), "{resolved:?}");
}

mod archived;
