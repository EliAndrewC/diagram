// The tick inside the ejected commit. A hand-in carries its task's tick, so the change that an eject reverts holds the tick itself: its
// box, the moves of the box and the plan section to the archive, and the fix's `done` row. The revert keeps the record as the tip has
// it ([`super::super::kept`]), which by itself would leave the box ticked over reverted work. The tick inside the change is taken back
// in the one revert commit, as a later tick is, and the rest of the record, here a later filing, is kept. This holds on `staging`
// before the change is promoted and on `develop` after it.

use super::super::super::branches::{DEVELOP, STAGING};
use super::super::eject;
use super::{World, NOW, TASKS_MD};
use l7r_gate_core::ci::fixtures::git;

const PLAN: &str = "specs/open/features/451-x/plan.md";
const PLAN_DONE: &str = "specs/open/features/451-x/plan-done.md";
const DONE: &str = "specs/open/features/451-x/tasks-done.md";
const ARBITER: &str = "specs/open/features/451-x/arbiter.jsonl";

const OPEN: &str = "- [ ] T1 a\n- [ ] T2 c\n- [ ] T3 d\n";
const RULING: &str = "{\"trigger\": \"ask:t2-fix\", \"ruling\": \"continue\", \"fix\": \"open\"}\n";
const DONE_ROW: &str =
    "{\"fix_of\":\"ask:t2-fix\",\"status\":\"done\",\"note\":\"built (landed with 451-x T2)\"}\n";
const HEAD: &str = "# Plan\n\n## Decisions\n\nD1 a decision.\n\n";
const T2: &str = "### T2 c\n\nT2's plan.\n\n";

// The world after T2's hand-in, with its work and its tick in one commit, and a later filing (T4) on `staging`. Returns the change too.
fn handed(tag: &str) -> (World, String) {
    let w = World::new(
        tag,
        &[
            (TASKS_MD, OPEN),
            (PLAN, &format!("{HEAD}{T2}")),
            (ARBITER, RULING),
        ],
    );
    let change = w.on_staging(
        "451 T2: c",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (TASKS_MD, "- [ ] T1 a\n- [ ] T3 d\n"),
            (DONE, "- [x] T2 c\n"),
            (PLAN, HEAD),
            (PLAN_DONE, T2),
            (ARBITER, &format!("{RULING}{DONE_ROW}")),
        ],
    );
    w.on_staging(
        "451: T4 filed",
        &[(TASKS_MD, "- [ ] T1 a\n- [ ] T3 d\n- [ ] T4 e\n")],
    );
    (w, change)
}

#[test]
fn an_eject_of_a_hand_in_carrying_its_own_tick_unticks_it_in_the_revert() {
    for branch in [STAGING, DEVELOP] {
        let (w, change) = handed(&format!(
            "eject-inside-{}",
            branch.rsplit('/').next().unwrap()
        ));
        if branch == DEVELOP {
            git(&w.root, &["update-ref", DEVELOP, STAGING]);
        }
        let tip = git(&w.root, &["rev-parse", branch]);
        let mut e = w.ejection(&change);
        e.branch = branch.to_owned();
        e.snapshot = tip.clone();
        assert!(eject(&w.tree, NOW, &e).is_ok(), "{branch}");
        let revert = git(&w.root, &["rev-parse", branch]);
        assert_eq!(
            git(&w.root, &["rev-parse", &format!("{revert}^")]),
            tip,
            "{branch}: one commit"
        );
        assert_eq!(
            w.at(&revert, "rust/c.rs"),
            None,
            "{branch}: the work reverted"
        );
        assert_eq!(
            w.at(&revert, TASKS_MD).as_deref(),
            Some("- [ ] T1 a\n- [ ] T2 c\n- [ ] T3 d\n- [ ] T4 e\n"),
            "{branch}: the box open again, the later filing kept"
        );
        assert_eq!(w.at(&revert, DONE).as_deref(), Some(""), "{branch}");
        let plan = w.at(&revert, PLAN).unwrap();
        assert!(plan.contains(T2), "{branch}: the plan section back: {plan}");
        assert_eq!(
            w.at(&revert, ARBITER).as_deref(),
            Some(RULING),
            "{branch}: the fix open again"
        );
        let line = &w.log()[1];
        assert_eq!(line["unticked"], "T2", "{branch}");
        assert_eq!(
            line["reopened"],
            serde_json::json!(["ask:t2-fix"]),
            "{branch}"
        );
        if branch == DEVELOP {
            assert_eq!(
                git(&w.root, &["rev-parse", STAGING]),
                tip,
                "staging untouched"
            );
        }
    }
}
