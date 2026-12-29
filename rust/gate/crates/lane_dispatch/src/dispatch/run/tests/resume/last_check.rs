// Would catch a builder briefed again in its held tree not being told the last check the tree keeps, and running the same code
// whole again after a green.

use std::path::PathBuf;

use super::{held, moves_named, pool, swept, Held, DISPATCHED, RUN};

pub(super) const GREEN: &str = "builder-checks\\t0\\t2026-12-19T17:29:36Z\\t";
pub(super) const WHERE: &str = "\\t/k/1.log\\tmake builder-checks '\\''CRATE=b a'\\''\\n";

// `h`'s tree given a `last-run.sh` that prints `said` (a printf format) where it is asked of the time the tree was taken.
pub(super) fn keeps(h: &Held, said: &str) {
    keeps_at(&h.tree, said);
}

fn keeps_at(top: &std::path::Path, said: &str) {
    let since = karo_os::iso::parse(RUN).unwrap();
    let sh = top.join("scripts/gates/last-run.sh");
    std::fs::create_dir_all(sh.parent().unwrap()).unwrap();
    let text = format!("#!/bin/bash\n[ \"$*\" = '--last {since}' ] || exit 2\nprintf '{said}'\n");
    std::fs::write(sh, text).unwrap();
}

// The line the builder after `h`'s reads of the last check, empty where it has none.
fn told(h: &Held) -> String {
    let _ = swept(h);
    let d = moves_named(&h.common, DISPATCHED);
    assert_eq!(d.len(), 2, "{d:?}");
    let out = PathBuf::from(d[1]["agent_log"].as_str().unwrap());
    let read = || std::fs::read_to_string(&out).unwrap_or_default();
    assert!(read().contains("RESUME:"));
    let all = read();
    let line = all.lines().find(|l| l.starts_with("LAST CHECK:"));
    line.unwrap_or_default().to_owned()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn a_green_whose_code_stands_is_handed_in_next() {
    for (code, also) in [("stands", false), ("beside", true)] {
        let h = held("t38-green", "477 T16; STOP POINT met; not handed in");
        keeps(&h, &format!("{GREEN}{code}{WHERE}"));
        let line = told(&h);
        let command =
            "`make builder-checks 'CRATE=b a'` ended GREEN (exit 0) at 2026-12-19T17:29:36Z";
        assert!(line.contains(command), "{line}");
        assert!(line.contains("run no check again: hand in next"), "{line}");
        assert_eq!(line.contains("the hand-in reads them"), also, "{line}");
    }
}

// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_with_no_scripts_is_read_by_the_running_build_s() {
    let h = held("t38-kept", "477 T16; STOP POINT met; not handed in");
    let kept = h.common.join("kept");
    keeps_at(&kept, &format!("{GREEN}stands{WHERE}"));
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    assert!(told(&h).contains("ended GREEN"));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn a_red_a_moved_code_and_a_part_are_told_with_no_hand_in() {
    for (said, want) in [
        (
            format!("{GREEN}moved{WHERE}"),
            "the code has moved since: ask it again",
        ),
        (
            format!("{GREEN}stands{WHERE}").replace("\\t0\\t", "\\t2\\t"),
            "ended RED (exit 2)",
        ),
        (
            format!("{GREEN}stands{WHERE}").replace("\\t0\\t", "\\t2\\t"),
            "read its output first: /k/1.log",
        ),
        (
            format!("{GREEN}stands{WHERE}").replace("builder-checks\\t", "rust-test\\t"),
            "a part of the first tier",
        ),
        (
            format!("{GREEN}moved{WHERE}").replace("\\t0\\t", "\\t2\\t"),
            "read its output first: /k/1.log; the code has moved since",
        ),
    ] {
        let h = held("t38-other", "477 T16; NOT met: its context cap");
        keeps(&h, &said);
        let line = told(&h);
        assert!(line.contains(want), "{want}: {line}");
        assert!(!line.contains("hand in next"), "{line}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn a_tree_that_keeps_none_or_cannot_say_is_told_nothing() {
    for said in ["", "torn\\n"] {
        let h = held("t38-none", "477 T16; NOT met: its context cap");
        keeps(&h, said);
        assert_eq!(told(&h), "");
    }
    // a script that does not know `--last` and refuses the word, and a tree with no script
    let h = held("t38-old", "477 T16; NOT met: its context cap");
    keeps(&h, "x\\tx\\tx\\tx\\tx\\tx\\n'; exit 2; '");
    assert_eq!(told(&h), "");
    let h = held("t38-bare", "477 T16; NOT met: its context cap");
    pool(&h.common, &h.tree, &["T16"]);
    assert_eq!(told(&h), "");
}
