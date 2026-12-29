// `make plan-delta` reads each file once a call - plan.md, the review record, tasks.md, request.md, spec.md, and every archived record,
// flat or in parts.

use karo_gate_core::ci::fixtures::plan_files;
use std::path::Path;

use serde_json::json;

use super::super::tests::{feature_at, git, repo, run};
use super::{files, held, makes, read, reads};

const PLAN: &str = concat!(
    "# plan\n\n### T05 (the bath)\n\n- **Approach**: one tub by the door.\n\n### T05 Approach (checklist part A)\n\n",
    "1. **The goal.** a bath\n",
    "6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.\n",
    "\n### T06 (the well)\n\n- **Approach**: one well by the kitchen.\n\n",
    "### T06 Approach (checklist part A)\n\n1. **The goal.** a well\n",
    "6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.\n"
);
const DONE: &str = "# plan done\n\n### T01 (the gate)\n\n- **Approach**: a gate.\n\n### T01 Approach (checklist part A)\n\n1. **The goal.** a gate\n";
const BOXES: &str = "# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 the well\n";
const TICKED: &str = "# Tasks done\n\n- [x] T01 the gate\n";

// A feature whose plan's two sections changed since a commit, a block its record judged now removed, and its archive flat.
fn changed(root: &Path) -> std::path::PathBuf {
    let review = json!({"blocks": {"### T04 (the shed)": {"sha256": "0", "verdict": "CLEAR", "text": "### T04 (the shed)\n"}}, "tasks": {}});
    let dir = feature_at(root, Some(PLAN), Some(&review), "375-x");
    karo_gate_core::ci::fixtures::task_files(&dir, BOXES);
    std::fs::write(dir.join("spec.md"), "# spec\n\n**FR-001** a bath.\n").unwrap();
    std::fs::write(dir.join("plan-done.md"), DONE).unwrap();
    std::fs::write(dir.join("tasks-done.md"), TICKED).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "plan"]);
    plan_files(
        &dir,
        PLAN.replace("one tub", "two tubs")
            .replace("one well", "two wells"),
    );
    dir
}

// Each file `make plan-delta` read through `once`, read once; plan-done's text among them.
fn read_once(root: &Path) {
    reads();
    let got = run(root, &["delta", "375"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("MODE 4"), "{}", got.stdout);
    let counted = reads();
    let archived = counted
        .keys()
        .any(|p| p.to_string_lossy().contains("plan-done"));
    assert!(archived, "{counted:?}");
    assert!(counted.values().all(|n| *n == 1), "{counted:?}");
}

#[test]
fn plan_delta_reads_each_file_once_flat_and_split() {
    let root = repo();
    let dir = changed(&root);
    read_once(&root);
    karo_records::features::archive::fold(&dir, true).unwrap();
    assert!(dir.join("archive").is_dir());
    read_once(&root);
}

#[test]
fn a_read_outside_a_hold_goes_to_disk_each_time_and_a_hold_ends_with_its_call() {
    let root = repo();
    let path = root.join("x.md");
    std::fs::write(&path, "one").unwrap();
    reads();
    assert_eq!(read(&path).as_deref(), Some("one"));
    assert_eq!(read(&path).as_deref(), Some("one"));
    assert_eq!(reads()[&path], 2);
    let inside = held(|| {
        let first = read(&path);
        std::fs::write(&path, "two").unwrap();
        (first, read(&path), read(&root.join("none.md")))
    });
    assert_eq!(
        inside,
        (Some("one".to_owned()), Some("one".to_owned()), None)
    );
    assert_eq!(reads()[&path], 1);
    assert_eq!(read(&path).as_deref(), Some("two"));
    let unwound = std::panic::catch_unwind(|| held(|| panic!("inside")));
    assert!(unwound.is_err());
    assert_eq!(read(&path).as_deref(), Some("two"));
    assert_eq!(reads()[&path], 2);
}

// Each file `make decide` read through `once`, read once; the archived tasks among them.
fn decided_once(root: &Path) {
    reads();
    let got = run(root, &["decide", "375", "T05"]);
    let (out, err) = (&got.stdout, &got.stderr);
    assert!(out.contains("MODE 4"), "{out}{err}");
    let counted = reads();
    let archived = counted
        .keys()
        .any(|p| p.to_string_lossy().contains("tasks-done"));
    assert!(archived, "{counted:?}");
    assert!(counted.values().all(|n| *n == 1), "{counted:?}");
}

// `make decide` reads each file once a call - plan.md, tasks.md, request.md, the review record and the archived tasks, flat or in
// parts - though several of its rules ask for the same ones.
#[test]
fn decide_reads_each_file_once_flat_and_split() {
    let root = repo();
    let dir = changed(&root);
    decided_once(&root);
    karo_records::features::archive::fold(&dir, true).unwrap();
    assert!(dir.join("archive").is_dir());
    decided_once(&root);
}

// Catches the standalone tasks' files listed and parsed again for each block judged, and the texts, the boxes and the record made of them.
// Outside a hold each is made anew, so that a call which writes reads what stands.
#[test]
fn what_is_made_of_the_task_files_is_made_once_a_call() {
    let root = repo();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for id in ["S2", "S3", "S4"] {
        let text = format!("---\nid: {id}\ntitle: {id}'s bath\ntype: Lane\nkind: local/tooling\nrule: none: a bath alone\n---\n\n### {id} ({id}'s bath)\n\n- **Approach**: the bath moves.\n\n### {id} Approach (checklist part A)\n\n1. **The goal.** a bath\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2, S3, S4: filed"]);
    for verb in [
        &["delta", "standalone"][..],
        &["decide", "standalone", "S2"],
    ] {
        makes();
        let got = run(&root, verb);
        assert!(got.stdout.contains("MODE 4"), "{}", got.stderr);
        let made = makes();
        for what in ["task files", "task boxes", "plan.md", "tasks.md"] {
            assert_eq!(made.get(what), Some(&1), "{verb:?}: {what} in {made:?}");
        }
        assert!(made.values().all(|n| *n == 1), "{verb:?}: {made:?}");
    }
    assert_eq!((files(&home).len(), files(&home).len()), (3, 3));
    assert_eq!(makes()["task files"], 2);
}

// Would catch an open task's section passed over where its feature has no plan.md (S2094): `make plan-section`, `make decide` and every
// other reader of the plan's text took the task for having none. The plan stage the feature owes is still said, by `plan_bytes`.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn a_task_s_section_is_read_from_its_own_file_where_the_feature_has_no_plan() {
    let root = repo();
    let dir = root.join("specs/open/features/380-x");
    let plan = dir.join("plan.md");
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!((read(&plan), super::plan_bytes(&dir)), (None, None));
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    let own = "---\nid: F380.T05\ntitle: the bath\ntype: Lane\n---\n\n### T05 (the bath)\n\n- **Approach**: one tub by the door.\n";
    std::fs::write(dir.join("tasks/F380.T05.md"), own).unwrap();
    assert!(super::sections(&dir)["T05"].contains("one tub by the door"));
    let got = run(&root, &["section", "380", "T05"]);
    assert!(got.stdout.contains("one tub by the door"), "{}", got.stderr);
    assert_eq!(super::plan_bytes(&dir), None);
    std::fs::write(&plan, "# plan\n").unwrap();
    let whole = String::from_utf8(super::plan_bytes(&dir).unwrap()).unwrap();
    assert!(whole.starts_with("# plan\n") && whole.contains("one tub by the door"));
}
