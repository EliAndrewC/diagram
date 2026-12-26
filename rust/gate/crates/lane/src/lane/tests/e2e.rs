// `make lane`, `make lane-start` and `make builders-set` over real repositories: what stands in no value here is said at each.

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

use super::{ask_git, no_env, words};
use crate::lane::cli;
use crate::log;

// Real, since each state is read of commits that a side branch, a cherry-pick and `origin/main` hold in `git` itself.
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
    git(root, &["checkout", "-qb", "side"]);
    let waiting = sha("w.txt", "461 T01: the waiting one");
    let batched = sha("b.txt", "461 T02: the batched one");
    let landed = sha("l.txt", "461 T03: the landed one");
    git(root, &["checkout", "-q", "main"]);
    git(root, &["cherry-pick", &landed]);
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    for (task, c) in [("T01", &waiting), ("T02", &batched), ("T03", &landed)] {
        git(
            root,
            &["update-ref", &format!("refs/l7r/done/461-{task}"), c],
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
    std::fs::write(common.join(l7r_text::names::POOL_LOG), pool).unwrap();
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
// Real, since the correctness tier's runner starts only where `git` names its two branches, and what starts is a process.
#[test]
fn a_start_under_a_hold_starts_the_correctness_tier_s_runner_alone() {
    let dir = repo("lane-start-held");
    let common = dir.path().join(".git");
    for r in ["refs/heads/staging", "refs/heads/develop"] {
        git(dir.path(), &["update-ref", r, "HEAD"]);
    }
    // a stand-in for the runner of either tier: the last word the common directory, `--tier` naming the tier's lock
    let exe = dir.path().join("fake-l7r-gate");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nfor c; do :; done\nl=lane.lock; [ \"$3\" = --tier ] && l=check.lock\n\
         exec 9<>\"$c/l7r-lane/$l\"\nflock -w 1 9 || exit 0\necho $$ > \"$c/l7r-lane/$l\"\nexec sleep 30\n",
    );
    let hold = l7r_lane::lane_hold::Hold {
        utc: "2026-11-29T05:00:00Z".to_owned(),
        reason: "the hand landing of T101".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    l7r_lane::lane_hold::write(&common, &hold).unwrap();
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
    assert!(l7r_gate_lane_base::check_lock::holder(&common).is_none());
    let alone = one("check");
    let pid = l7r_gate_lane_base::check_lock::holder(&common).unwrap();
    let _ = crate::runner::check::stop(&common, true, 5.0);
    let started = format!("lane: the correctness tier's runner started (pid {pid})\n");
    assert_eq!((alone.code, alone.stdout), (0, started));
    let said = cli(&words(&["start"]), dir.path(), &exe, &no_env);
    let tier = l7r_gate_lane_base::check_lock::holder(&common);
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

// The env var that makes [`the_lane_s_command_line_as_the_make_recipe_runs_it`] the gate binary: the lane's command line, its
// words one a line, after `lane`.
const SHIM: &str = "L7R_LANE_TEST_SHIM_ARGS";

// The gate binary as a test's stub `scripts/gates/l7r-gate.sh` runs it: this test binary, asked for this test alone with [`SHIM`]
// set, runs the lane's command line from its working directory and exits with its code. Run as a test of the suite, with no
// [`SHIM`], it does nothing.
#[test]
fn the_lane_s_command_line_as_the_make_recipe_runs_it() {
    let Ok(words) = std::env::var(SHIM) else {
        return;
    };
    // the child stands in for the program, so it reads the environment it was given
    l7r_text::env::started();
    let args: Vec<String> = words.lines().skip(1).map(str::to_owned).collect();
    let cwd = std::env::current_dir().unwrap();
    let said = cli(
        &args,
        &cwd,
        std::path::Path::new("/no/such/l7r-gate"),
        // the commit's subject, which the recipe hands over
        &|name| std::env::var(name).ok().filter(|_| name == "MSG"),
    );
    print!("{}", said.stdout);
    eprint!("{}", said.stderr);
    std::process::exit(said.code);
}

// `make builders-set N= REASON=` end to end in a scratch repository. The Makefile's own recipe runs in the coordinator's tree,
// with this test binary in the gate binary's place ([`the_lane_s_command_line_as_the_make_recipe_runs_it`]). It sets the knob
// `builders`, commits that tree's `docs/settings/switches.json` and writes the lane's `knob` line, and every tree of the
// repository reads the count. Real, since the recipe is `make`'s own and what it leaves is a commit. With N missing it is refused naming the command, and nothing is written.
#[test]
fn make_builders_set_commits_the_count_in_the_coordinator_s_tree_and_writes_the_lane_s_knob_line() {
    let dir = repo("lane-builders-set");
    let root = dir.path();
    let common = root.join(".git");
    git(root, &["config", "user.name", "Tester"]);
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    l7r_text::makefile::copy(&tree, root);
    let stub = root.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    let exe = std::env::current_exe().unwrap();
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\n{SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact lane::tests::e2e::the_lane_s_command_line_as_the_make_recipe_runs_it --nocapture --test-threads=1 >&2\n",
            exe.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "the recipe and its stub"]);
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(root);
    let make = |args: &[&str]| {
        std::process::Command::new("make")
            .args(args)
            .current_dir(&coordinator)
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .output()
            .unwrap()
    };
    let head = || git(&coordinator, &["rev-parse", "HEAD"]);
    let before = head();
    // N missing: refused naming the command, nothing set or committed
    let bare = make(&["builders-set", "REASON=five"]);
    assert_eq!(bare.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bare.stderr).starts_with(
        "make builders-set: N=<count> is required - make builders-set N=<count> REASON=\"<why>\""
    ));
    assert_eq!(head(), before);
    assert!(super::builders_set::unwritten(root, &coordinator));
    // N=5: the record written and committed, the knob line on the lane's log
    let set = make(&["builders-set", "N=5", "REASON=five at once"]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&set.stdout),
        String::from_utf8_lossy(&set.stderr)
    );
    let (code, want) = (
        set.status.code(),
        "committed: tiers builders=5 - five at once\n",
    );
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains(want), "{said}");
    assert_eq!(
        git(&coordinator, &["log", "-1", "--format=%s", "--name-only"]),
        "chore: tiers builders=5 - five at once\n\ndocs/settings/switches.json"
    );
    assert_eq!(git(&coordinator, &["status", "--porcelain"]), "");
    assert!(!root.join("docs/settings/switches.json").exists());
    let line = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(
        (
            line["event"].clone(),
            line["knob"].clone(),
            line["from"].clone(),
            line["to"].clone()
        ),
        (json!("knob"), json!("builders"), json!("4"), json!("5"))
    );
    assert_eq!(
        (line["why"].clone(), line["who"].clone()),
        (json!("five at once"), json!("Tester"))
    );
    // every tree of the repository reads it
    let tree = root.join(".worktrees/tree");
    git(
        root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    for at in [tree.as_path(), root, coordinator.as_path()] {
        let (got, at) = (l7r_lane::tiers::builders_at(at), at.display());
        assert_eq!(got, Some(5), "{at}");
    }
}
