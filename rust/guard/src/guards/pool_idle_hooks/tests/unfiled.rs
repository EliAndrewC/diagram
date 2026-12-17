// 477 T133: while `make builder-tree` stands refused for the clone's own commits (`shared::clone_refused`) - every take refused
// before a tree is touched, against `staging` and `origin/main` as they are - a free tree and a READY pick hold no Stop, and the
// cause with its route is named once; a moved tip holds it again.

use std::path::Path;

use serde_json::{json, Value};

use super::{judge, put, refusal, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use crate::protocol::{run, Event};
use crate::shared::base_refused::MAIN;
use crate::shared::clone_refused::{record, STAGING};

const SAID: &str = "builder-tree: refused - no tree handed out: the clone's HEAD holds 1 commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in /c, then make builder-tree again\n";

// The clone's `staging` and `origin/main` at fixed tips, every take refused over them.
fn refused(clone: &Path) {
    let common = clone.join(".git");
    put(
        &common.join(STAGING),
        "1111111111111111111111111111111111111111\n",
    );
    put(
        &common.join(MAIN),
        "2222222222222222222222222222222222222222\n",
    );
    record(&common, SAID).unwrap();
}

// RED FIRST (477 T133): the old Stop read no take refusal but the base's, and held a stop over the pick (1 of 1), as it held the
// coordinator's over r336, 477 T131 and T132 in turn from 17:36Z on 2026-12-07.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_take_refused_for_the_clones_commits_holds_no_stop_and_a_moved_tip_holds_it_again() {
    let (_dir, clone) = world("clone-refused", "T3 fix crates=rust/guard files=-\n");
    refused(&clone);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None, "{said:?}");
    // filed onto staging: the take may serve now, so the stop is held
    put(
        &clone.join(".git").join(STAGING),
        "4444444444444444444444444444444444444444\n",
    );
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(refusal(&said).is_some_and(|b| b.contains("451 T3 is READY")));
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_pool_idle_ok_over_the_refusal_is_recorded_as_its_escape() {
    let (_dir, clone) = world("clone-refused-ok", "T3 fix crates=rust/guard files=-\n");
    refused(&clone);
    let said = judge(
        &stop("POOL_IDLE_OK: file-staged waits on the GM"),
        Some(&clone),
        3,
    );
    assert_eq!(
        said,
        super::Said::Escaped("file-staged waits on the GM".to_owned())
    );
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_guard_names_the_cause_and_its_route_once_and_holds_nothing() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("clone-refused-run", "T3 fix crates=rust/guard files=-\n");
    refused(&clone);
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let input = json!({"hook_event_name": "Stop", "session_id": "s-unfiled", "last_assistant_message": "done"});
    let first = ask(input.clone());
    let second = ask(input);
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!first.contains("\"decision\":\"block\""), "{first}");
    assert!(
        first.contains("every handout is refused until staging or origin/main moves - builder-tree said: refused - no tree handed out: the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{first}"
    );
    assert!(first.contains("make file-staged"), "{first}");
    assert_eq!(second, "");
}

// 477 T631 fix-up r592: since the memory line retired, the walk's refusal other than the base (the count, the take's) is asked
// first by the Stop itself, so it reaches the walk only where the Stop's reading of the lane stands under another common
// directory than the clone's (or the take's refusal lands between the two reads): that refusal is said in the handout's words.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_take_refused_under_the_stop_s_reading_alone_is_said_as_the_handout_s_refusal() {
    let (dir, clone) = world("clone-refused-read", "T3 fix crates=rust/guard files=-\n");
    let other = dir.join("o");
    refused(&other);
    let read = crate::shared::lane_wake::Reading::new(other.join(".git"));
    let said = super::super::judge_in(&stop("done"), Some((&clone, &read)), 3);
    assert_eq!(
        said,
        super::Said::Refused(format!(
            "make builder-tree refuses every take until staging or origin/main moves: {} (477 T133)",
            SAID.trim_start_matches("builder-tree: ").trim_end()
        ))
    );
}
