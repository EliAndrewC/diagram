// `karo-gate lane status` on a clone told of (`asks/tests.rs`): an empty lane, a waiting hand-in, an open batch, the
// last landed batch and an open repair; outside a repository; and a verb the lane lacks.

use crate::asks::tests::{checkout, commit, openable, point, repo, tip, Told};
use serde_json::json;

pub(crate) use karo_gate_lane_batch::run::bare::fake;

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
pub(crate) fn ask(args: &[&str], cwd: &std::path::Path) -> karo_gate_core::Reply {
    ask_as(args, cwd, &no_env)
}

// [`ask`] with the environment `env`; what `git` and `date` say is what the test told ([`Told`]).
pub(crate) fn ask_as(
    args: &[&str],
    cwd: &std::path::Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> karo_gate_core::Reply {
    let exe = std::path::Path::new("/no/such/karo-gate");
    super::cli_in(&words(args), cwd, exe, env, &Told(cwd))
}

// [`ask`] of a real repository, through the command's own door.
pub(crate) fn ask_git(args: &[&str], cwd: &std::path::Path) -> karo_gate_core::Reply {
    let exe = std::path::Path::new("/no/such/karo-gate");
    cli(&words(args), cwd, exe, &no_env)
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
            .starts_with("usage: karo-gate lane status|start [--tier lane|check]|stop [--now]"));
    }
}

#[test]
fn the_runner_s_verbs_are_asked_of_the_clone_s_common_directory() {
    let dir = repo("lane-verbs");
    // the correctness tier's start asks `git` itself for its two branches
    openable(dir.path());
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
    assert!(failed.stderr.contains("/no/such/karo-gate lane --work"));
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
    assert!(common.join("karo-lane/read-mark").is_file());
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
    let lock = karo_text::names::lane_dir(&common).join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let second = ask(&["watchdog"], dir.path());
    assert_eq!(second.code, 2);
    assert!(second.stderr.contains("already runs"), "{}", second.stderr);
    assert!(karo_os::tool::flock(&held, "-u"));
    drop(held);
    let bare = ask(&["watchdog", "stop"], dir.path());
    assert_eq!(bare.code, 2);
    assert!(bare.stderr.contains("REASON="), "{}", bare.stderr);
    assert_eq!(ask(&["watchdog", "report"], dir.path()).code, 0);
    let slow = ask(&["watchdog", "slow-run"], dir.path());
    assert_eq!(
        (slow.code, slow.stderr.as_str()),
        (1, "slow-run: no run in the last day\n")
    );
    let turns = ask(&["watchdog", "turns"], dir.path());
    assert!(turns.stdout.contains("tokens read"), "{turns:?}");
    // no SINCE= is given
    assert_eq!(ask(&["watchdog", "screen-turns"], dir.path()).code, 2);
    assert_eq!(ask(&["watchdog", "screen-drawn"], dir.path()).code, 2);
    assert_eq!(ask(&["watchdog", "passed-over"], dir.path()).code, 2);
    // the reads the watchdog asks of a child
    assert_eq!(
        ask(&["watchdog", "ask", "waiting"], dir.path()).stdout,
        "[]\n"
    );
    assert_eq!(ask(&["watchdog", "ask", "x"], dir.path()).code, 2);
    // none runs, so none is restarted
    let restart = ask(&["watchdog", "restart"], dir.path());
    assert_eq!(restart.code, 1);
    assert!(restart.stderr.contains("none runs"), "{}", restart.stderr);
    // `make tier-carry`, asked of the clone: with no C= or REASON= its usage
    let carry = ask(&["tier-carry"], dir.path());
    assert_eq!(carry.code, 2);
    assert!(
        carry.stderr.contains("make tier-carry C="),
        "{}",
        carry.stderr
    );
    let nowhere = karo_gate_core::ci::fixtures::scratch("lane-verbs-norepo");
    let lost = ask(&["stop"], nowhere.path());
    assert_eq!(lost.code, 1);
    assert!(lost.stderr.contains("is in no git repository"));
}

#[test]
fn outside_a_repository_status_is_an_error_naming_the_directory() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-no-repo");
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

// A repair superseded by a later hand-in of its task is closed: the status lists the repairs that the queue's reader
// (`karo_queue::builder_queue::repairs::open`) keeps open. r1's T01 is handed in again after its ejection, r2's T02 only before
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
    std::fs::write(common.join(karo_text::names::POOL_LOG), pool).unwrap();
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
        json!({"event": "flaky", "batch": "461-2", "n": 1, "suites": ["karo-guard.sh", "x.sh"], "logs": [], "again": true}),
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
        "lane: 0 hand-in(s) on the lane, 0 waiting\nlane: batch 461-2 gating 2, 1 change(s)\n  flaky at attempt 1: karo-guard.sh, x.sh green alone, the set run again (no kept log)\nlane: batch 461-3 carrying, 1 change(s)\nlane: the last landed batch 461-1: 0 landed, 0 ejected, 1 run(s), 2.0 minutes beside the builders\n  flaky at attempt 1: set-down-hooks.sh green alone (kept: /k/a.log)\nlane: no repair open\n"
    );
}

// A fix-up's entry is never ejected, since its batch waits whole, so it stays open until a commit answers it. The status names it
// with the one command that briefs its builder, and drops both once the fix-up's commit moves the batch's ref.
#[test]
fn status_lists_a_batch_s_open_fix_up_entry_with_its_brief_command() {
    let dir = repo("lane-fixup");
    let root = dir.path();
    // whether the entry is answered is read of the batch's ref, by the queue's own reader
    openable(root);
    let common = root.join(".git");
    let base = tip(root, "HEAD");
    let at = "refs/karo/batch/461-12";
    point(root, at, &base);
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
    commit(root, "the fix-up");
    point(root, at, "HEAD");
    let said = ask(&["status"], root);
    assert!(said.stdout.ends_with("lane: no repair open\n"));
}

#[test]
fn a_landing_asked_through_the_lane_is_the_land_crate_s_and_its_runner_start_is_the_release_s() {
    let dir = repo("lane-land-held");
    let exe = std::path::Path::new("/no/such/karo-gate");
    // the land crate's own usage refusal, nothing held
    assert_eq!(
        super::held(
            &words(&["only-one"]),
            dir.path(),
            exe,
            &karo_gate_land::cli_held
        )
        .code,
        2
    );
    assert!(!dir.path().join(".git/karo-lane/hold.json").exists());
    // the release's start: outside a repository it names the directory, in one it starts the runner as `make lane-release` does
    let out = karo_gate_core::ci::fixtures::scratch("lane-land-held-out");
    assert_eq!(super::in_lane(None, &out, (exe, 0.0)).code, 1);
    let started = super::in_lane(Some(&dir.path().join(".git")), dir.path(), (exe, 0.0));
    assert!(
        started.stderr.contains("/no/such/karo-gate lane --work"),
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
    let exe = std::path::Path::new("/no/such/karo-gate");
    // the landing's stand-in: the hold placed at its start and lifted at its end, as the land crate's own does
    let land = |_: &[String], _: &std::path::Path, hold: &dyn karo_gate_land_run::HandHold| {
        hold.place("the hand landing of 461 T01");
        let held = common.join("karo-lane/hold.json").exists();
        hold.lift();
        karo_gate_core::Reply {
            stdout: format!("held: {held}\n"),
            stderr: String::new(),
            code: 0,
        }
    };
    let said = super::held_by(
        &words(&["461", "T01"]),
        dir.path(),
        (exe, 0.0),
        Ok(Some(common.clone())),
        &land,
    );
    assert_eq!(said.stdout, "held: true\n");
    assert!(!common.join("karo-lane/hold.json").exists());
    let lines = log::read(&common).to_vec();
    assert!(lines.iter().any(|x| x["event"] == "release"), "{lines:?}");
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
        super::clone_or(Ok(Some(cwd.join(".git"))), cwd).unwrap(),
        cwd.join(".git")
    );
    // the hand landing: no landing started, nothing held
    let land = |_: &[String], _: &std::path::Path, _: &dyn karo_gate_land_run::HandHold| {
        ran.set(true);
        super::reply(String::new(), String::new(), 0)
    };
    let exe = std::path::Path::new("/no/such/karo-gate");
    let held = super::held_by(
        &words(&["461", "T01"]),
        cwd,
        (exe, 0.0),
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
    assert!(!cwd.join(".git/karo-lane/hold.json").exists());
    // the stand-ins themselves run where they are reached: what the asks above proved unreached
    assert_eq!(
        (
            verb(cwd).code,
            land(&[], cwd, &karo_gate_land_run::NoHold).code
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
    let sha = |subject: &str| commit(root, subject);
    checkout(root, "side");
    let one = sha("461 T01: ejected, repaired on main");
    let two = sha("461 T02: ejected, repair not on main");
    let fix_two = sha("461 T02 repair r2");
    checkout(root, "main");
    let fix_one = sha("461 T01 repair r1");
    point(root, "refs/remotes/origin/main", "HEAD");
    let pool: String = [
        json!({"utc": "2026-12-03T01:00:00Z", "event": "done", "detail": "461 T01", "commit": one, "handed_in": true}),
        json!({"utc": "2026-12-03T01:00:00Z", "event": "done", "detail": "461 T02", "commit": two, "handed_in": true}),
        json!({"utc": "2026-12-03T03:00:00Z", "event": "done", "detail": "461 T01", "commit": fix_one, "repair_of": "r1", "base": "staged"}),
        json!({"utc": "2026-12-03T03:00:00Z", "event": "done", "detail": "461 T02", "commit": fix_two, "repair_of": "r2", "base": "staged"}),
    ]
    .iter()
    .map(|l| l.to_string() + "\n")
    .collect();
    std::fs::write(common.join(karo_text::names::POOL_LOG), pool).unwrap();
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
    let sha = commit(root, "461 T01: on its branch");
    let line = json!({"utc": "2026-11-28T01:00:00Z", "event": "done", "detail": "461 T01,T02", "commit": sha, "handed_in": true});
    std::fs::write(
        root.join(".git").join(karo_text::names::POOL_LOG),
        format!("{line}\n"),
    )
    .unwrap();
    point(root, "refs/heads/task/461-T01+T02", &sha);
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
mod e2e;
mod over_git;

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
    let named = ask_as(&["moot"], dir.path(), &env);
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
    let said = |verb: &str| ask_as(&[verb], dir.path(), &env);
    let r = said("restart-override");
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("is no longer its task's"), "{}", r.stderr);
    let r = said("restart-reviews");
    let counted = r.stdout.contains("1 STOP") && r.stdout.contains("0 overridden");
    assert!(counted, "{}", r.stdout);
    // and each feature's spend beside its price, of which this clone has no plan
    let r = said("work-price");
    assert!(r.stderr.starts_with("work-price: "), "{}", r.stderr);
}

// Under the staged tiers the tools follow `develop`, read among the one listing's refs.
#[test]
fn the_status_under_the_staged_tiers_reads_develop_s_tip_for_the_tools() {
    let dir = repo("lane-status-staged");
    for b in ["staging", "develop"] {
        point(&dir, &format!("refs/heads/{b}"), "HEAD");
    }
    let said = ask(&["status"], dir.path());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
}
