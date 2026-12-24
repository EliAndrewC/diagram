// An open feature with neither a builders' queue nor a started task - its spec's last verdict FAITHFUL, its Status not closed,
// Deferred or Draft - is ranked as any other: its class work in its class, and its other open boxes at its form, briefed by `make
// builder-brief` as an unlisted task is. Read only from started and queued features, its tasks would be offered to nobody with
// every tree free.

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

// A builders' queue quiets only the tasks its lines name: with no READY line it holds none of its feature's other open boxes back.
// A queue of another form (a page session's) still walks nothing.
#[test]
fn a_feature_whose_builders_queue_names_no_open_task_still_offers_its_open_boxes() {
    let (_dir, clone) = world("queued-empty", "");
    answered(&clone);
    feature(&clone, "9111-queued", "Open", FAITHFUL);
    put(
        &clone.join("specs/9111-queued/queue.txt"),
        "# the builders' queue\nT1 fix crates=- files=-\n",
    );
    feature(&clone, "9112-header", "Open", FAITHFUL);
    put(
        &clone.join("specs/9112-header/queue.txt"),
        "# only the header\n",
    );
    feature(&clone, "9113-named", "Open", FAITHFUL);
    put(
        &clone.join("specs/9113-named/queue.txt"),
        "T3 fix crates=- files=- waits=session\n",
    );
    feature(&clone, "9114-page", "Open", FAITHFUL);
    put(
        &clone.join("specs/9114-page/queue.txt"),
        "a page session's queue: no builder's line\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(of_key(&r, "9111"), ["9111 T2", "9111 T3"]);
    assert_eq!(of_key(&r, "9112"), ["9112 T2", "9112 T3"]);
    // a task its queue names is the queue's, waiting there - never offered beside its line
    assert_eq!(of_key(&r, "9113"), ["9113 T2"]);
    assert!(of_key(&r, "9114").is_empty(), "{:?}", of_key(&r, "9114"));
}

// An open task the walk drops is said with why - its feature not put forward (a class task's feature not open and FAITHFUL), a
// ruling, a parked stage or a wait - and [`passed::summary`] lists them by reason, counting past its first few.
#[test]
fn an_open_task_the_walk_drops_is_said_with_why() {
    let (_dir, clone) = world("passed", "");
    answered(&clone);
    // a Draft feature with a builders' queue: its bugfix T2 is walked by its class, its plain T3 is not put forward
    feature(&clone, "9121-draft", "Draft", FAITHFUL);
    put(
        &clone.join("specs/9121-draft/queue.txt"),
        "T1 fix crates=- files=-\n",
    );
    let changes = FAITHFUL.replace("round 2: FAITHFUL.", "round 2: CHANGES REQUIRED, 1 item.");
    feature(&clone, "9122-changes", "Open", &changes);
    feature(
        &clone,
        "9123-none",
        "Open",
        "## Review history\n\n- not yet reviewed\n",
    );
    feature(&clone, "9124-nostatus", "", FAITHFUL);
    let spec = clone.join("specs/9124-nostatus/spec.md");
    put(
        &spec,
        &std::fs::read_to_string(&spec)
            .unwrap()
            .replace("**Status**: ", ""),
    );
    for name in ["9122-changes", "9123-none", "9124-nostatus"] {
        put(
            &clone.join(format!("specs/{name}/queue.txt")),
            "T1 fix crates=- files=-\n",
        );
    }
    let r = ranked(&clone, "");
    assert_eq!(of_key(&r, "9121"), ["9121 T2"]);
    let of = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        of("9121 T3").as_deref(),
        Some("its feature is not put forward (its spec's Status is Draft, not open), only its class work offered")
    );
    // the one condition that holds is named, not the whole list of them
    for (name, what) in [
        (
            "9122-changes",
            "its spec's last verdict is CHANGES REQUIRED, not FAITHFUL",
        ),
        (
            "9123-none",
            "its spec's Review history holds no verdict, so none FAITHFUL",
        ),
        ("9124-nostatus", "its spec has no Status line"),
    ] {
        let id = &name[..4];
        assert_eq!(
            of(&format!("{id} T3")).as_deref(),
            Some(
                format!("its feature is not put forward ({what}), only its class work offered")
                    .as_str()
            )
        );
    }
    assert!(of("9121 T2").is_none(), "{:?}", r.passed);
    let p = |n: &str, why: &str| Passed {
        name: n.to_owned(),
        why: why.to_owned(),
    };
    let many: Vec<Passed> = (1..=10)
        .map(|i| p(&format!("9 T{i}"), "b"))
        .chain([p("8 T1", "a")])
        .collect();
    assert_eq!(
        passed::summary(&many, "  "),
        "  1 passed over - a: 8 T1\n  10 passed over - b: 9 T1, 9 T2, 9 T3, 9 T4, 9 T5, 9 T6, 9 T7, 9 T8 and 2 more\n"
    );
}

// A feature's set-down is said only where `set-downs.jsonl` holds one since its last start, never as a fallback reason, and a page
// session's queue is said as its own: here a started feature holding a page session's `queue.txt` (`unqueued::features` walks it
// out), whose bugfix brings it into the walk.
#[test]
fn a_feature_not_put_forward_is_said_set_down_only_where_its_log_says_so() {
    let (_dir, clone) = world("setdown", "");
    answered(&clone);
    // a page session's queue (not a builders' queue) on a started, open and FAITHFUL feature: its bugfix T2 is walked by its class
    feature(&clone, "9131-page", "Open", FAITHFUL);
    put(
        &clone.join("specs/9131-page/queue.txt"),
        "T1 nokind files=-\n",
    );
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"9131-page\", \"task\": \"T2\", \"utc\": \"2026-12-01T10:00:00Z\"}\n",
    );
    // set down after its start: walked only as the caller's preferred feature, whose set-downs the class walk does not count
    feature(&clone, "9132-down", "Open", FAITHFUL);
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"9132-down\", \"utc\": \"2026-12-01T13:00:00Z\"}\n",
    );
    let of = |r: &Ranking, n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    let r = ranked(&clone, "");
    assert_eq!(of_key(&r, "9131"), ["9131 T2"]);
    assert_eq!(
        of(&r, "9131 T3").as_deref(),
        Some("its feature is not put forward (its queue.txt is a page session's, not a builders' queue), only its class work offered")
    );
    let r = ranked(&clone, "9132");
    assert_eq!(of_key(&r, "9132"), ["9132 T2"]);
    assert_eq!(
        of(&r, "9132 T3").as_deref(),
        Some("its feature is not put forward (set down since its last start), only its class work offered")
    );
}

// A ready feature (open, FAITHFUL) the walk reached by its class work alone, not put forward, with no set-down logged, no page
// session's queue and the open features read, is said by the reason that names no cause.
#[test]
fn a_ready_feature_reached_by_its_class_alone_with_no_cause_is_said_so() {
    let (_dir, clone) = world("set-down-said", "");
    feature(&clone, "9131-open", "Open", FAITHFUL);
    let reads = super::super::super::Reads::of(&clone, &super::super::super::common_of(&clone));
    let g = Ground {
        clone: &clone,
        held: &[],
        uncarried: BTreeSet::new(),
        repairs: Vec::new(),
        unlisted: Vec::new(),
        bugfixes: ["9131 T2".to_owned()].into(),
        known: BTreeSet::new(),
        on_main: BTreeSet::new(),
        left: BTreeMap::new(),
        unqueued: BTreeSet::new(),
        unqueued_err: None,
        reads: &reads,
    };
    let (work, passed) = gather_passed(&Policy::default(), &g, &[]);
    assert_eq!(work.iter().map(Work::name).collect::<Vec<_>>(), ["9131 T2"]);
    let why = passed
        .iter()
        .find(|p| p.name == "9131 T3")
        .map(|p| p.why.as_str());
    assert_eq!(
        why,
        Some("its feature is not put forward (not among the open features put forward, its Status, verdict, queue and set-downs clear), only its class work offered")
    );
}

// A standalone task is ranked by its own header beside the features' tasks, though its home has no spec to be ruled on: its class, its
// wait on a feature's open task, its number's order, and the command that briefs it by its id. One finished is not.
#[test]
fn a_standalone_task_is_ranked_by_its_header_with_no_spec_of_its_own() {
    let (_dir, clone) = world("standalone", "");
    answered(&clone);
    feature(&clone, "9101-open", "Open", FAITHFUL);
    let task = |at: &str, id: &str, header: &str| {
        let own = format!("---\nid: {id}\ntitle: own work\n{header}---\n\nWhy.\n");
        put(
            &clone.join(format!("specs/{at}/standalone-tasks/{id}.md")),
            &own,
        );
    };
    task("closed", "S1", "");
    task("open", "S2", "touches: rust/a\n");
    task("open", "S3", "bugfix: yes\n");
    task("open", "S4", "waits-on: F9101.T3\n");
    task("open", "S10", "");
    let r = ranked(&clone, "");
    let own: Vec<_> = r
        .work
        .iter()
        .filter(|w| w.work.key == "standalone")
        .collect();
    let of: Vec<_> = own.iter().map(|w| (w.work.name(), w.class)).collect();
    assert_eq!(
        of,
        [
            ("standalone S3".to_owned(), Some(Class::Bugfix)),
            ("standalone S2".to_owned(), None),
            ("standalone S10".to_owned(), None),
        ]
    );
    assert_eq!(
        own[1].work.command,
        "make builder-brief T=S2 F=standalone KIND=fix"
    );
}
