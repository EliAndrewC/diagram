// `l7r-gate lane status` on a real repository: an empty lane, a waiting hand-in, one landed on `origin/main`, an open batch, the
// last landed batch and an open repair; outside a repository; and a verb the lane lacks.

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

pub(crate) use super::stop::tests::fake;

use super::cli;
use crate::log;

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

pub(crate) fn no_env(_: &str) -> Option<String> {
    None
}

// The command line from `cwd`, with no knobs and no binary to start: a test binary run as the runner would run the tests again.
// The tiers' tests ask through it too.
pub(crate) fn ask(args: &[&str], cwd: &std::path::Path) -> l7r_gate_core::Reply {
    cli(
        &words(args),
        cwd,
        std::path::Path::new("/no/such/l7r-gate"),
        &no_env,
    )
}

#[test]
fn a_verb_the_lane_lacks_is_refused_with_its_usage() {
    for args in [
        vec![],
        words(&["wait", "--now"]),
        words(&["start", "x"]),
        words(&["stop", "--later"]),
        words(&["stop", "--tier", "both"]),
        words(&["stop", "--now", "--tier"]),
        words(&["start", "--tier", "both"]),
        words(&["--work"]),
    ] {
        let said = cli(
            &args,
            std::path::Path::new("."),
            std::path::Path::new("x"),
            &no_env,
        );
        assert_eq!(said.code, 2);
        assert!(said
            .stderr
            .starts_with("usage: l7r-gate lane status|start [--tier lane|check]|stop [--now]"));
    }
}

#[test]
fn the_runner_s_verbs_are_asked_of_the_clone_s_common_directory() {
    let dir = repo("lane-verbs");
    let common = dir.path().join(".git");
    // `start` runs the binary through setsid: one that does not exist takes no lock, an error naming the command
    // `--work` reads its knobs from the environment (none set here) before it asks for the common directory it was named
    let gone = ask(&["--work", "/no/such/.git"], dir.path());
    assert_eq!(
        (gone.code, gone.stderr.as_str()),
        (1, "lane: /no/such/.git is no git directory\n")
    );
    let failed = ask(&["start"], dir.path());
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("/no/such/l7r-gate lane --work"));
    // both tiers' runners: the correctness tier's has no branches here, so its start says so and starts nothing
    assert!(failed
        .stdout
        .contains("the correctness tier has no staging and develop branches"));
    let none = "lane: no runner\nlane: no correctness tier's runner\nlane-stop: the lane's runner was not running; the correctness tier's runner was not running\n";
    assert_eq!(ask(&["stop"], dir.path()).stdout, none);
    assert_eq!(ask(&["stop", "--now"], dir.path()).stdout, none);
    let tier = ask(&["--work", "--tier", "check", "/no/such/.git"], dir.path());
    assert_eq!(
        (tier.code, tier.stderr.as_str()),
        (1, "lane: /no/such/.git is no git directory\n")
    );
    // a supervisor of the runner it names, given a launcher that does not exist: said, exit 1
    let sup = ask(
        &[
            "--supervise",
            "check",
            "/no/such/launcher",
            common.to_str().unwrap(),
        ],
        dir.path(),
    );
    assert_eq!(sup.code, 1);
    assert!(
        sup.stderr.starts_with("lane: /no/such/launcher: "),
        "{}",
        sup.stderr
    );
    assert_eq!(
        ask(&["--supervise", "tier", "/l", "/c"], dir.path()).code,
        2
    );
    // `wait` reads the lane of the clone it is run in: an owed line past the mark is printed and the mark moved
    crate::log::append(
        &common,
        "2026-11-28T03:00:00Z",
        "owed",
        &serde_json::json!({"line": "lane: woken"}),
    )
    .unwrap();
    assert_eq!(ask(&["wait"], dir.path()).stdout, "lane: woken\n");
    assert!(common.join("l7r-lane/read-mark").is_file());
    let env = |k: &str| (k == "LANE_IDLE_S").then(|| "0".to_owned());
    let worked = cli(
        &words(&["--work", &common.to_string_lossy()]),
        dir.path(),
        std::path::Path::new("x"),
        &env,
    );
    assert_eq!(worked.stdout, "lane: the runner stopped (idle)\n");
    // the watchdog's verbs, asked of the clone's common directory: a second watch is refused while one holds its lock (so none
    // runs here), a stop with no REASON= is refused, and the report is read
    let lock = l7r_base::names::lane_dir(&common).join(l7r_lane::lane_wake::WATCHDOG_LOCK);
    let held = l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let second = ask(&["watchdog"], dir.path());
    assert_eq!(second.code, 2);
    assert!(second.stderr.contains("already runs"), "{}", second.stderr);
    assert!(l7r_base::tool::flock(&held, "-u"));
    drop(held);
    let bare = ask(&["watchdog", "stop"], dir.path());
    assert_eq!(bare.code, 2);
    assert!(bare.stderr.contains("REASON="), "{}", bare.stderr);
    assert_eq!(ask(&["watchdog", "report"], dir.path()).code, 0);
    // `make tier-carry`, asked of the clone: with no C= or REASON= its usage
    let carry = ask(&["tier-carry"], dir.path());
    assert_eq!(carry.code, 2);
    assert!(
        carry.stderr.contains("make tier-carry C="),
        "{}",
        carry.stderr
    );
    let nowhere = l7r_gate_core::ci::fixtures::scratch("lane-verbs-norepo");
    let lost = ask(&["stop"], nowhere.path());
    assert_eq!(lost.code, 1);
    assert!(lost.stderr.contains("is in no git repository"));
}

#[test]
fn outside_a_repository_status_is_an_error_naming_the_directory() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-no-repo");
    let said = ask(&["status"], dir.path());
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("is in no git repository"));
}

#[test]
fn an_empty_lane_is_read_without_writing_anything() {
    let dir = repo("lane-empty");
    let said = ask(&["status"], dir.path());
    assert_eq!(said.code, 0);
    assert_eq!(
        said.stdout,
        "lane: 0 hand-in(s) on the lane, 0 waiting\nlane: no batch open\nlane: no batch landed yet\nlane: no repair open\n"
    );
    assert!(!dir.path().join(".git").join(log::DIR).exists());
}

// A hand landing that holds the lane's tree is said first, with why no batch forms.
#[test]
fn status_names_a_hand_landing_holding_the_lane_s_tree() {
    let dir = repo("lane-status-tree");
    let held = crate::tree_lock::take(
        &dir.path().join(".git"),
        "a hand landing of 462 T563 (pid 1)",
    )
    .unwrap()
    .unwrap();
    let said = ask(&["status"], dir.path());
    assert!(said.stdout.starts_with("lane: the lane's tree is held by a hand landing of 462 T563 (pid 1) - the runner forms no batch until it lets go\nlane: 0 hand-in(s)"), "{}", said.stdout);
    drop(held);
}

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
    std::fs::write(common.join(l7r_base::names::POOL_LOG), pool).unwrap();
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
    let said = ask(&["status"], root);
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

// A repair superseded by a later hand-in of its task is closed: the status lists the repairs that the queue's reader
// (`l7r_queue::builder_queue::repairs::open`) keeps open. r1's T01 is handed in again after its ejection, r2's T02 only before
// it, and r3's T03 answers its repair by `repair_of`.
#[test]
fn status_closes_a_repair_a_later_hand_in_of_its_task_superseded_as_the_queue_does() {
    let dir = repo("lane-superseded");
    let common = dir.path().join(".git");
    let ejected = |n: u8| format!("{n}{}", "a".repeat(39));
    for (n, task) in [(1, "T01"), (2, "T02"), (3, "T03")] {
        let entry = crate::repairs::Entry {
            feature: "461-landing-lane".into(),
            tasks: vec![task.into()],
            kind: "fix".into(),
            ejected: vec![ejected(n)],
            batch: format!("461-{n}"),
            why: "red".into(),
            units: Vec::new(),
            attempt: "a.log".into(),
        };
        let id = crate::repairs::file(&common, "2026-11-28T02:00:00Z", &entry).unwrap();
        let fields =
            json!({"batch": entry.batch, "change": ejected(n), "repair": id, "why": "red"});
        log::append(&common, "2026-11-28T02:00:00Z", "eject", &fields).unwrap();
    }
    let done = |utc: &str, task: &str, n: u8, repair_of: Option<&str>| {
        let mut l = json!({"utc": utc, "event": "done", "detail": format!("461 {task}"), "commit": format!("{n}{}", "b".repeat(39)), "handed_in": true});
        if let Some(r) = repair_of {
            l["repair_of"] = json!(r);
        }
        l.to_string() + "\n"
    };
    let pool = [
        done("2026-11-28T03:00:00Z", "T01", 1, None),
        done("2026-11-28T01:00:00Z", "T02", 2, None),
        done("2026-11-28T03:00:00Z", "T03", 3, Some("r3")),
    ]
    .concat();
    std::fs::write(common.join(l7r_base::names::POOL_LOG), pool).unwrap();
    let said = ask(&["status"], dir.path());
    assert_eq!(said.code, 0, "{}", said.stderr);
    let last = said.stdout.lines().last();
    assert_eq!(last, Some("lane: repairs open: r2"));
}

// `make lane` lists the `flaky` lines of the open batch and of the last landed one under that batch: the attempt, the suites that
// went green alone, whether the set ran again, and the kept logs. A batch with none lists nothing more.
#[test]
fn status_lists_the_open_and_the_last_landed_batch_s_flaky_suites_with_their_kept_logs() {
    let lines = [
        json!({"event": "batch", "batch": "461-1", "changes": ["0000000aaa"]}),
        json!({"event": "run", "batch": "461-1", "code": 1}),
        json!({"event": "flaky", "batch": "461-1", "n": 1, "suites": ["set-down-hooks.sh"], "logs": ["/k/a.log"], "again": false}),
        json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [], "runs": 1, "minutes": 2.0}),
        json!({"event": "batch", "batch": "461-2", "changes": ["0000000bbb"]}),
        json!({"event": "run", "batch": "461-2", "code": 1}),
        json!({"event": "flaky", "batch": "461-2", "n": 1, "suites": ["l7r-guard.sh", "x.sh"], "logs": [], "again": true}),
        json!({"event": "batch", "batch": "461-3", "changes": ["0000000ccc"]}),
    ];
    let batches = log::batches(&lines);
    let none = std::collections::BTreeSet::new();
    let w = log::World {
        hand_ins: &[],
        all: &[],
        on_main: &none,
        log: &lines,
        batches: &batches,
    };
    let said = super::report(&w, &std::collections::BTreeMap::new(), &[], None);
    assert_eq!(
        said,
        "lane: 0 hand-in(s) on the lane, 0 waiting\nlane: batch 461-2 gating 2, 1 change(s)\n  flaky at attempt 1: l7r-guard.sh, x.sh green alone, the set run again (no kept log)\nlane: batch 461-3 carrying, 1 change(s)\nlane: the last landed batch 461-1: 0 landed, 0 ejected, 1 run(s), 2.0 minutes beside the builders\n  flaky at attempt 1: set-down-hooks.sh green alone (kept: /k/a.log)\nlane: no repair open\n"
    );
}

// A fix-up's entry is never ejected, since its batch waits whole, so it stays open until a commit answers it. The status names it
// with the one command that briefs its builder, and drops both once the fix-up's commit moves the batch's ref.
#[test]
fn status_lists_a_batch_s_open_fix_up_entry_with_its_brief_command() {
    let dir = repo("lane-fixup");
    let root = dir.path();
    let common = root.join(".git");
    let base = git(root, &["rev-parse", "HEAD"]);
    let at = "refs/l7r/batch/461-12";
    git(root, &["update-ref", at, &base]);
    let entry = crate::repairs::Entry {
        feature: "461-landing-lane".into(),
        tasks: vec!["T20".into()],
        kind: "fixup".into(),
        ejected: Vec::new(),
        batch: "461-12".into(),
        why: "fixup".into(),
        units: vec!["rust/gate/crates/lane format".into()],
        attempt: "a7.log".into(),
    };
    let id = crate::repairs::file(&common, "2026-11-28T05:00:00Z", &entry).unwrap();
    for (event, fields) in [
        ("batch", json!({"batch": "461-12", "changes": ["aaa"]})),
        (
            "fixup",
            json!({"batch": "461-12", "n": 1, "repair": id, "base": base, "ref": at, "units": [], "carried": ["aaa"]}),
        ),
    ] {
        log::append(&common, "2026-11-28T05:00:01Z", event, &fields).unwrap();
    }
    let said = ask(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let fixing = "lane: batch 461-12 awaiting its fix-up, 1 change(s)\n";
    assert!(said.stdout.contains(fixing));
    // where the runner's brief of that fix-up was refused, or its builder did not start, that is said under the batch until a
    // later dispatch of it: the batch would otherwise wait with nothing saying why
    let refused = json!({"move": crate::dispatch::run::REFUSED, "task": format!("461 T20 (repair {id})"), "run": "u", "said": "its brief took the pool tree /p/b1 but the builder did not start (no output file)"});
    log::append(
        &common,
        "2026-11-28T05:00:02Z",
        crate::moves::MOVE,
        &refused,
    )
    .unwrap();
    let said = ask(&["status"], root);
    let not = "lane: batch 461-12 awaiting its fix-up, 1 change(s)\n  its fix-up's builder did not start (2026-11-28T05:00:02Z): its brief took the pool tree /p/b1 but the builder did not start (no output file)\n";
    assert!(said.stdout.contains(not), "{}", said.stdout);
    let started = json!({"move": crate::dispatch::run::DISPATCHED, "task": format!("461 T20 (repair {id})"), "run": "u"});
    log::append(
        &common,
        "2026-11-28T05:00:03Z",
        crate::moves::MOVE,
        &started,
    )
    .unwrap();
    let said = ask(&["status"], root);
    let out = &said.stdout;
    let cleared = out.contains(fixing) && !out.contains("did not start");
    assert!(cleared, "{out}");
    let listed = "lane: repairs open: r1\n  r1 the fix-up of batch 461-12: make builder-brief T=T20 F=461 KIND=fixup CRATE=\"rust/gate/crates/lane\" REPAIR=r1\n";
    assert!(said.stdout.ends_with(listed));
    // the fix-up's commit on the ref: the entry is answered, and neither line stands
    put(root, "f.txt", "the fix-up");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the fix-up"]);
    git(root, &["update-ref", at, "HEAD"]);
    let said = ask(&["status"], root);
    assert!(said.stdout.ends_with("lane: no repair open\n"));
}

#[test]
fn a_landing_asked_through_the_lane_is_the_land_crate_s_and_its_runner_start_is_the_release_s() {
    let dir = repo("lane-land-held");
    let exe = std::path::Path::new("/no/such/l7r-gate");
    // the land crate's own usage refusal, nothing held
    assert_eq!(
        super::held(
            &words(&["only-one"]),
            dir.path(),
            exe,
            &l7r_gate_land::cli_held
        )
        .code,
        2
    );
    assert!(!dir.path().join(".git/l7r-lane/hold.json").exists());
    // the release's start: outside a repository it names the directory, in one it starts the runner as `make lane-release` does
    let out = l7r_gate_core::ci::fixtures::scratch("lane-land-held-out");
    assert_eq!(super::in_lane(None, &out, exe).code, 1);
    let started = super::in_lane(Some(&dir.path().join(".git")), dir.path(), exe);
    assert!(
        started.stderr.contains("/no/such/l7r-gate lane --work"),
        "{}",
        started.stderr
    );
    super::say("");
}

#[test]
fn a_hand_landing_s_hold_lifted_with_a_batch_open_starts_the_runner() {
    let dir = repo("lane-land-held-lift");
    let common = dir.path().join(".git");
    log::append(
        &common,
        "2026-11-29T00:00:00Z",
        "batch",
        &json!({"batch": "lane-1", "changes": []}),
    )
    .unwrap();
    let exe = std::path::Path::new("/no/such/l7r-gate");
    // the landing's stand-in: the hold placed at its start and lifted at its end, as the land crate's own does
    let land = |_: &[String], _: &std::path::Path, hold: &dyn l7r_gate_land_run::HandHold| {
        hold.place("the hand landing of 461 T01");
        let held = common.join("l7r-lane/hold.json").exists();
        hold.lift();
        l7r_gate_core::Reply {
            stdout: format!("held: {held}\n"),
            stderr: String::new(),
            code: 0,
        }
    };
    let said = super::held_by(
        &words(&["461", "T01"]),
        dir.path(),
        exe,
        crate::git::common_dir(dir.path()),
        &land,
    );
    assert_eq!(said.stdout, "held: true\n");
    assert!(!common.join("l7r-lane/hold.json").exists());
    let lines = log::read(&common).to_vec();
    assert!(lines.iter().any(|x| x["event"] == "release"), "{lines:?}");
}

// `make lane-start` under a standing hold starts the correctness tier's runner alone, since the hold does not hold that tier, and
// says that the lane's runner is not started, exit 0. With no hold it starts both.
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

// A git that never said which clone it is in is an error that names what git last said, with no verb run and no landing started,
// and never "is in no git repository". Git's own word that there is no repository still is.
#[test]
fn a_git_that_never_answered_is_an_error_never_no_repository() {
    let dir = repo("lane-unanswered");
    let cwd = dir.path();
    let ran = std::cell::Cell::new(false);
    let verb = |_: &std::path::Path| {
        ran.set(true);
        super::reply(String::new(), String::new(), 0)
    };
    let said = super::clone_or(Err("exit None: Bad address".to_owned()), cwd).unwrap_err();
    let want = format!(
        "lane: git could not say which clone {} is in (exit None: Bad address) - nothing was done; run it again\n",
        cwd.display()
    );
    assert_eq!(
        (said.code, said.stderr.as_str(), ran.get()),
        (1, want.as_str(), false)
    );
    let none = super::clone_or(Ok(None), cwd).unwrap_err();
    assert_eq!(
        (none.code, none.stderr),
        (
            1,
            format!("lane: {} is in no git repository\n", cwd.display())
        )
    );
    assert_eq!(
        super::clone_or(crate::git::common_dir(cwd), cwd).unwrap(),
        cwd.join(".git")
    );
    // the hand landing: no landing started, nothing held
    let land = |_: &[String], _: &std::path::Path, _: &dyn l7r_gate_land_run::HandHold| {
        ran.set(true);
        super::reply(String::new(), String::new(), 0)
    };
    let exe = std::path::Path::new("/no/such/l7r-gate");
    let held = super::held_by(
        &words(&["461", "T01"]),
        cwd,
        exe,
        Err("exit Some(128): fatal: odd".to_owned()),
        &land,
    );
    assert_eq!(held.code, 1);
    assert!(
        held.stderr
            .contains("(exit Some(128): fatal: odd) - nothing was done"),
        "{}",
        held.stderr
    );
    assert!(!ran.get());
    assert!(!cwd.join(".git/l7r-lane/hold.json").exists());
    // the stand-ins themselves run where they are reached: what the asks above proved unreached
    assert_eq!(
        (
            verb(cwd).code,
            land(&[], cwd, &l7r_gate_land_run::NoHold).code
        ),
        (0, 0)
    );
    assert!(ran.get());
}

// An ejected hand-in whose repair has landed is no longer listed. A repair of the kind `integrate` is answered by a commit whose
// `done` line has `repair_of` and no `handed_in`, so it is no later hand-in of the task, and the old one would stay listed as
// ejected for good. T01's repair r1 is answered on `origin/main` and drops off; T02's r2 is answered by a commit main does not
// hold and stays.
#[test]
fn status_drops_an_ejected_hand_in_whose_repair_landed_on_main() {
    let dir = repo("lane-repaired");
    let root = dir.path();
    let common = root.join(".git");
    let sha = |rel: &str, subject: &str| {
        put(root, rel, subject);
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", subject]);
        git(root, &["rev-parse", "HEAD"])
    };
    git(root, &["checkout", "-qb", "side"]);
    let one = sha("one.txt", "461 T01: ejected, repaired on main");
    let two = sha("two.txt", "461 T02: ejected, repair not on main");
    let fix_two = sha("fix2.txt", "461 T02 repair r2");
    git(root, &["checkout", "-q", "main"]);
    let fix_one = sha("fix1.txt", "461 T01 repair r1");
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let pool: String = [
        json!({"utc": "2026-12-03T01:00:00Z", "event": "done", "detail": "461 T01", "commit": one, "handed_in": true}),
        json!({"utc": "2026-12-03T01:00:00Z", "event": "done", "detail": "461 T02", "commit": two, "handed_in": true}),
        json!({"utc": "2026-12-03T03:00:00Z", "event": "done", "detail": "461 T01", "commit": fix_one, "repair_of": "r1", "base": "staged"}),
        json!({"utc": "2026-12-03T03:00:00Z", "event": "done", "detail": "461 T02", "commit": fix_two, "repair_of": "r2", "base": "staged"}),
    ]
    .iter()
    .map(|l| l.to_string() + "\n")
    .collect();
    std::fs::write(common.join(l7r_base::names::POOL_LOG), pool).unwrap();
    for (event, fields) in [
        ("batch", json!({"batch": "lane-1", "changes": [&one, &two]})),
        (
            "eject",
            json!({"batch": "lane-1", "change": &one, "repair": "r1", "why": "red"}),
        ),
        (
            "eject",
            json!({"batch": "lane-1", "change": &two, "repair": "r2", "why": "red"}),
        ),
        (
            "landed",
            json!({"batch": "lane-1", "landed": [], "ejected": [&one, &two], "runs": 1, "minutes": 1.0}),
        ),
    ] {
        log::append(&common, "2026-12-03T02:00:00Z", event, &fields).unwrap();
    }
    let said = ask(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let first = said.stdout.lines().take(2).collect::<Vec<_>>().join("\n");
    assert_eq!(
        first,
        format!(
            "lane: 1 hand-in(s) on the lane, 0 waiting\n  461 T02  {}  ejected -> repair r2  2026-12-03T01:00:00Z  \"461 T02: ejected, repair not on main\"",
            &two[..10]
        )
    );
}

// A hand-in kept on its handout's task branch, with no done ref beside it, is on the lane and waiting, as one under a done ref
// is.
#[test]
fn status_lists_a_hand_in_kept_on_a_task_branch_as_waiting() {
    let dir = repo("lane-status-branch");
    let root = dir.path();
    put(root, "w.txt", "w");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "461 T01: on its branch"]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    let line = json!({"utc": "2026-11-28T01:00:00Z", "event": "done", "detail": "461 T01,T02", "commit": sha, "handed_in": true});
    std::fs::write(
        root.join(".git").join(l7r_base::names::POOL_LOG),
        format!("{line}\n"),
    )
    .unwrap();
    git(root, &["update-ref", "refs/heads/task/461-T01+T02", &sha]);
    let said = ask(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.starts_with(&format!(
            "lane: 1 hand-in(s) on the lane, 1 waiting\n  461 T01,T02  {}  waiting",
            &sha[..10]
        )),
        "{}",
        said.stdout
    );
}

// A batch that awaits its tier review reads so in `make lane`, and none of its hand-ins is listed as waiting.
#[test]
fn status_reads_a_batch_awaiting_its_tier_review_as_waiting() {
    let dir = repo("lane-reviewing");
    let common = dir.path().join(".git");
    for (event, fields) in [
        ("batch", json!({"batch": "lane-1", "changes": []})),
        ("owed", json!({"batch": "lane-1", "review": "/b.md"})),
    ] {
        log::append(&common, "2026-11-30T05:00:01Z", event, &fields).unwrap();
    }
    let said = ask(&["status"], dir.path());
    assert_eq!(said.code, 0, "{}", said.stderr);
    for line in [
        "lane: batch lane-1 awaiting its tier review, 0 change(s)",
        "lane: 0 hand-in(s) on the lane, 0 waiting",
    ] {
        assert!(said.stdout.contains(line), "{}", said.stdout);
    }
}

mod builders_set;

// The moot's and the tier review's verbs reach their own refusals from the clone, a repair named or not.
#[test]
fn the_moot_and_review_verbs_are_asked_of_the_clone() {
    let dir = repo("lane-moot-review");
    let bare = ask(&["moot"], dir.path());
    assert_ne!(bare.code, 0);
    assert!(bare.stderr.contains("make repair-moot"), "{}", bare.stderr);
    let env = |k: &str| match k {
        "R" => Some("r1".to_owned()),
        "REASON" => Some("its change stands on main".to_owned()),
        _ => None,
    };
    let exe = std::path::Path::new("/no/such/l7r-gate");
    let named = cli(&words(&["moot"]), dir.path(), exe, &env);
    assert_ne!(named.code, 0);
    assert!(named.stderr.contains("r1"), "{}", named.stderr);
    let owed = ask(&["review", "state", "lane-1"], dir.path());
    assert_eq!(owed.code, 3, "{}{}", owed.stdout, owed.stderr);
}

// The session's word over a restart review and the count of the reviews reach their own replies from the clone: a STOP on record whose
// tree its task no longer holds is not overruled, and it is counted.
#[test]
fn the_restart_override_and_the_restart_reviews_are_asked_of_the_clone() {
    let dir = repo("lane-restart-verbs");
    let common = dir.path().join(".git");
    let verdict = json!({"move": "restart-verdict", "task": "900 T01", "verdict": "STOP", "why": "nothing moved"});
    log::append(
        &common,
        "2026-12-18T09:05:00Z",
        crate::moves::MOVE,
        &verdict,
    )
    .unwrap();
    let env = |k: &str| match k {
        "T" => Some("T01".to_owned()),
        "F" => Some("900".to_owned()),
        "REASON" => Some("the outage stopped it".to_owned()),
        _ => None,
    };
    let exe = std::path::Path::new("/no/such/l7r-gate");
    let said = |verb: &str| cli(&words(&[verb]), dir.path(), exe, &env);
    let r = said("restart-override");
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("is no longer its task's"), "{}", r.stderr);
    let r = said("restart-reviews");
    let counted = r.stdout.contains("1 STOP") && r.stdout.contains("0 overridden");
    assert!(counted, "{}", r.stdout);
}

// Under the staged tiers the tools follow `develop`, read among the one listing's refs.
#[test]
fn the_status_under_the_staged_tiers_reads_develop_s_tip_for_the_tools() {
    let dir = repo("lane-status-staged");
    let switches = r#"{"hand-in-base": {"state": "staged", "why": "t", "who": "t", "utc": "t"}}"#;
    put(&dir, "docs/settings/switches.json", switches);
    for b in ["staging", "develop"] {
        git(&dir, &["update-ref", &format!("refs/heads/{b}"), "HEAD"]);
    }
    let said = ask(&["status"], dir.path());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
}
