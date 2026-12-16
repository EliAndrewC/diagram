// RED FIRST (470 T140; the GM 2026-12-05, of the Stop held over 468 T221 at 21:46Z: "it makes me nervous that we are once again
// falling into the trap of making a hook to address a problem that we saw, but then having that hook create a whole bunch of extra
// turns"): where `make builder-tree` itself would refuse every pick - the builder count reached, or the memory line passed - the
// Stop passes on the first try, its reason recorded; and one `SCHED_OK` that names the tool's own refusal, standing in the pool's
// log with no tree freed since, passes every pick, not one a Stop.
// GUARD_EDIT_OK: feature 470 T140 - the pool-idle Stop passes where the handout would refuse every pick: its tests

use serde_json::json;

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};
use crate::shared::memuse::GIB;

// The clone's sampler's newest row, fresh: the containers' shared slice at `used` GiB of 10, and the runners' `/proc` empty (both
// reserved whole: the line 7.00 less 1.81, 5.19 GiB).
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

// RED FIRST, the memory line: past it the handout refuses every tree, and the old code held the Stop over the pick (`Said::Held`,
// 1 of 1 stops held), a forced turn for a brief certain to be refused.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn past_the_memory_line_every_pick_is_refused_and_the_stop_passes() {
    let (_dir, clone) = world("full-memory", "T3 fix crates=rust/guard files=-\n");
    memory(&clone, 6.0);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert!(
        matches!(&said, Said::Refused(why) if why.contains("memory in use is 6.00 of 10.00 GiB") && why.contains("5.19")),
        "{said:?}"
    );
    // under the line the pick is held as ever
    memory(&clone, 5.0);
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 3),
        Said::Held(_)
    ));
}

// A measurement's handout stands on its share past the line (470 T47), so the Stop over a measurement pick is held there, and passes
// only past the share too.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_measurement_pick_is_held_on_its_share_and_passes_past_it() {
    let (_dir, clone) = world("full-share", "T3 measurement measures=1 files=-\n");
    memory(&clone, 6.0);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(matches!(&said, Said::Held(_)), "{said:?}");
    memory(&clone, 6.5);
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 3),
        Said::Refused(_)
    ));
}

// 470 T146 (lane-219's f273): past the line a measurement's handout takes only a warm tree - a free one on disk - and refuses a cold
// one (`builder_tree/memuse.rs`, `Share::cold`), so with only cold trees free the Stop holds nothing over the measurement pick. Never
// red: the pick is ranked only beside a free tree on disk (`builder_queue::idle_past`), the handout's warm one, so `full::after` needs
// no reading of its own; pinned here so a pick ranked without one is caught.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_measurement_pick_past_the_line_with_only_cold_trees_free_holds_no_stop() {
    let (dir, clone) = world("full-cold", "T3 measurement measures=1 files=-\n");
    std::fs::remove_dir(dir.join("c-b1")).unwrap();
    memory(&clone, 6.0);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert!(!matches!(&said, Said::Held(_)), "{said:?}");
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
    let refused =
        r#"{"utc":"2026-12-05T21:45:12Z","event":"memory-refused","detail":"451 T3","why":"line"}"#;
    put(&log, &format!("{release}\n{refused}\n"));
    let message = "SCHED_OK: 451 T3 refused by the pool's memory line";
    let said = judge(&stop(message), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert!(
        matches!(&said, Said::Refused(why) if why.contains("memory-refused") && why.contains("451 T3")),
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
        matches!(judge(&stop("SCHED_OK: 451 T3 refused by the pool's memory line"), Some(&clone), 3), Said::Held(i) if i.tasks == "451 T4")
    );
}

// The guard run whole: past the memory line the Stop passes with nothing said, the pass recorded with the handout's reason.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_guard_passes_a_stop_the_handout_would_refuse_and_holds_nothing() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("full-run", "T3 fix crates=rust/guard files=-\n");
    memory(&clone, 6.0);
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let mut event = crate::protocol::Event {
        name: "Stop".to_owned(),
        input: json!({"hook_event_name": "Stop", "session_id": "s-full", "last_assistant_message": "done"}),
    };
    let out = crate::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!out.contains("\"decision\":\"block\""), "{out}");
}
