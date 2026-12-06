//! A DEFERRED FIX-UP NEVER BRIEFED (feature 468 T97; lane-123's r173, 2026-12-03): at `lane-dispatch` `runner` a fix-up owed while
//! the gate beside the owed tier review ran is held for the runner's brief at the gate's end - but that gate's end ran no brief, and
//! lane-123's runner re-exec'd in place a second later ("the lane's tree's tool moved under this runner"), so no headless builder
//! started and every owed line of r173 stood moved and deferred. The runner's next start or poll briefs it.
//!
//! THE BUILDER STARTED AT THE OWED LINE (468 T206; lane-213's r254, 2026-12-05): a gate beside the owed review makes no lint head
//! start at its end, so its early fix-up's builder is started at once, while that gate still runs - lane-213's lint was owed at
//! 18:33:08Z and its builder started at 18:39:19Z, once hooks-test and the rest ended. A log an older runner left deferred is still
//! briefed at the next poll.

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

/// Repair `r`'s dispatch moves among `lines`.
fn dispatched(lines: &[Value], r: &str) -> Vec<usize> {
    let at = |(i, x): (usize, &Value)| {
        (x["event"] == "move" && x["move"] == "dispatch" && x["repair"] == r).then_some(i)
    };
    lines.iter().enumerate().filter_map(at).collect()
}

#[test]
fn a_fix_up_owed_beside_the_review_starts_its_builder_while_that_gate_still_runs() {
    let w = reviewed_streaming("lane-early-start-beside");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    w.on_develop("T01", "lib/a.txt", "a\n");
    let (pool, env) = runner_dispatch(&w);
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let lines = w.lane();
    let beside = lines.iter().position(|x| x["event"] == "beside").unwrap();
    // the early owed line itself starts the builder: moved, its tree named, never held for the gate's end
    let owed = ended(&w, "lane-1", "r1");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["builder"], pool.to_string_lossy().as_ref());
    assert_eq!(owed[0]["moved"], true);
    let said = owed[0]["line"].as_str().unwrap();
    assert!(said.contains("its gate still running"), "{said}");
    let moves = dispatched(&lines, "r1");
    assert!(moves.len() == 1 && moves[0] < beside, "{lines:?}");
    // the poll after the gate's end briefs no second builder
    assert!(step(&l).is_ok());
    assert_eq!(dispatched(&w.lane(), "r1").len(), 1);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// Batch lane-1's log as a runner before 468 T206 left it: repair `r`'s early owed line moved and deferred, no builder started.
fn as_deferred(w: &World, r: &str) {
    let file = w.common.join("l7r-lane").join("lane.jsonl");
    let kept: Vec<String> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] != "move" || x["repair"] != r)
        .map(|mut x| {
            if x["event"] == "owed" && x["repair"] == r {
                for k in ["builder", "pid", "agent_log"] {
                    x.as_object_mut().unwrap().remove(k);
                }
                x["deferred"] = json!(true);
            }
            x.to_string()
        })
        .collect();
    std::fs::write(file, kept.join("\n") + "\n").unwrap();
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
    as_deferred(&w, "r1");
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

/// A crate of the tooling's (468 T93, `fixup::head::WHOLE`).
const TOOL: &str = "rust/gate/crates/x";

/// A world whose gate beside the owed review is red in [`TOOL`]'s lint, the lint fix's stand-in appending a line to the crate's
/// `a.txt`, the batch's one change that file.
fn beside_tool_lint(tag: &str) -> World {
    let w = reviewed_streaming(tag);
    std::fs::write(w.common.join("stream-red"), phase_of(TOOL, "lint")).unwrap();
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let rule = "lint-fix:\n\t@printf 'linted\\n' >> $(CRATE)/a.txt\n";
    put(&w.clone, "Makefile", &format!("{makefile}{rule}"));
    git(&w.clone, &["commit", "-qam", "the lint fix's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.on_develop("T01", &format!("{TOOL}/a.txt"), "a\n");
    w
}

/// 468 T207, review finding f262 of lane-215: beside the review a lint red in a tooling crate, which the lane's lint fix - made in a
/// tree of its own while the gate runs - leaves clean, starts no builder: the head start is held through the gate's end and taken
/// as the fix-up's commit once the review's reply is in.
#[test]
fn a_lint_red_beside_the_review_the_head_start_fixes_whole_starts_no_builder() {
    let w = beside_tool_lint("lane-beside-whole");
    let (_pool, env) = runner_dispatch(&w);
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let lines = w.lane();
    assert!(dispatched(&lines, "r1").is_empty(), "{lines:?}");
    let kept = lines.iter().find(|x| x["event"] == "linted").unwrap();
    assert_eq!(kept["held"], true);
    assert_eq!(kept["units"], json!([format!("{TOOL} lint")]));
    let sha = kept["commit"].as_str().unwrap().to_owned();
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(
        git(&w.clone, &["rev-parse", name]),
        kept["base"].as_str().unwrap()
    );
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:{TOOL}/a.txt")]),
        "a\nlinted"
    );
    // made in a tree of its own, removed after
    assert!(!w.dir.path().join(fixup::head::SIDE).exists());
    // the gate has ended, the reply not in: still held, no builder
    assert_eq!(step(&l), Ok(false));
    assert!(dispatched(&w.lane(), "r1").is_empty());
    assert_eq!(
        git(&w.clone, &["rev-parse", name]),
        kept["base"].as_str().unwrap()
    );
    // the reply clear: the head start taken as the fix-up's commit, its attempt green
    std::fs::remove_file(w.common.join("stream-red")).unwrap();
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert!(lines
        .iter()
        .any(|x| x["event"] == "linted" && x["fixup"] == name && x["commit"] == sha.as_str()));
    assert!(dispatched(&lines, "r1").is_empty());
    assert!(lines.iter().any(|x| x["event"] == "landed"), "{lines:?}");
}

/// The same head start held, a red reply joined to its repair: the builder is started, the head start its first pick.
#[test]
fn a_held_head_start_a_red_reply_joins_starts_the_builder() {
    let w = beside_tool_lint("lane-beside-whole-red");
    let (pool, env) = runner_dispatch(&w);
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert!(dispatched(&w.lane(), "r1").is_empty());
    let one = git(&w.clone, &["rev-parse", "develop"]);
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert!(step(&l).is_ok());
    let lines = w.lane();
    assert_eq!(dispatched(&lines, "r1").len(), 1, "{lines:?}");
    let owed = ended(&w, "lane-1", "r1");
    assert_eq!(owed[0]["builder"], pool.to_string_lossy().as_ref());
    assert!(lines
        .iter()
        .all(|x| x["event"] != "linted" || x["fixup"].is_null()));
}

/// 468 T227 with T93, lane-220's uncovered brief: at the knob's `runner` an early lint red in [`TOOL`], which the head start takes
/// whole, is held and starts no builder; a `lib` lint red joining it before the gate ends, which the lint fix leaves red, makes the
/// attempt's end's head start no longer whole - so that end starts the runner's builder, its line naming the gate's whole red.
#[test]
fn an_early_red_held_whole_then_joined_by_one_the_head_start_leaves_starts_the_builder_at_the_gate_s_end(
) {
    let w = streaming_more("lane-held-joined", &[phase("lint")]);
    std::fs::write(w.common.join("stream-red"), phase_of(TOOL, "lint")).unwrap();
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let rule = "lint-fix:\n\t@printf 'linted\\n' >> $(CRATE)/a.txt; [ \"$(CRATE)\" != lib ]\n";
    put(&w.clone, "Makefile", &format!("{makefile}{rule}"));
    git(&w.clone, &["commit", "-qam", "the lint fix's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.hand_in("461", "T01", &format!("{TOOL}/a.txt"), "a\n");
    w.hand_in("461", "T02", "lib/a.txt", "a\n");
    let (pool, env) = runner_dispatch(&w);
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    let lines = w.lane();
    let early = lines.iter().find(|x| x["event"] == "linted").unwrap();
    assert_eq!(early["held"], true, "{lines:?}");
    let owed = ended(&w, "lane-1", "r1");
    assert_eq!(owed.len(), 1, "{lines:?}");
    assert_eq!(owed[0]["builder"], pool.to_string_lossy().as_ref());
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.starts_with(&format!(
            "lane: batch lane-1's fix-up (repair r1), its gate ended ({TOOL} lint, lib lint): "
        )),
        "{said}"
    );
    assert!(said.contains("ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of refs/l7r/batch/lane-1 the batch's next attempt - brief it: make builder-brief"), "{said}");
    assert_eq!(dispatched(&w.lane(), "r1").len(), 1);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}
