// A close-out's record is filed beside a file that is not spec-only, so it waits on `staging`; its tick is filed alone. Would catch the
// tick laid onto `develop`, where the plan gate refuses a ticked task whose close-out stands unrecorded.

use l7r_gate_core::ci::fixtures::git;

use super::{filed, on, tiers, Track, DEVELOP, STAGING, TASKS, TASKS_MD};

const RECORD: &str = "specs/451-x/plan-review.json";
const PLAN_MD: &str = "specs/451-x/plan.md";
const DONE_MD: &str = "specs/451-x/tasks-done.md";
const ROW: &str = "{\"tasks\": {\"T9\": {\"verdict\": \"CLEAR\", \"as\": \"procedure\"}}}\n";

// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_tick_whose_record_waits_on_staging_waits_with_it() {
    let (_d, root) = tiers("fast-track-record-waits");
    let start = git(&root, &["rev-parse", STAGING]);
    // the close-out's filing: its record beside a file not spec-only, so it waits
    let tip = on(
        &root,
        &start,
        &[(RECORD, ROW), ("docs/process/claims-index.json", "{}\n")],
    );
    git(&root, &["update-ref", STAGING, &tip]);
    let said = filed(&root, &start, &tip).unwrap().said();
    assert!(said.contains("claims-index.json, not spec-only"), "{said}");
    // the tick, filed alone
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let to = on(&root, &tip, &[(TASKS_MD, &ticked)]);
    git(&root, &["update-ref", STAGING, &to]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(
        said.contains("it would tick on develop 451 T9, whose plan-review.json row"),
        "{said}"
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
    // a line filed after it is no tick: laid, the box still open on develop
    let more = ticked.replace("nine\n", "nine\n- [ ] T10 filed\n");
    let next = on(&root, &to, &[(TASKS_MD, &more)]);
    git(&root, &["update-ref", STAGING, &next]);
    let track = filed(&root, &to, &next).unwrap();
    assert!(matches!(track, Track::Moved { .. }), "{track:?}");
    let tasks = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
    assert!(
        tasks.contains("- [ ] T9 nine") && tasks.contains("- [ ] T10 filed"),
        "{tasks}"
    );
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn a_tick_filed_with_its_record_or_with_none_to_wait_for_goes_onto_develop_at_once() {
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let with = [(TASKS_MD, ticked.as_str()), (RECORD, ROW)];
    for (tag, files) in [("with", &with[..]), ("none", &with[..1])] {
        let (_d, root) = tiers(&format!("fast-track-record-{tag}"));
        let tip = git(&root, &["rev-parse", STAGING]);
        let to = on(&root, &tip, files);
        git(&root, &["update-ref", STAGING, &to]);
        let track = filed(&root, &tip, &to).unwrap();
        assert!(matches!(track, Track::Moved { .. }), "{tag}: {track:?}");
        let tasks = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
        assert!(tasks.contains("- [x] T9 nine"), "{tag}: {tasks}");
    }
}

// A hand-in onto `staging` ticks a task's box and takes out its unfilled stub, and the next filing's rollover archives the box. Would
// catch that filing's lay carrying the tick onto `develop` without the stub's removal, which the filing's base held already: the plan
// gate then refuses the ticked task for its stub.
// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_tick_a_filing_s_rollover_carries_waits_while_develop_s_plan_section_is_not_staging_s() {
    let (_d, root) = tiers("fast-track-section-waits");
    let stub = l7r_gate_plan::plan::template::stubs("T9")[1].clone();
    let start = git(&root, &["rev-parse", STAGING]);
    let start = on(&root, &start, &[(PLAN_MD, &format!("# P\n\n{stub}"))]);
    for r in [STAGING, DEVELOP] {
        git(&root, &["update-ref", r, &start]);
    }
    // the withdrawal handed in: on `staging` alone until the promotion
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let tip = on(&root, &start, &[(TASKS_MD, &ticked), (PLAN_MD, "# P\n\n")]);
    // the next filing: its own line, and the ticked box archived
    let rolled = TASKS.replace("- [ ] T9 nine", "- [ ] T10 filed");
    let done = "# 451-x - ticked\n\n- [x] T9 nine\n";
    let files = [(TASKS_MD, rolled.as_str()), (DONE_MD, done)];
    let to = on(&root, &tip, &files);
    git(&root, &["update-ref", STAGING, &to]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(
        said.contains("it would tick on develop 451 T9, whose plan section there is not staging's"),
        "{said}"
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn a_tick_whose_plan_section_develop_holds_as_staging_does_goes_onto_develop_at_once() {
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine");
    let stub = l7r_gate_plan::plan::template::stubs("T9")[1].clone();
    let written = "# P\n\n### T9 (why)\n\nx\n";
    let marked =
        format!("{written}\n<!-- plan-archive: T7 moved to plan-done.md, 2026-12-18 -->\n");
    // the stub taken out by the tick's own filing; a section standing on both, a neighbor's archive marker after it on `staging`
    for (tag, before, staged, after) in [
        ("cut", format!("# P\n\n{stub}"), None, "# P\n\n"),
        ("same", written.to_owned(), Some(&marked), marked.as_str()),
    ] {
        let (_d, root) = tiers(&format!("fast-track-section-{tag}"));
        let start = git(&root, &["rev-parse", STAGING]);
        let start = on(&root, &start, &[(PLAN_MD, &before)]);
        git(&root, &["update-ref", DEVELOP, &start]);
        let tip = staged.map_or_else(|| start.clone(), |s| on(&root, &start, &[(PLAN_MD, s)]));
        let to = on(&root, &tip, &[(TASKS_MD, &ticked), (PLAN_MD, after)]);
        git(&root, &["update-ref", STAGING, &to]);
        let track = filed(&root, &tip, &to).unwrap();
        assert!(matches!(track, Track::Moved { .. }), "{tag}: {track:?}");
        let tasks = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
        assert!(tasks.contains("- [x] T9 nine"), "{tag}: {tasks}");
    }
}

// A tick of a feature with no plan review anywhere waits: on `develop` the plan gate would refuse every batch for it. The same task
// withdrawn, which decides nothing, goes at once.
// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_tick_of_a_feature_with_no_plan_review_waits_and_a_withdrawal_goes_onto_develop() {
    let ticked = TASKS.replace("- [ ] T9 nine", "- [x] T9 nine\n- [ ] T8 eight");
    let gone = ticked.replace(
        "T9 nine",
        "T9 nine Withdrawn 2026-12-21: measured elsewhere",
    );
    for (tag, tasks, waits) in [("tick", &ticked, true), ("withdrawn", &gone, false)] {
        let (_d, root) = tiers(&format!("fast-track-no-review-{tag}"));
        let tip = git(&root, &["rev-parse", STAGING]);
        let start = on(
            &root,
            &tip,
            &[
                ("docs/settings/switches.json", "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}, \"review-tier\": {\"state\": \"builder\"}}\n"),
                ("specs/451-x/spec.md", "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n"),
                (PLAN_MD, "# P\n"),
            ],
        );
        for r in [STAGING, DEVELOP] {
            git(&root, &["update-ref", r, &start]);
        }
        let to = on(&root, &start, &[(TASKS_MD, tasks)]);
        git(&root, &["update-ref", STAGING, &to]);
        let track = filed(&root, &start, &to).unwrap();
        if waits {
            let said = track.said();
            assert!(said.contains("the landing's first pass would refuse develop for it: specs/451-x (the plan gate refuses it: no plan-review.json"), "{said}");
            assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
        } else {
            assert!(matches!(track, Track::Moved { .. }), "{track:?}");
        }
    }
}
