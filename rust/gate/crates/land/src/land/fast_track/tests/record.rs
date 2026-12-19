// RED FIRST, 490 T68's repair r631: 490 T03's close-out record (2483deb8a3, 2026-12-18) was filed beside `docs/process/claims-index.json`,
// so it waited on `staging`; its tick, filed alone 20 s later, was laid onto `develop` (c53ab87b65), and lane-598's plan gate refused
// the snapshot: a ticked task whose close-out stood unrecorded there.

use l7r_gate_core::ci::fixtures::git;

use super::{filed, on, tiers, Track, DEVELOP, STAGING, TASKS, TASKS_MD};

const RECORD: &str = "specs/451-x/plan-review.json";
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
