// The builders' scheduling policy (461 T81, FR-011): the record read or refused by its line, its default, the [bugfix] tag, the
// ranking's five steps, and the 2026-11-28 case it was filed on.

use std::path::{Path, PathBuf};

use super::*;
use l7r_base::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn tree(path: &str, feature: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: PathBuf::from(path),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

fn work(key: &str, task: &str, source: Source, perf: bool, bugfix: bool) -> Work {
    Work {
        key: key.to_owned(),
        tasks: vec![task.to_owned()],
        source,
        command: format!("make builder-brief T={task} F={key}"),
        perf,
        bugfix,
        blocking: false,
        detection: false,
        measurement: false,
        benefit: None,
    }
}

fn names(r: &[Ranked]) -> Vec<String> {
    r.iter().map(|r| r.work.name()).collect()
}

const WORDS: &str = " note=the GM 2026-11-28: \"his words\"";

#[test]
fn the_record_is_read_line_by_line_and_each_malformed_line_is_named() {
    let text = format!("# the policy\n\nclass bugfix{WORDS}\nclass perf{WORDS}\n461 all{WORDS}\n462 floor 2{WORDS}\n451 share{WORDS}\n");
    let p = parse(&text).unwrap();
    assert_eq!(p.classes, vec![Class::Bugfix, Class::Perf]);
    assert_eq!(
        (p.form("461"), p.form("462"), p.form("451"), p.form("9")),
        (Form::All, Form::Floor(2), Form::Share, Form::Share)
    );
    let bad = format!("461 all\nclass speed{WORDS}\nclass perf{WORDS}\nclass perf{WORDS}\n462 floor 0{WORDS}\n462 floor x{WORDS}\n463 most{WORDS}\nfeature 461 all{WORDS}\n464 all{WORDS}\n464 share{WORDS}\n");
    let why = parse(&bad).unwrap_err();
    let lines: Vec<&str> = why.lines().collect();
    assert_eq!(lines.len(), 8, "{why}");
    assert!(lines[0].starts_with("docs/settings/builder-policy.txt line 1: it carries no note="));
    assert!(lines[1].contains("line 2: `speed` is no class"));
    assert!(lines[2].contains("line 4: class perf is given twice"));
    assert!(lines[3].contains("line 5: `floor 0`: a floor is a count"));
    assert!(lines[4].contains("line 6: `floor x`"));
    assert!(lines[5].contains("line 7: `most` is no form"));
    assert!(lines[6].contains("line 8: no line of the policy"));
    assert!(lines[7].contains("line 10: feature 464 is given twice"));
}

#[test]
fn an_absent_record_is_the_default_and_a_malformed_one_reads_as_it_and_says_why() {
    let dir = TempDir::new("policy-read");
    let r = read(&dir);
    assert!(r.absent && r.why.is_empty());
    assert_eq!(
        r.policy.classes,
        vec![Class::Measurement, Class::Perf, Class::Bugfix]
    );
    assert!(r.policy.features.is_empty());
    put(&dir.join(FILE), "461 all\n");
    let r = read(&dir);
    assert!(!r.absent);
    assert_eq!(r.policy, Policy::default());
    assert!(r.why.contains("line 1: it carries no note="));
    assert!(r.why.ends_with("every feature share)"));
    put(&dir.join(FILE), &format!("461 all{WORDS}\n"));
    let r = read(&dir);
    assert_eq!((r.why.as_str(), r.absent), ("", false));
    // no class line: the default's three stand
    assert_eq!(
        r.policy.classes,
        vec![Class::Measurement, Class::Perf, Class::Bugfix]
    );
    assert_eq!(r.policy.form("461"), Form::All);
}

// The repository's own record parses.
#[test]
fn the_repository_s_record_parses() {
    // parses, whatever lines the GM's words add (the crate's `reads` names `docs/settings/builder-policy.txt`, so an edit re-runs this)
    assert!(parse(include_str!(
        "../../../../../../../docs/settings/builder-policy.txt"
    ))
    .is_ok());
}

#[test]
fn class_none_ranks_no_class_and_stands_alone() {
    let p = parse(&format!("class none{WORDS}\n461 all{WORDS}\n")).unwrap();
    assert!(p.classes.is_empty());
    let w = vec![
        work("462", "T1", Source::Entry(1), true, true),
        work("461", "T2", Source::Entry(1), false, false),
    ];
    assert_eq!(names(&rank(&p, w, &[], "")), vec!["461 T2", "462 T1"]);
    for bad in [
        "class none{W}\nclass perf{W}\n",
        "class perf{W}\nclass none{W}\n",
    ] {
        let why = parse(&bad.replace("{W}", WORDS)).unwrap_err();
        assert!(why.contains("line 2: class none stands alone"), "{why}");
    }
}

#[test]
fn the_bugfix_tag_is_read_among_the_tags_after_the_id_and_never_from_the_title() {
    assert!(bugfix("[bugfix] the lane drops a superseded change"));
    assert!(bugfix("[P] [bugfix] a tag after another"));
    assert!(bugfix("[bugfix] [perf] before perf"));
    assert!(bugfix("[bugfix]"));
    assert!(!bugfix("names a [bugfix] tag in its prose"));
    assert!(!bugfix("[P] plain"));
    assert!(!bugfix(""));
    // a tag holding a space is read whole, as PERF_TAG reads it; a tag run into the next word, or left open, ends the scan
    assert!(bugfix("[waits: T80] [bugfix] after a spaced tag"));
    assert!(bugfix("[P]  [bugfix] two spaces"));
    assert!(!bugfix("[bugfix]x run on"));
    assert!(!bugfix("[P]x [bugfix] run on"));
    assert!(!bugfix("[open tag [bugfix]"));
}

// THE CASE FR-011 WAS FILED ON (2026-11-28): 462's disk entries were handed builders while 461's phase 3 tasks stood ready -
// asked from a 462 tree (`make builder-done`'s caller) and from the Stop guard (no caller). Under `461 all`, every pick is 461's
// while one stands ready, and a performance or bugfix task of any feature goes ahead of both.
#[test]
fn the_2026_11_28_case_a_feature_given_every_builder_is_picked_over_the_caller_s_queue() {
    let p = parse(&format!(
        "class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n"
    ))
    .unwrap();
    let ready = || {
        vec![
            work("462", "T533", Source::Entry(1), false, false),
            work("462", "T301", Source::Entry(2), false, false),
            work("461", "T81", Source::Unlisted(3), false, false),
            work("461", "T77", Source::Entry(4), false, false),
        ]
    };
    for prefer in ["462", ""] {
        let r = rank(&p, ready(), &[], prefer);
        let want = ["461 T77", "461 T81", "462 T533", "462 T301"];
        assert_eq!(
            (prefer, names(&r)),
            (prefer, want.map(str::to_owned).to_vec())
        );
        assert_eq!(r[0].why, "feature 461 (all: every builder it can use)");
    }
    // a performance task of 462 and a bugfix of 451 go ahead of 461's: the classes rank across every feature
    let mut w = ready();
    w.push(work("462", "T550", Source::Entry(9), true, false));
    w.push(work("451", "T600", Source::Entry(1), false, true));
    let r = rank(&p, w, &[], "462");
    assert_eq!(&names(&r)[..3], &["462 T550", "451 T600", "461 T77"]);
    assert_eq!(r[0].why, "class perf first, then feature 462 (share)");
    assert_eq!(r[0].class, Some(Class::Perf));
    // with no policy line for 461, the caller's own queue is preferred, as before
    let r = rank(&Policy::default(), ready(), &[], "462");
    assert_eq!(names(&r)[0], "462 T533");
    let r = rank(&Policy::default(), ready(), &[], "");
    assert_eq!(names(&r)[0], "461 T77");
}

// A floor not yet met ranks first, even over `all`; met, its feature fills only what no other contends for.
#[test]
fn a_floor_is_a_guarantee_until_met_and_then_ranks_last() {
    let p = parse(&format!("461 all{WORDS}\n462 floor 1{WORDS}\n")).unwrap();
    let w = || {
        vec![
            work("451", "T1", Source::Entry(1), false, false),
            work("461", "T2", Source::Entry(1), false, false),
            work("462", "T3", Source::Entry(1), false, false),
        ]
    };
    let r = rank(&p, w(), &[], "");
    assert_eq!(names(&r), vec!["462 T3", "461 T2", "451 T1"]);
    assert_eq!(r[0].why, "feature 462 (floor 1, 0 held: its guarantee)");
    assert_eq!(r[0].form, Form::Floor(1));
    // 462 holds its one tree: it ranks below every share feature; a free tree in the pool counts for nobody
    let held = [tree("/b0", "462", &["T9"]), tree("/b1", "", &[])];
    let r = rank(&p, w(), &held, "462");
    assert_eq!(names(&r), vec!["461 T2", "451 T1", "462 T3"]);
    assert_eq!(
        r[2].why,
        "feature 462 (floor 1, 1 held: only an uncontended tree)"
    );
}

// Within one feature and form: its queue's entries in their order, then its unlisted tasks in their boxes' order. An OWED REPAIR
// OR FIX-UP of the lane ranks first of all (461 T234): its open batch's critical path, above every class, `[blocking]` included -
// lane-34's fix-up r66 was refused on 2026-11-30 as departing from the blocking pick 462 T614, its task of no class.
#[test]
fn within_a_feature_its_queue_then_its_unlisted_tasks_and_an_owed_repair_first_of_all() {
    let p = Policy::default();
    let blocked = Work {
        blocking: true,
        ..work("464", "T113", Source::Unlisted(0), false, true)
    };
    let w = vec![
        work("461", "T5", Source::Unlisted(0), false, false),
        work("461", "T4", Source::Entry(7), false, false),
        work("461", "T3", Source::Entry(2), false, false),
        work("461", "T2", Source::Repair("r1".to_owned()), false, false),
        work("451", "T1", Source::Entry(3), true, false),
        blocked,
    ];
    let r = rank(&p, w, &[], "");
    assert_eq!(
        names(&r),
        vec!["461 T2", "464 T113", "451 T1", "461 T3", "461 T4", "461 T5"]
    );
    // its task's class is kept and said, and the rank says why it stands first
    assert_eq!((r[0].class, r[1].class), (None, Some(Class::Blocking)));
    assert_eq!(
        r[0].why,
        "an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 461 (share)"
    );
    assert_eq!(r[0].short, "an owed repair (r1) first of all, then share");
}

// A feature's repairs stand in their filing order, by number: r2 before r10, which text put first (461 T105); an id that is no
// `r<n>` after them, and every repair before the queue's entries.
#[test]
fn a_features_repairs_rank_by_their_number_never_as_text() {
    let repair =
        |task: &str, id: &str| work("461", task, Source::Repair(id.to_owned()), false, false);
    let w = vec![
        work("461", "T5", Source::Entry(0), false, false),
        repair("T4", "odd"),
        repair("T3", "r10"),
        repair("T2", "r2"),
        repair("T1", "r1"),
    ];
    let r = rank(&Policy::default(), w, &[], "");
    assert_eq!(
        names(&r),
        vec!["461 T1", "461 T2", "461 T3", "461 T4", "461 T5"]
    );
    let two = Source::Repair("r2".to_owned());
    assert_eq!(
        two.partial_cmp(&Source::Unlisted(0)),
        Some(std::cmp::Ordering::Less)
    );
}

// A checkout, its trees under `.worktrees/`: 461 with a queue whose entries are landed and phase 3 tasks no line names, 462 with READY disk entries, a pool of four
// trees with one free, a repair of 462's, and the policy's record as given.
fn world(tag: &str, policy: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("policy-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["init", "-q"]),
    )
    .unwrap();
    assert!(ran.status.success());
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [x] T09 landed\n- [ ] T76 held by a tree\n- [ ] T81 phase 3, its policy\n- [ ] T82 [bugfix] phase 3, a defect\n- [ ] T83 built, its carry owed\n- [ ] GM the GM's box\n",
    );
    put(
        &clone.join("specs/461-landing-lane/queue.txt"),
        "T09 fix crates=- files=-\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 disk\n- [ ] T301 disk\n- [ ] T550 [perf] faster, no line\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "#! order=queue - the GM 2026-11-27: the disk tasks first\nT533 fix crates=- files=a\nT301 fix crates=- files=b\n",
    );
    let pool = r#"{"trees": [{"tree": "<C>/.worktrees/b0", "feature": "461", "tasks": ["T76"], "since": ""}, {"tree": "<C>/.worktrees/b1", "feature": "", "tasks": [], "since": ""}]}"#;
    put(
        &clone.join(".git/builder-pool.json"),
        &pool.replace("<C>", &clone.to_string_lossy()),
    );
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "x",
            ]),
    )
    .unwrap();
    assert!(ran.status.success());
    let head = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["update-ref", "refs/l7r/done/461-T83", "HEAD"]),
    )
    .unwrap();
    assert!(head.status.success());
    put(
        &clone.join(".git/l7r-lane/repairs.jsonl"),
        "{\"repair\": \"r1\", \"feature\": \"462-efficiency-backlog\", \"tasks\": [\"T301\"], \"kind\": \"fix\", \"batch\": \"462-1\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"a.log\"}\n",
    );
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{{\"utc\": \"2026-11-28T02:54:14Z\", \"event\": \"eject\", \"batch\": \"462-1\", \"change\": \"{sha}\", \"repair\": \"r1\"}}\n"),
    );
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"462-efficiency-backlog\", \"task\": \"T533\", \"utc\": \"2026-11-28T00:38:50Z\"}\n{\"feature\": \"461-landing-lane\", \"task\": \"T76\", \"utc\": \"2026-11-28T03:17:45Z\"}\n",
    );
    if !policy.is_empty() {
        put(&clone.join(FILE), policy);
    }
    (dir, clone)
}

// The world's repair r1 answered: no repair of the lane owed, so the class and form rules the test is about decide the pick (an
// owed repair ranks first of all, 461 T234).
fn answered(clone: &Path) {
    std::fs::remove_file(clone.join(".git/l7r-lane/repairs.jsonl")).unwrap();
}

#[test]
fn the_one_reader_ranks_the_clone_s_work_by_its_record() {
    let (_dir, clone) = world(
        "ranked",
        &format!("class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n"),
    );
    let r = ranked(&clone, "462");
    assert_eq!((r.read.why.as_str(), r.unread.len()), ("", 0));
    let said: Vec<String> = r
        .work
        .iter()
        .map(|r| format!("{} {:?} {}", r.work.name(), r.work.source, r.work.command))
        .collect();
    assert_eq!(
        said,
        vec![
            "462 T301 Repair(\"r1\") make builder-brief T=T301 F=462 KIND=fix REPAIR=r1",
            "462 T550 Unlisted(2) make builder-brief T=T550 F=462 KIND=fix",
            "461 T82 Unlisted(2) make builder-brief T=T82 F=461 KIND=fix",
            "461 T81 Unlisted(1) make builder-brief T=T81 F=461 KIND=fix",
            "462 T533 Entry(2) make builder-brief T=T533 F=462 KIND=fix ENTRY=1",
            "462 T301 Entry(3) make builder-brief T=T301 F=462 KIND=fix ENTRY=1",
        ]
    );
    // the record absent: the default, the caller's own queue next after the classes - 461's unlisted T81 is no longer put
    // forward, but its unlisted bugfix still is, with its class, though 461 is a share feature (the class ranks across every
    // feature, as T313 names performance work)
    std::fs::remove_file(clone.join(FILE)).unwrap();
    let r = ranked(&clone, "462");
    assert!(r.read.absent);
    assert_eq!(
        names(&r.work),
        vec!["462 T301", "462 T550", "461 T82", "462 T533", "462 T301"]
    );
    assert_eq!(r.work[2].class, Some(Class::Bugfix));
    // an unreadable queue is said; its feature's tasks are not named unlisted, since its lines cannot be read
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T1 nokind files=-\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(r.unread.len(), 1);
    assert_eq!(names(&r.work), vec!["462 T301", "461 T82"]);
    // a feature set down offers no unlisted bugfix (the active walk's test)
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"461-landing-lane\", \"utc\": \"2026-11-28T09:00:00Z\"}\n",
    );
    assert_eq!(names(&ranked(&clone, "").work), vec!["462 T301"]);
}

// A repair whose task is a performance task ranks with the class; a repair of a feature with no directory has no class.
#[test]
fn a_repair_is_classed_by_its_own_task_s_box() {
    let (_dir, clone) = world("repair-class", "");
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 disk\n- [ ] T301 [perf] disk, faster\n",
    );
    put(&clone.join("specs/462-efficiency-backlog/plan.md"), "");
    let r = ranked(&clone, "");
    assert_eq!(
        names(&r.work)[..2],
        ["462 T301".to_owned(), "462 T301".to_owned()]
    );
    assert_eq!(r.work[0].work.source, Source::Repair("r1".to_owned()));
    assert_eq!(r.work[0].class, Some(Class::Perf));
    let reads = super::super::Reads::of(&clone, &super::super::common_of(&clone));
    let g = Ground {
        clone: &clone,
        held: &[],
        uncarried: BTreeSet::new(),
        repairs: vec![super::super::repairs::Repair {
            id: "r2".to_owned(),
            key: "777".to_owned(),
            tasks: vec!["T1".to_owned()],
            kind: "fix".to_owned(),
            ..Default::default()
        }],
        unlisted: Vec::new(),
        bugfixes: BTreeSet::new(),
        known: BTreeSet::new(),
        on_main: BTreeSet::new(),
        left: BTreeMap::new(),
        unqueued: BTreeSet::new(),
        unqueued_err: None,
        reads: &reads,
    };
    let w = repairs_of(&g);
    assert_eq!((w.len(), w[0].perf, w[0].bugfix), (1, false, false));
    // the gather without its passed list: the repair alone, no board and nothing unlisted
    let all = gather(&Policy::default(), &g, &[]);
    assert_eq!(
        (all.len(), all[0].source.clone()),
        (1, Source::Repair("r2".to_owned()))
    );
}

// A floor not met puts its feature's unlisted tasks forward, met it does not; a new mechanism's unlisted task is listed build-half.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_floor_not_met_names_its_unlisted_tasks_and_a_mechanism_is_listed_build_half() {
    let (_dir, clone) = world("floor", &format!("461 floor 2{WORDS}\n"));
    answered(&clone);
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [x] T09 landed\n- [ ] T81 a new guard, its policy\n",
    );
    let r = ranked(&clone, "");
    // the class first (462's unlisted performance task), then the floor's guarantee
    assert_eq!(
        names(&r.work)[..2],
        ["462 T550".to_owned(), "461 T81".to_owned()]
    );
    assert_eq!(
        r.work[1].work.command,
        "make builder-brief T=T81 F=461 KIND=build-half"
    );
    // met, and a feature the record names with no directory: neither names an unlisted task
    put(
        &clone.join(FILE),
        &format!("461 floor 1{WORDS}\n999 all{WORDS}\n"),
    );
    let r = ranked(&clone, "");
    assert!(names(&r.work).iter().all(|n| n.starts_with("462")));
}

// GUARD_EDIT_OK: feature 461 T237 - an unlisted measurement is offered KIND=measurement MEASURES=, never KIND=fix
#[test]
fn an_unlisted_measurement_is_offered_as_a_measurement_with_its_things_measured() {
    let (_dir, clone) = world("measure", &format!("461 floor 2{WORDS}\n"));
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [x] T09 landed\n- [ ] T81 trace the builds: which ran, whether each takes a slot, and what a fifth tree adds\n- [ ] T82 the same builds' slot, fixed\n",
    );
    let r = ranked(&clone, "");
    let of = |t: &str| r.work.iter().find(|w| w.work.name() == format!("461 {t}"));
    assert_eq!(
        of("T81").map(|w| w.work.command.as_str()),
        Some("make builder-brief T=T81 F=461 KIND=measurement MEASURES=3")
    );
    assert_eq!(
        of("T82").map(|w| w.work.command.as_str()),
        Some("make builder-brief T=T82 F=461 KIND=fix")
    );
}

// GUARD_EDIT_OK: feature 461 T94 - the reader skips an unlisted task that cannot start, as the set-down hook's picker does
#[test]
fn an_unlisted_task_that_cannot_start_is_never_the_pick() {
    let (_dir, clone) = world("waits", &format!("461 all{WORDS}\n"));
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T81 can start\n- [ ] T84 (waits: T81 lands) its wait\n- [ ] T85 after T81, its order\n- [ ] T86 it lands before T87\n- [ ] T87 waits on T86's landing\n- [ ] T88 a question for the GM\n- [ ] T89 a ruling holds it\n- [ ] T90 [perf] (waits: T81 lands) a class task waits too\n",
    );
    put(
        &clone.join("specs/461-landing-lane/gm-review.jsonl"),
        "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"may it go? (T88)\"}\n",
    );
    put(
        &clone.join("specs/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:set-down-461-x\", \"ruling\": \"continue\", \"utc\": \"2026-11-28T00:00:00Z\", \"what\": \"go on; do not start T89\"}\n",
    );
    let r = ranked(&clone, "");
    let unlisted = |r: &Ranking| -> Vec<String> {
        let ours = r
            .work
            .iter()
            .filter(|w| w.work.key == "461" && matches!(w.work.source, Source::Unlisted(_)));
        ours.map(|w| w.work.name()).collect()
    };
    assert_eq!(unlisted(&r), ["461 T81", "461 T86"]);
    // a ruling that holds the feature's new work names none of its tasks
    put(
        &clone.join("specs/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:set-down-461-y\", \"ruling\": \"accept\", \"utc\": \"2026-11-28T00:00:00Z\", \"what\": \"461 starts no new task\"}\n",
    );
    assert!(unlisted(&ranked(&clone, "")).is_empty());
    // a GM-review log that cannot be read names the task rather than hide it
    std::fs::remove_file(clone.join("specs/461-landing-lane/arbiter.jsonl")).unwrap();
    std::fs::write(
        clone.join("specs/461-landing-lane/gm-review.jsonl"),
        b"\xff\n",
    )
    .unwrap();
    assert!(unlisted(&ranked(&clone, "")).contains(&"461 T88".to_owned()));
}

// GUARD_EDIT_OK: feature 497 T02 - a wait clause naming two tasks was read as no wait
// 497 T02: a `(waits: ...)` clause naming several tasks holds its task until every one of them landed, as one naming a single task
// does. Found 2026-12-19: `make builder-next` offered 495 T40, its line opening `(waits: T38, T39 land)`, with both open.
#[test]
fn a_wait_clause_naming_several_tasks_holds_until_the_last_lands() {
    let (_dir, clone) = world("waits-several", &format!("461 all{WORDS}\n"));
    let offered = |t37: &str, t38: &str, t39: &str| -> Vec<String> {
        put(
            &clone.join("specs/461-landing-lane/tasks.md"),
            &format!("- [{t37}] T37 the types\n- [{t38}] T38 (waits: T37 lands) one\n- [{t39}] T39 (waits: T37 lands) two\n- [ ] T40 [kind: docs/tooling] (waits: T38, T39 land) both\n- [ ] T41 (waits: T37 and T39 land) by a word\n- [ ] T42 (waits: T37-T38, T40, and T41 land) a range among them\n"),
        );
        let r = ranked(&clone, "");
        let ours = r
            .work
            .iter()
            .filter(|w| w.work.key == "461" && matches!(w.work.source, Source::Unlisted(_)));
        ours.map(|w| w.work.name()).collect()
    };
    assert_eq!(offered(" ", " ", " "), ["461 T37"]);
    assert_eq!(offered("x", " ", " "), ["461 T38", "461 T39"]);
    // one of the two landed is not both, whichever it is
    assert_eq!(offered("x", "x", " "), ["461 T39"]);
    assert_eq!(offered("x", " ", "x"), ["461 T38", "461 T41"]);
    assert_eq!(offered("x", "x", "x"), ["461 T40", "461 T41"]);
}

// GUARD_EDIT_OK: feature 461 T82 - a verdict's Idle, both arms reached, so a test asks it with no unreached panic line
// A verdict's `Idle`, none for another verdict.
fn idle_of(v: crate::builder_queue::Verdict) -> Option<crate::builder_queue::Idle> {
    match v {
        crate::builder_queue::Verdict::Idle(i) => Some(i),
        _ => None,
    }
}

// The 2026-11-28 world with no class work: 461 given every builder, its phase 3 tasks unlisted, 462's disk tasks READY.
fn case(tag: &str) -> (TempDir, PathBuf) {
    let (dir, clone) = world(tag, &format!("461 all{WORDS}\n"));
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [x] T09 landed\n- [ ] T76 held by a tree\n- [ ] T81 phase 3, its policy\n- [ ] T82 phase 3, its wiring\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 disk\n- [ ] T301 disk\n",
    );
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    (dir, clone)
}

// GUARD_EDIT_OK: feature 461 T82 - the red-first case: the Stop guard names the policy's pick, not 462's disk task
#[test]
fn the_2026_11_28_case_the_stop_guard_names_461_s_phase_3_work_before_462_s_disk_tasks() {
    let (_dir, clone) = case("case-idle");
    answered(&clone);
    let i = idle_of(crate::builder_queue::idle(&clone, 3)).unwrap();
    let first: Vec<&str> = i.unlisted.iter().map(|u| u.tasks.as_str()).collect();
    assert_eq!(first, ["461 T81", "461 T82"]);
    // 461 T178: the first unlisted task is the pick, offered by its brief as a READY entry is (FR-012's builder tier queues nothing)
    assert_eq!(
        i.unlisted[0].command,
        "make builder-brief T=T81 F=461 KIND=fix"
    );
    // GUARD_EDIT_OK: feature 461 T82 - 462's READY work, which 461's unlisted work outranks by form, is never named: its brief departs
    assert_eq!((i.tasks.as_str(), i.command.as_str()), ("", ""));
    // the split itself: 461's first unlisted task is the pick, its second the rest ranked above 462's work; past them (as a
    // SCHED_OK ground passes them over) 462's is named
    let r = ranked(&clone, "");
    let all: Vec<&Ranked> = r.work.iter().collect();
    let (above, pick) = handout(&all);
    let pick = pick.map(|p| p.work.name());
    let above: Vec<String> = above.iter().map(|w| w.work.name()).collect();
    assert_eq!(
        (above, pick),
        (vec!["461 T82".to_owned()], Some("461 T81".to_owned()))
    );
    let (above, pick) = handout(&all[2..]);
    assert_eq!(
        (above.len(), pick.as_ref().map(|p| p.work.key.as_str())),
        (0, Some("462"))
    );
}

// GUARD_EDIT_OK: feature 461 T82 - a departure, the one test the brief and the Stop guard ask
#[test]
fn a_departure_is_work_ranked_below_the_pick_by_class_or_form_and_never_by_a_tie_break() {
    let (dir, clone) = case("case-departs");
    answered(&clone);
    let r = ranked(&clone, "");
    // the pick and the member below it, by name
    let departs = |r: &Ranking, key: &str, tasks: &[&str]| -> Option<(String, String)> {
        let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
        departs(r, &clone, key, &tasks).map(|(p, m)| (p.work.name(), m.work.name()))
    };
    let both = |p: &str, m: &str| Some((p.to_owned(), m.to_owned()));
    // 462's disk task departs from 461's pick; so does a task with no open box
    assert_eq!(departs(&r, "462", &["T533"]), both("461 T81", "462 T533"));
    assert!(departs(&r, "462", &["T999"]).is_some());
    // the pick itself (unlisted, its line not yet written), a bundle holding it, and another task of the `all` feature: none
    assert_eq!(departs(&r, "461", &["T81"]), None);
    assert_eq!(departs(&r, "461", &["T82", "T81"]), None);
    assert_eq!(departs(&r, "461", &["T82"]), None);
    // two `share` features: the name order is a tie-break, no departure
    put(&clone.join(FILE), "");
    let r = ranked(&clone, "");
    assert_eq!(r.work[0].work.key, "462");
    assert_eq!(departs(&r, "461", &["T81"]), None);
    // a class task outranks a feature's form: a perf box of 462 is no departure from 461's `all`, and 461's work departs from it
    put(&clone.join(FILE), &format!("461 all{WORDS}\n"));
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 [perf] disk, faster\n- [ ] T301 [bugfix] disk\n- [ ] T534 [perf] more disk\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(departs(&r, "462", &["T301"]), both("462 T533", "462 T301"));
    assert!(departs(&r, "461", &["T81"]).is_some());
    assert_eq!(departs(&r, "462", &["T534"]), None);
    // GUARD_EDIT_OK: feature 461 T114 - a bundle is asked member by member: a perf member hides no other member's departure
    assert_eq!(
        departs(&r, "462", &["T534", "T301"]),
        both("462 T533", "462 T301")
    );
    // nothing to rank: no departure
    assert_eq!(departs(&Ranking::default(), "462", &["T533"]), None);
    drop(dir);
}

// GUARD_EDIT_OK: feature 461 T82 - SCHED_OK's ground passes over the work it names, whole names only
#[test]
fn the_stop_guard_passes_over_the_work_a_sched_ok_line_names() {
    let (_dir, clone) = case("case-past");
    let past = |skip: &str| {
        let i = idle_of(crate::builder_queue::idle_past(&clone, 3, skip)).unwrap();
        let unlisted: Vec<String> = i.unlisted.iter().map(|u| u.tasks.clone()).collect();
        (unlisted, i.tasks, i.why)
    };
    // the owed repair first of all (461 T234); a ground naming no whole piece passes nothing over
    let (unlisted, tasks, why) = past("461 T8 waits on the GM");
    assert!(unlisted.is_empty());
    assert_eq!(
        (tasks.as_str(), why.as_str()),
        (
            "462 T301 (repair r1), a FRESH builder",
            "an owed repair (r1) first of all, then share"
        )
    );
    assert_eq!(
        past("462 T301 waits on the GM's word").0,
        ["461 T81", "461 T82"]
    );
    // every piece passed over: quiet
    let all = "461 T81 461 T82 462 T301 462 T533 wait";
    let quiet = crate::builder_queue::idle_past(&clone, 3, all);
    assert_eq!(quiet, crate::builder_queue::Verdict::Quiet);
    assert_eq!(idle_of(quiet), None);
}

// GUARD_EDIT_OK: feature 461 T178 - the red-first case: a feature with a builders' queue and no live start still has its class work
// 461 T178 (found 2026-11-29): under FR-012's builder tier nothing runs `make task-start`, so a feature worked by builders has no
// live start (461's one start, T107, was unstarted) and the class walk, which read only started features, named none of its open
// bugfix and performance tasks to a caller preferring no feature - `make builder-next` and the pool-idle Stop guard - while
// `make builder-done`, preferring its own feature, named them all. A feature holding a builders' queue is walked too.
#[test]
fn a_feature_with_a_builders_queue_and_no_live_start_names_its_class_work_to_every_caller() {
    let (_dir, clone) = world("queued-unstarted", "");
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"461-landing-lane\", \"task\": \"T107\", \"utc\": \"2026-11-28T11:42:55Z\"}\n{\"unstart\": {\"feature\": \"461-landing-lane\", \"task\": \"T107\"}, \"utc\": \"2026-11-28T12:23:42Z\"}\n",
    );
    let r = ranked(&clone, "");
    let classed: Vec<String> = r
        .work
        .iter()
        .filter(|w| w.class.is_some())
        .map(|w| w.work.name())
        .collect();
    assert_eq!(classed, ["462 T550", "461 T82"]);
    // a queue of another form (a page session's) walks no feature in: 9003's bugfix stays unnamed
    put(
        &clone.join("specs/9003-pages/tasks.md"),
        "- [ ] T1 [bugfix] a page defect\n",
    );
    put(
        &clone.join("specs/9003-pages/queue.txt"),
        "not a builders' queue\n",
    );
    let r = ranked(&clone, "");
    assert!(r.work.iter().all(|w| w.work.key != "9003"));
    // a feature set down, its set-down after no start, stays set down
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"461-landing-lane\", \"utc\": \"2026-11-28T13:00:00Z\"}\n",
    );
    assert!(ranked(&clone, "").work.iter().all(|w| w.work.key != "461"));
}

// GUARD_EDIT_OK: feature 464 T37 - the work whose hand-in is on origin/main, its box open
mod benefit;
// GUARD_EDIT_OK: feature 461 T248 - a bugfix against small performance work, and a stopped lane read as blocking
mod bugfix_rank;
mod closed;
mod half; // GUARD_EDIT_OK: feature 494 T81 - a task waiting on its closing half
          // GUARD_EDIT_OK: feature 470 T27 - an unlisted task and a READY entry held back by a held tree's paths
mod held;
// GUARD_EDIT_OK: feature 463 T77 - the ranking in the develop branch layout reads the pool's held trees from the common directory
mod layout;
mod left_rest;
mod moved; // 498 T05
mod on_main;
// GUARD_EDIT_OK: feature 461 T200 - an entry whose brief the sizing refuses is set aside, never the pick
mod single;
mod sized; // GUARD_EDIT_OK: feature 494 T43 - the handout names one task
           // GUARD_EDIT_OK: feature 470 T16 - an open FAITHFUL feature with no queue and no start, ranked as any other
mod unqueued;
// GUARD_EDIT_OK: feature 468 T186 - a task whose line develop lacks, at start-base develop, passed over with its wait named
mod unpromoted;
// 477 T344: the run list - only its work offered, in its order, its done line
mod run;
// 489 T72: the run list's tasks queued for a builder, the status line's count
mod queued;
// GUARD_EDIT_OK: feature 477 T539 - a tick-only task offered with the session's make tick, never a brief
mod tick_only;
// 477 T626: a [detection] task ranks first after an owed repair, above blocking
mod detection;
// 500 T62: a conversion whose close-out is under way elsewhere, passed over
mod closing;
// 491 T01: a feature `first` ranks after the showstoppers, ahead of every class and form
mod first;
mod fix_wait;
// 499 T73: a task its run-list builder found too early, passed over till its reason can have changed
mod early;
// 477 T649, 501 T23: class measurement ranks right after a feature `first`, ahead of every other class
mod measurement;
// 477 T640: a rolled-over tasks.md's parts read by the ranking's preload, no git start a part
mod parts;

// 461 T228: the BLOCKING class - a box tagged `[blocking]` (make task-add BLOCKING=1) - ranks above every other class, whatever the
// record's class lines say (`class none` too), and across every feature and form; the record cannot name it (the GM's standing rule,
// 2026-11-29: "this is blocking EVERYTHING"); its tag is read as the bugfix tag is, among the tags after the id.
#[test]
fn a_blocking_task_ranks_above_every_class_and_every_form() {
    assert!(blocking("[blocking] a red review stops the runner"));
    assert!(blocking("[bugfix] [blocking] after another tag"));
    assert!(!blocking("names a [blocking] tag in its prose"));
    assert!(!blocking("[bugfix] only"));
    let blocked = |key: &str, task: &str| Work {
        blocking: true,
        ..work(key, task, Source::Unlisted(9), false, false)
    };
    let p = parse(&format!(
        "class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n462 floor 1{WORDS}\n"
    ))
    .unwrap();
    let w = || {
        vec![
            work("462", "T1", Source::Entry(1), false, false),
            work("461", "T2", Source::Entry(1), false, false),
            work("451", "T3", Source::Entry(1), true, false),
            work("451", "T4", Source::Entry(2), false, true),
            blocked("464", "T113"),
        ]
    };
    let r = rank(&p, w(), &[], "461");
    assert_eq!(
        names(&r),
        vec!["464 T113", "451 T3", "451 T4", "462 T1", "461 T2"]
    );
    assert_eq!(r[0].class, Some(Class::Blocking));
    assert_eq!(r[0].why, "class blocking first, then feature 464 (share)");
    // `class none` ranks no class of the record's, but blocking work still stands first
    let none = parse(&format!("class none{WORDS}\n")).unwrap();
    assert_eq!(names(&rank(&none, w(), &[], ""))[0], "464 T113");
    // a blocking task that is also a bugfix ranks as blocking
    let mut both = w();
    both[4].bugfix = true;
    assert_eq!(rank(&p, both, &[], "")[0].class, Some(Class::Blocking));
    // the record cannot name the class: its rank is no record's to move
    let why = parse(&format!("class blocking{WORDS}\n")).unwrap_err();
    let named = why.contains("line 1: class blocking is no record line");
    assert!(named, "{why}");
}

// 461 T228: an unlisted `[blocking]` task of a `share` feature no queue line names is put forward, first, by the one reader - as an
// unlisted bugfix is - and a brief for anything else departs from it.
#[test]
fn the_one_reader_names_an_unlisted_blocking_task_first() {
    let (_dir, clone) = world(
        "blocking",
        &format!("class perf{WORDS}\nclass bugfix{WORDS}\n"),
    );
    answered(&clone);
    put(
        &clone.join("specs/464-develop-to-main-tier/tasks.md"),
        "- [x] T01 landed\n- [ ] T113 [bugfix] [blocking] a red review stops the runner\n",
    );
    put(
        &clone.join("specs/464-develop-to-main-tier/queue.txt"),
        "T01 fix crates=- files=-\n",
    );
    let r = ranked(&clone, "462");
    assert_eq!(
        (
            r.work[0].work.name(),
            r.work[0].class,
            r.work[0].work.command.as_str()
        ),
        (
            "464 T113".to_owned(),
            Some(Class::Blocking),
            "make builder-brief T=T113 F=464 KIND=fix"
        )
    );
    let (pick, me) = departs(&r, &clone, "462", &["T533".to_owned()]).unwrap();
    assert_eq!((pick.work.name(), me.class), ("464 T113".to_owned(), None));
    assert!(asked(&clone, "464", &["T113".to_owned()], &BTreeMap::new()).blocking);
}

// GUARD_EDIT_OK: feature 468 T248 - lane-225's fix-up: the handout of no work, its early return reached
// 461 T82: a ranking with no work hands out nothing - no pick and nothing above it.
#[test]
fn the_handout_of_no_work_is_no_pick_and_nothing_above_it() {
    let (above, pick) = handout(&[]);
    assert!(above.is_empty() && pick.is_none());
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the specs directory listed once a ranking
// 477 T356: a ranking lists `specs/` once, however many features it asks the directory of (each ask listed the 400 entries
// again, 99M of a 2.14G-instruction free-tree Stop, callgrind 2026-12-10); outside a ranking each ask lists afresh, and the
// directory found is the first by name whose key matches and that holds a tasks.md.
#[test]
fn a_ranking_lists_the_specs_directory_once() {
    let t = TempDir::new("dir-of-listed");
    put(&t.path().join("specs/470-b/tasks.md"), "");
    put(&t.path().join("specs/470-a/spec.md"), "");
    put(&t.path().join("specs/471-c/tasks.md"), "");
    LISTED.set(0);
    {
        let _scope = super::super::memo::Scope::begin();
        assert_eq!(dir_of(t.path(), "470"), Some(t.path().join("specs/470-b")));
        assert_eq!(dir_of(t.path(), "471"), Some(t.path().join("specs/471-c")));
        assert_eq!(dir_of(t.path(), "472"), None);
    }
    assert_eq!(LISTED.get(), 1);
    put(&t.path().join("specs/472-d/tasks.md"), "");
    assert_eq!(dir_of(t.path(), "472"), Some(t.path().join("specs/472-d")));
    assert_eq!(dir_of(Path::new("/nonexistent-477-t356"), "472"), None);
    assert_eq!(LISTED.get(), 3);
}

// Would catch a pass for another reason - a reviewer's note, a SCHED_OK - counted as held for the GM's go, or one he holds missed.
#[test]
fn only_the_pieces_the_gm_s_go_holds_are_counted_as_his() {
    use super::passed::{gm_held, Passed};
    let passed = |why: &str| Passed {
        name: "489 T73".to_owned(),
        why: why.to_owned(),
    };
    let all = [
        passed("held for the GM's go, make pool-hold (a reason; make pool-hold CLEAR=1 lifts it)"),
        passed("a reviewer's note holds it"),
        passed("SCHED_OK passes it"),
    ];
    assert_eq!(gm_held(&all), 1);
    assert_eq!(gm_held(&[]), 0);
}
