//! THE RUNNER IS THE BUILD OF THE TREE IT SERVES (461 T153): before a batch is formed, and before an open one is resumed, the tree is
//! brought, its tool built and that build's id compared with the runner's own; a runner whose tree's tool moved forms no batch and
//! resumes none - no `batch` line, nothing carried - and one whose tree's tool will not build serves none either.

use super::*;
use crate::runner::run::{declines, MOVED};
use crate::runner::Moved;

/// The stand-in launcher of the lane's tree: it "builds" - failing as cargo does where `<common>/build-fails` exists - and prints
/// its binary, `<common>/tool`, whose build's id the test writes beside it (`tool.build.json`, out of the reset's reach).
const STAMPED: &str = "#!/bin/sh\n\
c=$(git -C \"$(dirname \"$0\")\" rev-parse --path-format=absolute --git-common-dir)\n\
[ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
echo \"$c/tool\"\n";

const OLD: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) fn old(k: &str) -> Option<String> {
    (k == "L7R_GATE_BUILD").then(|| OLD.to_owned())
}

/// The world with [`STAMPED`] landed as its launcher and the tree's tool's id `stamp`.
pub(super) fn stamped(tag: &str, stamp: &str) -> World {
    let w = world(tag);
    let script = w.clone.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, STAMPED);
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    std::fs::write(w.common.join("tool.build.json"), stamp).unwrap();
    w
}

#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_batch_and_the_tree_s_own_build_forms_and_lands_it() {
    let w = stamped(
        "lane-outrun-step",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.hand_in("461", "T01", "a.txt", "a\n");
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(false));
    // 477 T314: the decline said
    assert_eq!(w.events(), ["rebuild", "rebuilt", "declines"]);
    assert_eq!(w.lane()[2]["why"], MOVED);
    assert!(w.refs().contains("461-T01"));
    let found: Moved = moved.take().unwrap();
    assert_eq!(found.launcher, w.land().join("scripts/gates/l7r-gate.sh"));
    assert!(found
        .why
        .contains("its build is of aaaaaaaaaa, the tree's tool now of bbbbbbbbbb"));
    // the runner that is the tree's build: the same step forms the batch and lands it
    std::fs::write(w.common.join("tool.build.json"), OLD).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        [
            "rebuild", "rebuilt", "declines", "rebuild", "rebuilt", "batch", "carry", "run",
            "push", "landed", "owed"
        ]
    );
    assert_eq!(moved.take(), None);
}

/// The id of a build of the clone's `origin/main` tip: the build of the tools' ref (`tools_ref`, the origin setting's).
fn of_main(w: &World) -> String {
    let tip = git(&w.clone, &["rev-parse", "origin/main"]);
    format!(r#"{{"commit": "{}", "dirty": {{}}}}"#, tip.trim())
}

/// 477 T314: a runner that is the tools' ref's build as its step begins forms the batch though the tree's tool moved during the
/// step (here: before the batch's compare, the tree's id already another's) - the compare is asked at the step's start, so the
/// correctness tier's promotions during a step's minutes no longer start the runner again with its batch unformed. RED on the
/// code before: the step's compare at the batch found the tool moved, `Ok(false)`, no batch (2026-12-09 15:15Z-15:53Z, six times).
#[test]
fn a_runner_current_as_its_step_begins_forms_the_batch_though_the_tool_moved_during_the_step() {
    let w = stamped(
        "lane-outrun-current",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.hand_in("461", "T01", "a.txt", "a\n");
    let own = of_main(&w);
    let env = move |k: &str| (k == "L7R_GATE_BUILD").then(|| own.clone());
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &env,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "push", "landed", "owed"]
    );
    assert_eq!(moved.take(), None);
}

/// 477 T314: a build with uncommitted sources, or one of another commit, is never read current: the compare is asked at the batch.
#[test]
fn a_dirty_build_or_one_of_another_commit_is_not_current() {
    let w = stamped("lane-outrun-dirty", OLD);
    let tip = git(&w.clone, &["rev-parse", "origin/main"]);
    let dirty = format!(
        r#"{{"commit": "{}", "dirty": {{"a.rs": "x"}}}}"#,
        tip.trim()
    );
    let moved = std::cell::RefCell::new(None);
    let ask = |id: String| {
        let env = move |k: &str| (k == "L7R_GATE_BUILD").then(|| id.clone());
        crate::runner::run::bring::current(&Lane {
            common: &w.common,
            now: &now,
            env: &env,
            moved: &moved,
        })
    };
    assert!(!ask(dirty));
    assert!(!ask(OLD.to_owned()));
    assert!(!ask("not json".to_owned()));
    assert!(ask(of_main(&w)));
    assert!(crate::runner::run::bring::current(&lane_of(&w)));
}

/// 477 T314: a decline standing `declines::OWED_S` is ONE `owed` line the session wakes on, said once a state; its line written once
/// a state, and `make lane`'s line names it while it stands - none once a batch forms.
#[test]
fn a_decline_is_said_once_and_owed_once_past_its_bound() {
    let w = stamped(
        "lane-outrun-declines",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.hand_in("461", "T01", "a.txt", "a\n");
    let moved = std::cell::RefCell::new(None);
    let at = |t: fn() -> f64| Lane {
        common: &w.common,
        now: Box::leak(Box::new(t)),
        env: &old,
        moved: &moved,
    };
    assert_eq!(step(&at(now)), Ok(false));
    assert!(declines::status_line(&w.lane()).contains(MOVED));
    // under the bound: no second line, no owed line
    assert_eq!(step(&at(|| 1000.0 + declines::OWED_S - 1.0)), Ok(false));
    let said = |e: &str| w.events().iter().filter(|x| *x == e).count();
    assert_eq!((said("declines"), said("owed")), (1, 0));
    // past it: one owed line, said once
    assert_eq!(step(&at(|| 1000.0 + declines::OWED_S)), Ok(false));
    assert_eq!(step(&at(|| 2000.0 + declines::OWED_S)), Ok(false));
    assert_eq!((said("declines"), said("owed")), (1, 1));
    let owed = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert_eq!(owed["why"], declines::OWED);
    let line = owed["line"].as_str().unwrap();
    assert!(
        line.starts_with("lane: no batch formed for 15 minutes with hand-ins waiting (since "),
        "{line}"
    );
    assert!(
        line.ends_with(&format!("the runner declines: {MOVED}")),
        "{line}"
    );
    assert!(owed.get("info").is_none());
    // the state ends with no batch (no hand-in waits now): one `cleared` line, and nothing stands
    let refs = git(
        &w.clone,
        &["for-each-ref", "--format=%(refname)", "refs/l7r/"],
    );
    for r in refs.lines() {
        git(&w.clone, &["update-ref", "-d", r]);
    }
    let pool = w.common.join(l7r_shared::builder_queue::LOG);
    std::fs::write(&pool, "").unwrap();
    assert_eq!(step(&at(now)), Ok(false));
    assert_eq!(w.lane().last().unwrap()["cleared"], true);
    assert_eq!(declines::status_line(&w.lane()), "");
    // cleared once
    let n = w.lane().len();
    assert_eq!(step(&at(now)), Ok(false));
    assert_eq!(w.lane().len(), n);
}

#[test]
fn a_runner_whose_tree_s_tool_moved_resumes_no_batch_and_leaves_it_open() {
    let w = stamped(
        "lane-outrun-resume",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [one]}),
    )
    .unwrap();
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    resume(&l, &open(&w), &[one.clone()]).unwrap();
    assert_eq!(w.events(), ["batch", "rebuild", "rebuilt"]);
    assert!(moved.borrow().is_some());
    assert!(w.refs().contains("461-T01"));
}

#[test]
fn a_tree_whose_tool_will_not_build_is_served_no_batch_and_the_error_names_the_build_s_words() {
    let w = stamped("lane-outrun-build-fails", OLD);
    w.hand_in("461", "T01", "a.txt", "a\n");
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    let refused = step(&l).unwrap_err();
    let kept = w.common.join("l7r-lane/tool-build.log");
    assert!(refused.contains("did not build (exit 1)"));
    assert!(refused.contains(&kept.display().to_string()));
    assert_eq!(w.events(), ["rebuild", "rebuilt"]);
    assert_eq!(
        std::fs::read_to_string(kept).unwrap(),
        "error[E0425]: cannot find value `x`\n"
    );
}
