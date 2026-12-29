// THE PUSH ASKS WHAT IT LANDS, NEVER THE WHOLE PLAN. Under review-tier builder each builder's review clears its own section alone, so a
// busy feature's other blocks - its preamble, its summary, another task's section - stay owed, and a push that asked every ticked task's
// section and every block outside a task's section would be refused though each landing task's own section is CLEAR. The tick is scoped the
// same way.

use karo_gate_core::ci::fixtures::{plan_files, relist, task_files, whole_plan};
use std::path::{Path, PathBuf};

use super::super::super::status::{judge_held, push_scope};
use super::super::super::tests::{current, feature_at, git, repo, run, write_json};
use super::super::{push_owed, range_base};

const T05: &str = "- the bath 10 x 8 ft (GUESS)";

// A feature reviewed CLEAR whole - its preamble holding D1, a summary, the ticked T04, the open T05 and T06 - whose T05 section reads
// `t05`; then its preamble, summary and T06 edited past a typo with nobody's review since, and that committed as the push's base.
fn base_of(t05: &str) -> (karo_os::tempdir::TempDir, PathBuf, String) {
    let root = repo();
    let plan = format!("# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## Summary\n\n- the baths of one house\n\n## T04 the drain\n\n- one drain a tub\n\n## T05 the bath\n\n{t05}\n\n## T06 the wells\n\n- a well by the kitchen\n");
    let dir = feature_at(&root, Some(&plan), None, "375-x");
    let boxes = "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 the bath\n- [ ] T06 the wells\n";
    task_files(&dir, boxes);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &plan));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    let stale = plan
        .replace(
            "Each tub by a door.",
            "Each tub by a door, and a drain beside it.",
        )
        .replace(
            "- the baths of one house",
            "- the baths and wash-houses of one compound",
        )
        .replace(
            "- a well by the kitchen",
            "- a well by the kitchen, its depth to be measured",
        );
    plan_files(&dir, stale);
    std::fs::remove_file(root.join("w.json")).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    (root, dir, base)
}

// T05 ticked, and `plan` applied to plan.md, committed: the push's range from `base`. The rules the push refused on, each feature's.
fn landed(root: &Path, dir: &Path, base: &str, plan: impl Fn(&str) -> String) -> Vec<String> {
    relist(dir, "- [ ] T05", "- [x] T05");
    let text = whole_plan(&dir);
    plan_files(&dir, plan(&text));
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "work"]);
    push_owed(root, &format!("{base}...HEAD"), "HEAD")
        .into_iter()
        .map(|(f, rule, reason)| format!("{f} {rule} {reason}"))
        .collect()
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_asks_the_sections_it_lands_and_what_they_cite_never_the_rest_of_the_plan() {
    // T05 lands citing nothing: the stale preamble, summary and open T06, unchanged by the push, refuse nothing
    let (root, dir, base) = base_of(T05);
    let found = landed(&root, &dir, &base, str::to_owned);
    assert!(found.is_empty(), "{found:?}");
    // a T05 that cites D1 answers for the block holding it
    let (root, dir, base) = base_of("- the bath 10 x 8 ft (GUESS), by D1's door");
    let found = landed(&root, &dir, &base, str::to_owned);
    assert!(
        found.len() == 1 && found[0].contains("preamble") && !found[0].contains("Summary"),
        "{found:?}"
    );
    // ...and so does one its tick archived to plan-done.md
    let cited = "## T05 the bath\n\n- the bath 10 x 8 ft (GUESS), by D1's door\n\n";
    let (root, dir, base) = base_of("- the bath 10 x 8 ft (GUESS), by D1's door");
    std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{cited}")).unwrap();
    let found = landed(&root, &dir, &base, |p| p.replace(cited, ""));
    assert!(
        found.len() == 1 && found[0].contains("preamble") && !found[0].contains("T05"),
        "{found:?}"
    );
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_asks_every_block_outside_a_task_s_section_it_changes_and_every_ticked_section() {
    // a summary the push itself changes is asked, the preamble it leaves is not
    let (root, dir, base) = base_of(T05);
    let found = landed(&root, &dir, &base, |p| {
        p.replace("of one compound", "of one compound and its farms")
    });
    assert!(
        found.len() == 1 && found[0].contains("## Summary") && !found[0].contains("preamble"),
        "{found:?}"
    );
    // ...so is a ticked task's section it changes, and a block of no task it removes
    let (root, dir, base) = base_of(T05);
    let found = landed(&root, &dir, &base, |p| {
        p.replace("- one drain a tub", "- two drains a tub, one to the garden")
    });
    assert!(
        found.len() == 1 && found[0].contains("## T04 the drain") && !found[0].contains("Summary"),
        "{found:?}"
    );
    let (root, dir, base) = base_of(T05);
    let found = landed(&root, &dir, &base, |p| {
        p.replace(
            "## Summary\n\n- the baths and wash-houses of one compound\n\n",
            "",
        )
    });
    assert!(
        found.len() == 1 && found[0].contains("(removed) ## Summary"),
        "{found:?}"
    );
    // an open task's section the push changes is still its own tick's to ask
    let (root, dir, base) = base_of(T05);
    let found = landed(&root, &dir, &base, |p| {
        p.replace("its depth to be measured", "its depth 30 ft")
    });
    assert!(found.is_empty(), "{found:?}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_range_s_base_is_its_merge_base_its_left_side_or_itself() {
    let (root, _dir, base) = base_of(T05);
    assert_eq!(
        range_base(&root, &format!("{base}...HEAD")),
        Some(base.clone())
    );
    assert_eq!(
        range_base(&root, &format!("{base}..HEAD")),
        Some(base.clone())
    );
    assert_eq!(range_base(&root, "HEAD"), Some(base.clone()));
    assert_eq!(range_base(&root, "nosuch...HEAD"), None);
    assert_eq!(range_base(&root, "nosuch"), None);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_push_whose_base_is_unread_keeps_the_whole_scope_of_451_t84() {
    let (_root, dir, _) = base_of(T05);
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    let open = karo_records::features::task_view::open_tasks(&dir);
    let (tasks, plan, review) = (
        open,
        whole_plan(&dir),
        karo_records::features::review_record::text(&dir).unwrap(),
    );
    let held = |was: Option<(&str, &str)>| {
        let scope = push_scope(&tasks, &plan, "", was, "375");
        judge_held(Some(plan.as_bytes()), Some(&review), None, "", Some(&scope))
            .map(|(.., keys)| keys)
    };
    assert_eq!(
        held(None),
        Some(vec!["preamble".to_owned(), "## Summary".to_owned()])
    );
    assert_eq!(held(Some((&tasks, &plan))), None);
}

// The push of a move answers for no moved task's section in the closing feature - the section went with the task to its successor
// (`make task-move`), whose own review answers for it - where the task map at the reference moves it; a box in the move's form the map does
// not name still answers for its removed filled section (the form alone exempts nothing).
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_of_a_move_answers_for_no_moved_task_s_section() {
    let moved = |map: &str| {
        let (root, dir, base) = base_of(T05);
        let ticked = "- [x] T06 [withdrawn: 2026-12-17: moved to 376 T01] the wells";
        relist(&dir, "- [ ] T06 the wells", ticked);
        let text = whole_plan(&dir);
        let cut = "\n## T06 the wells\n\n- a well by the kitchen, its depth to be measured\n";
        plan_files(&dir, text.replace(cut, ""));
        std::fs::write(root.join(karo_records::features::moved::MAP), map).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the move"]);
        push_owed(&root, &format!("{base}...HEAD"), "HEAD")
            .into_iter()
            .map(|(f, rule, reason)| format!("{f} {rule} {reason}"))
            .collect::<Vec<_>>()
    };
    let found = moved("375 T06\t376 T01\t2026-12-17\n");
    assert!(found.is_empty(), "{found:?}");
    let found = moved("375 T09\t376 T02\t2026-12-17\n");
    assert!(found.len() == 1 && found[0].contains("T06"), "{found:?}");
}

// A push that takes a ticked task's section out whole, its record left as it was, is refused on the block it removed; one that moves the
// section to the archive and one that takes an open task's out are asked nothing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_asks_a_ticked_task_s_section_it_removes_whole() {
    let removed = |cut: &str, archived: Option<&str>| {
        let (root, dir, base) = base_of(T05);
        if let Some(text) = archived {
            std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{text}")).unwrap();
        }
        landed(&root, &dir, &base, |p| {
            assert!(p.contains(cut));
            p.replace(cut, "")
        })
    };
    let drain = "## T04 the drain\n\n- one drain a tub\n\n";
    let found = removed(drain, None);
    assert!(
        found.len() == 1 && found[0].contains("(removed) ## T04 the drain"),
        "{found:?}"
    );
    let found = removed(drain, Some(drain));
    assert!(found.is_empty(), "{found:?}");
    let wells = "## T06 the wells\n\n- a well by the kitchen, its depth to be measured\n";
    let found = removed(wells, None);
    assert!(found.is_empty(), "{found:?}");
}

// Would catch a ticked task's section rewritten on its way to the archive passing the push unread, where no tick of the push asks it; and a
// sound move held: the section as it was, a typo mended, or an open task's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_asks_a_ticked_task_s_section_it_rewrites_as_it_archives_it() {
    let drain = "## T04 the drain\n\n- one drain a tub\n\n";
    let wells = "## T06 the wells\n\n- a well by the kitchen, its depth to be measured\n";
    let archived = |cut: &str, done: &str, summary: &str| {
        let (root, dir, base) = base_of(T05);
        std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{done}")).unwrap();
        landed(&root, &dir, &base, |p| {
            assert!(p.contains(cut));
            p.replace(cut, "").replace("one compound", summary)
        })
    };
    let two = drain.replace("one drain a tub", "two drains a tub, one to the garden");
    let found = archived(drain, &two, "one compound");
    assert!(
        found.len() == 1
            && found[0].contains("1 block(s)")
            && found[0].contains("## T04 the drain")
            && found[0].contains("the archived section of T04 is not the one that was reviewed"),
        "{found:?}"
    );
    // a block written under the moved section is new, though each reviewed one stands
    let more = format!("{drain}### T04 Approach\n\n1. dig it by the gate\n\n");
    let found = archived(drain, &more, "one compound");
    assert!(
        found.len() == 1 && found[0].contains("### T04 Approach"),
        "{found:?}"
    );
    // beside a block the push changes in the plan, both are listed
    let found = archived(drain, &two, "one compound and its farms");
    assert!(
        found.len() == 1
            && found[0].contains("## Summary")
            && found[0].contains("; and 1 block(s)")
            && found[0].contains("## T04 the drain"),
        "{found:?}"
    );
    let typo = drain.replace("one drain a tub", "one drian a tub");
    for (cut, done) in [
        (drain, drain.to_owned()),
        (drain, typo),
        (wells, wells.replace("measured", "asked")),
    ] {
        let found = archived(cut, &done, "one compound");
        assert!(found.is_empty(), "{found:?}");
    }
}

// Would catch the hold reaching text that the archive held before the push, which sweeps of moved paths edit.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_section_edited_where_the_archive_holds_it_is_asked_nothing() {
    let (root, dir, _) = base_of(T05);
    let drain = "## T04 the drain\n\n- one drain a tub\n\n";
    std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{drain}")).unwrap();
    let text = whole_plan(&dir);
    plan_files(&dir, text.replace(drain, ""));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "archived"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let two = drain.replace("one drain a tub", "two drains a tub, one to the garden");
    std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{two}")).unwrap();
    let found = landed(&root, &dir, &base, str::to_owned);
    assert!(found.is_empty(), "{found:?}");
}
