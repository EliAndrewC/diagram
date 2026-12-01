//! 464 T147, RED FIRST: `make task-add` in a pool tree no task holds (its hand-in done) commits the filing there and files it onto
//! `staging` through `land --file-onto-staging HEAD`; refused, nothing written, where `hand-in-base` is not `staged`; a held tree's
//! filing left for its hand-in.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

/// A repository whose own tree is in the pool, held by `tasks`, at `base`; the stand-in gate binary exits `code`.
fn pool(
    tag: &str,
    tasks: &[&str],
    base: &str,
    code: i32,
) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = quick_repo(tag);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T01 done\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    put(&root, "specs/9001-x/plan.md", "## T04 - the close\n");
    put(&root, ".gitignore", "dev/switches.json\ngate.log\n");
    landed(&root);
    if !base.is_empty() {
        put(
            &root,
            "dev/switches.json",
            &format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}"),
        );
    }
    let trees = serde_json::json!({"trees": [{"tree": root, "feature": "9001", "tasks": tasks, "since": "t"}]});
    put(&root, ".git/builder-pool.json", &trees.to_string());
    l7r_gate_core::write_executable(
        &dir.join("gate"),
        &format!(
            "#!/bin/sh\necho \"$PWD $*\" >> {}\necho 'file-staged: the stand-in filed it'\nexit {code}\n",
            dir.join("gate.log").display()
        ),
    );
    (dir, root)
}

fn filed(dir: &Path, root: &Path) -> crate::Reply {
    let gate = dir.join("gate").to_string_lossy().into_owned();
    super::super::cli_with(
        &words(&["9001"]),
        root,
        "a late find",
        &env_of(&[("L7R_GATE_BIN", &gate)]),
    )
}

fn head_subject(root: &Path) -> String {
    let (_, out) = crate::git(root, &["log", "-1", "--format=%s"]);
    String::from_utf8_lossy(&out).trim().to_owned()
}

fn dirty(root: &Path) -> String {
    let (_, out) = crate::git(root, &["status", "--porcelain", "--untracked-files=no"]);
    String::from_utf8_lossy(&out).into_owned()
}

#[test]
fn a_released_tree_s_filing_is_committed_and_filed_onto_staging() {
    let (dir, root) = pool("released-staged", &[], "staged", 0);
    let said = filed(&dir, &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        head_subject(&root),
        "9001 T05 filed from the pool tree repo after its hand-in (464 T147)"
    );
    assert!(
        !dirty(&root).contains("specs/"),
        "the filing was left uncommitted"
    );
    let ran = std::fs::read_to_string(dir.join("gate.log")).unwrap();
    let here = std::fs::canonicalize(&root).unwrap();
    assert!(
        ran.starts_with(&here.display().to_string())
            && ran.trim_end().ends_with(" land --file-onto-staging HEAD"),
        "{ran}"
    );
    assert!(
        said.stdout
            .contains("T05 committed in the released pool tree"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains("file-staged: the stand-in filed it"),
        "{}",
        said.stdout
    );
}

#[test]
fn a_filing_the_door_cannot_file_says_the_command_that_does() {
    let (dir, root) = pool("released-door-red", &[], "staged", 1);
    let said = filed(&dir, &root);
    assert_eq!(said.code, 1);
    assert!(head_subject(&root).contains("T05 filed from the pool tree"));
    assert!(
        said.stderr.contains("NOT filed onto staging - run there: scripts/gates/l7r-gate.sh land --file-onto-staging HEAD"),
        "{}",
        said.stderr
    );
    // a binary that cannot start is said too
    let gate = dir.join("no-such-gate").to_string_lossy().into_owned();
    let said = super::super::cli_with(
        &words(&["9001"]),
        &root,
        "another",
        &env_of(&[("L7R_GATE_BIN", &gate)]),
    );
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("could not run"), "{}", said.stderr);
}

#[test]
fn a_filing_its_commit_refuses_is_written_and_said() {
    let (dir, root) = pool("released-commit-red", &[], "staged", 0);
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    l7r_gate_core::write_executable(&root.join(".git/hooks/pre-commit"), "#!/bin/sh\nexit 1\n");
    let said = filed(&dir, &root);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("T05 is written but NOT committed"),
        "{}",
        said.stderr
    );
    assert!(!dir.join("gate.log").exists());
}

#[test]
fn a_released_tree_off_staged_is_refused_with_nothing_written() {
    let (dir, root) = pool("released-origin", &[], "", 0);
    let before = std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap();
    let said = filed(&dir, &root);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("refused - nothing written")
            && said.stderr.contains("File it before make builder-done"),
        "{}",
        said.stderr
    );
    assert_eq!(
        std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap(),
        before
    );
}

#[test]
fn a_held_tree_s_filing_is_left_for_its_hand_in() {
    let (dir, root) = pool("released-held", &["T01"], "staged", 0);
    let said = filed(&dir, &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(head_subject(&root), "the test's files");
    assert!(dirty(&root).contains("tasks.md"));
    assert!(!dir.join("gate.log").exists());
}

/// The pool's log of `root`'s hold by 9001 `tasks`: its take, then a brief as `kind`.
fn briefed(root: &Path, tasks: &str, kind: &str) {
    let tree = root.to_string_lossy();
    let detail = format!("9001 {tasks}");
    let take = serde_json::json!({"utc": "2026-12-01T00:00:00Z", "event": "take", "tree": tree, "detail": detail});
    let brief = serde_json::json!({"utc": "2026-12-01T00:00:01Z", "event": "brief", "tree": tree, "detail": detail, "kind": kind});
    put(root, ".git/builder-pool.log", &format!("{take}\n{brief}\n"));
}

/// The ids the clone's reservation file holds.
fn reserved(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/task-ids.txt")).unwrap_or_default()
}

/// 464 T173, RED FIRST: a held tree briefed as a fix-up hands in onto its batch's ref, and a build half's (at `staged`) waits off
/// `staging` for its closing half - a box filed there reported an id (T164, T165 on 2026-12-01) no other tree saw, and one a
/// superseded batch dropped. Refused, nothing written and no id reserved, naming the clone's filing.
#[test]
fn a_fix_up_s_or_a_build_half_s_tree_refuses_a_filing_its_hand_in_would_keep_off_staging() {
    for (tag, kind, base) in [
        ("held-fixup", "fixup", "staged"),
        ("held-fixup-origin", "fixup", ""),
        ("held-build-half", "build-half", "staged"),
    ] {
        let (dir, root) = pool(tag, &["T01"], base, 0);
        briefed(&root, "T01", kind);
        let before = std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap();
        let said = filed(&dir, &root);
        assert_eq!(said.code, 2, "{kind} {base}: {}", said.stdout);
        assert!(
            said.stderr
                .starts_with("task-add: refused - nothing written, no id taken: ")
                && said
                    .stderr
                    .contains(&format!("is held by 9001 T01, briefed as {kind}")),
            "{}",
            said.stderr
        );
        assert!(
            said.stderr.contains("NOT filed: ")
                && said
                    .stderr
                    .contains("make task-add F=9001 TITLE=\"a late find\""),
            "{}",
            said.stderr
        );
        assert_eq!(
            std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap(),
            before
        );
        assert!(!reserved(&root).contains("T05"), "{}", reserved(&root));
        assert!(!dir.join("gate.log").exists());
    }
}

/// A held entry whose tree is gone is passed over as its own path, the fix-up's tree still found and refused (r93: the canonical
/// form's fallback was reached by no test).
#[test]
fn a_held_entry_whose_tree_is_gone_is_passed_over() {
    let (dir, root) = pool("held-gone", &["T01"], "staged", 0);
    briefed(&root, "T01", "fixup");
    let trees = serde_json::json!({"trees": [
        {"tree": dir.join("gone"), "feature": "9001", "tasks": ["T02"], "since": "t"},
        {"tree": root, "feature": "9001", "tasks": ["T01"], "since": "t"},
    ]});
    put(&root, ".git/builder-pool.json", &trees.to_string());
    let said = filed(&dir, &root);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("briefed as fixup"), "{}", said.stderr);
}

/// A build half's tree off `staged` hands in where a fix does, and a held fix's tree files as before: both left for the hand-in.
#[test]
fn a_build_half_off_staged_and_a_fix_file_for_their_hand_in() {
    for (tag, kind, base) in [
        ("held-build-half-origin", "build-half", ""),
        ("held-fix", "fix", "staged"),
    ] {
        let (dir, root) = pool(tag, &["T01"], base, 0);
        briefed(&root, "T01", kind);
        let said = filed(&dir, &root);
        assert_eq!(said.code, 0, "{kind}: {}", said.stderr);
        assert!(dirty(&root).contains("tasks.md"));
        assert!(!dir.join("gate.log").exists());
    }
}

/// With no `L7R_GATE_BIN` the door is the running binary itself - here the test binary, which refuses `land`'s flags - and its red
/// is said; a root that does not exist is no pool tree.
#[test]
fn no_gate_named_runs_the_binary_itself_and_a_missing_root_is_no_pool_tree() {
    let (_dir, root) = pool("released-self", &[], "staged", 0);
    let said = super::super::cli_with(&words(&["9001"]), &root, "a late find", &env_of(&[]));
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("NOT filed onto staging"));
    assert!(super::super::released::of(&root.join("no-such-dir")).is_none());
}
