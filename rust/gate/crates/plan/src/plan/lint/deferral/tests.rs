// The deferral's form, each refused form and each passing one.

use std::path::Path;

use super::{boxes, class_unlabeled, closed, unformed, Boxes};
use crate::checks::scratch;

const TASKS: &str = "# Tasks\n\n- [ ] T123 open one\n- [ ] T124 open two\n- [x] T120 ticked\n- [ ] T22 the close\n- [ ] T32 a\n- [ ] T33 b\n- [ ] T34 c\n";
const DONE: &str = "# Done\n\n- [x] T110 archived\n";

fn fixture() -> (l7r_os::tempdir::TempDir, std::rc::Rc<Boxes>) {
    let dir = scratch("deferral");
    std::fs::write(dir.join("tasks.md"), TASKS).unwrap();
    std::fs::write(dir.join("tasks-done.md"), DONE).unwrap();
    let b = boxes(&dir);
    (dir, b)
}

// A section whose found-and-left answer is `found`.
fn sec(found: &str) -> String {
    format!("### T17 Approach (checklist part A)\n\n12. **Before any fix.** n/a.\n\n**Found and left?** {found}\n\n**Performance work?** no\n")
}

fn words(found: &[((usize, usize), String)]) -> Vec<String> {
    found.iter().map(|(_, w)| w.clone()).collect()
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn the_boxes_are_read_from_both_task_files() {
    let (_dir, b) = fixture();
    for id in ["T123", "T124", "T120", "T110"] {
        assert!(b.filed.contains(id), "{id}");
    }
    assert!(b.open.contains("T123") && !b.open.contains("T120") && !b.open.contains("T110"));
    let none = boxes(Path::new("/nonexistent-t17"));
    assert!(none.filed.is_empty());
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed and PLAN_LINTED_BEFORE_REVIEW.deferral_open.
#[test]
fn a_formed_deferral_none_and_a_fixed_item_pass() {
    let (_dir, b) = fixture();
    for found in [
        "none",
        "none - the two readers first found here were fixed in T05.",
        "<none - or each item with its visible effect or the research finding it breaks; an item with neither is not a defect and is not filed>",
        "- The wells stage draws a well in a road. Not fixed here: it is in the wells stage, outside this task's files. Filed as T123; lands before T124.",
        "\n- The wells stage draws a well in a road. Not fixed here because the stage is outside T17's files; filed as `T123`, which lands before T124 and T22.",
        "- A comment in the reader was stale; fixed here.",
        "- T17's own, fixed here before its tick: the `docs/guards.md` row.",
        "`dist()` calls a software `hypot`: not a defect (no output is wrong) and moot under the rebuild.",
    ] {
        let s = sec(found);
        assert_eq!(words(&unformed(&s, &b)), Vec::<String>::new(), "{found}");
        assert_eq!(words(&closed(&s, &b)), Vec::<String>::new(), "{found}");
    }
    let template = crate::plan::template::TEMPLATE.replace("{T}", "T17");
    assert!(unformed(&template, &b).is_empty() && class_unlabeled(&template).is_empty());
    assert!(unformed("no found-and-left here\n", &b).is_empty());
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn a_deferral_missing_its_reason_id_or_order_is_refused_naming_what_it_lacks() {
    let (_dir, b) = fixture();
    for (found, lacks) in [
        (
            "- The wells break. Not fixed here: outside the files. Lands before T124.",
            "no task id",
        ),
        ("- The wells break. Filed as T123; lands before T124.", "no reason"),
        (
            "- The wells break. Not fixed here: outside the files. Filed as T123.",
            "no order",
        ),
        ("- The wells break.", "no reason, no task id, no order"),
        (
            "- The wells break; fixed before its landing.",
            "no reason, no task id, no order",
        ),
        (
            "- The wells break before this task's tick.",
            "no reason, no task id, no order",
        ),
        (
            "- The wells stage is mended by the session before T17 lands.",
            "no reason, no task id, no order",
        ),
        (
            "- The wells break; fixed in this task.",
            "no reason, no task id, no order",
        ),
        (
            "- The wells read as ponds: no wrong outcome of this task.",
            "no reason, no task id, no order",
        ),
        (
            "- `POLL_CHECK_S` goes into D14's knob table with T22, which lands before the close (T22 is the close).",
            "no reason, no task id, no order",
        ),
        (
            "- The wells break. Not fixed here: outside the files. Filed as T999; lands before T124.",
            "T999 is filed in no tasks.md or tasks-done.md",
        ),
        (
            "- The wells break. Not fixed here: outside the files. Filed as T123; lands before T998.",
            "T998 is filed in no tasks.md or tasks-done.md",
        ),
        (
            "- The wells break. Not fixed here: outside the files. Filed as T123; lands before T123.",
            "orders nothing: it lands before its own id T123",
        ),
        (
            "- The wells break. Not fixed here: outside the files, filed as T123 (lands before T124). A comment was stale and is not fixed here either.",
            "",
        ),
    ] {
        let s = sec(found);
        let got = words(&unformed(&s, &b));
        if lacks.is_empty() {
            assert!(got.is_empty(), "{found}: {got:?}");
            continue;
        }
        assert_eq!(got.len(), 1, "{found}: {got:?}");
        assert!(got[0].contains(lacks), "{found}: {got:?}");
        assert!(got[0].contains("The wells") || got[0].contains("POLL_CHECK_S"), "{got:?}");
    }
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn a_bare_not_fixed_here_is_neither_a_fix_nor_a_reason() {
    let (_dir, b) = fixture();
    let s = sec("- The wells break. Not fixed here. Filed as T123; lands before T124.");
    assert!(words(&unformed(&s, &b))[0].contains("no reason"));
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn each_item_of_a_list_is_judged_alone_and_placed_by_its_offset() {
    let (_dir, b) = fixture();
    let ok =
        "- The wells break. Not fixed here: outside the files. Filed as T123; lands before T124.";
    let bad = "- The roads break. Filed as T123.";
    let s = sec(&format!(
        "\n{ok}\n{bad}\n  its second line.\n- T17's own, fixed here."
    ));
    let got = unformed(&s, &b);
    assert_eq!(got.len(), 1, "{got:?}");
    let ((a, z), text) = &got[0];
    assert_eq!(
        &s[*a..*z],
        "- The roads break. Filed as T123.\n  its second line."
    );
    assert!(text.contains("no reason, no order"), "{text}");
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_open.
#[test]
fn a_deferral_to_a_task_no_longer_open_is_refused_at_the_decision_alone() {
    let (_dir, b) = fixture();
    for (found, id) in [
        ("- The wells break. Not fixed here: outside the files. Filed as T120; lands before T124.", "T120"),
        ("- The wells break. Not fixed here: outside the files. Filed as T110; lands before T124.", "T110"),
        ("- The wells break. Not fixed here: outside the files. Filed as T123; lands before T120.", "T120"),
        ("- The wells break. Not fixed here: outside the files. Filed as T123; lands before T124, T22 and T110.", "T110"),
    ] {
        let s = sec(found);
        assert!(unformed(&s, &b).is_empty(), "{found}");
        let got = words(&closed(&s, &b));
        assert_eq!(got.len(), 1, "{found}: {got:?}");
        assert!(got[0].contains(&format!("{id} is not an open task")), "{got:?}");
    }
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn the_real_t14_blocks_deferrals_pass_and_its_unfixed_item_and_t16s_are_refused() {
    let (_dir, b) = fixture();
    let t14 = "\n- T14's own, written before its tick (the session wrote them, 2026-11-20): the `docs/guards.md` row, the `STATIC_RUNS_A_TASK` row of its knob\n  table (D14), the `rust/guard/CLAUDE.md` mention.\n- The guard crate's tests read the process's environment: with `L7R_FEATURE_DIRECTORY` exported (a page session exports it), 17 to\n  20 tests of other guards fail, measured 2026-11-20 (`make rust-test CRATE=rust/guard FRESH=1` with it exported).\n  Not fixed here: it is in six other guards' tests, outside T14's files. How every instance was found: the crate's whole test run under\n  the export. Filed as T32; lands before T22 (SC-005 is measured on work that runs these tests).\n- `guard_file_hooks` refused this builder's `sed -i` on a guard file but let a Python heredoc write the same files. Not fixed here: `guard_file_hooks` is outside T14's files. Filed as T33; lands\n  before T22.\n- No make target formats one file. Not fixed here (a Makefile change, outside T14's files). Filed as T34; lands before T22.";
    let s = sec(t14).replace("T17", "T14");
    let got = words(&unformed(&s, &b));
    assert!(got.len() == 1 && got[0].contains("T14's own"), "{got:?}");
    assert!(closed(&s, &b).is_empty());
    assert!(class_unlabeled(&s).is_empty(), "{:?}", class_unlabeled(&s));
    let t16 = sec("\n- `POLL_CHECK_S` goes into D14's knob table with T22, which lands before the close (T22 is the close).");
    assert_eq!(unformed(&t16, &b).len(), 1);
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.class_fix_shown.
#[test]
fn a_class_fix_carries_its_labeled_line() {
    for (text, refused) in [
        (sec("- Each of the tests slept; fixed here."), false),
        (sec("- Each of the six guards slept; fixed here."), true),
        (sec("- Each of the copies drifted; fixed here."), true),
        (
            "### T17 Approach\n\n12. **Before any fix.** Each of the steps reads the variable.\n\n**Found and left?** none\n".to_owned(),
            false,
        ),
        (sec("- Every writer of the log dropped its newline; fixed here."), true),
        (
            sec("- Every writer of the log dropped its newline; fixed here (observed 2026-11-20, method: a grep for the log's writers)."),
            false,
        ),
        (
            sec("- All the readers of the stamp skip it; fixed here, measured 2026-11-20 (`make rust-test`, the readers' tests)."),
            false,
        ),
        (
            "### T17 Approach\n\n12. **Before any fix.** Each of the guards reads the variable; each now takes it as an argument.\n\n**Found and left?** none\n".to_owned(),
            true,
        ),
        (
            "### T17 Approach\n\n12. **Before any fix.** Each of the guards reads the variable (observed 2026-11-20, method: a grep of `rust/guard`).\n\n**Found and left?** none\n".to_owned(),
            false,
        ),
        (
            "### T17 Approach\n\n12. **Before any fix.** n/a - every writer is named in item 9.\n\n**Found and left?** none\n".to_owned(),
            true,
        ),
        (
            "### T17 Approach\n\n9. **Done.** Every file of the crate is covered.\n12. **Before any fix.** n/a.\n\n**Found and left?** none\n".to_owned(),
            false,
        ),
    ] {
        let got = class_unlabeled(&text);
        assert_eq!(!got.is_empty(), refused, "{text}: {got:?}");
    }
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.class_fix_shown.
#[test]
fn an_item_12_ends_at_an_html_comment() {
    // the archive marker a tick leaves on the section's tail is no part of the item
    let text = "### T17 Approach\n\n12. **Before any fix.** Every writer is named.\n\n<!-- plan-archive: T58 to T58 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->\n";
    let got = class_unlabeled(text);
    let shown = got.first().map_or("", |(_, t)| t);
    assert!(shown.ends_with("Every writer is named."), "{got:?}");
}

// A feature past its cap files its follow-ups in a successor: `Filed as 489 T16` names that feature's box, read from its own directory
// beside this one; its own number written out is its own box; a moved task's old id reads through the task map, and a closed feature's
// tasks are read no more.
// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed and PLAN_LINTED_BEFORE_REVIEW.deferral_open.
#[test]
fn a_deferral_filed_in_a_successor_feature_is_read_from_its_tasks() {
    // the flat layout, the new one, and a tree with one half moved
    for (own, next, shut) in [
        ("", "", ""),
        ("open/features", "open/features", "closed/features"),
        ("", "open/features", "closed/features"),
    ] {
        read_from_its_tasks(own, next, shut);
    }
}

// The case above, each feature standing in its folder under `specs/`.
fn read_from_its_tasks(own: &str, next: &str, shut: &str) {
    let root = scratch("deferral-successor");
    let specs = root.join("specs");
    let own = specs.join(own).join("477-capped");
    let next = specs.join(next).join("489-followups");
    let shut = specs.join(shut).join("476-closed");
    for (dir, tasks) in [
        (&own, "- [ ] T750 the close\n- [x] T700 ticked\n"),
        (
            &next,
            "- [ ] T16 open there\n- [x] T15 ticked there\n- [ ] T07 moved in\n",
        ),
        (&shut, "- [ ] T5 left open, never read\n"),
    ] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    }
    std::fs::write(
        shut.join("spec.md"),
        "# 476\n\n**Status**: Done - closed into 489\n",
    )
    .unwrap();
    std::fs::write(
        specs.join("task-map.tsv"),
        "476 T241\t489 T07\t2026-12-16\n",
    )
    .unwrap();
    let b = boxes(&own);
    let ours = boxes(&next);
    let why = "- The pause leaks. Not fixed here: outside the files.";
    for (found, by, shut) in [
        ("Filed as 489 T16; lands before T750.", &b, 0),
        ("Filed as `489 T16`; lands before 477 T750.", &b, 0),
        ("Filed as T750; lands before 489 T16.", &b, 0),
        (
            "Filed as 477 T750; lands before T700, 489 T16 and `489  T16`.",
            &b,
            1,
        ),
        ("Filed as 476 T241; lands before T750.", &b, 0),
        ("Filed as T16; lands before 476 T241.", &ours, 0),
    ] {
        let s = sec(&format!("{why} {found}"));
        let got = words(&unformed(&s, by));
        assert!(got.is_empty(), "{found}: {got:?}");
        assert_eq!(closed(&s, by).len(), shut, "{found}");
    }
    for (found, says) in [
        (
            "Filed as 489 T99; lands before T750.",
            "489 T99 is filed in no tasks.md",
        ),
        (
            "Filed as 500 T16; lands before T750.",
            "500 T16 is filed in no tasks.md",
        ),
        (
            "Filed as 476 T5; lands before T750.",
            "476 T5 is in a closed feature, moved by no line",
        ),
        (
            "Filed as 489 T16; lands before 489 T16.",
            "orders nothing: it lands before its own id 489 T16",
        ),
        (
            "Filed as 477 T750; lands before T750.",
            "orders nothing: it lands before its own id T750",
        ),
        (
            "Filed as 476 T241; lands before T07.",
            "orders nothing: it lands before its own id T07",
        ),
    ] {
        let by = if found.contains("T07") { &ours } else { &b };
        let got = words(&unformed(&sec(&format!("{why} {found}")), by));
        assert!(got.len() == 1 && got[0].contains(says), "{found}: {got:?}");
    }
    let got = words(&closed(
        &sec(&format!("{why} Filed as 489 T15; lands before T750.")),
        &b,
    ));
    let want = "489 T15 is not an open task";
    assert!(got.len() == 1 && got[0].contains(want), "{got:?}");
}

// A feature in the closed folder is closed whatever its Status line says, and a number two directories carry is refused as that.
// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn a_deferral_to_the_closed_folder_or_a_shared_number_is_refused() {
    let root = scratch("deferral-folders");
    let own = root.join("specs/open/features/477-capped");
    for d in [
        "open/features/477-capped",
        "closed/features/476-shut",
        "196-a",
        "open/features/196-b",
    ] {
        let dir = root.join("specs").join(d);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tasks.md"), "- [ ] T5 a\n- [ ] T6 b\n").unwrap();
    }
    let b = boxes(&own);
    for (id, says) in [
        ("476 T5", "476 T5 is in a closed feature"),
        (
            "196 T5",
            "196 T5 has a feature number that more than one directory carries",
        ),
    ] {
        let s = sec(&format!(
            "- The pause leaks. Not fixed here: outside the files. Filed as {id}; lands before T6."
        ));
        let got = words(&unformed(&s, &b));
        assert!(got.len() == 1 && got[0].contains(says), "{id}: {got:?}");
    }
}

// A standalone task is found by its id alone from a feature's plan, and a feature's task by its number from a standalone task's section;
// one finished or filed nowhere is refused as a feature's is.
// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn a_deferral_to_a_standalone_task_and_from_one_is_read() {
    let dir = scratch("deferral-standalone");
    let put = |rel: &str, text: &str| {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    let own = |id: &str| format!("---\nid: {id}\ntitle: own\n---\n");
    put("specs/498-x/tasks.md", "- [ ] T1 one\n");
    put("specs/open/standalone-tasks/S2.md", &own("S2"));
    put("specs/closed/standalone-tasks/S3.md", &own("S3"));
    let feature = boxes(&dir.join("specs/498-x"));
    let state = |b: &Boxes, id: &str| b.state(&b.canon(id));
    assert_eq!(state(&feature, "S2"), Ok(true));
    assert_eq!(state(&feature, "S3"), Ok(false));
    assert!(state(&feature, "S4").is_err());
    let home = boxes(&dir.join("specs/open/standalone-tasks"));
    assert_eq!(state(&home, "S2"), Ok(true));
    assert_eq!(state(&home, "498 T1"), Ok(true));
    assert!(state(&home, "497 T1").is_err());
}

// Catches a filed task called unfiled once it became a standalone one: its old id read as a task of no feature.
// Asserts PLAN_LINTED_BEFORE_REVIEW.deferral_formed.
#[test]
fn a_deferral_filed_as_a_task_now_standalone_is_read_from_its_file() {
    let root = scratch("deferral-standalone");
    let (own, alone) = (
        root.join("specs/477-capped"),
        root.join("specs/open/standalone-tasks"),
    );
    for d in [&own, &alone] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(own.join("tasks.md"), "- [ ] T750 the close\n").unwrap();
    let task = "---\nid: S7\ntitle: x\n---\n\ntext\n";
    std::fs::write(alone.join("S7.md"), task).unwrap();
    std::fs::write(root.join("specs/task-map.tsv"), "476 T9\tS7\t2026-12-25\n").unwrap();
    let why = "- The pause leaks. Not fixed here: outside the files.";
    let s = sec(&format!("{why} Filed as 476 T9; lands before T750."));
    let got = words(&unformed(&s, &boxes(&own)));
    assert!(got.is_empty(), "{got:?}");
}
