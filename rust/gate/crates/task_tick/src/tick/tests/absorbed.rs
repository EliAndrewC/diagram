// A task built inside another's plan section: ticked with its host, and refused where the host does not carry it.

use super::*;
use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};

// A repository whose T05 is built inside T01's section, reviewed CLEAR, its own stub unfilled: it, its root and the plan.
pub(super) fn absorbed(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf, String) {
    let dir = held_repo(tag);
    let root = root_of(&dir);
    let host = "### T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered, for T05 too\n\nBuilt here: T05 - the half it absorbed\n\n";
    let stub = karo_gate_plan::plan::template::stubs("T05")[1].clone();
    let plan = format!("{host}{stub}\n## T06 the task\n\n### T06 Approach (checklist part A)\n\n1. **one** answered\n\n");
    plan_files(&root.join("specs/open/features/9001-x"), &plan);
    let tasks = "- [ ] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n";
    task_files(&root.join("specs/open/features/9001-x"), tasks);
    let sec =
        karo_os::plan_text::task_sections(&whole_plan(&root.join("specs/open/features/9001-x")))
            .remove("T01")
            .unwrap();
    let digest = karo_base::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), &review);
    (dir, root, plan)
}

// The landing's first pass of `ids` in a repository of [`absorbed`].
fn first_of(root: &Path, ids: &[&str]) -> Vec<Checked> {
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("KARO_GATE_TREE", &root.to_string_lossy()),
    ]);
    let d = root.join("specs/open/features/9001-x");
    checks(root, &d, "n", &words(ids), false, &env, Section::Owed).unwrap()
}

// A task whose work was built inside another task's reviewed section closes with it: `Built here:` in the host's section, the host CLEAR
// and in the landing or ticked, its own section the unfilled stub. It is refused otherwise, in the first pass (`checks`) as at the tick.
// Asserts TASK_APPROACH_ANSWERED.where_section_owed.
#[test]
fn a_task_built_inside_another_s_section_closes_with_it() {
    let (_dir, root, _) = absorbed("built-inside");
    let d = root.join("specs/open/features/9001-x");
    let first = |ids: &[&str]| first_of(&root, ids);
    // alone, its host neither landing nor ticked; beside it, in either order, nothing
    let alone = first(&["T05"]).remove(0).refusal;
    assert!(alone.contains("T05 is named built inside T01's section (`Built here: T05 - the half it absorbed`), but T01 is neither in this landing nor ticked - make land F=9001 T=\"T01 T05\""), "{alone}");
    assert!(first(&["T05", "T01"])
        .iter()
        .all(|c| c.refusal.is_empty() && c.tick.is_empty()));
    assert!(first(&["T01", "T05"]).iter().all(|c| c.refusal.is_empty()));
    // the tick: its box says so, its stub is gone, the event written
    let mut b = ask(&root, &d, "T05", "landed in batch");
    b.landing = words(&["T05", "T01"]);
    let ticked = tick(&b, false, true);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    assert!(
        ticked
            .stdout
            .contains("tick: T05 closed built inside T01's section; recorded in"),
        "{}",
        ticked.stdout
    );
    let now = whole_plan(&d);
    assert!(!now.contains("### T05") && now.contains("Built here: T05"));
    let done = std::fs::read_to_string(d.join("tasks/closed/F9001.T05.md")).unwrap();
    assert!(done.contains("\nbuilt-inside: T01\n"), "{done}");
}

// The same task with its host already ticked: alone, nothing; its host not CLEAR, or its own section filled: refused, each said.
#[test]
fn a_task_built_inside_a_host_not_clear_or_with_its_own_section_filled_is_refused() {
    let (_dir, root, plan) = absorbed("built-inside-refused");
    let d = root.join("specs/open/features/9001-x");
    let first = |ids: &[&str]| first_of(&root, ids);
    plan_files(&root.join("specs/open/features/9001-x"), &plan);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n",
    );
    assert_eq!(first(&["T05"])[0].refusal, "");
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), "{}");
    let filled = plan.replace("<the place as it should be>", "the wells drawn");
    plan_files(&root.join("specs/open/features/9001-x"), &filled);
    let both = first(&["T05"]).remove(0).refusal;
    assert!(
        both.contains("but its own plan section has been filled in, and")
            && both.contains(
                "; and T01's section carries no current CLEAR verdict - make decide F=9001 T=T01"
            )
    );
    let refused = tick(&ask(&root, &d, "T05", "n"), false, true);
    assert_eq!(refused.code, 2);
    // past the builder's review tier no section owes a review: the host's missing CLEAR refuses nothing, its own filled section still does
    plan_files(&root.join("specs/open/features/9001-x"), &plan);
    crate::tests::at_tier(&root, "develop-to-main");
    assert_eq!(first(&["T05"])[0].refusal, "");
    plan_files(&root.join("specs/open/features/9001-x"), &filled);
    let own = first(&["T05"]).remove(0).refusal;
    let said = own.contains("its own plan section has been filled in") && !own.contains("CLEAR");
    assert!(said, "{own}");
    crate::tests::at_tier(&root, "builder");
    plan_files(&root.join("specs/open/features/9001-x"), &plan);
    // a task no section names is asked as before: its own Approach block
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &plan.replace("Built here: T05 - the half it absorbed\n\n", ""),
    );
    assert!(!first(&["T05"])[0].refusal.contains("built inside"));
}

// Closing with its host, a task's constraints are still questioned: the host's Approach must name it outside the `Built here:` line, in a
// block that leaves nothing unanswered. Past the builder's review tier no section is owed, and it is not asked.
// Asserts TASK_APPROACH_ANSWERED.where_section_owed.
// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn a_task_built_inside_a_section_whose_approach_does_not_name_it_is_refused() {
    let (_dir, root, plan) = absorbed("built-inside-unnamed");
    let unnamed = plan.replace(", for T05 too", "");
    plan_files(&root.join("specs/open/features/9001-x"), &unnamed);
    // the host's section is reviewed CLEAR as it stands, so its Approach alone refuses
    let sec =
        karo_os::plan_text::task_sections(&whole_plan(&root.join("specs/open/features/9001-x")))
            .remove("T01")
            .unwrap();
    let digest = karo_base::sha256::hex(sec.as_bytes());
    let review =
        serde_json::json!({"tasks": {"T01": {"verdict": "CLEAR", "section_sha256": digest}}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &review.to_string(),
    );
    let refusal = || first_of(&root, &["T01", "T05"]).remove(1).refusal;
    let said = refusal();
    assert!(said.contains("T05 is built inside T01's section, whose Approach block does not name T05 - in `### T01 Approach` of 9001-x/tasks/F9001.T01.md answer part A for T05 too"), "{said}");
    assert!(!said.contains("CLEAR"), "{said}");
    crate::tests::at_tier(&root, "develop-to-main");
    assert_eq!(refusal(), "");
}

// A task built inside a host already archived to plan-done.md, with no plan.md left and no stub of its own, closes and nothing is removed;
// a plan.md that cannot be read as text raises the tick.
#[test]
fn a_task_built_inside_an_archived_host_closes_and_an_unreadable_plan_raises() {
    let dir = held_repo("built-inside-archived");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let host = "### T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered, for T05 too\n\nBuilt here: T05 - the half it absorbed\n\n";
    put(&root, "specs/open/features/9001-x/plan-done.md", host);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n",
    );
    let sec = karo_os::plan_text::task_sections(host)
        .remove("T01")
        .unwrap();
    let digest = karo_base::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), &review);
    let ticked = tick(&ask(&root, &d, "T05", "landed in batch"), false, true);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    assert!(ticked
        .stdout
        .contains("tick: T05 closed built inside T01's section; recorded in"));
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n",
    );
    // a plan.md with the host's section and, from before the task was a file, the task's stub that cannot be written: the tick raises with the write's error. The host's
    // section must be there, or the tick is refused for the host's missing CLEAR and never reaches the write
    let stub = karo_gate_plan::plan::template::stubs("T05")[1].clone();
    let plan = format!("{host}{stub}");
    put(&root, "specs/open/features/9001-x/plan.md", &plan);
    let sec =
        karo_os::plan_text::task_sections(&whole_plan(&root.join("specs/open/features/9001-x")))
            .remove("T01")
            .unwrap();
    let digest = karo_base::sha256::hex(sec.as_bytes());
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), &format!("{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"),
    );
    let mut ro = std::fs::metadata(d.join("plan.md")).unwrap().permissions();
    ro.set_readonly(true);
    std::fs::set_permissions(d.join("plan.md"), ro).unwrap();
    let raised = tick(&ask(&root, &d, "T05", "landed in batch"), false, true);
    let mut rw = std::fs::metadata(d.join("plan.md")).unwrap().permissions();
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "the fixture's file is made writable again so its directory can be removed"
    )]
    rw.set_readonly(false);
    std::fs::set_permissions(d.join("plan.md"), rw).unwrap();
    assert_ne!(raised.code, 0);
    assert!(raised.stderr.contains("Traceback") && raised.stderr.contains("plan.md: "));
    // a plan.md that is not text: the tick raises naming it
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n",
    );
    std::fs::write(d.join("plan.md"), b"\xff\n").unwrap();
    let raised = tick(&ask(&root, &d, "T05", "landed in batch"), false, true);
    assert_ne!(raised.code, 0);
    assert!(raised.stderr.contains("UnicodeDecodeError"));
}

// Catches a task built inside a host whose filing checklist stands in place of its review refused for a CLEAR nobody will give (494 T13);
// the same host with an item unanswered owes its review, and the task is refused for it.
// Asserts TASK_APPROACH_ANSWERED.where_section_owed.
#[test]
fn a_task_built_inside_a_host_that_owes_no_review_is_not_refused_for_its_verdict() {
    let (_dir, root, plan) = absorbed("built-inside-checklist");
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), "{}");
    let line = "Built here: T05 - the half it absorbed\n\n";
    let said = |last: &str| {
        let list = format!("{line}### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** {last}\n\n");
        plan_files(
            &root.join("specs/open/features/9001-x"),
            &plan.replace(line, &list),
        );
        first_of(&root, &["T01", "T05"]).remove(1).refusal
    };
    assert_eq!(said("Nothing left."), "");
    let owed = said("");
    assert!(
        owed.contains("T01's section carries no current CLEAR verdict"),
        "{owed}"
    );
}
