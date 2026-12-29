// The first tick and the first push of a feature whose plan was never reviewed.

use karo_gate_core::ci::fixtures::{relist, task_files};
use serde_json::{json, Value};

use super::super::super::task::push_owed;
use super::super::super::tests::{feature, feature_at, git, repo};
use super::super::{owed, owed_for};

const WORDING: &str = "### T05 Decisions\n\n**Wording only.** a comment.\n";
const SMALL: &str = "**Small change.** one word.\n";
const CHECKLIST: &str = "### T05 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** none named.\n2. **The population and the share sampled.** one page, read whole.\n3. **What it must run before.** nothing waits.\n4. **What is left and where filed.** Nothing left.\n";
const DECIDES: &str = "- a tub by the kitchen\n";

fn plan(body: &str) -> String {
    format!(
        "# plan\n\nThe yard.\n\n## T04 the drain\n\n- one drain a tub\n\n## T05 the bath\n\n{body}"
    )
}

// What a tick of `asked` is held on, in a feature of the plan `body` gives T05, `review` its record.
fn ticked(body: &str, review: Option<&Value>, asked: &[&str]) -> Option<(&'static str, String)> {
    let dir = feature(Some(&plan(body)), review);
    task_files(&dir, "- [ ] T04 a\n- [ ] T05 b\n- [ ] T06 c\n");
    owed_for(&dir, asked)
}

// Catches a tick refused for a review its own section does not owe, which `make plan-delta` builds no bundle for (527 T16's hand-in).
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_first_tick_whose_section_owes_no_review_is_not_held_for_the_record() {
    let opened = json!({"feature": "243-x"});
    for body in [WORDING, SMALL, CHECKLIST] {
        for review in [None, Some(&opened)] {
            assert_eq!(ticked(body, review, &["T05"]), None, "{body}");
        }
    }
}

// Catches the exemption reaching a section that decides something, a task beside the exempt one, one with no section, a decision the
// exempt section cites, a checklist left unanswered, or a judgment of the whole plan.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_first_tick_that_owes_a_review_is_still_held_for_the_record() {
    let cites = format!("{SMALL}\nAs D7 says.\n\n## D7 - the yard\n\n**D7 - the yard.** Paved.\n");
    let unanswered = CHECKLIST.replace("Nothing left.", "");
    for (body, asked) in [
        (DECIDES, &["T05"][..]),
        (SMALL, &["T04", "T05"]),
        (SMALL, &["T06"]),
        (SMALL, &[]),
        (&cites, &["T05"]),
        (&unanswered, &["T05"]),
    ] {
        let (rule, reason) = ticked(body, None, asked).expect(body);
        assert_eq!(rule, "plan-review-missing");
        assert!(reason.contains("no plan review recorded"), "{reason}");
    }
    let opened = json!({"feature": "243-x"});
    let (_, reason) = ticked(DECIDES, Some(&opened), &["T05"]).unwrap();
    assert!(reason.contains("holds no review yet"), "{reason}");
    let whole = feature(Some(&plan(SMALL)), None);
    assert_eq!(owed(&whole).unwrap().0, "plan-review-missing");
}

// The rules a push that ticks T05 is held on, T05's section `body`, `archive` whether the tick moves it to the archive.
fn pushed(body: &str, archive: bool) -> Vec<&'static str> {
    let root = repo();
    let text = plan(body);
    let dir = feature_at(&root, Some(&text), None, "476-x");
    task_files(&dir, "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 the bath\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    relist(&dir, "- [ ] T05", "- [x] T05");
    if archive {
        let at = text.find("## T05").unwrap();
        std::fs::write(dir.join("plan.md"), &text[..at]).unwrap();
        std::fs::write(
            dir.join("plan-done.md"),
            format!("# done\n\n{}", &text[at..]),
        )
        .unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let owed = push_owed(&root, "HEAD^..HEAD", "HEAD");
    owed.into_iter().map(|(_, rule, _)| rule).collect()
}

// Catches the tick passed and its landing then refused for the same record.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_first_push_is_held_only_where_a_task_it_lands_owes_a_review() {
    for archive in [false, true] {
        assert_eq!(pushed(CHECKLIST, archive), Vec::<&str>::new());
        assert_eq!(pushed(DECIDES, archive), ["plan-review-missing"]);
    }
}
