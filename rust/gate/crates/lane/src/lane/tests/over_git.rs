// `make lane` and `make lane-start` over repositories held in memory, whose commits and refs the command asks `git` itself for.

use karo_gate_core::ci::fixtures::{git, held_repo as repo, put};
use serde_json::json;

use super::{ask_git, no_env, words};
use crate::lane::cli;
use crate::log;

// Each state is read of commits that a side branch, a cherry-pick and `origin/main` hold in `git` itself.
#[test]
fn status_lists_each_hand_in_s_state_the_open_batch_the_last_landed_and_the_repairs() {
    let dir = repo("lane-status");
    let root = dir.path();
    let common = root.join(".git");
    let sha = |rel: &str, subject: &str| {
        put(root, rel, subject);
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", subject]);
        git(root, &["rev-parse", "HEAD"])
    };
    // three hand-ins on a side branch: one waiting, one in a batch, one that reached origin/main
    git(root, &["checkout", "-q", "-b", "side"]);
    let waiting = sha("w.txt", "461 T01: the waiting one");
    let batched = sha("b.txt", "461 T02: the batched one");
    let landed = sha("l.txt", "461 T03: the landed one");
    git(root, &["checkout", "-q", "main"]);
    git(root, &["cherry-pick", &landed]);
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    for (task, c) in [("T01", &waiting), ("T02", &batched), ("T03", &landed)] {
        git(
            root,
            &["update-ref", &format!("refs/karo/done/461-{task}"), c],
        );
    }
    let pool: String = [("T01", &waiting), ("T02", &batched), ("T03", &landed)]
        .iter()
        .map(|(t, c)| {
            json!({"utc": "2026-11-28T01:00:00Z", "event": "done", "detail": format!("461 {t}"), "commit": c, "handed_in": true})
                .to_string()
                + "\n"
        })
        .collect();
    std::fs::write(common.join(karo_text::names::POOL_LOG), pool).unwrap();
    // the runner files the entry before its `eject` line (`repairs.rs`), and the status lists it once that line names it
    let entry = crate::repairs::Entry {
        feature: "461-landing-lane".into(),
        tasks: vec!["T09".into()],
        kind: "fix".into(),
        ejected: vec!["0000000aaa".into()],
        batch: "461-1".into(),
        why: "red".into(),
        units: Vec::new(),
        attempt: "a.log".into(),
    };
    crate::repairs::file(&common, "2026-11-28T02:00:00Z", &entry).unwrap();
    for (event, fields) in [
        (
            "batch",
            json!({"batch": "461-1", "changes": ["0000000aaa"]}),
        ),
        (
            "eject",
            json!({"batch": "461-1", "change": "0000000aaa", "repair": "r1", "why": "red"}),
        ),
        (
            "landed",
            json!({"batch": "461-1", "landed": [], "ejected": ["0000000aaa"], "runs": 2, "minutes": 6.5}),
        ),
        (
            "batch",
            json!({"batch": "461-2", "changes": [&batched[..10]]}),
        ),
        ("carry", json!({"batch": "461-2", "code": 0})),
    ] {
        log::append(&common, "2026-11-28T02:00:00Z", event, &fields).unwrap();
    }
    let said = ask_git(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        format!(
            "lane: 2 hand-in(s) on the lane, 1 waiting\n  461 T01  {}  waiting  2026-11-28T01:00:00Z  \"461 T01: the waiting one\"\n  461 T02  {}  in batch 461-2  2026-11-28T01:00:00Z  \"461 T02: the batched one\"\nlane: batch 461-2 gating 1, 1 change(s)\nlane: the last landed batch 461-1: 0 landed, 1 ejected, 2 run(s), 6.5 minutes beside the builders\nlane: repairs open: r1\n",
            &waiting[..10],
            &batched[..10]
        )
    );
}

// `make lane-start` under a standing hold starts the correctness tier's runner alone, since the hold does not hold that tier, and
// says that the lane's runner is not started, exit 0. With no hold it starts both.
// The correctness tier's runner starts only where `git` names its two branches, and what starts is a process.
#[test]
fn a_start_under_a_hold_starts_the_correctness_tier_s_runner_alone() {
    let dir = repo("lane-start-held");
    let common = dir.path().join(".git");
    for r in ["refs/heads/staging", "refs/heads/develop"] {
        git(dir.path(), &["update-ref", r, "HEAD"]);
    }
    // a stand-in for the runner of either tier: the last word the common directory, `--tier` naming the tier's lock
    let exe = dir.path().join("fake-karo-gate");
    karo_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nfor c; do :; done\nl=lane.lock; [ \"$3\" = --tier ] && l=check.lock\n\
         exec 9<>\"$c/karo-lane/$l\"\nflock -w 1 9 || exit 0\necho $$ > \"$c/karo-lane/$l\"\nexec sleep 30\n",
    );
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-11-29T05:00:00Z".to_owned(),
        reason: "the hand landing of T101".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    // with the lane's runner alone asked for, the hold refuses it and the correctness tier's is not started in its place; asked
    // for alone, the correctness tier's starts
    let one = |tier: &str| {
        cli(
            &words(&["start", "--tier", tier]),
            dir.path(),
            &exe,
            &no_env,
        )
    };
    let refused = one("lane");
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    assert!(refused.stderr.contains("the hand landing of T101"));
    assert!(karo_gate_lane_base::check_lock::holder(&common).is_none());
    let alone = one("check");
    let pid = karo_gate_lane_base::check_lock::holder(&common).unwrap();
    let _ = crate::runner::check::stop(&common, true, 5.0);
    let started = format!("lane: the correctness tier's runner started (pid {pid})\n");
    assert_eq!((alone.code, alone.stdout), (0, started));
    let said = cli(&words(&["start"]), dir.path(), &exe, &no_env);
    let tier = karo_gate_lane_base::check_lock::holder(&common);
    let _ = crate::runner::check::stop(&common, true, 5.0);
    let (code, out) = (said.code, said.stdout.as_str());
    assert_eq!((code, said.stderr.as_str()), (0, ""), "{out}");
    assert!(!crate::locks::held(&common));
    let pid = tier.unwrap();
    assert!(said.stdout.starts_with("lane: the lane is held ("));
    assert!(said.stdout.ends_with(&format!(
        ", by the tree c: the hand landing of T101): the lane's runner is not started - make lane-release lifts the hold, and starts it where hand-ins wait; the correctness tier's runner, which the hold does not hold, starts alone\nlane: the correctness tier's runner started (pid {pid})\n"
    )));
}
