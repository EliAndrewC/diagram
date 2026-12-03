//! A DEFERRED FIX-UP NEVER BRIEFED (feature 468 T97; lane-123's r173, 2026-12-03): at `lane-dispatch` `runner` a fix-up owed while
//! the gate beside the owed tier review ran is held for the runner's brief at the gate's end - but that gate's end ran no brief, and
//! lane-123's runner re-exec'd in place a second later ("the lane's tree's tool moved under this runner"), so no headless builder
//! started and every owed line of r173 stood moved and deferred. The runner's next start or poll briefs it.

use super::*;

/// The knob at `runner` in `w`, a brief's stand-in naming a pool tree and a `claude` that only echoes: the pool tree and the env.
fn runner_dispatch(w: &World) -> (std::path::PathBuf, impl Fn(&str) -> Option<String>) {
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T97's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let shell = w.dir.path().join("shell");
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
            pool.display()
        ),
    );
    let claude = w.dir.path().join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\necho started\n");
    let (shell, claude) = (
        shell.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    let env = move |k: &str| match k {
        crate::dispatch::builder::SHELL => Some(shell.clone()),
        crate::dispatch::PROGRAM => Some(claude.clone()),
        _ => fast(k),
    };
    (pool, env)
}

/// Batch `id`'s `owed` lines of repair `r` the gate's end writes: not deferred.
fn ended(w: &World, id: &str, r: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "owed" && x["batch"] == id && x["repair"] == r)
        .filter(|x| x[crate::dispatch::builder::DEFERRED] != true)
        .collect()
}

#[test]
fn a_fix_up_deferred_beside_the_review_with_no_builder_is_briefed_at_the_runner_s_next_poll() {
    let w = reviewed_streaming("lane-unbriefed-beside");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    w.on_develop("T01", "lib/a.txt", "a\n");
    let (pool, env) = runner_dispatch(&w);
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    // the gate beside the review has ended; the fix-up's every line is deferred and no builder started - where lane-123's runner
    // re-exec'd (a fresh runner below: nothing held in memory carries over)
    let lines = w.lane();
    assert_eq!(lines.last().unwrap()["event"], "beside");
    let early = lines.iter().find(|x| x["event"] == "fixup").unwrap();
    assert_eq!(early["early"], true);
    assert_eq!(early["attempt"], lines.last().unwrap()["attempt"]);
    assert!(ended(&w, "lane-1", "r1").is_empty());
    let again = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert!(step(&again).is_ok());
    let owed = ended(&w, "lane-1", "r1");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["builder"], pool.to_string_lossy().as_ref());
    assert_eq!(owed[0]["moved"], true);
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.starts_with("lane: batch lane-1's fix-up (repair r1), its gate ended (lib lint) with no builder briefed"),
        "{said}"
    );
    assert!(
        said.contains("brief it: make builder-brief T=T01"),
        "{said}"
    );
    let moves: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "move" && x["move"] == "dispatch" && x["repair"] == "r1")
        .collect();
    assert_eq!(moves.len(), 1);
    // a further poll starts no second builder
    assert!(step(&again).is_ok());
    assert_eq!(ended(&w, "lane-1", "r1").len(), 1);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}

/// At the knob's `session` the early line woke the session already: nothing for the poll to brief.
#[test]
fn at_lane_dispatch_session_the_poll_briefs_nothing() {
    let w = reviewed_streaming("lane-unbriefed-session");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let before = ended(&w, "lane-1", "r1").len();
    assert!(step(&l).is_ok());
    assert_eq!(ended(&w, "lane-1", "r1").len(), before);
    assert!(w
        .lane()
        .iter()
        .all(|x| x["move"] != "dispatch" || x["repair"] != "r1"));
}
