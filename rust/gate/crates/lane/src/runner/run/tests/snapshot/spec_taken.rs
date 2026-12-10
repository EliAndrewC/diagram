//! A SNAPSHOT'S SPEC OR ARCHIVE DEFECT THE SESSION FIXED ON `staging` (465 T11): batch lane-50 froze develop at 3b5b56ba21, and
//! its attempt 5's first pass refused `push-checks: .../archive/tasks-done/039-T168-T168.md:3: task id T168 is taken` - a duplicate
//! archive part the session removed from `staging` at about 05:15Z 2026-12-01, after the snapshot was cut. A row naming no change
//! stopped the runner, and every resume ran the same frozen snapshot, so the batch could never pass. Such a row's spec files are
//! taken from `staging`'s tip onto the candidate and the attempt runs again; a row `staging` has not fixed still stops it.

use super::*;
use crate::runner::run::spec_taken::{named, TOOK};

/// The first pass's refusal of a duplicate archive part, as lane-50's attempt 5 printed it.
const ROW: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  push-checks: /specs/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> TITLE=...`, which takes the next free id
";

const PART: &str = "specs/461-x/archive/refuse.md";

impl World {
    /// The session's fix on `staging` alone, after the snapshot: `file` removed in one commit there, `develop` left where it stood.
    fn removed_on_staging(&self, file: &str) -> String {
        let tree = self.dir.path().join("fix-on-staging");
        let tip = git(&self.clone, &["rev-parse", "refs/heads/staging"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        git(&tree, &["rm", "-q", file]);
        git(&tree, &["commit", "-qm", "the duplicate part removed"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        git(&self.clone, &["update-ref", "refs/heads/staging", &sha]);
        sha
    }

    /// Whether `origin/main`, fetched, holds `file`.
    fn main_has(&self, file: &str) -> bool {
        git(&self.clone, &["fetch", "-q", "origin"]);
        l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&self.clone)
                .args(["cat-file", "-e", &format!("origin/main:{file}")]),
        )
        .unwrap()
        .status
        .success()
    }
}

#[test]
fn a_spec_row_staging_fixed_after_the_snapshot_is_taken_from_staging_and_the_batch_lands() {
    let w = world("lane-spec-taken");
    w.staged();
    w.filing(PART, ROW);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let fixed = w.removed_on_staging(PART);
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let lines = w.lane();
    let took = lines.iter().find(|x| x["event"] == TOOK).unwrap();
    assert_eq!(
        (&took["paths"], &took["staging"]),
        (&json!([PART]), &json!(fixed))
    );
    let runs = lines.iter().filter(|x| x["event"] == "run").count();
    assert_eq!(runs, 2);
    let landed = lines.iter().rfind(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([one]));
    assert!(!w.main_has(PART));
    assert!(w.main_has("a.txt"));
    assert!(lines.iter().all(|x| x["event"] != "eject"));
}

#[test]
fn a_spec_row_staging_has_not_fixed_ends_the_batch_nothing_taken() {
    let w = world("lane-spec-not-fixed");
    w.staged();
    w.filing(PART, ROW);
    w.on_develop("T01", "a.txt", "a\n");
    // a row on the session's filing ends the batch, to re-form on develop's next snapshot (468 T11, `unowned`)
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert!(w.owed().last().unwrap().contains("develop's next snapshot"));
    assert!(w.lane().iter().all(|x| x["event"] != TOOK));
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}

#[test]
fn a_row_s_spec_files_are_its_tasks_md_and_archive_paths_alone() {
    let lane_50 = "first-pass push-checks: /specs/464-develop-to-main-tier/archive/tasks-done/039-T168-T168.md:3: task id T168 is taken (031-T168-T168";
    assert_eq!(
        named(lane_50),
        ["specs/464-develop-to-main-tier/archive/tasks-done/039-T168-T168.md"]
    );
    assert_eq!(
        named("first-pass spec-lint: specs/465-a/tasks.md:22: a box twice; specs/465-a/tasks.md:23 too"),
        ["specs/465-a/tasks.md"]
    );
    // a part tasks.md rolled over into (477 T330) is taken as tasks.md is, no counterpart read after it
    assert_eq!(
        named(
            "first-pass spec-lint: specs/465-a/tasks/01-t01-to-t09.md:4: a box twice (02-t10.md)"
        ),
        ["specs/465-a/tasks/01-t01-to-t09.md"]
    );
    // a plan, a spec, a bare directory or a lock name no spec file the lane takes
    for row in [
        "first-pass plan-gate.sh: specs/465-a/plan.md: T11's stub",
        "first-pass specs/465-a/spec.md: no Approved line",
        "first-pass specs/465-a/archive/ is empty",
        "first-pass the clone's lock is held (pid 42)",
    ] {
        assert_eq!(named(row), Vec::<String>::new(), "{row}");
    }
}

#[test]
fn a_taking_whose_commit_fails_an_origin_batch_or_a_tree_off_the_batch_s_ref_takes_nothing() {
    use crate::runner::run::spec_taken::took;
    let w = world("lane-spec-no-commit");
    w.staged();
    w.filing(PART, ROW);
    w.on_develop("T01", "a.txt", "a\n");
    w.removed_on_staging(PART);
    // a commit the lane's tree cannot make (a hook refusing it): nothing taken, the runner stops as before
    put(&w.common, "hooks/pre-commit", "#!/bin/sh\nexit 1\n");
    let hook = w.common.join("hooks/pre-commit");
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert!(w
        .lane()
        .iter()
        .any(|x| x["event"] == crate::runner::run::unowned::EVENT));
    assert!(w.lane().iter().all(|x| x["event"] != TOOK));
    std::fs::remove_file(&hook).unwrap();
    let rows = [format!(
        "first-pass push-checks: /{PART}:3: task id T01 is taken"
    )];
    let l = lane_of(&w);
    // a tree not at the batch's ref (a bisection's prefix): the clone stands at main
    assert_eq!(took(&l, "lane-1", &w.clone, &rows), Ok(false));
    // a batch the log has no snapshot line for (an `origin` batch, or none)
    assert_eq!(took(&l, "lane-9", &w.clone, &rows), Ok(false));
    let line =
        json!({"utc": "2026-12-01T00:00:00Z", "event": "batch", "batch": "lane-8", "changes": []});
    let log = l7r_shared::lane_log::write::path(&w.common);
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    assert_eq!(took(&l, "lane-8", &w.clone, &rows), Ok(false));
    // a row naming no spec file
    assert_eq!(
        took(&l, "lane-1", &w.clone, &["first-pass a lock".to_owned()]),
        Ok(false)
    );
}

/// The taking asked directly of a tree at the batch's ref (r93: these roads were reached by no test): no `staging` takes nothing;
/// a `staging` that does not hold the frozen tip takes nothing; one that holds it, with the row's `tasks.md` changed and its part
/// removed there, takes both - the `tasks.md` checked out, the part removed - in one commit, the ref moved.
#[test]
fn a_taking_needs_a_staging_holding_the_frozen_tip_and_takes_a_changed_tasks_md_by_checkout() {
    use crate::runner::run::snapshot::{red::ref_of, MODE};
    use crate::runner::run::spec_taken::took;
    const TASKS: &str = "specs/461-x/tasks.md";
    let w = world("lane-spec-direct");
    w.staged();
    w.filing(PART, ROW);
    w.filing(TASKS, "- [ ] T01 one\n- [ ] T01 one\n");
    let d = w.on_develop("T01", "a.txt", "a\n");
    let line = json!({"utc": "2026-12-01T00:00:00Z", "event": "batch", "batch": "lane-7", "mode": MODE, "snapshot": d, "changes": []});
    let log = l7r_shared::lane_log::write::path(&w.common);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    git(&w.clone, &["update-ref", &ref_of("lane-7"), &d]);
    let tree = w.dir.path().join("lane-tree");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &d]);
    let rows = [format!(
        "first-pass push-checks: /{PART}:3: task id T01 is taken; spec-lint: {TASKS}:2: a box twice"
    )];
    let l = lane_of(&w);
    // no staging
    git(&w.clone, &["update-ref", "-d", "refs/heads/staging"]);
    assert_eq!(took(&l, "lane-7", &tree, &rows), Ok(false));
    // a staging that does not hold the frozen tip
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &main]);
    assert_eq!(took(&l, "lane-7", &tree, &rows), Ok(false));
    // the session's fix on staging: the part removed, the tasks.md mended
    git(&w.clone, &["update-ref", "refs/heads/staging", &d]);
    w.removed_on_staging(PART);
    let fix = w.dir.path().join("fix-on-staging");
    put(&fix, TASKS, "- [ ] T01 one\n");
    git(&fix, &["commit", "-qam", "the box once"]);
    let s = git(&fix, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &s]);
    assert_eq!(took(&l, "lane-7", &tree, &rows), Ok(true));
    let head = git(&tree, &["rev-parse", "HEAD"]);
    assert_eq!(git(&w.clone, &["rev-parse", &ref_of("lane-7")]), head);
    assert_eq!(
        std::fs::read_to_string(tree.join(TASKS)).unwrap(),
        "- [ ] T01 one\n"
    );
    assert!(!tree.join(PART).exists());
    let lines = w.lane();
    let took_line = lines.iter().rfind(|x| x["event"] == TOOK).unwrap();
    assert_eq!(took_line["paths"], json!([PART, TASKS]));
}

/// lane-53's finding f89: at staging 12af4f846e, `archive/tasks-done/` added 036-T71-T71.md and 037-T130-T130.md (f2d3f96d8b) for tasks
/// the snapshot leaves open, and the scope - the part's whole directory - took them onto the candidate. Only the parts the row names
/// that staging dropped or rewrote are taken, never one it added, and the feature's index is made to name what the tree holds.
#[test]
fn a_taking_takes_only_the_row_s_parts_staging_dropped_or_rewrote_never_a_part_it_added_and_mends_the_index(
) {
    const INDEX: &str = "specs/461-x/archive/index.json";
    const ADDED: &str = "specs/461-x/archive/036-T71-T71.md";
    const OTHER: &str = "specs/461-x/archive/030-T01-T01.md";
    let index = |parts: &[&str]| {
        serde_json::to_string_pretty(
            &json!({"parts": {"tasks-done.md": parts}, "tasks": {"tasks-done.md": {"T01": parts}}}),
        )
        .unwrap()
            + "\n"
    };
    let w = world("lane-spec-taken-scope");
    w.staged();
    w.filing(OTHER, "- [x] T01 one\n");
    w.filing(INDEX, &index(&["030-T01-T01.md", "refuse.md"]));
    w.filing(PART, ROW);
    let one = w.on_develop("T01", "a.txt", "a\n");
    w.removed_on_staging(PART);
    // a tick on staging after the snapshot: a part of a task the snapshot leaves open, and the index naming it
    let tree = w.dir.path().join("fix-on-staging");
    put(&tree, ADDED, "- [x] T71 seventy-one\n");
    put(&tree, INDEX, &index(&["030-T01-T01.md", "036-T71-T71.md"]));
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "461 T71 ticked"]);
    let s = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &s]);
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.owed());
    let lines = w.lane();
    let took = lines.iter().find(|x| x["event"] == TOOK).unwrap();
    assert_eq!(took["paths"], json!([PART, INDEX]));
    let landed = lines.iter().rfind(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([one]));
    assert!(!w.main_has(PART));
    assert!(!w.main_has(ADDED));
    assert!(w.main_has(OTHER));
    assert_eq!(w.origin_holds(INDEX), index(&["030-T01-T01.md"]).trim_end());
}

#[test]
fn a_row_names_its_archive_part_s_counterpart_in_the_same_directory() {
    assert_eq!(
        named("first-pass push-checks: /specs/464-a/archive/tasks-done/039-T168-T168.md:3: task id T168 is taken (031-T168-T168.md:3) - file a task"),
        [
            "specs/464-a/archive/tasks-done/039-T168-T168.md",
            "specs/464-a/archive/tasks-done/031-T168-T168.md"
        ]
    );
    // a `tasks.md` row's parenthesis names no part
    assert_eq!(
        named("first-pass spec-lint: specs/465-a/tasks.md:22: task id T01 is taken (line 3)"),
        ["specs/465-a/tasks.md"]
    );
}

#[test]
fn a_struck_part_leaves_every_list_and_a_task_it_alone_filled() {
    use crate::runner::run::spec_taken::strike;
    let mut index = json!({"parts": {"tasks-done.md": ["a.md", "b.md"], "plan-done.md": []}, "tasks": {"tasks-done.md": {"T01": ["a.md"], "T02": ["a.md", "b.md"]}}, "bound": 65536});
    let mut changed = false;
    strike(&mut index, "a.md", &mut changed);
    assert!(changed);
    assert_eq!(
        index,
        json!({"parts": {"tasks-done.md": ["b.md"], "plan-done.md": []}, "tasks": {"tasks-done.md": {"T02": ["b.md"]}}, "bound": 65536})
    );
    let mut again = false;
    strike(&mut index, "a.md", &mut again);
    assert!(!again);
}

/// A dropped part its feature's index does not list leaves the index unwritten and names no path; a feature with no index is passed.
#[test]
fn a_dropped_part_the_index_does_not_list_leaves_it_unwritten() {
    use crate::runner::run::spec_taken::struck;
    let dir = scratch("lane-struck-unlisted");
    let rel = "specs/465-a/archive/index.json";
    let text = "{\"parts\": {\"tasks-done.md\": [\"b.md\"]}}";
    put(dir.path(), rel, text);
    let a = "specs/465-a/archive/a.md".to_owned();
    let none = "specs/465-b/archive/a.md".to_owned();
    assert!(struck(dir.path(), &[&a, &none]).is_empty());
    assert_eq!(std::fs::read_to_string(dir.path().join(rel)).unwrap(), text);
}
