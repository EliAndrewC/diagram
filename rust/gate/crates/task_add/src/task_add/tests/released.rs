// 464 T147, RED FIRST: `make task-add` in a pool tree no task holds (its hand-in done) commits the filing there and files it onto
// `staging` through `land --file-onto-staging HEAD`; refused, nothing written, where `hand-in-base` is not `staged`; a held tree's
// filing left for its hand-in.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, landed, quick_repo, tree, words};
use crate::tests::env_of;

// [`quick_repo`]'s develop branch layout with its pool tree `.worktrees/b1`, held by `tasks`, the coordinator's tree's switch record
// at `base`; the stand-in gate binary exits `code`. Answers b1.
fn pool(
    tag: &str,
    tasks: &[&str],
    base: &str,
    code: i32,
) -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let (dir, coordinator) = quick_repo(tag);
    put(
        &coordinator,
        "specs/9001-x/tasks.md",
        "- [x] T01 done\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    put(&coordinator, "specs/9001-x/plan.md", "## T04 - the close\n");
    put(
        &coordinator,
        ".gitignore",
        "docs/settings/switches.json\ngate.log\n",
    );
    landed(&coordinator);
    if !base.is_empty() {
        put(
            &coordinator,
            "docs/settings/switches.json",
            &format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}"),
        );
    }
    let b1 = tree(&coordinator, "b1");
    registry(
        &b1,
        &[serde_json::json!({"tree": b1, "feature": "9001", "tasks": tasks, "since": "t"})],
    );
    l7r_gate_core::write_executable(
        &dir.join("gate"),
        &format!(
            "#!/bin/sh\necho \"$PWD $*\" >> {}\necho 'file-staged: the stand-in filed it'\nexit {code}\n",
            dir.join("gate.log").display()
        ),
    );
    (dir, b1)
}

// The coordinator's tree beside the pool tree `b1`.
fn coordinator(b1: &Path) -> std::path::PathBuf {
    b1.with_file_name("coordinator")
}

// The registry of `b1`'s pool: the coordinator's entry (the layout's switch), then `trees`.
fn pool_json(b1: &Path, trees: &[serde_json::Value]) -> String {
    let mut all = vec![
        serde_json::json!({"tree": coordinator(b1), "feature": "", "tasks": [l7r_base::builder_pool::COORDINATOR], "since": "t"}),
    ];
    all.extend_from_slice(trees);
    serde_json::json!({ "trees": all }).to_string()
}

// [`pool_json`] written as the registry.
fn registry(b1: &Path, trees: &[serde_json::Value]) {
    put(&common_of(b1), "builder-pool.json", &pool_json(b1, trees));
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
        "9001 T05 filed from the pool tree b1 after its hand-in (464 T147)"
    );
    assert!(
        !dirty(&root).contains("specs/"),
        "the filing was left uncommitted"
    );
    // 477 T588: the ticked T01 left in tasks.md for the writer onto staging to archive - no tasks-done.md here
    let (_, shown) = crate::git(&root, &["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&shown), "specs/9001-x/tasks.md\n");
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

// 498 T06: a task's own file from a released tree is committed alone and filed onto staging as a box is.
#[test]
fn a_released_tree_s_own_file_is_committed_and_filed_onto_staging() {
    let (dir, root) = pool("released-own-file", &[], "staged", 0);
    let gate = dir.join("gate").to_string_lossy().into_owned();
    let env = env_of(&[("L7R_GATE_BIN", &gate)]);
    for (words, id, rel) in [
        (
            &["--form", "file"][..],
            "S1",
            "specs/open/standalone-tasks/S1.md",
        ),
        (
            &["9001", "--form", "file"],
            "F9001.T05",
            "specs/9001-x/tasks/F9001.T05.md",
        ),
    ] {
        let said = super::super::cli_with(&super::words(words), &root, "a late find", &env);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let subject = format!("{id} filed from the pool tree b1 after its hand-in (464 T147)");
        assert_eq!(head_subject(&root), subject);
        let (_, shown) = crate::git(&root, &["show", "--name-only", "--format=", "HEAD"]);
        assert_eq!(String::from_utf8_lossy(&shown), format!("{rel}\n"));
        assert!(
            said.stdout.contains("the stand-in filed it"),
            "{}",
            said.stdout
        );
    }
}

// 477 T26: a note folded from a released tree is committed and filed onto staging as a box is.
#[test]
fn a_released_tree_s_folded_note_is_committed_and_filed() {
    let (dir, root) = pool("released-fold", &[], "staged", 0);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T03 open\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    let gate = dir.join("gate").to_string_lossy().into_owned();
    let env = [("L7R_GATE_BIN", gate.as_str()), ("TASK_FOLD_INTO", "T03")];
    let said = super::super::cli_with(&words(&["9001"]), &root, "a late find", &env_of(&env));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        head_subject(&root),
        "9001 T03's folded note filed from the pool tree b1 after its hand-in (464 T147)"
    );
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert!(
        tasks.starts_with("- [ ] T03 open\n      folded in: a late find\n"),
        "{tasks}"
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
    let hooks = common_of(&root).join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    l7r_gate_core::write_executable(&hooks.join("pre-commit"), "#!/bin/sh\nexit 1\n");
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
            && said.stderr.contains(
                "File it before make builder-done, or from the coordinator's tree: make task-add"
            ),
        "{}",
        said.stderr
    );
    // where to file it is the coordinator's tree, never the checkout whose common directory it is (463 T065)
    let here = format!(
        "make task-add F=9001 TITLE=\"...\" in {}\n",
        coordinator(&root).display()
    );
    assert!(said.stderr.ends_with(&here), "{}", said.stderr);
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

// The pool's log of `root`'s hold by 9001 `tasks`: its take, then a brief as `kind`.
fn briefed(root: &Path, tasks: &str, kind: &str) {
    let tree = root.to_string_lossy();
    let detail = format!("9001 {tasks}");
    let take = serde_json::json!({"utc": "2026-12-01T00:00:00Z", "event": "take", "tree": tree, "detail": detail});
    let brief = serde_json::json!({"utc": "2026-12-01T00:00:01Z", "event": "brief", "tree": tree, "detail": detail, "kind": kind});
    put(
        &common_of(root),
        "builder-pool.log",
        &format!("{take}\n{brief}\n"),
    );
}

// The ids the common directory's reservation file holds.
fn reserved(root: &Path) -> String {
    std::fs::read_to_string(common_of(root).join("task-ids.txt")).unwrap_or_default()
}

// 464 T173, RED FIRST: a held tree briefed as a fix-up hands in onto its batch's ref, and a build half's (at `staged`) waits off
// `staging` for its closing half - a box filed there reported an id (T164, T165 on 2026-12-01) no other tree saw, and one a
// superseded batch dropped. Refused, nothing written and no id reserved, naming the filing from the coordinator's tree.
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
        let from = format!(
            "files it from the coordinator's tree {}: ",
            coordinator(&root).display()
        );
        assert!(said.stderr.contains(&from), "{}", said.stderr);
        assert_eq!(
            std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap(),
            before
        );
        assert!(!reserved(&root).contains("T05"), "{}", reserved(&root));
        assert!(!dir.join("gate.log").exists());
    }
}

// A held entry whose tree is gone is passed over as its own path, the fix-up's tree still found and refused (r93: the canonical
// form's fallback was reached by no test).
#[test]
fn a_held_entry_whose_tree_is_gone_is_passed_over() {
    let (dir, root) = pool("held-gone", &["T01"], "staged", 0);
    briefed(&root, "T01", "fixup");
    registry(
        &root,
        &[
            serde_json::json!({"tree": dir.join("gone"), "feature": "9001", "tasks": ["T02"], "since": "t"}),
            serde_json::json!({"tree": root, "feature": "9001", "tasks": ["T01"], "since": "t"}),
        ],
    );
    let said = filed(&dir, &root);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("briefed as fixup"), "{}", said.stderr);
}

// A build half's tree off `staged` hands in where a fix does, and a held fix's tree files as before: both left for the hand-in.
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

// 502 T64: `make task-add` runs as `l7r-gate-task`, which has no `land`, so the filing goes through the launcher of the tree it was
// started from.
#[test]
fn a_filing_by_the_task_program_goes_through_the_launcher() {
    let (dir, root) = pool("released-task-program", &[], "staged", 0);
    let tree = dir.join("gate-tree");
    std::fs::create_dir_all(tree.join("scripts/gates")).unwrap();
    std::fs::copy(dir.join("gate"), tree.join("scripts/gates/l7r-gate.sh")).unwrap();
    let env = env_of(&[
        ("L7R_GATE_BIN", "/x/l7r-gate-task"),
        ("L7R_GATE_TREE", &tree.to_string_lossy()),
    ]);
    let said = super::super::cli_with(&words(&["9001"]), &root, "a late find", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let ran = std::fs::read_to_string(dir.join("gate.log")).unwrap();
    assert!(ran.contains("land --file-onto-staging HEAD"), "{ran}");
}

// With no `L7R_GATE_BIN` the door is the running binary itself - here the test binary, which refuses `land`'s flags - and its red
// is said; a root that does not exist is no pool tree.
#[test]
fn no_gate_named_runs_the_binary_itself_and_a_missing_root_is_no_pool_tree() {
    let (_dir, root) = pool("released-self", &[], "staged", 0);
    let said = super::super::cli_with(&words(&["9001"]), &root, "a late find", &env_of(&[]));
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("NOT filed onto staging"));
    assert!(super::super::released::of(&root.join("no-such-dir")).is_none());
}

// 463 T065, RED FIRST: a released tree whose git ask fails (its `.git` a FILE, git not answering for it) is still found in the pool
// by the resolver and refused off `staged`, nothing written; the old ask's empty answer read no registry, so the filing went ahead
// and raised on a lock under `<tree>/.git`, a file.
#[test]
fn a_released_tree_git_cannot_answer_for_is_still_a_released_tree() {
    let (dir, b1) = pool("layout-unanswered", &[], "", 0);
    std::fs::remove_file(common_of(&b1).join("worktrees/b1/HEAD")).unwrap();
    let before = std::fs::read(b1.join("specs/9001-x/tasks.md")).unwrap();
    let said = filed(&dir, &b1);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stderr.contains("is a pool tree no task holds"),
        "{}",
        said.stderr
    );
    assert_eq!(
        std::fs::read(b1.join("specs/9001-x/tasks.md")).unwrap(),
        before
    );
}

// 468 T36, RED FIRST: a filing started in a held tree whose hand-in released the tree while the filing's `make quick` ran (the hand-in
// set its box aside and put it back) is kept in a released tree - so its own end commits it and files it onto `staging`, as a filing
// made after the hand-in is, never left uncommitted there.
#[test]
fn a_filing_whose_tree_was_released_while_it_ran_files_onto_staging_at_its_end() {
    let (dir, root) = pool("held-then-released", &["T01"], "staged", 0);
    freed_while_quick_runs(&root);
    let said = filed(&dir, &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        head_subject(&root),
        "9001 T05 filed from the pool tree b1 after its hand-in (464 T147)"
    );
    assert!(
        dir.join("gate.log").exists(),
        "nothing was filed onto staging"
    );
}

// The same filing at `hand-in-base` `origin` (lane-74's fix-up r118): nothing would carry a filing from the released tree, so it is
// kept there uncommitted and said, exit 1.
#[test]
fn a_filing_whose_tree_was_released_while_it_ran_at_origin_is_kept_uncommitted_and_said() {
    let (dir, root) = pool("held-then-released-origin", &["T01"], "origin", 0);
    freed_while_quick_runs(&root);
    let said = filed(&dir, &root);
    assert_eq!(said.code, 1, "{}", said.stderr);
    let kept =
        said.stderr.contains("is kept in") && said.stderr.contains("hand-in-base is not staged");
    assert!(kept, "{}", said.stderr);
    assert!(!dir.join("gate.log").exists());
}

// `root`'s `make quick` frees its tree in the registry as a hand-in's release would, while the filing runs.
fn freed_while_quick_runs(root: &Path) {
    let free = serde_json::json!({"tree": root, "feature": "9001", "tasks": [], "since": "t"});
    let freed = pool_json(root, &[free]);
    let at = common_of(root).join("builder-pool.json");
    put(
        root,
        "early.sh",
        &format!("printf '%s' '{freed}' > '{}'\nexit 0\n", at.display()),
    );
}

// 477 T37, RED FIRST: a note folded into a task another pool tree holds, or whose hand-in waits on its landing, is marked late and
// says so - told, not refused; the tick keeps such a note open as a box of its own.
#[test]
fn a_note_folded_into_a_task_in_flight_is_marked_late_and_said() {
    let (_dir, b1) = pool("fold-in-flight", &["T03"], "staged", 0);
    let root = coordinator(&b1);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T03 open\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    let fold = |title: &str| {
        let env = [("TASK_FOLD_INTO", "T03")];
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let said = fold("a late find");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("T03 is in flight (b1 held T03)"),
        "{}",
        said.stdout
    );
    // the tree let go, its hand-in kept on its task branch: still in flight
    registry(&b1, &[]);
    let (code, _) = crate::git(&root, &["branch", "task/9001-T03"]);
    assert_eq!(code, Some(0));
    let said = fold("another");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("T03's hand-in "), "{}", said.stdout);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    let want = "- [ ] T03 open\n      folded in: a late find [late: b1 held T03]\n      folded in: another [late: T03's hand-in ";
    assert!(tasks.starts_with(want), "{tasks}");
    // its hand-in landed (the branch gone): a plain note
    crate::git(&root, &["branch", "-D", "task/9001-T03"]);
    let said = fold("a third");
    assert!(!said.stdout.contains("in flight"), "{}", said.stdout);
    // a holding tree whose directory is gone (no canonical path) is still read as holding it, by its path as written
    let gone = b1.with_file_name("b9");
    registry(
        &b1,
        &[serde_json::json!({"tree": gone, "feature": "9001", "tasks": ["T03"], "since": "t"})],
    );
    let said = fold("a fourth");
    assert!(
        said.stdout.contains("T03 is in flight (b9 held T03)"),
        "{}",
        said.stdout
    );
}

// 477 T26: a folded note started in a held tree whose hand-in released the tree while its `make quick` ran is filed onto `staging`
// at its end as a box is (lane-255's fix-up r301: the fold's own end reached no released tree).
#[test]
fn a_folded_note_whose_tree_was_released_while_it_ran_files_onto_staging_at_its_end() {
    let (dir, root) = pool("fold-then-released", &["T01"], "staged", 0);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T03 open\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    freed_while_quick_runs(&root);
    let gate = dir.join("gate").to_string_lossy().into_owned();
    let env = [("L7R_GATE_BIN", gate.as_str()), ("TASK_FOLD_INTO", "T03")];
    let said = super::super::cli_with(&words(&["9001"]), &root, "a late find", &env_of(&env));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        head_subject(&root),
        "9001 T03's folded note filed from the pool tree b1 after its hand-in (464 T147)"
    );
    assert!(
        dir.join("gate.log").exists(),
        "nothing was filed onto staging"
    );
}

// 477 T542: a filing goes onto `staging` at once from the coordinator's tree or a paperwork tree (490 T65) at `hand-in-base` `staged`
// alone - not off `staged`, not from a pool tree, not from a directory in no repository; `cli_kind_wrote` (`make task-add`'s own entry, its kind asked) names
// what a kept filing wrote, which the lane's `review::at_once` commits alone.
#[test]
fn a_filing_goes_onto_staging_at_once_from_the_coordinator_s_tree_at_staged_alone() {
    use super::super::coordinator::at_staged;
    let (_dir, b1) = pool("at-staged", &[], "staged", 0);
    assert!(at_staged(&coordinator(&b1)));
    assert!(!at_staged(&b1));
    // RED FIRST (490 T65): and from a paperwork dispatch's marked tree, whose filing stayed uncommitted there, so the close-out's
    // next make builder-brief, which reads `staging`, said `has no task T63` (490 T02's, 2026-12-18)
    let paper = tree(&coordinator(&b1), "paperwork-close-out");
    assert!(!at_staged(&paper));
    crate::paperwork_tree::mark(&paper, "close-out", "t").unwrap();
    assert!(at_staged(&paper));
    let nowhere = l7r_base::tempdir::TempDir::new("at-staged-nowhere");
    assert!(!at_staged(nowhere.path()));
    let (_dir, b1) = pool("at-origin", &[], "", 0);
    assert!(!at_staged(&coordinator(&b1)));
    // the CLI's own filing, its kind refused where none is given (the process names no TASK_KIND in a test)
    let (said, wrote) =
        super::super::cli_kind_wrote(&words(&["9001"]), &coordinator(&b1), "a finding");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(wrote.inserted.is_empty());
}

// The pool's log of `root` taken for 9001 `tasks` and never briefed: the session's own take of a close-out's tree (500 T06's practice).
fn taken_unbriefed(root: &Path, tasks: &str) {
    let tree = root.to_string_lossy();
    let take = serde_json::json!({"utc": "2026-12-21T04:48:31Z", "event": "take", "tree": tree, "detail": format!("9001 {tasks}")});
    put(&common_of(root), "builder-pool.log", &format!("{take}\n"));
}

// 500 T16: a filing in a tree held by a hold no builder was briefed in (light2 under 500 T08, 2026-12-21T05:48Z: 500 T04's
// close-out round T14 kept uncommitted there, its brief refused `has no task T14`) is committed and filed onto staging as a
// released tree's is; off `staged` refused in its own words, nothing written.
#[test]
fn an_unbriefed_hold_s_filing_is_committed_and_filed_onto_staging() {
    let (dir, root) = pool("unbriefed-staged", &["T08"], "staged", 0);
    taken_unbriefed(&root, "T08");
    let said = filed(&dir, &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        head_subject(&root),
        "9001 T05 filed from the pool tree b1, held by 9001 T08 with no builder briefed (500 T16)"
    );
    assert!(
        !dirty(&root).contains("specs/"),
        "the filing was left uncommitted"
    );
    assert!(
        dir.join("gate.log").exists(),
        "nothing was filed onto staging"
    );
    assert!(
        said.stdout
            .contains("T05 committed in the unbriefed held pool tree"),
        "{}",
        said.stdout
    );
    let (dir, root) = pool("unbriefed-origin", &["T08"], "", 0);
    taken_unbriefed(&root, "T08");
    let before = std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap();
    let said = filed(&dir, &root);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("is held by 9001 T08 with no builder briefed in it, so no hand-in carries it (500 T16), and hand-in-base is not staged"),
        "{}",
        said.stderr
    );
    assert_eq!(
        std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap(),
        before
    );
}
