// The tiers' knobs: each one's reading from the coordinator's tree's record, its default, a value it does not take refused with
// the list of values, and the set that keeps every other entry.

use std::path::Path;

use serde_json::{json, Value};

use super::{builders_at, whole, RUN_FOLLOW_CAP, RUN_FOLLOW_DEPTH};
use super::{
    describe, describe_knobs, env_refusal, fixup_partial, hand_in_branch, host_io_report_only,
    runner_dispatches, seconds, set, slot_wait_report_only, start_base, targets, By, Start,
    BUILDER_COUNT, CHECK_TIER_CHECKS, CHECK_TIER_WAIT_S, HAND_IN_REF, HOST_IO_REPORT_ONLY,
    LAND_TIER_CHECKS, LAND_TIER_WAIT_S, LANE_DISPATCH, SLOT_WAIT_REPORT_ONLY, START_BASE,
};
// the light builders' count
use super::{lights, lights_at, BUILDERS_LIGHT};
// the pool's spare trees
use super::{step_up_builders, STEP_UP_BUILDERS};
use super::{tree_spare_at, TREE_SPARE};
// the run list's dispatch knob
use super::{run_dispatches, RUN_DISPATCH};
use super::{RESTART_MAX, RESTART_S, RESTART_WINDOW_S};
use l7r_base::builder_pool::Base;
use l7r_base::tempdir::TempDir;
use l7r_lane_facts::knobs::testkit::{listed, recorded, repo, write};
use l7r_lane_facts::knobs::{
    builder_reuse, clone_of, embed_places_at, hand_in_base, review_tier, review_tier_at, value,
    Knob, Knobs, Reuse, ReviewTier, BUILDER_REUSE, HAND_IN_BASE, REVIEW_TIER,
};
use l7r_lane_facts::switches::FILE;

// The knob `name` of a tree with no list of its own: the built-in row.
fn built_in(name: &str) -> Knob {
    l7r_lane_facts::knobs::knob(Path::new("/nowhere"), name).unwrap()
}

const BY: By = By {
    why: " the GM said so ",
    who: "E",
    utc: "2026-11-28T20:00:00Z",
};

#[test]
fn a_clone_with_no_record_reads_every_knob_s_default_which_is_today_s_behavior() {
    let t = repo("tiers-none");
    let common = t.common.clone();
    let read: Vec<String> = Knobs::of(t.path())
        .unwrap()
        .names()
        .map(|k| value(t.path(), k).unwrap())
        .collect();
    assert_eq!(
        read,
        [
            "origin",
            "origin",
            "rust-changed lint-changed hooks-changed",
            "0",
            "full",
            "0",
            "develop-to-main",
            "4",
            "3",
            // 511 T23: the light builders' own count
            "2",
            "fresh",
            "session",
            "off",
            "off",
            // step-up-builders
            "0",
            "done-ref",
            "2",
            "10",
            // run-dispatch
            "session",
            // restart-s, restart-max and restart-window-s
            "300",
            "3",
            "3600",
            // map-work
            "on",
            // validation
            "on",
            // session-restart
            "off",
            // builder-read-bar
            "8000",
            // builder-account
            "inherit",
            // embed-places
            "1",
            // compiler-places
            "8",
            // record-places, then research-trees
            "3",
            "3",
            // coordinator-foreground-s
            "5",
            // start-room-mib, then start-stall-pct
            "2560",
            "10",
            // builder-mem-gib
            "3",
            // brief-jobs, then builder-context-cap
            "3",
            "300000",
            // build-wide, critical-places, then short-places
            "2",
            "2",
            "2",
            // docs-apart-min
            "10",
        ]
    );
    assert_eq!(whole(&common, RUN_FOLLOW_DEPTH), Ok(2));
    assert_eq!(whole(&common, RUN_FOLLOW_CAP), Ok(10));
    assert_eq!(seconds(&common, RESTART_S), Ok(300));
    assert_eq!(whole(&common, RESTART_MAX), Ok(3));
    assert_eq!(seconds(&common, RESTART_WINDOW_S), Ok(3600));
    let depth = built_in(RUN_FOLLOW_DEPTH);
    assert!(depth.takes("0").is_ok());
    assert_eq!(
        depth.takes("-1").unwrap_err(),
        "run-follow-depth takes a whole number, 0 or more, not \"-1\""
    );
    // no record is a fresh builder a task
    assert_eq!(builder_reuse(&common), Ok(Reuse::Fresh));
    assert_eq!(hand_in_base(&common), Ok(Base::Origin));
    assert_eq!(start_base(&common), Ok(Start::Origin));
    assert_eq!(seconds(&common, CHECK_TIER_WAIT_S), Ok(0));
    assert_eq!(seconds(&common, LAND_TIER_WAIT_S), Ok(0));
    assert_eq!(
        targets(&common, CHECK_TIER_CHECKS).unwrap(),
        ["rust-changed", "lint-changed", "hooks-changed"]
    );
    assert_eq!(targets(&common, LAND_TIER_CHECKS).unwrap(), ["full"]);
    // a record that holds other switches and none of the knobs: the same
    write(
        t.path(),
        &json!({"research": {"state": "open"}}).to_string(),
    );
    assert_eq!(hand_in_base(&common), Ok(Base::Origin));
    // the record's home is the coordinator's tree the registry names, never the main checkout
    assert_eq!(clone_of(&common), t.path());
    assert_ne!(clone_of(&common), *t.checkout);
}

#[test]
fn each_knob_reads_each_value_it_takes() {
    for (word, base) in [
        ("clone", Base::Clone),
        ("origin", Base::Origin),
        ("staged", Base::Staged),
    ] {
        let (_t, common) = recorded("tiers-base", &json!({"hand-in-base": {"state": word}}));
        assert_eq!(hand_in_base(&common), Ok(base));
    }
    for (word, start) in [("origin", Start::Origin), ("develop", Start::Develop)] {
        let (_t, common) = recorded("tiers-start", &json!({"start-base": {"state": word}}));
        assert_eq!(start_base(&common), Ok(start));
    }
    let record = json!({
        "check-tier-checks": {"state": "rust-test"},
        "check-tier-wait-s": {"state": "30"},
        "land-tier-checks": {"state": "full"},
        "land-tier-wait-s": {"state": "600"},
    });
    let (_t, common) = recorded("tiers-rest", &record);
    assert_eq!(targets(&common, CHECK_TIER_CHECKS).unwrap(), ["rust-test"]);
    assert_eq!(seconds(&common, CHECK_TIER_WAIT_S), Ok(30));
    assert_eq!(seconds(&common, LAND_TIER_WAIT_S), Ok(600));
    // a knob that is none of seconds, asked for seconds, is 0
    assert_eq!(seconds(&common, LAND_TIER_CHECKS), Ok(0));
}

#[test]
fn a_value_a_knob_does_not_take_is_refused_by_each_kind_of_reading() {
    let record = json!({
        "start-base": {"state": "staging"},
        "check-tier-checks": {"state": "rust-test  hooks-test"},
        "check-tier-wait-s": {"state": "-1"},
    });
    let (_t, common) = recorded("tiers-refused", &record);
    assert!(start_base(&common).is_err());
    assert!(
        seconds(&common, CHECK_TIER_WAIT_S).is_err()
            && targets(&common, CHECK_TIER_CHECKS).is_err()
    );
}

#[test]
fn a_record_that_does_not_parse_is_never_set_and_is_shown_unreadable() {
    let t = repo("tiers-malformed");
    for body in ["{", "[]"] {
        write(t.path(), body);
        assert!(set(t.path(), HAND_IN_BASE, "clone", BY)
            .unwrap_err()
            .contains("MALFORMED"));
        assert!(describe(t.path()).contains("hand-in-base       UNREADABLE - "));
    }
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_set_writes_the_knob_with_its_reason_and_keeps_every_other_entry() {
    let research = json!({"state": "open", "why": "w", "who": "E", "utc": "t"});
    let (t, common) = recorded("tiers-set", &json!({"research": research, "later": [1]}));
    let done = set(t.path(), HAND_IN_BASE, "staged", BY).unwrap();
    assert_eq!(
        (done.knob.as_str(), done.from.as_str(), done.to.as_str()),
        (HAND_IN_BASE, "origin", "staged")
    );
    assert_eq!(hand_in_base(&common), Ok(Base::Staged));
    let body = std::fs::read_to_string(t.path().join(FILE)).unwrap();
    assert!(body.ends_with("}\n") && body.contains("\n  \"hand-in-base\": {"));
    let now: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(now["research"], research);
    assert_eq!(now["later"], json!([1]));
    let want = json!({"state": "staged", "why": "the GM said so", "who": "E", "utc": "2026-11-28T20:00:00Z"});
    assert_eq!(now["hand-in-base"], want);
    // set again: the value it had is the record's
    let back = set(t.path(), HAND_IN_BASE, "origin", BY).unwrap();
    assert_eq!((back.from.as_str(), back.to.as_str()), ("staged", "origin"));
    // the refusals: the value it has, no reason, no such knob, a value it does not take - nothing written by any
    let before = std::fs::read_to_string(t.path().join(FILE)).unwrap();
    assert_eq!(
        set(t.path(), HAND_IN_BASE, "origin", BY).unwrap_err(),
        "hand-in-base is origin already: nothing written"
    );
    assert_eq!(
        set(t.path(), START_BASE, "origin", BY).unwrap_err(),
        "start-base is origin already: nothing written"
    );
    let silent = By { why: " ", ..BY };
    assert!(set(t.path(), HAND_IN_BASE, "clone", silent)
        .unwrap_err()
        .starts_with("a reason is required (REASON=...)"));
    assert!(set(t.path(), "base", "clone", BY)
        .unwrap_err()
        .starts_with("no knob \"base\": the knobs are hand-in-base, "));
    assert_eq!(
        set(t.path(), START_BASE, "staged", BY).unwrap_err(),
        "start-base takes origin, develop, not \"staged\""
    );
    assert_eq!(
        std::fs::read_to_string(t.path().join(FILE)).unwrap(),
        before
    );
    // a clone with no record gets one; a record that cannot be written says where
    let fresh = repo("tiers-set-fresh");
    set(fresh.path(), LAND_TIER_WAIT_S, "60", BY).unwrap();
    assert_eq!(seconds(&fresh.common, LAND_TIER_WAIT_S), Ok(60));
    std::fs::write(fresh.path().join("file"), "").unwrap();
    let err = set(&fresh.path().join("file"), LAND_TIER_WAIT_S, "60", BY).unwrap_err();
    assert!(err.contains("docs/settings/switches.json: "), "{err}");
}

#[test]
fn the_record_is_shown_a_knob_a_pair_of_lines() {
    let entry = json!({"state": "staged", "why": "the GM", "who": "E", "utc": "t"});
    let (t, _common) = recorded(
        "tiers-show",
        &json!({"hand-in-base": entry, "start-base": {"state": "develop"}}),
    );
    let shown = describe(t.path());
    let lines: Vec<&str> = shown.lines().collect();
    // a heading, then two lines a knob
    let knobs = Knobs::of(t.path()).unwrap().names().count();
    assert_eq!(lines.len(), 1 + 2 * knobs);
    assert_eq!(
        lines[13],
        "  review-tier        develop-to-main        (default)"
    );
    assert_eq!(
        lines[21],
        "  builder-reuse      fresh                  (default)"
    );
    assert_eq!(
        lines[0],
        "tiers (the coordinator's tree's docs/settings/switches.json; make tiers SET=<knob>=<value> REASON=\"<why>\"):"
    );
    assert_eq!(
        lines[1],
        "  hand-in-base       staged                 since t by E: the GM"
    );
    assert_eq!(lines[2], "                     takes clone, origin, staged");
    assert_eq!(
        lines[3],
        "  start-base         develop                since ? by ?: ?"
    );
    assert_eq!(
        lines[5],
        "  check-tier-checks  rust-changed lint-changed hooks-changed (default)"
    );
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.read_from_the_record.
#[test]
fn the_old_variable_is_refused_naming_the_fix() {
    assert_eq!(env_refusal(None), None);
    assert_eq!(env_refusal(Some("")), None);
    let said = env_refusal(Some("clone")).unwrap();
    assert!(
        said.starts_with("HAND_IN_BASE=clone is no longer read from the environment (461 T130)")
    );
    assert!(said.contains("make tiers SET=hand-in-base=clone REASON=\"<why>\" in the clone"));
}

// Asserts WORK_COMPARED_WITH_DEVELOP.starts_at_develop.
#[test]
fn start_base_develop_with_hand_in_base_origin_is_refused_whichever_is_set_second() {
    let (t, common) = recorded("tiers-clash", &json!({}));
    // the default hand-in base is origin: develop is refused first, nothing written
    let err = set(t.path(), START_BASE, "develop", BY).unwrap_err();
    let said = err.starts_with("start-base develop with hand-in-base origin makes no sense, and hand-in-base is origin: a tree started at develop's tip")
        && err.contains("set hand-in-base=staged before start-base=develop");
    assert!(said, "{err}");
    assert_eq!(start_base(&common), Ok(Start::Origin));
    // staged first, then develop; then origin is refused while develop stands, and allowed once start-base is origin again
    set(t.path(), HAND_IN_BASE, "staged", BY).unwrap();
    set(t.path(), START_BASE, "develop", BY).unwrap();
    let back = set(t.path(), HAND_IN_BASE, "origin", BY).unwrap_err();
    assert!(back.contains("and start-base is develop"), "{back}");
    set(t.path(), HAND_IN_BASE, "clone", BY).unwrap();
    set(t.path(), START_BASE, "origin", BY).unwrap();
    set(t.path(), HAND_IN_BASE, "origin", BY).unwrap();
    assert_eq!(hand_in_base(&common), Ok(Base::Origin));
}

// The knob takes `staged-to-develop`, and a record holding it reads as that tier and not as `builder`.
#[test]
fn staged_to_develop_is_taken_once_the_correctness_tier_asks_its_review() {
    let (t, common) = recorded("tiers-staged-review", &json!({}));
    set(t.path(), REVIEW_TIER, "staged-to-develop", BY).unwrap();
    assert_eq!(review_tier(&common), Ok(ReviewTier::StagedToDevelop));
    assert_eq!(review_tier_at(t.path()), ReviewTier::StagedToDevelop);
}

// The builder count is a knob of the record, the pool's default cap by default, read from any tree of the clone. A count it does
// not take, or a tree with no git directory, reads none, so each reader keeps its own default.
// Asserts MEASURED_MAX_BUILDERS.count_recorded.
#[test]
fn the_builder_count_is_a_knob_of_the_record_read_from_any_tree_of_the_clone() {
    let k = built_in(BUILDER_COUNT);
    // `builder_auto::BUILDERS` is held to this default by that module's own test
    assert_eq!(k.default.parse::<usize>(), Ok(l7r_base::builder_pool::CAP));
    for bad in ["0", "-1", "five", ""] {
        assert!(k.takes(bad).is_err(), "{bad}");
    }
    assert_eq!(
        k.takes("0").unwrap_err(),
        "builders takes a whole number, at least 1, not \"0\""
    );
    assert_eq!(k.takes("5"), Ok(()));
    let (t, _common) = recorded("tiers-builders", &json!({"builders": {"state": "5"}}));
    assert_eq!(builders_at(t.path()), Some(5));
    assert_eq!(builders_at(&t.path().join("docs/settings")), Some(5));
    assert_eq!(builders_at(&t.checkout.join(".worktrees/b1")), Some(5));
    write(
        t.path(),
        &json!({"builders": {"state": "many"}}).to_string(),
    );
    assert_eq!(builders_at(t.path()), None);
    write(t.path(), "{}");
    assert_eq!(builders_at(t.path()), Some(4));
    let none = TempDir::new("tiers-builders-none");
    assert_eq!(builders_at(none.path()), None);
    // set like every knob, and refused at a count it does not take
    assert!(set(t.path(), BUILDER_COUNT, "0", BY).is_err());
    let done = set(t.path(), BUILDER_COUNT, "5", BY).unwrap();
    assert_eq!((done.from.as_str(), done.to.as_str()), ("4", "5"));
    assert_eq!(builders_at(t.path()), Some(5));
}

// The pool's spare trees are a knob of the record, the pool's own `SPARE` by default, 0 taken. They are read from any tree of the
// clone, and are none where the record does not read, so the pool keeps its default.
#[test]
fn the_pools_spare_trees_are_a_knob_of_the_record() {
    let k = built_in(TREE_SPARE);
    assert_eq!(
        k.default.parse::<usize>(),
        Ok(l7r_base::builder_pool::SPARE)
    );
    assert_eq!((k.takes("0"), k.takes("5")), (Ok(()), Ok(())));
    assert!(k.takes("-1").is_err() && k.takes("three").is_err());
    let (t, _common) = recorded("tiers-spare", &json!({}));
    assert_eq!(tree_spare_at(t.path()), Some(3));
    assert_eq!(tree_spare_at(&t.checkout.join(".worktrees/b1")), Some(3));
    let done = set(t.path(), TREE_SPARE, "0", BY).unwrap();
    assert_eq!((done.from.as_str(), done.to.as_str()), ("3", "0"));
    assert_eq!(tree_spare_at(t.path()), Some(0));
    write(t.path(), &json!({TREE_SPARE: {"state": "x"}}).to_string());
    assert_eq!(tree_spare_at(t.path()), None);
    assert_eq!(tree_spare_at(TempDir::new("tiers-spare-none").path()), None);
}

// The size of the sampler's step up is a knob of the record, 0 (all the way) by default and where the record does not read.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_size_of_a_step_up_is_a_knob_of_the_record() {
    let (t, common) = recorded("tiers-step-up", &json!({}));
    assert_eq!(step_up_builders(&common), 0);
    set(t.path(), STEP_UP_BUILDERS, "2", BY).unwrap();
    assert_eq!(step_up_builders(&common), 2);
    write(t.path(), "{");
    assert_eq!(step_up_builders(&common), 0);
}

// The light builders' count is a knob of the record - 2 by default, the pool's own `LIGHT`, 0 taken - read from any tree of
// the clone and whatever the environment says, its default where the record does not read or there is no clone.
// Asserts MEASURED_MAX_BUILDERS.light_counted_apart.
#[test]
fn the_light_count_is_the_record_s() {
    let light = l7r_base::builder_pool::LIGHT;
    let k = built_in(BUILDERS_LIGHT);
    assert_eq!(k.default.parse::<usize>(), Ok(light));
    assert_eq!((k.takes("0"), k.takes("9")), (Ok(()), Ok(())));
    let (t, common) = recorded("tiers-light", &json!({}));
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "15");
    assert_eq!((lights(&common), lights_at(t.path())), (light, light));
    set(t.path(), BUILDERS_LIGHT, "9", BY).unwrap();
    let b1 = t.checkout.join(".worktrees/b1");
    assert_eq!((lights(&common), lights_at(&b1)), (9, 9));
    write(
        t.path(),
        &json!({BUILDERS_LIGHT: {"state": "x"}}).to_string(),
    );
    assert_eq!(lights_at(t.path()), light);
    assert_eq!(lights_at(TempDir::new("tiers-light-none").path()), light);
    l7r_base::env::unset("L7R_BUILDERS_LIGHT");
}

// The set writes the builder reuse with its reason, as every knob's, over a value the knob does not take.
#[test]
fn a_builder_reuse_no_build_takes_is_set_right() {
    let (t, _common) = recorded(
        "tiers-reuse-bad",
        &json!({"builder-reuse": {"state": "hot"}}),
    );
    let done = set(t.path(), BUILDER_REUSE, "warm", BY).unwrap();
    assert_eq!((done.from.as_str(), done.to.as_str()), ("hot", "warm"));
    assert!(describe(t.path()).contains("  builder-reuse      warm "));
}

// The landing tier's re-run after a fix-up is partial only where the record says `fixup-partial`; no record, `full`, or one that
// does not read is the whole gate.
#[test]
fn a_fix_up_s_re_run_is_partial_only_where_the_record_says_fixup_partial() {
    let (t, common) = recorded("tiers-partial", &json!({}));
    assert!(!fixup_partial(&common));
    set(t.path(), LAND_TIER_CHECKS, "fixup-partial", BY).unwrap();
    assert!(fixup_partial(&common));
    set(t.path(), LAND_TIER_CHECKS, "full", BY).unwrap();
    assert!(!fixup_partial(&common));
    let (_t, bad) = recorded(
        "tiers-partial-bad",
        &json!({"land-tier-checks": {"state": "partial"}}),
    );
    assert!(!fixup_partial(&bad));
}

// The lane's runner dispatches only where the record says `runner`; no record, or one that does not read, is the session's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_dispatches_only_where_the_record_says_runner() {
    let (t, common) = recorded("tiers-dispatch", &json!({}));
    assert!(!runner_dispatches(&common));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    assert!(runner_dispatches(&common));
    set(t.path(), LANE_DISPATCH, "session", BY).unwrap();
    assert!(!runner_dispatches(&common));
    let (_t, bad) = recorded(
        "tiers-dispatch-bad",
        &json!({"lane-dispatch": {"state": "both"}}),
    );
    assert!(!runner_dispatches(&bad));
}

// The lane's runner takes the run list's next task only where the record says `runner`; no record, `session`, or one that does
// not read is the session's, and the knob stands apart from `lane-dispatch`.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_takes_the_run_list_only_where_the_record_says_runner() {
    let (t, common) = recorded("tiers-run-dispatch", &json!({}));
    assert!(!run_dispatches(&common));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    assert!(!run_dispatches(&common));
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    assert!(run_dispatches(&common));
    set(t.path(), RUN_DISPATCH, "session", BY).unwrap();
    assert!(!run_dispatches(&common));
    let (_t, bad) = recorded(
        "tiers-run-dispatch-bad",
        &json!({"run-dispatch": {"state": "both"}}),
    );
    assert!(!run_dispatches(&bad));
}

// The build-slot waits are only reported where the knob reads `on`; no record, `off` or a record that does not read lets them
// step the builder count.
#[test]
fn slot_wait_report_only_reads_on_and_anything_else_is_the_rule_before_it() {
    for (state, on) in [("on", true), ("off", false), ("yes", false)] {
        let (_t, common) = recorded(
            "tiers-slot",
            &json!({SLOT_WAIT_REPORT_ONLY: {"state": state}}),
        );
        assert_eq!(slot_wait_report_only(&common), on);
    }
    let none = repo("tiers-slot-none");
    assert!(!slot_wait_report_only(&none.common));
}

// The host's io is only reported where the knob reads `on`; no record, `off` or a record that does not read lets it step the
// builder count.
#[test]
fn host_io_report_only_reads_on_and_anything_else_is_the_rule_before_it() {
    for (state, on) in [("on", true), ("off", false), ("yes", false)] {
        let (_t, common) = recorded(
            "tiers-host-io",
            &json!({HOST_IO_REPORT_ONLY: {"state": state}}),
        );
        assert_eq!(host_io_report_only(&common), on);
    }
    let none = repo("tiers-host-io-none");
    assert!(!host_io_report_only(&none.common));
}

// A hand-in is kept on its handout's task branch where the knob reads `branch`; no record, `done-ref` or a record that does not
// read is the done refs.
#[test]
fn hand_in_ref_reads_branch_and_anything_else_is_the_done_refs() {
    for (state, branch) in [("branch", true), ("done-ref", false), ("task", false)] {
        let (_t, common) = recorded("tiers-hand-in-ref", &json!({HAND_IN_REF: {"state": state}}));
        assert_eq!(hand_in_branch(&common), branch);
    }
    let none = repo("tiers-hand-in-ref-none");
    assert!(!hand_in_branch(&none.common));
    assert_eq!(
        built_in(HAND_IN_REF).takes("tag"),
        Err("hand-in-ref takes done-ref, branch, not \"tag\"".to_owned())
    );
}

// The coordinating session is restarted onto an update only where the record says `on`; unset, off or unread, never.
// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn the_session_is_restarted_only_where_the_record_says_on() {
    for (record, on) in [
        (json!({}), false),
        (json!({"session-restart": {"state": "off"}}), false),
        (json!({"session-restart": {"state": "soon"}}), false),
        (json!({"session-restart": {"state": "on"}}), true),
    ] {
        let (_repo, common) = recorded("tiers-session-restart", &record);
        assert_eq!(super::session_restarts(&common), on, "{record}");
    }
}

// The read bar is the record's number, 8,000 bytes unset or unread, and 0 is no bar.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn the_read_bar_is_the_record_s_bytes_and_0_is_none() {
    for (record, bar) in [
        (json!({}), Some(8000)),
        (json!({"builder-read-bar": {"state": "12000"}}), Some(12000)),
        (json!({"builder-read-bar": {"state": "0"}}), None),
        (json!({"builder-read-bar": {"state": "big"}}), Some(8000)),
    ] {
        let (_repo, common) = recorded("tiers-read-bar", &record);
        assert_eq!(super::read_bar(&common), bar, "{record}");
    }
}

// The builders' account is the record's word, the login unset or unread.
// Asserts BUILDER_ACCOUNT_BY_KNOB.account_by_knob.
#[test]
fn the_builder_account_is_the_record_s_word_and_inherit_unset() {
    for (record, account) in [
        (json!({}), "inherit"),
        (json!({"builder-account": {"state": "julie"}}), "julie"),
        (json!({"builder-account": {"state": "bob"}}), "inherit"),
    ] {
        let (_repo, common) = recorded("tiers-builder-account", &record);
        assert_eq!(super::builder_account(&common), account, "{record}");
    }
}

// The archive searches and the research queues at once are the record's counts, one and three where it says none or does not
// read.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn the_research_counts_are_the_record_s_and_their_defaults_unread() {
    let set = |name: &str, state: &str| json!({name: {"state": state}});
    for (record, places, trees) in [
        (json!({}), 1, 3),
        (set("embed-places", "2"), 2, 3),
        (set("research-trees", "5"), 1, 5),
        (set("embed-places", "0"), 1, 3),
        (set("research-trees", "many"), 1, 3),
    ] {
        let (repo, common) = recorded("tiers-research", &record);
        assert_eq!(embed_places_at(repo.path()), places, "{record}");
        assert_eq!(super::research_trees(&common), trees, "{record}");
    }
    assert_eq!(embed_places_at(Path::new("/no/such/tree")), 1);
    // the compiler places, their default the pool's
    let (_repo, common) = recorded("tiers-compiler-places", &set("compiler-places", "10"));
    assert_eq!(crate::compiler_places::recorded(&common), 10);
    let (_repo, common) = recorded("tiers-compiler-places-none", &json!({}));
    let default = crate::compiler_places::TOKENS;
    assert_eq!(crate::compiler_places::recorded(&common), default);
    for laid in crate::compiler_places::ALL {
        assert_eq!(built_in(laid.knob).default, laid.unset.to_string());
    }
    // the record's heavy commands
    let (repo, _) = recorded("tiers-record-places", &set("record-places", "2"));
    assert_eq!(super::record_places_at(repo.path()), 2);
    assert_eq!(super::record_places_at(Path::new("/no/such/tree")), 3);
}

// What it would catch: a knob that needs a compile to be added or reworded.
// Asserts SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant.
#[test]
fn a_knob_added_or_reworded_in_the_tree_s_list_alone_is_read_set_and_shown() {
    let t = repo("tiers-listed");
    let list = json!({
        "later-knob": {"takes": ["low", "high"], "default": "low", "sets": "a later thing"},
        "review-tier": {"takes": ["builder", "develop-to-main"], "default": "builder", "sets": "new words"},
    });
    listed(&t, &list.to_string());
    assert_eq!(value(t.path(), "later-knob"), Ok("low".to_owned()));
    let done = set(t.path(), "later-knob", "high", BY).unwrap();
    assert_eq!(
        (done.knob.as_str(), done.from.as_str(), done.to.as_str()),
        ("later-knob", "low", "high")
    );
    assert_eq!(value(t.path(), "later-knob"), Ok("high".to_owned()));
    assert_eq!(review_tier(&t.common), Ok(ReviewTier::Builder));
    let shown = describe(t.path());
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(
        lines[2],
        "                     takes low, high; sets a later thing"
    );
    assert!(lines[5].ends_with("; sets new words"));
    // a knob the list lacks is the built-in one
    assert_eq!(value(t.path(), HAND_IN_BASE), Ok("origin".to_owned()));
    let knobs = Knobs::of(t.path()).unwrap();
    assert!(knobs.has("later-knob") && knobs.has(HAND_IN_BASE) && !knobs.has("scope"));
}

#[test]
fn a_list_or_a_row_that_does_not_read_is_shown_with_its_mend() {
    let t = repo("tiers-list-malformed");
    listed(&t, "<<<<<<< ours");
    assert_eq!(describe(t.path()).lines().count(), 2);
    assert!(describe(t.path()).contains("\n  UNREADABLE - "));
    let row = json!({"takes": 3, "default": "0"});
    listed(&t, &json!({"later-knob": row}).to_string());
    assert!(describe(t.path()).contains("mend its row of docs/settings/knobs.json"));
}

// Catches a setting whose default is not the constant an unread record gives, or a start judged by other figures than the record's.
#[test]
fn a_start_s_memory_figures_are_the_record_s_and_else_the_constants() {
    use super::{
        start_room, START_ROOM_MIB, START_ROOM_MIB_UNREAD, START_STALL_PCT, START_STALL_PCT_UNREAD,
    };
    let constants = (START_ROOM_MIB_UNREAD, START_STALL_PCT_UNREAD);
    let record = |room: &str, stall: &str| json!({START_ROOM_MIB: {"state": room}, START_STALL_PCT: {"state": stall}});
    for (tag, given, want) in [
        ("none", json!({}), constants),
        ("set", record("3000", "4"), (3000, 4)),
        ("bad", record("much", "-1"), constants),
    ] {
        let (_repo, common) = recorded(&format!("tiers-start-{tag}"), &given);
        assert_eq!(start_room(&common), want, "{tag}");
    }
}

// What it would catch: a setting listed without its place, a switch of `make switches` set through the tiers, past what its own command
// does, and that switch shown twice by `make switches`.
// Asserts SETTING_CHANGED_WITHOUT_TASK.placed_when_added.
#[test]
fn each_setting_is_shown_with_its_place_and_a_switch_is_left_to_its_own_command() {
    let t = repo("tiers-places");
    let row = |place: &str| json!({"takes": "whole", "default": "0", "sets": "x", "place": place});
    let mut switch = row("never moved: his word");
    switch["set-by"] = json!("make claims-clean");
    let list = json!({"a": row("sheet"), "b": row("general"), "c": row(""), "claims": switch});
    listed(&t, &list.to_string());
    let shown = describe(t.path());
    for line in [
        "sets x\n                     judged by its own sheet, docs/settings/sheets/a.md\n",
        "sets x\n                     no sheet of its own: judged by docs/settings/sheets/general.md\n",
        "sets x\n                     NO PLACE: give its row of docs/settings/knobs.json a place",
        "sets x\n                     never moved: his word\n",
    ] {
        assert!(shown.contains(line), "{shown}");
    }
    let knobs = describe_knobs(t.path());
    assert!(knobs.contains("\n  b  ") && !knobs.contains("\n  claims  "));
    assert_eq!(
        set(t.path(), "claims", "1", BY).unwrap_err(),
        "claims is a switch with a command of its own: make claims-clean"
    );
}
