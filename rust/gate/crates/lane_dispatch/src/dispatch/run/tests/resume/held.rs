// RED FIRST (494 T49): a task the session holds (`make pool-hold`) is never briefed again in its tree, and a resume and a release
// of one tree take the same lock. 496 T21 was held at 2026-12-19T01:43:01Z and its builder killed; the runner read it as ended with
// no report and briefed it again at 01:47:13Z, twelve seconds before the tree's hand release, so a builder worked in a tree the
// registry read as free.

use l7r_gate_task::builder_brief::run_held::{briefing, briefing_path, SETS_ASIDE};
use l7r_lane::pool_hold;

use super::super::git;
use super::*;
use crate::dispatch::builder::SHELL;

// The sweep of `h`, its release answered by the script `release` and kept in `ran`; every other command run as it stands.
fn swept_freeing(h: &Held, release: &str) -> String {
    let (shell, ran) = (h.t.path().join("shell"), h.t.path().join("ran"));
    let script = format!("#!/bin/sh\ncase \"$2\" in make\\ builder-tree-release*) echo \"$2\" >> '{}'; {release};; esac\nexec sh -c \"$2\"\n", ran.display());
    l7r_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some("/bin/cat".to_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let proc = h.t.path().join("proc");
    let _ = sweep(&h.common, &env, "2026-12-14T09:00:00Z", &proc);
    std::fs::read_to_string(ran).unwrap_or_default()
}

const STATE: &str = "477 T16; NOT met: its context cap; nothing staged or committed";

fn hold(h: &Held, name: &str) {
    pool_hold::set(
        &h.common,
        &[name.to_owned()],
        "waits for the GM",
        "2026-12-14T08:30:00Z",
    )
    .unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_is_not_briefed_again_its_tree_kept_and_its_end_says_so() {
    let repair = "477 T16 (repair r9)";
    for (tag, name, held) in [
        ("t49-held", "477 T16", "477 T16"),
        ("t49-held-repair", repair, "r9"),
    ] {
        let h = held_as(tag, STATE, name, "");
        hold(&h, held);
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{name}");
        let w = woke(&h.common);
        assert_eq!(w.len(), 1, "{w:?}");
        let said = format!("{held} is held (make pool-hold: waits for the GM)");
        assert!(
            w[0].contains(&said) && w[0].contains("its tree still held: it has changes"),
            "{}",
            w[0]
        );
        // its tree its task's still, its report where it was, and the hold standing
        assert!(!l7r_base::builder_pool::read(&h.common)[0].free());
        assert!(h.report.is_file());
        assert_eq!(pool_hold::read(&h.common).len(), 1);
    }
    // a repair is held by its id alone, never by its task's name
    let h = held_as("t49-held-other", STATE, repair, "");
    hold(&h, "477 T16");
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_freed_or_a_task_held_under_the_briefing_lock_is_not_resumed() {
    // what the command holding the lock did meanwhile, and what the end then says
    type Did = fn(&Held);
    let cases: [(&str, Did, &str); 2] = [
        (
            "t49-freed",
            |h| pool(&h.common, &h.tree, &[]),
            "is no longer its task's",
        ),
        (
            "t49-late-hold",
            |h| hold(h, "477 T16"),
            "477 T16 is held (make pool-hold",
        ),
    ];
    for (tag, did, why) in cases {
        let h = held(tag, STATE);
        let lock = briefing(&h.common, "477 T16", 4343);
        std::thread::scope(|s| {
            let sweep = s.spawn(|| swept(&h));
            std::thread::sleep(std::time::Duration::from_millis(1500));
            did(&h);
            drop(lock);
            let _ = sweep.join().unwrap();
        });
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{tag}");
        let w = woke(&h.common);
        assert!(w.len() == 1 && w[0].contains(why), "{w:?}");
        assert!(h.report.is_file());
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_resume_that_cannot_take_the_briefing_lock_starts_no_builder() {
    let h = held("t49-locked", STATE);
    let _lock = briefing(&h.common, "477 T16", 4343);
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    let w = woke(&h.common);
    assert!(
        w.len() == 1 && w[0].contains("another command holds its briefing lock"),
        "{w:?}"
    );
}

// 494 T76: a held task's tree is freed at its builder's end where it holds no change, the run list it was dispatched under gone or
// not; one the release refuses, or with changes, stays held, the end's line saying which.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_s_clean_tree_is_freed_at_its_builder_s_end() {
    let release = "make builder-tree-release T=T16 F=477\n";
    let cases = [
        ("t76-clean", "exit 0", false, "its tree freed"),
        ("t76-list-gone", "exit 0", true, "its tree freed"),
        (
            "t76-refused",
            "echo 'no slot' >&2; exit 1",
            false,
            "its tree still held - its release refused: no slot",
        ),
    ];
    for (tag, answer, gone, said) in cases {
        let h = held(tag, STATE);
        git(&h.tree, &["init", "-q"]);
        hold(&h, "477 T16");
        if gone {
            pool_hold::run::clear(&h.common).unwrap();
        }
        assert_eq!(swept_freeing(&h, answer), release, "{tag}");
        // 494 T78: the set-aside names itself in the lock it takes, no brief
        let stamp = std::fs::read_to_string(briefing_path(&h.common, "477", "T16")).unwrap();
        assert_eq!(stamp, format!("{} {SETS_ASIDE}", std::process::id()));
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{tag}");
        let w = woke(&h.common);
        assert!(w.len() == 1 && w[0].contains(said), "{tag}: {w:?}");
    }
    let h = held("t76-dirty", STATE);
    git(&h.tree, &["init", "-q"]);
    std::fs::write(h.tree.join("new.rs"), "fn f() {}\n").unwrap();
    hold(&h, "477 T16");
    assert!(swept_freeing(&h, "exit 0").is_empty());
}

// 494 T76: what the command holding the briefing lock did before the held task's end had it: the hold lifted, the task is briefed
// again; its tree freed, nothing more is; the lock never let go, nothing is freed.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_s_end_reads_the_hold_and_the_tree_again_under_the_lock() {
    type Did = fn(&Held);
    let lift: Did = |h| drop(pool_hold::clear(&h.common, &[]));
    let free: Did = |h| pool(&h.common, &h.tree, &[]);
    for (tag, did, briefed, said) in [
        ("t76-lifted", Some(lift), 2, None),
        (
            "t76-freed",
            Some(free),
            1,
            Some("its tree no longer its task's"),
        ),
        (
            "t76-locked",
            None,
            1,
            Some("its tree still held - another command holds its briefing lock"),
        ),
    ] {
        let h = held(tag, STATE);
        git(&h.tree, &["init", "-q"]);
        hold(&h, "477 T16");
        let lock = briefing(&h.common, "477 T16", 4343);
        let ran = std::thread::scope(|s| {
            let sweep = s.spawn(|| swept_freeing(&h, "exit 0"));
            if let Some(did) = did {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                did(&h);
                drop(lock);
            }
            sweep.join().unwrap()
        });
        assert!(ran.is_empty(), "{tag}: {ran}");
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), briefed, "{tag}");
        let w = woke(&h.common);
        assert_eq!(w.len(), usize::from(said.is_some()), "{tag}: {w:?}");
        assert!(said.is_none_or(|s| w[0].contains(s)), "{tag}: {w:?}");
    }
}
