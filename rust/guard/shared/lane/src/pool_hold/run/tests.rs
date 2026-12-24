// The run list's record - its words read with each task's depth, set and ended beside the pause and the hold (neither losing the
// other), a filing held under it, and under `FOLLOW=1` a listed task's follow-up joining the end of the list, its depth counting
// down; past the cap the next one is held.

use super::super::{hold_filed_as, hold_filed_by, holding, path, pause, paused, resume};
use super::*;
use l7r_base::tempdir::TempDir;

fn common(tag: &str) -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new(&format!("pool-run-{tag}"));
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    (dir, common)
}

fn names(r: &Run) -> Vec<&str> {
    r.tasks.iter().map(String::as_str).collect()
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn the_words_are_read_with_each_task_s_own_depth() {
    let got = parse("477 T343:3, 477 T151:0 451 T3 468:T108 477:T9:1 r224:2").unwrap();
    let want: Vec<(String, Option<u64>)> = [
        ("477 T343", Some(3)),
        ("477 T151", Some(0)),
        ("451 T3", None),
        ("468 T108", None),
        ("477 T9", Some(1)),
        ("r224", Some(2)),
    ]
    .into_iter()
    .map(|(n, d)| (n.to_owned(), d))
    .collect();
    assert_eq!(got, want);
    assert!(parse("477 T343:x")
        .unwrap_err()
        .contains("a task's depth is a whole number"));
    assert!(parse("T343:3").unwrap_err().contains("names no feature"));
    assert!(parse("").is_err());
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_run_is_set_and_ended_beside_the_pause_and_the_hold() {
    let (_d, common) = common("set");
    assert_eq!(read(&common), None);
    assert_eq!(clear(&common), Ok(None));
    super::super::set(&common, &["468 T1".to_owned()], "the GM's go", "u").unwrap();
    set(
        &common,
        &parse("477 T343:3 477 T151").unwrap(),
        ("a chosen set", "2026-12-10T08:00:00Z"),
        (true, 2, 10),
    )
    .unwrap();
    let r = read(&common).unwrap();
    assert_eq!(names(&r), ["477 T343", "477 T151"]);
    assert_eq!(
        (r.follow, r.cap, r.reason.as_str()),
        (true, 10, "a chosen set")
    );
    assert_eq!(r.depth["477 T343"], 3);
    assert_eq!(r.depth["477 T151"], 2);
    assert_eq!(r.place("477 T151"), Some(1));
    assert_eq!(r.place("477 T1"), None);
    // a pause and a hold written after it keep it; it keeps them
    pause(&common, "the GM stopped it", "u").unwrap();
    super::super::set(&common, &["468 T2".to_owned()], "later", "u").unwrap();
    assert_eq!(read(&common).unwrap(), r);
    assert_eq!(clear(&common).unwrap(), Some(r));
    assert_eq!(read(&common), None);
    assert!(paused(&common).is_some());
    assert_eq!(super::super::read(&common).len(), 2);
    // a run alone keeps the file, its end with nothing else standing removes it
    resume(&common).unwrap();
    let _ = super::super::clear(&common, &[]);
    set(
        &common,
        &parse("477 T1").unwrap(),
        ("r", "u"),
        (false, 2, 10),
    )
    .unwrap();
    assert!(path(&common).is_file());
    clear(&common).unwrap();
    assert!(!path(&common).exists());
    // a damaged file stands no run
    std::fs::write(path(&common), "{not json").unwrap();
    assert_eq!(read(&common), None);
    std::fs::write(path(&common), "{\"run\": {\"tasks\": []}}").unwrap();
    assert_eq!(read(&common), None);
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_filing_under_the_run_is_held_and_with_follow_a_listed_task_s_joins() {
    let (_d, common) = common("follow");
    let parents = ["477 T343".to_owned()];
    // FOLLOW off: held as under the pause, whoever filed it
    set(
        &common,
        &parse("477 T343 477 T151:0").unwrap(),
        ("a set", "u"),
        (false, 2, 10),
    )
    .unwrap();
    let line = hold_filed_by(&common, "477 T400", "u", (&parents, None))
        .unwrap()
        .unwrap();
    let stands = line.contains("make pool-run's list stands (a set)");
    assert!(stands, "{line}");
    assert!(holding(&super::super::read(&common), "477 T400")
        .unwrap()
        .reason
        .starts_with(FILED));
    // FOLLOW on: a follow-up of a listed task joins the end, its depth one less, and its own follow-up joins too
    set(
        &common,
        &parse("477 T343 477 T151:0").unwrap(),
        ("a set", "u"),
        (true, 2, 10),
    )
    .unwrap();
    let line = hold_filed_by(&common, "477 T401", "u", (&parents, None))
        .unwrap()
        .unwrap();
    assert_eq!(line, "pool-run: 477 T401 joins the end of the run list, a follow-up of 477 T343 (depth left 1) - make pool-run lists it\n");
    let line = hold_filed_by(&common, "477 T402", "u", (&["477 T401".to_owned()], None))
        .unwrap()
        .unwrap();
    assert!(line.contains("(depth left 0)"), "{line}");
    // depth 0: no further level joins; T151:0 takes none; a filing by no listed task's builder is held
    for (name, by) in [
        ("477 T403", "477 T402"),
        ("477 T404", "477 T151"),
        ("477 T405", "468 T1"),
    ] {
        let line = hold_filed_by(&common, name, "u", (&[by.to_owned()], None))
            .unwrap()
            .unwrap();
        assert!(line.contains("held as it is filed"), "{name}: {line}");
    }
    let r = read(&common).unwrap();
    assert_eq!(names(&r), ["477 T343", "477 T151", "477 T401", "477 T402"]);
    assert_eq!(r.joined, ["477 T401", "477 T402"]);
    // under the pause every filing is held, the run untouched
    pause(&common, "the GM stopped it", "u").unwrap();
    let line = hold_filed_by(&common, "477 T406", "u", (&parents, None))
        .unwrap()
        .unwrap();
    assert!(line.contains("the pool is paused"), "{line}");
    assert_eq!(read(&common).unwrap(), r);
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn past_the_cap_the_next_follow_up_is_held_and_the_run_kept() {
    let (_d, common) = common("cap");
    set(
        &common,
        &parse("477 T343:5").unwrap(),
        ("a set", "u"),
        (true, 2, 1),
    )
    .unwrap();
    let by = ["477 T343".to_owned()];
    assert!(hold_filed_by(&common, "477 T401", "u", (&by, None))
        .unwrap()
        .unwrap()
        .contains("joins"));
    let line = hold_filed_by(&common, "477 T402", "u", (&by, None))
        .unwrap()
        .unwrap();
    let past = "pool-run: 477 T402, a follow-up of 477 T343, is past the run's cap of 1 follow-ups joined under no kind (make tiers: run-follow-cap) - held as it is filed, the run goes on with its list";
    assert!(line.starts_with(past), "{line}");
    let r = read(&common).unwrap();
    assert_eq!(names(&r), ["477 T343", "477 T401"]);
    assert!(holding(&super::super::read(&common), "477 T402").is_some());
    // a later one past the cap is held the same, the run's record unchanged
    let line = hold_filed_by(&common, "477 T403", "u", (&by, None))
        .unwrap()
        .unwrap();
    assert!(line.contains("is past the run's cap"), "{line}");
    assert_eq!(read(&common).unwrap(), r);
}

// The pause a run lifted is kept with it, through a new list set over it, for `make pool-run CLEAR=1` to put back; with no run
// standing there is nothing to keep it with.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn the_pause_a_run_lifted_is_kept_with_it() {
    let (_dir, common) = common("lifted");
    let z = super::super::Pause {
        reason: "the GM stopped it".to_owned(),
        utc: "t".to_owned(),
        soft_cap: None,
    };
    lifted(&common, &z).unwrap();
    assert!(read(&common).is_none());
    let first = parse("477 T1").unwrap();
    set(&common, &first, ("a set", "u"), (false, 2, 10)).unwrap();
    assert_eq!(read(&common).unwrap().lifted, None);
    lifted(&common, &z).unwrap();
    set(
        &common,
        &parse("477 T2").unwrap(),
        ("again", "v"),
        (false, 2, 10),
    )
    .unwrap();
    let r = read(&common).unwrap();
    assert_eq!((names(&r), r.lifted.clone()), (vec!["477 T2"], Some(z)));
    assert_eq!(
        clear(&common).unwrap().unwrap().lifted.unwrap().reason,
        "the GM stopped it"
    );
}

// A follow-up's own kind, given as it is filed, is recorded, and its own follow-ups are counted under it against its kind's cap,
// apart from those counted under its parent's; a kind recorded with no run standing writes nothing, and a word no kind is takes the
// run's cap.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_follow_up_s_own_kind_counts_its_follow_ups() {
    let (_d, common) = common("kind");
    let kinds = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(n, k)| ((*n).to_owned(), (*k).to_owned()))
            .collect()
    };
    super::kinds(&common, &kinds(&[("477 T343", "structural")])).unwrap();
    assert_eq!(read(&common), None);
    set(
        &common,
        &parse("477 T343:3").unwrap(),
        ("a set", "u"),
        (true, 2, 10),
    )
    .unwrap();
    super::kinds(&common, &kinds(&[("477 T343", "structural")])).unwrap();
    let by = |name: &str, parent: &str, kind: Option<&str>| {
        hold_filed_by(&common, name, "u", (&[parent.to_owned()], kind))
            .unwrap()
            .unwrap()
    };
    assert!(by("477 T401", "477 T343", Some("local")).contains("joins"));
    for name in ["477 T402", "477 T403"] {
        assert!(by(name, "477 T401", None).contains("joins"), "{name}");
    }
    let line = by("477 T404", "477 T401", None);
    let capped = line.contains(
        "477 T404, a follow-up of 477 T401, is past local's cap of 2 follow-ups joined under it",
    );
    assert!(capped, "{line}");
    let r = read(&common).unwrap();
    assert_eq!(
        r.kind,
        kinds(&[("477 T343", "structural"), ("477 T401", "local")])
    );
    let under = kinds(&[
        ("477 T401", "structural"),
        ("477 T402", "local"),
        ("477 T403", "local"),
    ]);
    assert_eq!(r.counted, under);
    assert_eq!(r.cap_of("477 T343"), (Some("structural"), 12));
    assert_eq!(r.cap_of("477 T402"), (None, 10));
    let mut odd = r.clone();
    odd.kind
        .insert("477 T402".to_owned(), "no such kind".to_owned());
    assert_eq!(odd.cap_of("477 T402"), (None, 10));
}

// A re-set naming a follow-up that joined keeps it joined and counted under its kind; one it leaves out is gone.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_re_set_keeps_the_follow_ups_it_names_joined() {
    let (_d, common) = common("reset");
    set(
        &common,
        &parse("477 T343").unwrap(),
        ("a set", "u"),
        (true, 2, 10),
    )
    .unwrap();
    let parents = ["477 T343".to_owned()];
    for n in ["477 T401", "477 T402"] {
        hold_filed_by(&common, n, "u", (&parents, None)).unwrap();
    }
    let r = read(&common).unwrap();
    assert_eq!(r.joined, ["477 T401", "477 T402"]);
    set(
        &common,
        &parse("477 T343 477 T401").unwrap(),
        ("again", "v"),
        (true, 2, 10),
    )
    .unwrap();
    let r = read(&common).unwrap();
    assert_eq!(names(&r), ["477 T343", "477 T401"]);
    assert_eq!(r.joined, ["477 T401"]);
    assert_eq!(r.counted.keys().collect::<Vec<_>>(), ["477 T401"]);
}

mod first;

// Under a run list a tooling or bug filing by the session (no parents) joins the list's end as a listed task, its kind and that
// kind's depth recorded, never as a follow-up; a map filing that is no bug, one with no tag, or a builder's is held.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_session_s_tooling_or_bug_filing_joins_the_run_s_end() {
    let (_d, common) = common("session");
    set(
        &common,
        &parse("477 T343").unwrap(),
        ("a set", "u"),
        (false, 2, 10),
    )
    .unwrap();
    let file = |name: &str, parents: &[String], kind, domain| {
        hold_filed_as(&common, name, "u", (parents, kind, domain))
            .unwrap()
            .unwrap()
    };
    let line = file("477 T500", &[], Some("mechanism"), Some("tooling"));
    assert_eq!(line, "pool-run: 477 T500 joins the end of the run list, the session's own mechanism/tooling filing, worked at once (477 T464) - make prioritize T=<n> F=<feature> puts it first, make pool-run lists it\n");
    assert!(file("477 T501", &[], Some("local"), Some("map")).contains("own local/map filing"));
    // filed again (a retry): listed once
    assert!(file("477 T501", &[], Some("local"), Some("map")).contains("joins the end"));
    for (name, kind, domain) in [
        ("477 T502", Some("mechanism"), Some("map")),
        ("477 T503", None, None),
        ("477 T504", Some("nokind"), Some("tooling")),
        ("477 T505", Some("local"), None),
    ] {
        let line = file(name, &[], kind, domain);
        let held = line.contains("no tooling or bug filing of the session");
        assert!(held, "{line}");
    }
    let line = file(
        "477 T506",
        &["477 T9".to_owned()],
        Some("local"),
        Some("tooling"),
    );
    assert!(line.contains("held as it is filed"), "{line}");
    let r = read(&common).unwrap();
    assert_eq!(names(&r), ["477 T343", "477 T500", "477 T501"]);
    assert!(r.joined.is_empty());
    assert_eq!((r.depth["477 T500"], r.depth["477 T501"]), (2, 1));
    assert_eq!(r.kind["477 T501"], "local");
}

// Catches a pool that stands empty for want of a list where a runner starts the builders, and a ranking worked with none where the
// session hands the work out.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn with_no_run_list_a_stand_in_takes_every_pick_where_a_runner_dispatches() {
    use crate::lane_wake::promotion_dispatches;
    use crate::{tiers::set as tier, tiers::By, tiers::RUN_DISPATCH};
    use l7r_lane_facts::{knobs::clone_of, knobs::HAND_IN_BASE};
    let (_d, common) = common("stand-in");
    let by = By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T00:00:00Z",
    };
    let clone = clone_of(&common);
    assert!(dispatching(&common).is_none());
    tier(&clone, RUN_DISPATCH, "runner", by).unwrap();
    let r = dispatching(&common).unwrap();
    assert!(r.stands_in() && r.takes("477 T1") && r.place("477 T1").is_none());
    assert_eq!(read(&common), None);
    // the base says which runner, not whether
    assert!(!promotion_dispatches(&common));
    tier(&clone, HAND_IN_BASE, "staged", by).unwrap();
    assert!(promotion_dispatches(&common) && dispatching(&common).is_some());
    tier(&clone, RUN_DISPATCH, "session", by).unwrap();
    assert!(!promotion_dispatches(&common) && dispatching(&common).is_none());
    // a list that stands is the run, at any base and knob
    let listed = [("477 T2".to_owned(), None)];
    set(&common, &listed, ("the GM's go", "u"), (false, 2, 10)).unwrap();
    let r = dispatching(&common).unwrap();
    assert!(!r.stands_in() && r.takes("477 T2") && !r.takes("477 T1"));
}
