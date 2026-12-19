// RED FIRST, 490 T68's repair r631: 490 T03's close-out record (2483deb8a3, 2026-12-18) was filed beside `docs/process/claims-index.json`,
// so it waited on `staging`; its tick, filed alone 20 s later, was laid onto `develop` (c53ab87b65), and lane-598's plan gate refused
// the snapshot: a ticked task whose close-out stood unrecorded there.

use l7r_gate_core::ci::fixtures::git;

use super::{filed, on, tiers, Track, DEVELOP, STAGING, TASKS, TASKS_MD};

const RECORD: &str = "specs/451-x/plan-review.json";
const PLAN_MD: &str = "specs/451-x/plan.md";
const DONE_MD: &str = "specs/451-x/tasks-done.md";
const ROW: &str = "{\"tasks\": {\"T9\": {\"verdict\": \"CLEAR\", \"as\": \"procedure\"}}}\n";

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
        said.contains("it would tick on develop specs/451-x T9, whose plan-review.json row"),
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

// RED FIRST, 489 T95: 490 T59's withdrawal (caa603aa2c, 2026-12-18), a hand-in onto `staging`, ticked its box and took out its
// unfilled stub; the next filing's rollover archived the box, so its lay (01641c0f9d) carried the tick onto `develop` and not the
// stub's removal, which the filing's base held already, and lane-593's plan gate refused the batch.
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
        said.contains(
            "it would tick on develop specs/451-x T9, whose plan section there is not staging's"
        ),
        "{said}"
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
}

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
