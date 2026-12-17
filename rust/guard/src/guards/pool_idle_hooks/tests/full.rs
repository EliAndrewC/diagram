// RED FIRST (470 T140; the GM 2026-12-05, of the Stop held over 468 T221 at 21:46Z: "it makes me nervous that we are once again
// falling into the trap of making a hook to address a problem that we saw, but then having that hook create a whole bunch of extra
// turns"): where `make builder-tree` itself would refuse every pick - the builder count reached (or the memory line passed, until
// 477 T631) - the Stop passes on the first try, its reason recorded; and one `SCHED_OK` that names the tool's own refusal, standing in the pool's
// log with no tree freed since, passes every pick, not one a Stop.
// GUARD_EDIT_OK: feature 470 T140 - the pool-idle Stop passes where the handout would refuse every pick: its tests

use serde_json::json;

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};
use crate::shared::memuse::GIB;

// The clone's sampler's newest row, fresh: the containers' shared slice at `used` GiB of 10, and the runners' `/proc` empty (both
// reserved whole: the old line 7.00 less 1.81, 5.19 GiB) - a reading the Stop no longer reads (477 T631).
pub(super) fn memory(clone: &std::path::Path, used: f64) {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a test's GiB"
    )]
    let row = json!({"shared": {"used": (used * GIB) as u64, "max": (10.0 * GIB) as u64}});
    put(
        &clone.join(".git/l7r-events/samples/mem-samples.jsonl"),
        &format!("{row}\n"),
    );
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
}

// RED FIRST, the count: the old code passed this already (`builder_queue::idle`'s count reads the handout's own, 470 T66), so the
// 21:46Z hold was no misread count - 468 T222 handed in at 21:45:31, between the brief's count refusal (21:45:12) and the Stop, and
// b3's slot was free (470 T140 itself took it at 21:48:22). What is new is the pass recorded with the handout's reason.
// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn a_full_count_with_a_free_tree_passes_the_first_stop_quoting_the_count() {
    let (_dir, clone) = world("full-count", "T3 fix crates=rust/guard files=-\n");
    let said = judge(&stop("done"), Some(&clone), 1);
    assert_eq!(refusal(&said), None);
    assert!(
        matches!(&said, Said::Refused(why) if why.contains("1 builders' trees are held, at or past the builder count of 1")),
        "{said:?}"
    );
}

// RED FIRST (477 T631): past the old memory line (6.00 GiB in use against 5.19) the handout refuses nothing, so the Stop holds
// over the pick - the old code passed it, `Refused` on the line - and a measurement pick past its old share is held too.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn past_the_old_memory_line_the_pick_is_held() {
    let (_dir, clone) = world("full-memory", "T3 fix crates=rust/guard files=-\n");
    memory(&clone, 6.0);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(matches!(&said, Said::Held(_)), "{said:?}");
    let (_dir, clone) = world("full-share", "T3 measurement measures=1 files=-\n");
    memory(&clone, 6.5);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(matches!(&said, Said::Held(_)), "{said:?}");
}

// RED FIRST, the one `SCHED_OK`: it named the tool's refusal for one pick, and the old code named the next (1 of 1 stops held, the
// list walked a Stop a pick); now, while the refusal stands in the pool's log - no tree released since - the one line passes them all.
// A release after it is a slot freed: the next pick is held as before, as at 21:46Z.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn one_sched_ok_naming_the_tools_refusal_passes_every_pick_while_it_stands() {
    let (_dir, clone) = world(
        "full-sched",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let log = clone.join(".git/builder-pool.log");
    let release =
        r#"{"utc":"2026-12-05T21:41:17Z","event":"release","tree":"/b2","detail":"451 T2"}"#;
    let refused = r#"{"utc":"2026-12-05T21:45:12Z","event":"count-refused","detail":"451 T3"}"#;
    put(&log, &format!("{release}\n{refused}\n"));
    let message = "SCHED_OK: 451 T3 refused by the builder count";
    let said = judge(&stop(message), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert!(
        matches!(&said, Said::Refused(why) if why.contains("count-refused") && why.contains("451 T3")),
        "{said:?}"
    );
    // a SCHED_OK on another ground passes its own pick alone
    put(&log, &format!("{release}\n{refused}\n"));
    assert!(
        matches!(judge(&stop("SCHED_OK: 451 T3 waits on the GM's word"), Some(&clone), 3), Said::Held(i) if i.tasks == "451 T4")
    );
    // a tree released since the refusal: the slot is real, the next pick held
    put(&log, &format!("{refused}\n{release}\n"));
    assert!(
        matches!(judge(&stop("SCHED_OK: 451 T3 refused by the builder count"), Some(&clone), 3), Said::Held(i) if i.tasks == "451 T4")
    );
}

// The guard run whole: with a SCHED_OK naming the handout's count refusal standing the Stop passes with nothing said, the pass
// recorded with the handout's reason.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_guard_passes_a_stop_the_handout_would_refuse_and_holds_nothing() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("full-run", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join(".git/builder-pool.log"),
        "{\"utc\":\"2026-12-05T21:45:12Z\",\"event\":\"count-refused\",\"detail\":\"451 T3\"}\n",
    );
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let mut event = crate::protocol::Event {
        name: "Stop".to_owned(),
        input: json!({"hook_event_name": "Stop", "session_id": "s-full", "last_assistant_message": "SCHED_OK: 451 T3 refused by the builder count"}),
    };
    let out = crate::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!out.contains("\"decision\":\"block\""), "{out}");
}
