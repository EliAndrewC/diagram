// 470 T108: while the handout's own base check stands refused for `develop` and `origin/main` as they are
// (`shared::base_refused`), a free tree and a READY pick hold no Stop - every handout would be refused - and the wait is named once;
// a moved tip, or a pick a handout starts past develop's base (a lane repair, a `[blocking]` line staging holds), holds it again.

use std::path::Path;

use serde_json::{json, Value};

use super::{judge, put, refusal, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use crate::protocol::{run, Event};
use crate::shared::base_refused::{record, DEVELOP, MAIN};

const D: &str = "1111111111111111111111111111111111111111";
const M: &str = "2222222222222222222222222222222222222222";

// The clone's `develop` and `origin/main` at `D` and `M`, the handout refused over them.
fn refused(clone: &Path) {
    let common = clone.join(".git");
    put(&common.join(DEVELOP), &format!("{D}\n"));
    put(&common.join(MAIN), &format!("{M}\n"));
    record(&common, D, M, "merge-main: stops in scripts/both.py\n").unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_refused_base_holds_no_stop_over_a_free_tree_and_a_moved_tip_holds_it_again() {
    let (_dir, clone) = world("base-refused", "T3 fix crates=rust/guard files=-\n");
    refused(&clone);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None, "{said:?}");
    // develop moved by the correctness tier: the handout may serve now, so the stop is held
    put(
        &clone.join(".git").join(DEVELOP),
        "4444444444444444444444444444444444444444\n",
    );
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(refusal(&said).is_some_and(|b| b.contains("451 T3 is READY")));
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_blocking_pick_is_held_over_a_refused_base() {
    let (_dir, clone) = world(
        "base-refused-blocking",
        "T3 fix crates=rust/guard files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 [blocking] open\n",
    );
    // 470 T157: the handout starts a [blocking] line at staging's tip (`staging_start`, 468 T49), so staging holds it
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(ok.status.success(), "{ok:?}");
    };
    git(&["init", "-q", "-b", "staging"]);
    git(&["add", "specs"]);
    git(&["commit", "-q", "-m", "staging"]);
    refused(&clone);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(refusal(&said).is_some_and(|b| b.contains("451 T3 is READY")));
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_guard_names_the_wait_once_and_holds_nothing() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("base-refused-run", "T3 fix crates=rust/guard files=-\n");
    refused(&clone);
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let input = json!({"hook_event_name": "Stop", "session_id": "s-base", "last_assistant_message": "done"});
    let first = ask(input.clone());
    let second = ask(input);
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!first.contains("\"decision\":\"block\""), "{first}");
    assert!(
        first.contains("every handout is refused while origin/main 2222222222 does not merge onto develop's tip 1111111111"),
        "{first}"
    );
    assert_eq!(second, "");
}

// RED FIRST (470 T157): a `[bugfix]` naming a stopped lane RANKS blocking (461 T248) but is no `[blocking]` line, so its handout
// starts at `develop` (`staging_start`, the handout's own rule) and the refused base refuses it - the old code read the ranking's
// flag in place of the handout's start and held the Stop (1 of 1), as it held the coordinator's over 468 T245 at ~01:35Z.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_pick_that_only_ranks_blocking_starts_at_develop_and_holds_no_stop_over_a_refused_base() {
    let (_dir, clone) = world("base-refused-ranks", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 [bugfix] the lane stopped on its gate\n",
    );
    refused(&clone);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None, "{said:?}");
}
