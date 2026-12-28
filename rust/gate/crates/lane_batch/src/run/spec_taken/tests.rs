// A taking's readings on rows, lines and indexes held in memory, and its actors on a bare directory: there every git call fails,
// and the tests check what is written then.

use l7r_gate_core::ci::fixtures::{commit, git, held_repo};
use l7r_os::tempdir::TempDir;

use super::*;
use crate::lines::MODE;
use crate::run::fixup::tests::{lane, of, strings};

const PART: &str = "specs/open/features/461-x/archive/refuse.md";

#[test]
fn a_row_s_spec_files_are_its_tasks_md_and_archive_paths_alone() {
    let lane_50 = "first-pass push-checks: /specs/open/features/464-develop-to-main-tier/archive/tasks-done/039-T168-T168.md:3: task id T168 is taken (031-T168-T168";
    assert_eq!(
        named(lane_50),
        ["specs/open/features/464-develop-to-main-tier/archive/tasks-done/039-T168-T168.md"]
    );
    assert_eq!(
        named("first-pass spec-lint: specs/open/features/465-a/tasks.md:22: a box twice; specs/open/features/465-a/tasks.md:23 too"),
        ["specs/open/features/465-a/tasks.md"]
    );
    // a plan, a spec, a bare directory or a lock name no spec file the lane takes
    for row in [
        "first-pass plan-gate.sh: specs/open/features/465-a/plan.md: T11's stub",
        "first-pass specs/open/features/465-a/spec.md: no Approved line",
        "first-pass specs/open/features/465-a/archive/ is empty",
        "first-pass the clone's lock is held (pid 42)",
    ] {
        assert_eq!(named(row), Vec::<String>::new(), "{row}");
    }
}

#[test]
fn a_row_names_its_archive_part_s_counterpart_in_the_same_directory() {
    assert_eq!(
        named("first-pass push-checks: /specs/open/features/464-a/archive/tasks-done/039-T168-T168.md:3: task id T168 is taken (031-T168-T168.md:3) - file a task"),
        [
            "specs/open/features/464-a/archive/tasks-done/039-T168-T168.md",
            "specs/open/features/464-a/archive/tasks-done/031-T168-T168.md"
        ]
    );
    // a `tasks.md` row's parenthesis names no part
    assert_eq!(
        named("first-pass spec-lint: specs/open/features/465-a/tasks.md:22: task id T01 is taken (line 3)"),
        ["specs/open/features/465-a/tasks.md"]
    );
}

#[test]
fn a_struck_part_leaves_every_list_and_a_task_it_alone_filled() {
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

// A dropped part its feature's index does not list leaves the index unwritten and names no path; a feature with no index is passed.
#[test]
fn a_dropped_part_the_index_does_not_list_leaves_it_unwritten() {
    let dir = TempDir::new("lane-struck-unlisted");
    let rel = "specs/open/features/465-a/archive/index.json";
    let text = "{\"parts\": {\"tasks-done.md\": [\"b.md\"]}}";
    let at = dir.path().join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, text).unwrap();
    let a = "specs/open/features/465-a/archive/a.md".to_owned();
    let none = "specs/open/features/465-b/archive/a.md".to_owned();
    assert!(struck(dir.path(), &[a, none]).is_empty());
    assert_eq!(std::fs::read_to_string(dir.path().join(rel)).unwrap(), text);
}

#[test]
fn the_frozen_tip_is_a_snapshot_batch_s_last_cut_and_an_origin_batch_has_none() {
    let batch =
        |id: &str, d: &str| json!({"event": "batch", "batch": id, "mode": MODE, "snapshot": d});
    let cut = json!({"event": "snapshot", "batch": "lane-1", "snapshot": "d2"});
    let origin = json!({"event": "batch", "batch": "lane-8", "changes": []});
    let lines = [batch("lane-1", "d1"), batch("lane-2", "d9"), cut, origin];
    assert_eq!(frozen(&lines, "lane-1").as_deref(), Some("d2"));
    assert_eq!(frozen(&lines, "lane-2").as_deref(), Some("d9"));
    assert_eq!(frozen(&lines, "lane-8"), None);
    assert_eq!(frozen(&lines, "lane-9"), None);
}

#[test]
fn rows_read_where_the_repository_shows_no_ref_take_nothing() {
    let dir = TempDir::new("lane-spec-bare");
    let l = lane(dir.path());
    let rows = [format!("first-pass push-checks: /{PART}:3: T01 is taken")];
    // no batch line, then a snapshot's whose ref names nothing
    assert_eq!(took(&l, "lane-1", dir.path(), &rows), Ok(false));
    let fields = json!({"batch": "lane-1", "mode": MODE, "snapshot": "d1"});
    l.append("batch", &fields).unwrap();
    assert_ne!(took(&l, "lane-1", dir.path(), &rows), Ok(true));
    // a taking of no path: the tree reset, nothing taken
    let none = Taking {
        staging: "s1".to_owned(),
        paths: Vec::new(),
        out: Vec::new(),
        gone: Vec::new(),
    };
    assert_eq!(taken(&l, "lane-1", dir.path(), &none), Ok(false));
    assert!(of(dir.path(), TOOK).is_empty());
}

// Where the commit cannot be made, here for want of a repository, nothing is taken; one that is made writes its line.
#[test]
fn a_taking_whose_commit_fails_takes_nothing_and_one_made_writes_its_line() {
    let dir = TempDir::new("lane-spec-taken");
    let l = lane(dir.path());
    let index = dir
        .path()
        .join("specs/open/features/461-x/archive/index.json");
    std::fs::create_dir_all(index.parent().unwrap()).unwrap();
    let text = "{\"parts\": {\"t.md\": [\"a.md\", \"refuse.md\"]}}";
    std::fs::write(&index, text).unwrap();
    let tasks = "specs/open/features/461-x/tasks.md";
    let t = Taking {
        staging: "s1".to_owned(),
        paths: strings(&[PART, tasks]),
        out: strings(&[tasks]),
        gone: strings(&[PART]),
    };
    assert_eq!(taken(&l, "lane-1", dir.path(), &t), Ok(false));
    // the dropped part was struck from the index the commit would have held
    let left = std::fs::read_to_string(&index).unwrap();
    let left: Value = serde_json::from_str(&left).unwrap();
    assert_eq!(left, json!({"parts": {"t.md": ["a.md"]}}));
    assert!(of(dir.path(), TOOK).is_empty());
    let repo = held_repo("lane-spec-taken-made");
    let l = lane(repo.path());
    let first = git(repo.path(), &["rev-parse", "HEAD"]);
    commit(repo.path(), PART, "a part\n");
    let head = git(repo.path(), &["rev-parse", "HEAD"]);
    let made = Some((&t.staging, &t.paths));
    assert_eq!(ended(&l, "lane-1", repo.path(), made), Ok(true));
    let name = crate::run::snapshot_base::ref_of("lane-1");
    assert_eq!(git(repo.path(), &["rev-parse", &name]), head);
    // a ref git will not move takes nothing: the commit is off the tree, no second line written
    let lock = repo.path().join(".git").join(format!("{name}.lock"));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    assert_eq!(ended(&l, "lane-1", repo.path(), made), Ok(false));
    assert_eq!(git(repo.path(), &["rev-parse", "HEAD"]), first);
    let took = of(repo.path(), TOOK);
    assert_eq!(took.len(), 1);
    let line = &took[0];
    assert_eq!(line["staging"], "s1");
    assert_eq!(line["paths"], json!(t.paths));
}

// A prefix's refusal is no red of it only where the candidate fixed every row: a part the row names is otherwise there. A row that names no part is never fixed.
#[test]
fn a_prefix_s_rows_are_fixed_later_only_where_every_one_is() {
    let part =
        format!("first-pass push-checks: /{PART}:3: task id T01 is taken (030-T01-T01.md:3)");
    let later =
        |rows: &[&str], differs: bool| every_later(&strings(rows), &|p| differs && p == PART);
    assert!(later(&[&part], true));
    assert!(!later(&[&part], false));
    assert!(!later(&[&part, "the clone's lock is held"], true));
    assert!(!later(&[], true));
    // a batch that froze no snapshot has no later commit to look in
    let t = TempDir::new("lane-spec-later");
    assert!(!fixed_later(
        &lane(t.path()),
        "lane-1",
        t.path(),
        &strings(&[&part])
    ));
}

// Catches a path outside every feature taken as a spec file: only a feature's tasks.md and its archive are.
#[test]
fn a_path_outside_every_feature_is_no_spec_file() {
    assert!(!spec_file("rust/gate/src/lib.rs"));
    assert!(spec_file("specs/open/features/470-x/tasks.md"));
}

// A path ends at any of the characters a row closes one with, and a parenthesis naming a path elsewhere is no counterpart.
#[test]
fn a_path_ends_at_a_row_s_punctuation_and_its_counterpart_is_a_bare_name() {
    for end in [":3", "(line 3)", ")", "; and", " and", ""] {
        let row = format!("spec-lint: specs/open/features/465-a/tasks.md{end}");
        assert_eq!(named(&row), ["specs/open/features/465-a/tasks.md"], "{end}");
    }
    let row = "push-checks: specs/open/features/465-a/archive/a.md:3: taken (docs/b.md:3)";
    assert_eq!(named(row), ["specs/open/features/465-a/archive/a.md"]);
    for none in [
        "specs/open/features/465-a/archive/",
        "specs/open/features/465-a/archive/tasks-done/",
        "specs/open/features/465-a/x/tasks.md",
    ] {
        assert!(!spec_file(none), "{none}");
    }
}

#[test]
fn two_parts_dropped_of_one_index_name_it_once() {
    let dir = TempDir::new("lane-struck-two");
    let rel = "specs/open/features/465-a/archive/index.json";
    let at = dir.path().join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let text = "{\"parts\": {\"tasks-done.md\": [\"a.md\", \"b.md\", \"c.md\"]}}";
    std::fs::write(&at, text).unwrap();
    let dropped = ["a", "b"].map(|p| format!("specs/open/features/465-a/archive/{p}.md"));
    assert_eq!(struck(dir.path(), &dropped), [rel]);
    let left: Value = serde_json::from_str(&std::fs::read_to_string(&at).unwrap()).unwrap();
    assert_eq!(left, json!({"parts": {"tasks-done.md": ["c.md"]}}));
}
