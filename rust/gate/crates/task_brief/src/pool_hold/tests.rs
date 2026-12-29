// `make pool-hold`: a hold set with its reason, listed, lifted by name or whole, refused without a reason or with words that name no
// task, outside a repository; and a builder's tree taken for a held task - cold, then warm - lifting it.

use karo_lane::pool_hold;

use super::run;
use crate::builder_tree::{self};
use crate::told::layout_world;
use crate::world::{common_of, env, words};

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_is_set_listed_and_lifted() {
    let (_dir, root) = layout_world("pool-hold-verb");
    let common = common_of(&root);
    let r = |tasks: &str, reason: &str, clear: bool| {
        run(&root, tasks, reason, clear, "2026-12-03T11:10:00Z")
    };
    assert_eq!(r("", "", false).stdout, "pool-hold: nothing held\n");
    let no = r("9001 T01", "go", false);
    assert_eq!(no.code, 2);
    assert!(
        no.stderr.contains("REASON=\"<why it waits"),
        "{}",
        no.stderr
    );
    let bad = r("T01", "the GM's go", false);
    assert!(
        bad.code == 2 && bad.stderr.contains("names no feature"),
        "{}",
        bad.stderr
    );
    let held = r("9001 T01 T02", "a round-two pick, the GM's go", false);
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout.contains("held 9001 T01, 9001 T02"),
        "{}",
        held.stdout
    );
    assert_eq!(
        r("", "", false).stdout,
        "pool-hold: 9001 T01 held since 2026-12-03T11:10:00Z, its end unnamed - a round-two pick, the GM's go\npool-hold: 9001 T02 held since 2026-12-03T11:10:00Z, its end unnamed - a round-two pick, the GM's go\n"
    );
    // a lane repair held by its id
    pool_hold::set(
        &common,
        &["r5".to_owned()],
        "waits on its fix",
        "2026-12-05T05:00:00Z",
    )
    .unwrap();
    assert!(r("", "", false).stdout.ends_with(
        "pool-hold: r5 held since 2026-12-05T05:00:00Z, its end unnamed - waits on its fix\n"
    ));
    assert!(r("r5", "", true).stdout.contains("lifted r5"));
    // a SCHED_OK's pass is listed apart, as no hold, and CLEAR=1 naming it ends it
    karo_queue::sched_pass::record(
        &common,
        &[("9001 T03".to_owned(), "cmd".to_owned())],
        "9001 T03 waits on its review",
        "2026-12-05T06:00:00Z",
    )
    .unwrap();
    assert!(r("", "", false).stdout.ends_with(
        "pool-hold: 9001 T03 set aside by a SCHED_OK since 2026-12-05T06:00:00Z until the pick changes or it lapses at its bound, no hold - 9001 T03 waits on its review\n"
    ));
    assert!(r("9001 T03", "", true)
        .stdout
        .contains("lifted 9001 T03 (a SCHED_OK's pass)"));
    assert!(karo_queue::sched_pass::read(&common).is_empty());
    // so is a task held off because its builder stopped before building, and the answer names that hold
    let early = serde_json::json!({"move": karo_queue::builder_queue::policy::early::EARLY, "task": "9001 T03", "why": "a light tree", "until": "2999-01-01T00:00:00Z"});
    karo_lane::lane_log::write::append(&common, "2026-12-05T06:00:00Z", "move", &early).unwrap();
    assert!(r("", "", false).stdout.ends_with(
        "pool-hold: 9001 T03 - its run-list builder stopped before building (a light tree): held off not before 2999-01-01T00:00:00Z\n"
    ));
    assert_eq!(
        r("9001 T03", "", true).stdout,
        "pool-hold: lifted 9001 T03 (held off: its builder stopped before building) - the scheduling policy offers it again\n"
    );
    assert!(r("9001 T03", "", true).stdout.contains("nothing lifted"));
    assert!(r("9001 T02", "", true).stdout.contains("lifted 9001 T02"));
    assert!(r("9001 T02", "", true).stdout.contains("nothing lifted"));
    assert!(r("", "", true).stdout.contains("lifted 9001 T01"));
    assert!(pool_hold::read(&common).is_empty());
    // a hold that cannot be written is said
    std::fs::create_dir_all(pool_hold::path(&common).join("x")).unwrap();
    let unwritten = r("9001 T01", "the GM's go", false);
    assert!(
        unwritten.code == 1 && unwritten.stderr.contains("not written"),
        "{}",
        unwritten.stderr
    );
    // the binary's verb, its words from the environment (no POOL_HOLD_* set in a test): the hold listed
    let listed = crate::pool_hold::cli(&root);
    assert_eq!(
        (listed.code, listed.stdout.as_str()),
        (0, "pool-hold: nothing held\n")
    );
    // no repository: refused
    let none = karo_os::tempdir::TempDir::new("pool-hold-none");
    assert_eq!(run(&none, "", "", false, "t").code, 2);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_tree_taken_for_a_held_task_lifts_it() {
    let (dir, root) = layout_world("pool-hold-go");
    let common = common_of(&root);
    let e = env(&dir);
    let names = pool_hold::parse("9001 T01 T02 T03").unwrap();
    pool_hold::set(&common, &names, "the GM's go", "t").unwrap();
    // cold: a new tree
    let first = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert!(
        first
            .stderr
            .contains("9001 T01 lifted from make pool-hold's hold"),
        "{}",
        first.stderr
    );
    let _ = builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // warm: the freed tree
    let again = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(again.stderr.contains("9001 T02 lifted"), "{}", again.stderr);
    let left: Vec<String> = pool_hold::read(&common)
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert_eq!(left, ["9001 T03"]);
    // a task not held says nothing
    assert_eq!(super::go(&common, &["T09".to_owned()], "9001"), "");
}

// `make pool-pause` refused without a reason and outside a repository, set and listed; `make pool-resume` lifts it once, naming the
// tasks filed under it, whose hold ends with it.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn the_pool_is_paused_listed_and_resumed() {
    let (_dir, root) = layout_world("pool-pause-verb");
    let common = common_of(&root);
    let no = super::pause(&root, "stop", "t");
    assert!(
        no.code == 2 && no.stderr.contains("REASON=\"<why the run is stopped"),
        "{}",
        no.stderr
    );
    assert!(super::resume(&root).stdout.contains("not paused"));
    let paused = super::pause(&root, "the GM stopped the run", "2026-12-03T15:40:00Z");
    assert_eq!(paused.code, 0, "{}", paused.stderr);
    assert!(paused.stdout.contains("PAUSED"), "{}", paused.stdout);
    assert_eq!(
        run(&root, "", "", false, "t").stdout,
        "pool-hold: the pool is PAUSED since 2026-12-03T15:40:00Z - the GM stopped the run (make pool-resume ends it)\npool-hold: nothing held\n"
    );
    pool_hold::hold_filed(&common, "9001 T05", "t").unwrap();
    pool_hold::set(&common, &["9001 T06".to_owned()], "the GM's go", "t").unwrap();
    let resumed = super::resume(&root);
    assert_eq!(resumed.code, 0, "{}", resumed.stderr);
    assert!(
        resumed.stdout.contains("lifted (the GM stopped the run)"),
        "{}",
        resumed.stdout
    );
    assert!(
        resumed
            .stdout
            .contains("9001 T05 filed under it, back in the ranking\n"),
        "{}",
        resumed.stdout
    );
    assert_eq!(pool_hold::read(&common).len(), 1);
    let listed = run(&root, "", "", false, "t").stdout;
    let unnamed = "9001 T06 held since t, its end unnamed - the GM's go";
    assert!(listed.contains(unnamed), "{listed}");
    // a resume with nothing filed under the pause names none
    assert_eq!(super::pause(&root, "the GM stopped the run", "t").code, 0);
    assert_eq!(pool_hold::clear(&common, &[]).len(), 2);
    assert!(!super::resume(&root).stdout.contains("filed under it"));
    // the binary's verbs (no POOL_PAUSE_REASON in a test: refused)
    assert_eq!(crate::pool_hold::pause_cli(&root).code, 2);
    assert_eq!(crate::pool_hold::resume(&root).code, 0);
    // unwritable: said
    assert_eq!(super::pause(&root, "the GM stopped the run", "t").code, 0);
    pool_hold::set(&common, &["9001 T06".to_owned()], "the GM's go", "t").unwrap();
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let stuck = super::resume(&root);
    assert!(
        stuck.code == 1 && stuck.stderr.contains("not written"),
        "{}",
        stuck.stderr
    );
    std::fs::remove_dir_all(&scratch).unwrap();
    std::fs::remove_file(pool_hold::path(&common)).unwrap();
    std::fs::create_dir_all(pool_hold::path(&common).join("x")).unwrap();
    assert_eq!(super::pause(&root, "the GM stopped the run", "t").code, 1);
    // no repository: refused
    let none = karo_os::tempdir::TempDir::new("pool-pause-none");
    assert_eq!(super::pause(&none, "the GM stopped the run", "t").code, 2);
    assert_eq!(super::resume(&none).code, 2);
}

// `make pool-hold FILINGS=on REASON=` set and listed, refused without a reason, a word neither on nor off, or outside a repository;
// `FILINGS=off` lifts it once, the tasks' holds with it; unwritable, said.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn the_hold_on_filing_is_set_listed_and_lifted() {
    let (_dir, root) = layout_world("pool-hold-filings-verb");
    let common = common_of(&root);
    let f = |word: &str, reason: &str| super::filings(&root, word, reason, "2026-12-04T09:00:00Z");
    let no = f("on", "go");
    assert!(
        no.code == 2 && no.stderr.contains("FILINGS=on REASON=\"<why"),
        "{}",
        no.stderr
    );
    let odd = f("yes", "the GM decides each filing");
    assert!(
        odd.code == 2 && odd.stderr.contains("FILINGS=on or FILINGS=off"),
        "{}",
        odd.stderr
    );
    assert!(f("off", "").stdout.contains("no hold on filing stands"));
    let on = f("on", "the GM decides each filing");
    assert_eq!(on.code, 0, "{}", on.stderr);
    assert!(on.stdout.contains("held as it is filed"), "{}", on.stdout);
    assert_eq!(
        run(&root, "", "", false, "t").stdout,
        "pool-hold: FILINGS=on since 2026-12-04T09:00:00Z - the GM decides each filing (make pool-hold FILINGS=off ends it)\npool-hold: nothing held\n"
    );
    assert!(pool_hold::hold_filed(&common, "9001 T05", "t")
        .unwrap()
        .is_some());
    let off = f("off", "");
    assert_eq!(off.code, 0, "{}", off.stderr);
    assert!(
        off.stdout.contains("lifted (the GM decides each filing)"),
        "{}",
        off.stdout
    );
    assert!(pool_hold::read(&common).is_empty());
    // the binary's verb: FILINGS= read from the environment it is not given in a test, so a bare list
    assert_eq!(crate::pool_hold::cli(&root).code, 0);
    // and FILINGS= read where it is given: the hold on filing asked, not a hold of tasks
    let given = |k: &str| {
        (if k == "FILINGS" {
            "on"
        } else {
            "the GM decides each filing"
        })
        .to_owned()
    };
    let verb = super::cli_with(&root, &given);
    assert!(
        verb.code == 0 && verb.stdout.contains("held as it is filed"),
        "{}",
        verb.stdout
    );
    // unwritable: said
    std::fs::remove_file(pool_hold::path(&common)).unwrap();
    std::fs::create_dir_all(pool_hold::path(&common).join("x")).unwrap();
    assert_eq!(f("on", "the GM decides each filing").code, 1);
    std::fs::remove_dir_all(pool_hold::path(&common)).unwrap();
    assert_eq!(f("on", "the GM decides each filing").code, 0);
    pool_hold::set(&common, &["9001 T06".to_owned()], "the GM's go", "t").unwrap();
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    assert_eq!(f("off", "").code, 1);
    std::fs::remove_dir_all(&scratch).unwrap();
    // no repository: refused
    let none = karo_os::tempdir::TempDir::new("pool-hold-filings-none");
    assert_eq!(
        super::filings(&none, "on", "the GM decides each filing", "t").code,
        2
    );
}

// `make pool-pause SOFT_CAP=1` reads this session's usage reading and records the account, its 7-day figure and its cap with the pause,
// its reason saying so where none is given; the pause lifts itself once that account's cap is raised above the figure or its week resets. Refused where
// the session has no live reading or its figure is under the cap.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn the_soft_cap_s_pause_records_its_reading_and_lifts_itself() {
    let (dir, root) = layout_world("pool-pause-soft-cap");
    let common = common_of(&root);
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    let put =
        |file: &str, v: serde_json::Value| std::fs::write(caps.join(file), v.to_string()).unwrap();
    let reading = serde_json::json!({"seven_day": 61, "seven_day_resets_at": 4e9, "account": {"uuid": "u", "name": "Eli"}});
    put("latest-s1.json", reading);
    put("caps.json", serde_json::json!({"u": {"cap": 60}}));
    let caps_dir = caps.display().to_string();
    let env = |sid: &'static str| {
        let d = caps_dir.clone();
        move |k: &str| match k {
            "USAGE_CAP_DIR" => Some(d.clone()),
            _ => (k == "CLAUDE_CODE_SESSION_ID").then(|| sid.to_owned()),
        }
    };
    let none = super::pause_with(&root, "", Some(&env("s2")), "t");
    assert!(
        none.code == 2 && none.stderr.contains("no live reading"),
        "{}",
        none.stderr
    );
    let paused = super::pause_with(&root, "", Some(&env("s1")), "2026-12-10T00:18:39Z");
    assert_eq!(paused.code, 0, "{}", paused.stderr);
    assert!(
        paused
            .stdout
            .contains("it lifts itself once the soft cap is above 61% or the week resets"),
        "{}",
        paused.stdout
    );
    let z = pool_hold::paused_in(&common, Some(&caps)).unwrap();
    assert_eq!(
        z.reason,
        "the weekly soft cap (60%) is reached at 61% on Eli's account; it lifts itself once the week resets or the cap is raised above 61% (python3 ~/.claude/hooks/usage_cap.py cap <N>)"
    );
    let s = z.soft_cap.unwrap();
    assert_eq!((s.account.as_str(), s.usage, s.cap), ("u", 61.0, 60.0));
    assert_eq!(s.resets, Some(4e9));
    // the cap raised: the pause stands no more
    put("caps.json", serde_json::json!({"u": {"cap": 85}}));
    assert_eq!(pool_hold::paused_in(&common, Some(&caps)), None);
    // the cap off: refused at any figure
    put("caps.json", serde_json::json!({"u": {"off": true}}));
    let off = super::pause_with(&root, "", Some(&env("s1")), "t");
    assert!(
        off.code == 2 && off.stderr.contains("(off) is not reached"),
        "{}",
        off.stderr
    );
    put("caps.json", serde_json::json!({"u": {"cap": 85}}));
    // under the cap: refused; a reason given is kept, and an account with no name said as this account's
    let under = super::pause_with(&root, "", Some(&env("s1")), "t");
    assert!(
        under.code == 2
            && under
                .stderr
                .contains("(85%) is not reached: the 7-day figure is 61%"),
        "{}",
        under.stderr
    );
    put(
        "latest-s3.json",
        serde_json::json!({"seven_day": 90, "account": {"uuid": "v"}}),
    );
    assert_eq!(
        super::pause_with(&root, "the cap stopped us", Some(&env("s3")), "t").code,
        0
    );
    assert_eq!(
        pool_hold::paused_in(&common, None).unwrap().reason,
        "the cap stopped us"
    );
    assert_eq!(super::pause_with(&root, "", Some(&env("s3")), "t").code, 0);
    assert!(pool_hold::paused_in(&common, None)
        .unwrap()
        .reason
        .contains("on this account"));
    // the binary's verb with SOFT_CAP unset is the plain pause (no POOL_PAUSE_REASON in a test: refused)
    assert_eq!(crate::pool_hold::pause_cli(&root).code, 2);
}

// A hold waits for a brief of its task under way, whose handout would lift it as the GM's go acted on: it is written only once its
// task's turn is taken, and that turn is held till it is. What the wait itself does is `run_held`'s own tests'.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_set_during_a_brief_of_its_task_is_written_after_it() {
    use crate::run_held::{briefing_path, turn, HOLDS, TURN_WAIT_S};
    let (_dir, root) = layout_world("pool-hold-briefing");
    let common = common_of(&root);
    let utc = "2026-12-19T01:43:01Z";
    // a task by its feature and id, a lane repair by its turn's own lock (`repair-r5.lock`)
    for (name, key, id) in [("9001 T01", "9001", "T01"), ("r5", "repair", "r5")] {
        let asked = std::cell::Cell::new(false);
        let waited = |at: &std::path::Path, of: (&str, &[String]), by: (&str, f64)| {
            assert_eq!((of.0, of.1), (key, &[id.to_owned()][..]));
            assert_eq!(by, (HOLDS, TURN_WAIT_S));
            assert!(pool_hold::read(at).is_empty());
            asked.set(true);
            turn(at, std::path::Path::new("/proc"), of, (by.0, 0.0))
        };
        let set = super::run_turned(&root, name, "waits its turn", (false, utc, None), &waited);
        assert_eq!((set.code, asked.get()), (0, true), "{}", set.stderr);
        assert_eq!(pool_hold::clear(&common, &[]), [name.to_owned()]);
    }
    // the hold names itself in the lock it takes, by the verb itself
    assert_eq!(run(&root, "9001 T02", "waits its turn", false, utc).code, 0);
    let stamp = std::fs::read_to_string(briefing_path(&common, "9001", "T02")).unwrap();
    assert_eq!(stamp, format!("{} make pool-hold", std::process::id()));
}

// A hold of a task whose tree is held names that tree and what ends its builder: `make run-stop` for the runner's whose end is unread,
// by its repair's id for a repair, else the release; a task with no tree, or whose tree is its repair's, names none.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_of_a_task_with_a_tree_names_the_command_that_stops_its_builder() {
    use karo_text::names::{lane_dir, LANE_LOG, POOL_LOG};
    let (dir, root) = layout_world("pool-hold-tree");
    let common = common_of(&root);
    let take = builder_tree::run(&words(&["take", "T01", "9001-x"]), &root, &env(&dir));
    assert_eq!(take.code, 0, "{}", take.stderr);
    let b1 = take.stdout.trim().to_owned();
    let hold = |tasks: &str| {
        let r = run(
            &root,
            tasks,
            "waits its turn",
            false,
            "2026-12-20T11:00:00Z",
        );
        assert_eq!(r.code, 0, "{}", r.stderr);
        r.stdout
    };
    let line = |file: &std::path::Path, v: &serde_json::Value| {
        use std::io::Write as _;
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let mut f = std::fs::File::options()
            .append(true)
            .create(true)
            .open(file)
            .unwrap();
        writeln!(f, "{v}").unwrap();
    };
    assert_eq!(hold("9001 T02").lines().count(), 1);
    let by_hand = format!("pool-hold: 9001 T01 holds the tree {b1}, with no run-list builder of it at work by the lane's log: stop the builder you briefed there, if it still works, then free the tree: make builder-tree-release T=T01 F=9001\n");
    assert!(hold("9001 T01").ends_with(&by_hand));
    let lane = lane_dir(&common).join(LANE_LOG);
    let mv = |m: &str, task: &str| serde_json::json!({"event": "move", "move": m, "task": task, "builder": b1, "agent_log": "/a/1.log"});
    line(&lane, &mv("run-dispatch", "9001 T01"));
    let runner_s = |name: &str, id: &str| {
        format!("pool-hold: {name} holds the tree {b1}, and the hold does not stop its builder: the lane runner's works on to its end and is then not briefed again. To stop it now: make run-stop T={id} F=9001 REASON=\"<why it is stopped>\"\n")
    };
    assert!(hold("9001 T01").ends_with(&runner_s("9001 T01", "T01")));
    // the tree its repair's: held by the repair's id, never by its task's name
    let brief = serde_json::json!({"utc": "2026-12-20T11:01:00Z", "event": "brief", "tree": b1, "detail": "9001 T01", "repair": "r5"});
    line(&common.join(POOL_LOG), &brief);
    assert_eq!(hold("9001 T01").lines().count(), 1);
    assert!(hold("r5").ends_with(&runner_s("r5", "r5")));
    // its end read: no builder of the runner's to stop
    line(&lane, &mv("run-ended", "9001 T01"));
    assert!(hold("r5").contains("make builder-tree-release T=T01 F=9001"));
}

// `UNTIL=` holds the tasks until a UTC time, said and listed with it; a time no tool reads, one past, and one with no task to
// hold or beside `CLEAR=1` are refused, nothing held.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_until_a_time_is_set_listed_and_refused_where_it_holds_nothing() {
    let (_dir, root) = layout_world("pool-hold-until");
    let ask = |tasks: &str, until: &str, clear: &str| {
        let given = |k: &str| {
            let word = match k {
                "TASKS" => tasks,
                "UNTIL" => until,
                "CLEAR" => clear,
                "REASON" => "a few days of samples",
                _ => "",
            };
            word.to_owned()
        };
        super::cli_with(&root, &given)
    };
    let far = "2999-01-01T00:00Z";
    for (tasks, until, clear, why) in [
        (
            "9001 T01",
            "2999-01-01",
            "",
            "UNTIL=2999-01-01 is no UTC time",
        ),
        ("9001 T01", "2026-01-01T00:00Z", "", "is past"),
        ("", far, "", "goes with the tasks it holds"),
        // no end named.
        ("9001 T01", "", "", "a hold names what ends it - ON="),
        ("9001 T01", far, "1", "goes with the tasks it holds"),
    ] {
        let no = ask(tasks, until, clear);
        assert!(no.code == 2 && no.stderr.contains(why), "{}", no.stderr);
    }
    assert!(pool_hold::read(&common_of(&root)).is_empty());
    let held = ask("9001 T01", far, "");
    let said = held.stdout + &held.stderr;
    let until = "until 2999-01-01T00:00:00Z, when it lifts itself, or before then make pool-hold";
    assert!(said.contains(until), "{said}");
    let listed = ask("", "", "").stdout;
    let until = " until 2999-01-01T00:00:00Z - a few days of samples";
    assert!(listed.contains(until), "{listed}");
    // a dated hold takes a new time; one held with none, waiting on the GM's go, takes none and stands as it was
    let common = common_of(&root);
    assert_eq!(ask("9001 T01", "2999-01-02T00:00Z", "").code, 0);
    pool_hold::set(&common, &["9001 T02".to_owned()], "the GM's go", "t").unwrap();
    let no = ask("9001 T01 T02", far, "");
    let why =
        "9001 T02 is already held with no time (the GM's go), and UNTIL= would lift that hold";
    assert!(no.code == 2 && no.stderr.contains(why), "{}", no.stderr);
    let held = pool_hold::read(&common);
    let undated = pool_hold::holding(&held, "9001 T02").map(|h| h.until);
    assert_eq!((held.len(), undated), (2, Some(None)));
}

// `make prioritize` says a task it puts first that is held off since its builder stopped before building, with why and what lifts it; one
// put last too, and one not held off says nothing. Would catch: a task first on the list and passed over with nobody told, as
// S1572 was on 2026-12-26.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_prioritized_task_held_off_as_too_early_is_said() {
    let (_dir, root) = layout_world("prioritize-early");
    let common = common_of(&root);
    let first = |t: &str| super::run::prioritize::run(&root, (t, "9001", false), "u").stdout;
    let early = serde_json::json!({"move": karo_queue::builder_queue::policy::early::EARLY, "task": "9001 T02", "why": "no whole day yet", "until": "2999-01-01T00:00:00Z"});
    karo_lane::lane_log::write::append(&common, "2026-12-25T19:45:27Z", "move", &early).unwrap();
    let said = "prioritize: 9001 T02 is NOT offered yet - its run-list builder stopped before building (no whole day yet): held off not before 2999-01-01T00:00:00Z; if that reason is gone, make pool-hold CLEAR=1 TASKS=\"9001 T02\" lifts it\n";
    let put = first("T02");
    assert!(put.ends_with(said), "{put}");
    let other = first("T01");
    assert!(!other.contains("NOT offered"), "{other}");
    let last = super::run::prioritize::filed(&root, ("9001", "T02", ""), true, "u").stdout;
    assert!(last.ends_with(said), "{last}");
    // the command it names lifts it
    let lifted = run(&root, "9001 T02", "", true, "2026-12-26T01:00:00Z").stdout;
    assert!(lifted.contains("lifted 9001 T02"), "{lifted}");
    let again = first("T02");
    assert!(!again.contains("NOT offered"), "{again}");
}
