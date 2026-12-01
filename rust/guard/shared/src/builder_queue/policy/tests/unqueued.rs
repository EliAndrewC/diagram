//! 470 T16: an open feature with neither a builders' queue nor a started task. On 2026-12-01 features 467-474 (115 open tasks, their
//! specs FAITHFUL) had neither, so the class walk (which read started and queued features) and the form's unlisted walk (which read
//! the features the record names) passed them all over: `make builder-next` said "0 of 6 builders in flight" with every tree free.
//! Such a feature - its spec's last verdict FAITHFUL, its Status not closed, Deferred or Draft - is ranked as any other: its class
//! work in its class, and its other open boxes at its form, briefed by `make builder-brief` as an unlisted task is.

use super::*;

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: CHANGES REQUIRED, 2 items, applied.\n- 2026-12-01, round 2: FAITHFUL.\n";

fn feature(clone: &Path, name: &str, status: &str, review: &str) {
    put(
        &clone.join(format!("specs/{name}/spec.md")),
        &format!("# A feature\n\n**Status**: {status}\n\n{review}"),
    );
    put(
        &clone.join(format!("specs/{name}/tasks.md")),
        "- [x] T1 landed\n- [ ] T2 [bugfix] a defect\n- [ ] T3 plain work\n",
    );
}

#[test]
fn an_open_faithful_feature_with_no_queue_and_no_start_is_ranked_by_its_classes_and_its_form() {
    let (_dir, clone) = world("unqueued", "");
    answered(&clone);
    feature(
        &clone,
        "9101-open",
        "Open - one of eight features",
        FAITHFUL,
    );
    feature(
        &clone,
        "9102-done",
        "Done 2026-12-01 - every task ticked",
        FAITHFUL,
    );
    feature(&clone, "9103-gone", "Superseded by 9101", FAITHFUL);
    feature(&clone, "9104-out", "Withdrawn - the GM's word", FAITHFUL);
    feature(
        &clone,
        "9105-later",
        "Deferred - the GM, 2026-11-27",
        FAITHFUL,
    );
    feature(&clone, "9106-draft", "Draft", FAITHFUL);
    let unreviewed = FAITHFUL.replace("round 2: FAITHFUL.", "round 2: CHANGES REQUIRED, 1 item.");
    feature(&clone, "9107-unreviewed", "Open", &unreviewed);
    feature(&clone, "9108-no-history", "Open", "");
    let r = ranked(&clone, "");
    let of = |key: &str| -> Vec<(String, Option<Class>)> {
        r.work
            .iter()
            .filter(|w| w.work.key == key)
            .map(|w| (w.work.name(), w.class))
            .collect()
    };
    assert_eq!(
        of("9101"),
        [
            ("9101 T2".to_owned(), Some(Class::Bugfix)),
            ("9101 T3".to_owned(), None)
        ]
    );
    let plain = r.work.iter().find(|w| w.work.name() == "9101 T3").unwrap();
    assert_eq!(
        plain.work.command,
        "make builder-brief T=T3 F=9101 KIND=fix"
    );
    for key in ["9102", "9103", "9104", "9105", "9106", "9107", "9108"] {
        assert!(of(key).is_empty(), "{key}: {:?}", of(key));
    }
    // an amendment's verdict-less line after the verdict leaves it FAITHFUL
    let amended = format!("{FAITHFUL}- 2026-12-02: amended - FR-003 restated in place.\n");
    feature(&clone, "9107-unreviewed", "Open", &amended);
    assert_eq!(of_key(&ranked(&clone, ""), "9107"), ["9107 T2", "9107 T3"]);
    // a set-down with no start after it holds the feature, as it holds a queued one
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"9101-open\", \"utc\": \"2026-12-01T13:00:00Z\"}\n",
    );
    assert!(of_key(&ranked(&clone, ""), "9101").is_empty());
    // a start after that set-down ends it: the feature is walked again
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"9101-open\", \"task\": \"T3\", \"utc\": \"2026-12-01T14:00:00Z\"}\n",
    );
    assert!(!of_key(&ranked(&clone, ""), "9101").is_empty());
}

fn of_key(r: &Ranking, key: &str) -> Vec<String> {
    r.work
        .iter()
        .filter(|w| w.work.key == key)
        .map(|w| w.work.name())
        .collect()
}
