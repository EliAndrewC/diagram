// The builders' scheduling policy: the record read or refused by its line, its default, the [bugfix] tag, the ranking's steps,
// and the case the policy was made for, a feature given every builder.

use std::path::{Path, PathBuf};

use super::*;
use crate::testkit::OPEN_SPEC;
use karo_os::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn tree(path: &str, feature: &str, tasks: &[&str]) -> Tree {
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
        status_line: false,
        measurement: false,
        benefit: None,
    }
}

pub(super) fn names(r: &[Ranked]) -> Vec<String> {
    r.iter().map(|r| r.work.name()).collect()
}

const WORDS: &str = " note=the GM 2026-11-28: \"his words\"";

#[test]
fn the_record_is_read_line_by_line_and_each_malformed_line_is_named() {
    let text = format!("# the policy\n\nclass bugfix{WORDS}\nclass perf{WORDS}\n461 all{WORDS}\n462 floor 2{WORDS}\n451 share{WORDS}\n");
    let p = policy(&text);
    assert_eq!(p.classes, vec![Class::Bugfix, Class::Perf]);
    assert_eq!(
        (p.form("461"), p.form("462"), p.form("451"), p.form("9")),
        (Form::All, Form::Floor(2), Form::Share, Form::Share)
    );
    let bad = format!("class bugfix\nclass speed{WORDS}\nclass perf{WORDS}\nclass perf{WORDS}\n");
    let why = super::parse(&(toml(&bad) + "[461]\nform = \"all\"\n[feature]\nform = \"all\"\n"));
    let why = why.unwrap_err();
    let lines: Vec<&str> = why.lines().collect();
    assert_eq!(lines.len(), 5, "{why}");
    assert!(lines[0].starts_with(".settings/builder-policy.toml entry 1: it carries no note="));
    assert!(lines[1].contains("entry 2: `speed` is no class"));
    assert!(lines[2].contains("entry 4: class perf is given twice"));
    // a feature's form is not git's to hold: the line is refused with the command that keeps it
    assert!(
        lines[3].contains("entry 5: a feature's form is not kept in git: make feature-rank F=461")
    );
    assert!(lines[4].contains("entry 6: no line of the policy"));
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
    put(&dir.join(FILE), "class = 1\n");
    let r = read(&dir);
    assert!(!r.absent);
    assert_eq!(r.policy, Policy::default());
    assert!(r.why.contains("entry 1: no line of the policy"));
    assert!(r.why.ends_with("every feature share)"));
    put(&dir.join(FILE), "# no class line\n");
    put(
        &dir.join(".git").join(forms::FILE),
        &format!("461 all{WORDS}\n"),
    );
    let r = read(&dir);
    assert_eq!((r.why.as_str(), r.absent), ("", false));
    // no class line: the default's three stand
    assert_eq!(
        r.policy.classes,
        vec![Class::Measurement, Class::Perf, Class::Bugfix]
    );
    assert_eq!(r.policy.form("461"), Form::All);
    // a form that does not read is said, the others kept
    put(
        &dir.join(".git").join(forms::FILE),
        &format!("461 all{WORDS}\n462 most{WORDS}\n"),
    );
    let r = read(&dir);
    assert_eq!(r.policy.form("461"), Form::All);
    assert!(
        r.why.starts_with("pool-features.txt: `most` is no form"),
        "{}",
        r.why
    );
}

// The class lines `text` as the record holds them, a table each.
fn toml(text: &str) -> String {
    let table = |l: &str| {
        let (name, note) = l.split_once(" note=").unwrap_or((l, ""));
        let note = serde_json::json!(note);
        format!(
            "[[class]]
name = \"{name}\"
note = {note}
"
        )
    };
    let classes = text.lines().filter_map(|l| l.strip_prefix("class "));
    classes.map(table).collect()
}

// The policy of the class lines `text`.
fn parse(text: &str) -> Result<Policy, String> {
    super::parse(&toml(text))
}

// Catches the TOML record's classes read out of their order, a class with no words of the GM's or an unknown entry taken in silence,
// and a file that does not parse read as one that sets nothing.
#[test]
fn the_toml_record_ranks_its_classes_in_order_and_refuses_what_it_does_not_know() {
    let class = |name: &str| format!("[[class]]\nname = \"{name}\"\nnote = \"his words\"\n");
    let both = class("bugfix") + &class("perf");
    let of = |text: &str| super::parse(text).map(|p| p.classes);
    assert_eq!(of(&both), Ok(vec![Class::Bugfix, Class::Perf]));
    assert_eq!(of(&class("none")), Ok(Vec::new()));
    assert_eq!(of("# words\n"), Ok(Policy::default().classes));
    for (text, why) in [
        (
            "[[class]]\nname = \"perf\"\n",
            "entry 1: it carries no note=",
        ),
        ("other = 1\n", "entry 1: no line of the policy"),
        ("class = \"perf\"\n", "entry 1: no line of the policy"),
        (
            "[503]\nform = \"all\"\n",
            "a feature's form is not kept in git",
        ),
        ("[[class", "does not parse"),
    ] {
        let said = of(text).unwrap_err();
        assert!(said.contains(why) && said.contains(FILE), "{text}: {said}");
    }
    let dir = TempDir::new("policy-toml");
    put(&dir.join(FILE), &both);
    assert_eq!(read(&dir).policy.classes, [Class::Bugfix, Class::Perf]);
}

// `text`'s class lines, and its features' lines.
fn split(text: &str) -> (String, String) {
    let feature = |l: &&str| l.starts_with(|c: char| c.is_ascii_digit());
    let (forms, classes): (Vec<&str>, Vec<&str>) = text.lines().partition(feature);
    let joined = |l: &[&str]| l.iter().fold(String::new(), |t, l| t + l + "\n");
    (joined(&classes), joined(&forms))
}

// The policy whose class lines and features' lines `text` gives together.
fn policy(text: &str) -> Policy {
    let dir = TempDir::new("policy-of");
    let (classes, forms) = split(text);
    put(&dir.join(forms::FILE), &forms);
    Policy {
        features: forms::read(&dir).0,
        ..parse(&classes).unwrap()
    }
}

// `text`'s class lines written to the record of `clone` and its features' lines beside the pool.
fn record(clone: &Path, text: &str) {
    let (classes, forms) = split(text);
    put(&clone.join(FILE), &toml(&classes));
    put(&clone.join(".git").join(forms::FILE), &forms);
}

// The repository's own record parses.
#[test]
fn the_repository_s_record_parses() {
    // parses, whatever lines the GM's words add (the crate's `reads` names `.settings/builder-policy.toml`, so an edit re-runs this)
    assert!(super::parse(include_str!(
        "../../../../../../../.settings/builder-policy.toml"
    ))
    .is_ok());
}

#[test]
fn class_none_ranks_no_class_and_stands_alone() {
    let p = policy(&format!("class none{WORDS}\n461 all{WORDS}\n"));
    assert!(p.classes.is_empty());
    let w = vec![
        work("462", "T1", Source::Unlisted(1), true, true),
        work("461", "T2", Source::Unlisted(1), false, false),
    ];
    assert_eq!(names(&rank(&p, w, &[], "")), vec!["461 T2", "462 T1"]);
    for bad in [
        "class none{W}\nclass perf{W}\n",
        "class perf{W}\nclass none{W}\n",
    ] {
        let why = parse(&bad.replace("{W}", WORDS)).unwrap_err();
        assert!(why.contains("entry 2: class none stands alone"), "{why}");
    }
}

// THE CASE THE POLICY WAS MADE FOR: 462's disk entries were handed builders while 461's phase 3 tasks stood ready, asked from a
// 462 tree (`make builder-done`'s caller) and from the Stop guard (no caller). Under `461 all`, every pick is 461's while one
// stands ready, and a performance or bugfix task of any feature goes ahead of both.
#[test]
fn the_2026_11_28_case_a_feature_given_every_builder_is_picked_over_the_caller_s_queue() {
    let p = policy(&format!(
        "class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n"
    ));
    let ready = || {
        vec![
            work("462", "T533", Source::Unlisted(1), false, false),
            work("462", "T301", Source::Unlisted(2), false, false),
            work("461", "T81", Source::Unlisted(4), false, false),
            work("461", "T77", Source::Unlisted(3), false, false),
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
    w.push(work("462", "T550", Source::Unlisted(9), true, false));
    w.push(work("451", "T600", Source::Unlisted(1), false, true));
    let r = rank(&p, w, &[], "462");
    assert_eq!(&names(&r)[..3], &["462 T550", "451 T600", "461 T77"]);
    assert_eq!(r[0].why, "class perf first, then feature 462 (share)");
    assert_eq!(r[0].class, Some(Class::Perf));
    // with no policy line for 461, the caller's own queue is preferred
    let r = rank(&Policy::default(), ready(), &[], "462");
    assert_eq!(names(&r)[0], "462 T533");
    let r = rank(&Policy::default(), ready(), &[], "");
    assert_eq!(names(&r)[0], "461 T77");
}

// A floor not yet met ranks first, even over `all`; met, its feature fills only what no other contends for.
#[test]
fn a_floor_is_a_guarantee_until_met_and_then_ranks_last() {
    let p = policy(&format!("461 all{WORDS}\n462 floor 1{WORDS}\n"));
    let w = || {
        vec![
            work("451", "T1", Source::Unlisted(1), false, false),
            work("461", "T2", Source::Unlisted(1), false, false),
            work("462", "T3", Source::Unlisted(1), false, false),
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

// Within one feature and form: its tasks in their boxes' order. An OWED REPAIR
// OR FIX-UP of the lane ranks first of all, above every class, `[blocking]` included, since its open batch waits on it; ranked by
// its task's class, a fix-up would be refused as a departure from a blocking pick.
#[test]
fn within_a_feature_its_boxes_order_and_an_owed_repair_first_of_all() {
    let p = Policy::default();
    let blocked = Work {
        blocking: true,
        ..work("464", "T113", Source::Unlisted(0), false, true)
    };
    let w = vec![
        work("461", "T5", Source::Unlisted(7), false, false),
        work("461", "T4", Source::Unlisted(5), false, false),
        work("461", "T3", Source::Unlisted(2), false, false),
        work("461", "T2", Source::Repair("r1".to_owned()), false, false),
        work("451", "T1", Source::Unlisted(3), true, false),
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

// A feature's repairs stand in their filing order, by number: r2 before r10, which text would put first; an id that is no `r<n>`
// after them, and every repair before the open tasks.
#[test]
fn a_features_repairs_rank_by_their_number_never_as_text() {
    let repair =
        |task: &str, id: &str| work("461", task, Source::Repair(id.to_owned()), false, false);
    let w = vec![
        work("461", "T5", Source::Unlisted(0), false, false),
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

// A checkout, its trees under `.worktrees/`: 461 with no spec, its open tasks reached by their class or its form alone; 462 open,
// with disk tasks; a pool of two trees with one free, a repair of 462's, and the policy's record as given.
fn world(tag: &str, policy: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("policy-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    crate::testkit::git(&clone, &["init", "-q"]);
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), "- [x] T09 landed\n- [ ] T76 held by a tree\n- [ ] T81 phase 3, its policy\n- [ ] T82 [bugfix] phase 3, a defect\n- [ ] T83 built, its carry owed\n- [ ] GM the GM's box\n");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T533 disk\n- [ ] T301 disk\n- [ ] T550 [perf] faster\n",
    );
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/spec.md"),
        OPEN_SPEC,
    );
    let pool = r#"{"trees": [{"tree": "<C>/.worktrees/b0", "feature": "461", "tasks": ["T76"], "since": ""}, {"tree": "<C>/.worktrees/b1", "feature": "", "tasks": [], "since": ""}]}"#;
    put(
        &clone.join(".git/builder-pool.json"),
        &pool.replace("<C>", &clone.to_string_lossy()),
    );
    let sha = "0123456789abcdef0123456789abcdef01234567";
    crate::testkit::git(
        &clone,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ],
    );
    crate::testkit::git(&clone, &["update-ref", "refs/karo/done/461-T83", "HEAD"]);
    put(
        &clone.join(".git/karo-lane/repairs.jsonl"),
        "{\"repair\": \"r1\", \"feature\": \"462-efficiency-backlog\", \"tasks\": [\"T301\"], \"kind\": \"fix\", \"batch\": \"462-1\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"a.log\"}\n",
    );
    put(
        &clone.join(".git/karo-lane/lane.jsonl"),
        &format!("{{\"utc\": \"2026-11-28T02:54:14Z\", \"event\": \"eject\", \"batch\": \"462-1\", \"change\": \"{sha}\", \"repair\": \"r1\"}}\n"),
    );
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"462-efficiency-backlog\", \"task\": \"T533\", \"utc\": \"2026-11-28T00:38:50Z\"}\n{\"feature\": \"461-landing-lane\", \"task\": \"T76\", \"utc\": \"2026-11-28T03:17:45Z\"}\n",
    );
    if !policy.is_empty() {
        record(&clone, policy);
    }
    (dir, clone)
}

// The world with its repair answered and five tasks of 462: T1 and T2 name one crate, T3 another, T4 and T5 one file.
pub(super) fn sweep_world() -> (TempDir, PathBuf) {
    let (dir, clone) = world("sweep", &format!("462 all{WORDS}\n"));
    answered(&clone);
    let of = clone.join("specs/open/features/462-efficiency-backlog");
    karo_os::testkit::tasks::put(&of, "- [ ] T1 [touches: rust/guard/shared/lane/src/a.rs] one\n- [ ] T2 [touches: rust/guard/shared/lane/src/b.rs] its sibling\n- [ ] T3 [touches: rust/guard/shared/text/src/c.rs] another\n- [ ] T4 [touches: docs/a.md] one\n- [ ] T5 [touches: docs/a.md] two\n");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/461-landing-lane"),
        "- [x] T09 landed\n",
    );
    (dir, clone)
}

// The world's repair r1 answered: no repair of the lane is owed, so the class and form rules the test is about decide the pick
// (an owed repair ranks first of all).
fn answered(clone: &Path) {
    std::fs::remove_file(clone.join(".git/karo-lane/repairs.jsonl")).unwrap();
}

#[test]
fn the_one_reader_ranks_the_clone_s_work_by_its_record() {
    let (_dir, clone) = world(
        "ranked",
        &format!("class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n"),
    );
    let r = ranked(&clone, "462");
    assert_eq!(r.read.why, "");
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
            "462 T301 Unlisted(0) make builder-brief T=T301 F=462 KIND=fix",
            "462 T533 Unlisted(1) make builder-brief T=T533 F=462 KIND=fix",
        ]
    );
    // the record absent: the default, the caller's own queue next after the classes - 461's unlisted T81 is no longer put
    // forward, but its unlisted bugfix still is, with its class, though 461 is a share feature (the class ranks across every
    // feature, as it does for performance work)
    std::fs::remove_file(clone.join(FILE)).unwrap();
    std::fs::remove_file(clone.join(".git").join(forms::FILE)).unwrap();
    let r = ranked(&clone, "462");
    assert!(r.read.absent);
    assert_eq!(
        names(&r.work),
        vec!["462 T301", "462 T550", "461 T82", "462 T301", "462 T533"]
    );
    assert_eq!(r.work[2].class, Some(Class::Bugfix));
    // a feature set down offers no unlisted bugfix (the active walk's test)
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"461-landing-lane\", \"utc\": \"2026-11-28T09:00:00Z\"}\n",
    );
    let r = ranked(&clone, "");
    assert!(r.work.iter().all(|w| w.work.key != "461"));
}

// A repair keeps the class of its own task's box, though it ranks first of all whatever that class; a repair of a feature with no
// directory has none.
#[test]
fn a_repair_is_classed_by_its_own_task_s_box() {
    let (_dir, clone) = world("repair-class", "");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T533 disk\n- [ ] T301 [perf] disk, faster\n",
    );
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/plan.md"),
        "",
    );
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
    // the gather without its passed list: the repair alone, nothing unlisted
    let all = gather(&Policy::default(), &g);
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
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/461-landing-lane"),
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
    record(&clone, &format!("461 floor 1{WORDS}\n999 all{WORDS}\n"));
    let r = ranked(&clone, "");
    assert!(names(&r.work).iter().all(|n| n.starts_with("462")));
}

// An unlisted measurement is offered KIND=measurement MEASURES=, never KIND=fix.
#[test]
fn an_unlisted_measurement_is_offered_as_a_measurement_with_its_things_measured() {
    let (_dir, clone) = world("measure", &format!("461 floor 2{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), "- [x] T09 landed\n- [ ] T81 trace the builds: which ran, whether each takes a slot, and what a fifth tree adds\n- [ ] T82 the same builds' slot, fixed\n");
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

// The reader skips an unlisted task that cannot start, as the set-down hook's picker does.
#[test]
fn an_unlisted_task_that_cannot_start_is_never_the_pick() {
    let (_dir, clone) = world("waits", &format!("461 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), "- [ ] T81 can start\n- [ ] T84 (waits: T81 lands) its wait\n- [ ] T85 after T81, its order\n- [ ] T86 it lands before T87\n- [ ] T87 waits on T86's landing\n- [ ] T88 a question for the GM\n- [ ] T89 a ruling holds it\n- [ ] T90 [perf] (waits: T81 lands) a class task waits too\n");
    put(
        &clone.join("specs/open/features/461-landing-lane/gm-review.jsonl"),
        "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"may it go? (T88)\"}\n",
    );
    put(
        &clone.join("specs/open/features/461-landing-lane/arbiter.jsonl"),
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
        &clone.join("specs/open/features/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:set-down-461-y\", \"ruling\": \"accept\", \"utc\": \"2026-11-28T00:00:00Z\", \"what\": \"461 starts no new task\"}\n",
    );
    assert!(unlisted(&ranked(&clone, "")).is_empty());
    // its question answered, the task can start
    std::fs::remove_file(clone.join("specs/open/features/461-landing-lane/arbiter.jsonl")).unwrap();
    let common = clone.join(".git");
    karo_records::gm_questions::close(&common, "461#0", "answered", &[], "t").unwrap();
    assert!(unlisted(&ranked(&clone, "")).contains(&"461 T88".to_owned()));
}

// A `(waits: ...)` clause naming several tasks holds its task until every one of them landed, as one naming a single task does.
#[test]
fn a_wait_clause_naming_several_tasks_holds_until_the_last_lands() {
    let (_dir, clone) = world("waits-several", &format!("461 all{WORDS}\n"));
    let offered = |t37: &str, t38: &str, t39: &str| -> Vec<String> {
        karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), &format!("- [{t37}] T37 the types\n- [{t38}] T38 (waits: T37 lands) one\n- [{t39}] T39 (waits: T37 lands) two\n- [ ] T40 [kind: docs/tooling] (waits: T38, T39 land) both\n- [ ] T41 (waits: T37 and T39 land) by a word\n- [ ] T42 (waits: T37-T38, T40, and T41 land) a range among them\n"));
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

// A verdict's `Idle`, none for another verdict; both arms are reached, so a test asks it with no unreached panic line.
fn idle_of(v: crate::builder_queue::Verdict) -> Option<crate::builder_queue::Idle> {
    match v {
        crate::builder_queue::Verdict::Idle(i) => Some(i),
        _ => None,
    }
}

// The world of the case above with no class work: 461 given every builder, its phase 3 tasks unlisted, 462's disk tasks open.
fn case(tag: &str) -> (TempDir, PathBuf) {
    let (dir, clone) = world(tag, &format!("461 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), "- [x] T09 landed\n- [ ] T76 held by a tree\n- [ ] T81 phase 3, its policy\n- [ ] T82 phase 3, its wiring\n");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T533 disk\n- [ ] T301 disk\n",
    );
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    (dir, clone)
}

// The Stop guard names the policy's pick, not 462's disk task.
#[test]
fn the_2026_11_28_case_the_stop_guard_names_461_s_phase_3_work_before_462_s_disk_tasks() {
    let (_dir, clone) = case("case-idle");
    answered(&clone);
    let i = idle_of(crate::builder_queue::idle(&clone, 3)).unwrap();
    let first: Vec<&str> = i.unlisted.iter().map(|u| u.tasks.as_str()).collect();
    assert_eq!(first, ["461 T81", "461 T82", "462 T301", "462 T533"]);
    // the first unlisted task is the pick, offered by its brief
    assert_eq!(
        i.unlisted[0].command,
        "make builder-brief T=T81 F=461 KIND=fix"
    );
    // a task is never the verdict's repair
    assert_eq!((i.tasks.as_str(), i.command.as_str()), ("", ""));
    // the split itself: 461's first task is the pick, the rest after it; past 461's (as a SCHED_OK ground passes them over) 462's first
    let r = ranked(&clone, "");
    let all: Vec<&Ranked> = r.work.iter().collect();
    let (above, pick) = handout(&all);
    let pick = pick.map(|p| p.work.name());
    let above: Vec<String> = above.iter().map(|w| w.work.name()).collect();
    let rest = ["461 T82", "462 T301", "462 T533"].map(str::to_owned);
    assert_eq!((above, pick), (rest.to_vec(), Some("461 T81".to_owned())));
    let (above, pick) = handout(&all[2..]);
    assert_eq!(
        (above.len(), pick.as_ref().map(|p| p.work.key.as_str())),
        (1, Some("462"))
    );
}

// A departure, the one test the brief and the Stop guard ask.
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
    // the pick itself, a bundle holding it, and another task of the `all` feature: none
    assert_eq!(departs(&r, "461", &["T81"]), None);
    assert_eq!(departs(&r, "461", &["T82", "T81"]), None);
    assert_eq!(departs(&r, "461", &["T82"]), None);
    // two `share` features: the name order is a tie-break, no departure
    record(&clone, "");
    let r = ranked(&clone, "");
    assert_eq!(r.work[0].work.key, "462");
    assert_eq!(departs(&r, "461", &["T81"]), None);
    // a class task outranks a feature's form: a perf box of 462 is no departure from 461's `all`, and 461's work departs from it
    record(&clone, &format!("461 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T533 [perf] disk, faster\n- [ ] T301 [bugfix] disk\n- [ ] T534 [perf] more disk\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(departs(&r, "462", &["T301"]), both("462 T533", "462 T301"));
    assert!(departs(&r, "461", &["T81"]).is_some());
    assert_eq!(departs(&r, "462", &["T534"]), None);
    // a bundle is asked member by member: a perf member hides no other member's departure
    assert_eq!(
        departs(&r, "462", &["T534", "T301"]),
        both("462 T533", "462 T301")
    );
    // nothing to rank: no departure
    assert_eq!(departs(&Ranking::default(), "462", &["T533"]), None);
    drop(dir);
}

// A `SCHED_OK`'s ground passes over the work it names, whole names only.
#[test]
fn the_stop_guard_passes_over_the_work_a_sched_ok_line_names() {
    let (_dir, clone) = case("case-past");
    let past = |skip: &str| {
        let i = idle_of(crate::builder_queue::idle_past(&clone, 3, skip)).unwrap();
        let unlisted: Vec<String> = i.unlisted.iter().map(|u| u.tasks.clone()).collect();
        (unlisted, i.tasks, i.why)
    };
    // the owed repair first of all; a ground naming no whole piece passes nothing over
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
        ["461 T81", "461 T82", "462 T533"]
    );
    // every piece passed over: quiet
    let all = "461 T81 461 T82 462 T301 462 T533 wait";
    let quiet = crate::builder_queue::idle_past(&clone, 3, all);
    assert_eq!(quiet, crate::builder_queue::Verdict::Quiet);
    assert_eq!(idle_of(quiet), None);
}

// A builder is briefed with no `make task-start`, so a feature worked by builders has no live start. An open feature its last review
// passed is therefore walked too: with only started features read, the class walk would name none of its open bugfix and performance
// tasks to a caller preferring no feature - `make builder-next` and the pool-idle Stop guard - while `make builder-done`, preferring its
// own feature, names them all.
#[test]
fn an_open_feature_with_no_live_start_names_its_class_work_to_every_caller() {
    let (_dir, clone) = world("open-unstarted", "");
    put(
        &clone.join("specs/open/features/461-landing-lane/spec.md"),
        OPEN_SPEC,
    );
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
    // a feature set down, its set-down after no start, stays set down
    put(
        &clone.join(".git/set-downs.jsonl"),
        "{\"feature\": \"461-landing-lane\", \"utc\": \"2026-11-28T13:00:00Z\"}\n",
    );
    assert!(ranked(&clone, "").work.iter().all(|w| w.work.key != "461"));
}

mod benefit;
mod bugfix_rank;
mod closed;
mod designated;
mod goal;
mod half;
mod held;
mod layout;
mod left_rest;
mod moved;
mod on_main;
mod single;
mod sized;
mod status_line;
mod unqueued;
// a task whose line develop lacks, passed over with its wait named
mod unpromoted;
// the run list: only its work offered, in its order, its done line
mod run;
// the run list's tasks queued for a builder, the status line's count
mod queued;
// that count kept between rankings
mod count;
mod tick_only;
// a [detection] task ranks first after an owed repair, above blocking
mod detection;
// a conversion whose close-out is under way elsewhere, passed over
mod closing;
// a feature `first` ranks after the showstoppers, ahead of every class and form
mod first;
mod fix_wait;
// a task its run-list builder found too early, passed over till its reason can have changed
mod early;
// class measurement ranks right after a feature `first`, ahead of every other class
mod measurement;
// the tasks that are files read by the ranking's preload, no git start a part
mod parts;

mod reads_once;

// The BLOCKING class - a box tagged `[blocking]` (make task-add BLOCKING=1) - ranks above every class the record names (`class
// none` too), only `[detection]` standing before it, and across every feature and form; the record cannot name it, since such a
// defect stops everyone's work whatever the policy of the day. Its tag is read as the bugfix tag is, among the tags after the id.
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
    let p = policy(&format!(
        "class perf{WORDS}\nclass bugfix{WORDS}\n461 all{WORDS}\n462 floor 1{WORDS}\n"
    ));
    let w = || {
        vec![
            work("462", "T1", Source::Unlisted(1), false, false),
            work("461", "T2", Source::Unlisted(1), false, false),
            work("451", "T3", Source::Unlisted(1), true, false),
            work("451", "T4", Source::Unlisted(2), false, true),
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
    let named = why.contains("entry 1: class blocking is no record line");
    assert!(named, "{why}");
}

// An unlisted `[blocking]` task of a `share` feature is put forward, first, by the one reader - as an
// unlisted bugfix is - and a brief for anything else departs from it.
#[test]
fn the_one_reader_names_an_unlisted_blocking_task_first() {
    let (_dir, clone) = world(
        "blocking",
        &format!("class perf{WORDS}\nclass bugfix{WORDS}\n"),
    );
    answered(&clone);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/464-develop-to-main-tier"),
        "- [x] T01 landed\n- [ ] T113 [bugfix] [blocking] a red review stops the runner\n",
    );
    put(
        &clone.join("specs/open/features/464-develop-to-main-tier/spec.md"),
        OPEN_SPEC,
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

// A ranking with no work hands out nothing: no pick and nothing above it.
#[test]
fn the_handout_of_no_work_is_no_pick_and_nothing_above_it() {
    let (above, pick) = handout(&[]);
    assert!(above.is_empty() && pick.is_none());
}

// A ranking lists `specs/` once, however many features it asks the directory of, since each listing reads hundreds of entries;
// outside a ranking each ask lists afresh, and the directory found is the first by name whose key matches and that holds a
// tasks.md.
#[test]
fn a_ranking_lists_the_specs_directory_once() {
    let t = TempDir::new("dir-of-listed");
    put(&t.path().join("specs/open/features/470-b/tasks.md"), "");
    put(&t.path().join("specs/open/features/470-a/spec.md"), "");
    put(&t.path().join("specs/open/features/471-c/tasks.md"), "");
    LISTED.set(0);
    {
        let _scope = super::super::memo::Scope::begin();
        assert_eq!(
            dir_of(t.path(), "470"),
            Some(t.path().join("specs/open/features/470-b"))
        );
        assert_eq!(
            dir_of(t.path(), "471"),
            Some(t.path().join("specs/open/features/471-c"))
        );
        assert_eq!(dir_of(t.path(), "472"), None);
    }
    assert_eq!(LISTED.get(), 1);
    put(&t.path().join("specs/open/features/472-d/tasks.md"), "");
    assert_eq!(
        dir_of(t.path(), "472"),
        Some(t.path().join("specs/open/features/472-d"))
    );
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
