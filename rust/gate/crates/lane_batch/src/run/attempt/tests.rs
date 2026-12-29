// A red attempt's first-pass refusal, read on reds held in memory: no git, no `make`.

use karo_os::tempdir::TempDir;

use super::super::bare::{bare, hand_in, sha, Bare};
use super::super::fixup::tests::{changes, lane, redden, reds, row, strings};
use super::super::park;
use super::*;

const CLAIM: &str = "claims-gate.sh: a claim owed (b.txt::reach#the-reach): make claims-owed";

// The reading of a refusal on [`CLAIM`] over T01 (`a.txt`) and T02 (`b.txt`), `own` the units the fix-up's delta holds.
fn read(tag: &str, own: Vec<String>) -> Attempt {
    let t = TempDir::new(tag);
    let set = changes(&["a.txt", "b.txt"]);
    let text = row(CLAIM);
    let red = reds(&[], &text);
    let refused = attribute::refusal(&red, &set);
    let mut out = redden(&red, &set);
    out.own = own;
    let of = ("lane-9", t.path());
    read_refusal(&lane(t.path()), of, (2, false), &text, refused, out).unwrap()
}

// A row over the fix-up's own delta is its red, which drops it, though a change holds the file too; a row that names only a
// change's file is that change's refusal.
#[test]
fn a_row_the_fix_up_s_delta_holds_is_its_red_and_any_other_its_change_s_refusal() {
    let unit = format!("first-pass {CLAIM}");
    let red = read("lane-attempt-own-row", vec![unit]);
    assert!(matches!(red, Attempt::Red(r) if r.own.len() == 1));
    let routed = read("lane-attempt-row", Vec::new());
    assert!(matches!(routed, Attempt::Refused(_, named) if named.len() == 1 && named[0].0 == 1));
}

// A fix-up owed while its gate ran answers the attempt, so a refusal that names a change is read as a red and waits.
#[test]
fn a_refusal_of_an_attempt_whose_fix_up_is_owed_early_is_its_red() {
    let t = TempDir::new("lane-attempt-early");
    let l = lane(t.path());
    let set = changes(&["a.txt", "b.txt"]);
    let text = row(CLAIM);
    let red = reds(&[], &text);
    let out = redden(&red, &set);
    let early = serde_json::json!({"batch": "lane-9", "n": 2, "repair": "r1", "early": true, "attempt": out.attempt});
    l.append(fixup::KIND, &early).unwrap();
    let refused = attribute::refusal(&red, &set);
    let read = read_refusal(&l, ("lane-9", t.path()), (2, false), &text, refused, out);
    assert!(matches!(read, Ok(Attempt::Red(r)) if r.own.is_empty()));
}

const PUSH: &str = "land: the push failed (exit 1) - its ticks reverted";
const FLOOR: &str = "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor (KARO_DISK_FLOOR_GB, a GUESS knob; 451 T158).";
const LOCK: &str =
    "GATE REFUSED: a `make done` is already running in this clone (pid 1, started 01:24:48)";

#[test]
fn an_attempt_s_end_is_read_pushed_first_then_killed_then_its_push_then_a_refused_gate_then_red() {
    let failed = format!("gate green\n  {PUSH}\n");
    // the landing's exit 3 reaches the runner as make's 2, its set on main
    assert_eq!(came(2, true, &failed), Came::Pushed);
    assert_eq!(came(0, true, ""), Came::Pushed);
    assert_eq!(came(-1, false, &failed), Came::Killed);
    assert_eq!(came(2, false, &failed), Came::PushFailed(PUSH));
    assert_eq!(came(1, false, LOCK), Came::Stop(Stop::Lock(LOCK)));
    assert_eq!(came(1, false, FLOOR), Came::Stop(Stop::Floor(FLOOR)));
    assert_eq!(came(2, false, "red"), Came::Red);
}

// A red attempt's `run` line names its candidate's content; a green one's does not.
#[test]
fn a_red_run_line_names_its_content() {
    let b = bare("lane-attempt-content");
    let set = changes(&["f/T01.txt", "f/T02.txt"]);
    let reds = || {
        let red = reds(&[], "red");
        (redden(&red, &set), attribute::refusal(&red, &set))
    };
    let (one, two) = (sha("a"), sha("b"));
    for (code, pushed) in [(2, false), (0, true)] {
        let e = Ended {
            n: 1,
            halving: false,
            took: None,
            code,
            minutes: 1.0,
            pushed,
            output: "red",
            at: "/a/lane-1-1.log",
            content: "t9",
            reds: &reds,
        };
        let _ = ended_as(&b.lane(), ("lane-1", &b.tree), &[&one, &two], &e);
    }
    let runs: Vec<serde_json::Value> = b
        .lines()
        .into_iter()
        .filter(|x| x["event"] == "run")
        .collect();
    assert_eq!(runs[0][repeat::CONTENT], "t9");
    assert_eq!(runs[1].get(repeat::CONTENT), None);
}

// Attempt 1 of batch lane-1 over T01 and T02, ended at `code` and `pushed` or not, having printed `output`.
fn ended(
    b: &Bare,
    code: i32,
    pushed: bool,
    output: &str,
    took: Option<u64>,
) -> Result<Attempt, String> {
    let set = changes(&["f/T01.txt", "f/T02.txt"]);
    let reds = || {
        let red = reds(&[], output);
        (redden(&red, &set), attribute::refusal(&red, &set))
    };
    let (one, two) = (sha("a"), sha("b"));
    let e = Ended {
        n: 1,
        halving: true,
        took,
        code,
        minutes: 12.9,
        pushed,
        output,
        at: "/a/lane-1-1.log",
        content: "",
        reds: &reds,
    };
    ended_as(&b.lane(), ("lane-1", &b.tree), &[&one, &two], &e)
}

#[test]
fn an_attempt_writes_its_run_line_and_a_push_line_where_its_gate_was_green() {
    let b = bare("lane-attempt-lines");
    let set = json!(["aaaaaaaaaa", "bbbbbbbbbb"]);
    assert!(matches!(
        ended(&b, 0, true, "", Some(3)),
        Ok(Attempt::Pushed)
    ));
    let failed = ended(&b, 2, false, PUSH, None).unwrap();
    assert!(
        matches!(failed, Attempt::PushFailed { line, attempt } if line == PUSH && attempt == "/a/lane-1-1.log")
    );
    assert_eq!(b.events(), ["run", "push", "run", "push"]);
    let lines = b.lines();
    assert_eq!(
        lines[0],
        json!({"utc": lines[0]["utc"], "event": "run", "batch": "lane-1", "n": 1, "set": set, "code": 0, "minutes": 12.9,
            "attempt": "/a/lane-1-1.log", "red": [], crate::lines::TOOK: 3})
    );
    assert_eq!((&lines[1]["set"], lines[1].get("failed")), (&set, None));
    assert_eq!(
        (&lines[3]["set"], &lines[3]["failed"]),
        (&set, &json!(true))
    );
    assert_eq!(lines[2].get(crate::lines::TOOK), None);
}

// A killed `make` and a gate the disk floor refused: the runner stopped, the batch open, nothing ejected, one `run` line.
// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
#[test]
fn a_make_killed_or_refused_by_the_floor_stops_the_runner_and_ejects_nothing() {
    for (code, output, said) in [
        (-1, "", "make land ended with no exit code at attempt 1"),
        (1, FLOOR, "disk floor at attempt 1"),
    ] {
        let b = bare("lane-attempt-stops");
        let err = ended(&b, code, false, output, None).err().unwrap();
        assert!(err.contains(said), "{err}");
        assert_eq!(b.events(), ["run", "owed"]);
        let lines = b.lines();
        assert_eq!(
            (&lines[0]["code"], &lines[0]["red"]),
            (&json!(code), &json!([]))
        );
        assert_eq!(lines[1][crate::lines::STOPPED], true);
        assert_eq!(lines[1]["line"], err);
    }
}

const GONE: &str = "build folder: /c/land: the external drive went away under this run (no marker), which is no red: it is made again on the laptop's drive";

// Would catch: a gate that died with the external drive charged to a change, or the runner stopped by it.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_gate_the_drive_went_away_under_runs_again_and_ejects_nothing() {
    let b = bare("lane-attempt-drive");
    let came = ended(&b, 2, false, GONE, None).unwrap();
    assert!(matches!(came, Attempt::Waited));
    assert_eq!(b.events(), ["run", "again"]);
    let lines = b.lines();
    assert_eq!(
        (&lines[0]["red"], &lines[1]["why"]),
        (&json!([]), &json!(DRIVE))
    );
    assert_eq!(lines[1]["line"], GONE);
}

// Where the runner dispatches the builders (`run-dispatch` `runner`) it parks the batch that a stop leaves and lives on. The stop's
// `owed` line and its error then say that the batch is parked and builders are still dispatched, never that the runner stopped,
// which would have the session start a runner that is alive. At the session's dispatch they say that it stopped.
#[test]
fn a_stop_at_the_runner_s_dispatch_says_the_batch_parked_and_the_runner_on() {
    for (knob, says, never) in [
        (Some("runner"), PARKED_OPEN, OPEN),
        (Some("session"), OPEN, PARKED_OPEN),
        (None, OPEN, PARKED_OPEN),
    ] {
        let b = bare("lane-attempt-parked");
        if let Some(to) = knob {
            let record = json!({"run-dispatch": {"state": to, "why": "a test", "who": "t", "utc": "2026-12-21T00:00:00Z"}});
            karo_os::testkit::knobs::write(&b.clone, &record.to_string());
        }
        let err = ended(&b, -1, false, "", None).err().unwrap();
        assert!(err.contains(says) && !err.contains(never), "{err}");
        assert_eq!(b.lines()[1]["line"], err);
        // a line with no such words is said as written
        let l = lane(&b.common);
        assert_eq!(said(&l, "lane: other".to_owned()), "lane: other");
    }
}

const HELD: &str ="held by T09 [bugfix] a test that never ends  <- started (make task-start), its edit of f/T01.txt in this push: land it with make land F=461 T=T09 - and T01 cannot land beside it (451 T101): f/T01.txt in the delta holds T09's edit of 2026-11-28T11:49:10.260Z, not theirs - land them together (make land F=461 T=\"T01 T09\")";

#[test]
fn a_hold_leaves_the_changes_it_names_waiting_with_the_commands_that_end_it() {
    let b = bare("lane-attempt-hold");
    let came = ended(&b, 2, false, &row(HELD), None).unwrap();
    assert!(
        matches!(came, Attempt::Held { waiting, commands, .. } if waiting == [0] && commands == ["make land F=461 T=\"T01 T09\""])
    );
    // a closing tick that owes only the report waits on a filing
    let filing = "T01: tick: refused - this tick would close the feature, and:\n      461-x has no report.md - `make feature-report F=461 WRITE=1` writes it (FR-009)";
    let came = ended(&b, 2, false, &row(filing), None).unwrap();
    assert!(
        matches!(came, Attempt::Held { waiting, commands, .. } if waiting == [0] && commands == ["make feature-report F=461 WRITE=1"])
    );
    assert_eq!(b.events(), ["run", "run"]);
}

// A refusal's rows name changes by task, each routed with its rows whole; one row that names none stops the batch whole.
#[test]
fn rows_naming_tasks_are_routed_and_a_row_naming_no_change_stops_the_runner_with_nothing_ejected() {
    let b = bare("lane-attempt-rows");
    let two = ended(&b, 2, false, &row("T01, T02: owe their claims round"), None).unwrap();
    let rows = strings(&["T01, T02: owe their claims round"]);
    let each = [(0, rows.clone()), (1, rows)];
    assert!(matches!(two, Attempt::Refused(_, named) if named == each));
    let lock = "another landing holds the clone's lock (pid 42)";
    for text in [
        lock.to_owned(),
        format!("T01: owes its claims round\n  {lock}"),
    ] {
        let before = b.lines().len();
        let err = ended(&b, 2, false, &row(&text), None).err().unwrap();
        let unnamed = "first pass refused at attempt 1, a row naming no change";
        assert!(err.contains(unnamed), "{err}");
        assert!(err.contains(lock), "{err}");
        assert_eq!(b.events()[before..], ["run", "owed"]);
        assert_eq!(b.lines().pop().unwrap()[repeat::REFUSED], 1);
        assert_eq!(b.lines().pop().unwrap()[crate::lines::STOPPED], true);
    }
    assert!(b.entries().is_empty());
}

const LEDGER: &str = "land: refused before the push - nothing pushed: review passes with no ledger row - make ledger-owed WRITE=\"<where>\"";
const WRITER: &str = "land: refused before the push - nothing pushed: uncommitted changes in the clone, not this landing's: dev/x.md";

// The ledger row's refusal runs again once a batch, whichever runner ran it. An `again` line of a waited-out gate or of a freed
// floor does not count.
#[test]
fn a_ledger_refusal_after_a_green_gate_runs_again_once_then_stops_the_runner() {
    let b = bare("lane-attempt-ledger");
    b.append("batch", &json!({"batch": "lane-1", "changes": [sha("a")]}));
    for why in [gate_lock::WHY, disk_floor::WHY] {
        b.append("again", &json!({"batch": "lane-1", "why": why}));
    }
    assert!(matches!(
        ended(&b, 2, false, LEDGER, None),
        Ok(Attempt::Again)
    ));
    let line = b.lines().pop().unwrap();
    assert_eq!(
        (&line["event"], &line["why"], &line["line"]),
        (&json!("again"), &json!("ledger"), &json!(LEDGER))
    );
    let err = ended(&b, 2, false, LEDGER, None).err().unwrap();
    let refused = "refused before the push at attempt 1";
    assert!(err.contains(refused), "{err}");
    assert!(err.contains("already run again once"), "{err}");
    assert!(b.entries().is_empty());
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.stop_after_green_is_no_red.
#[test]
fn a_refusal_after_green_gates_the_lane_cannot_answer_stops_the_runner_never_ejecting() {
    let old = WRITER.replace(
        "before the push - nothing pushed",
        "before the ticks - nothing ticked, nothing pushed",
    );
    let stamp = "land: the gates it named are green, but the green-gate stamp still refuses - nothing landed:\ngate-stamp: refusing to push code that no green gate has seen (docs/process/PUSH_NEEDS_GREEN_GATE/):\n  hooks: the last green gate ran against DIFFERENT code than you are pushing (make hooks-test again)\n";
    let claims = "land: the gates are green, but the claims round did not finish in 20 min - nothing landed: uncommitted changes: M docs/x.md";
    for (text, says) in [
        (
            WRITER,
            [
                "refused before the push at attempt 1",
                "uncommitted changes in the clone",
            ],
        ),
        (
            &old,
            [
                "refused before the push at attempt 1",
                "before the ticks - nothing ticked",
            ],
        ),
        (
            stamp,
            [
                "the green-gate stamp still refused at attempt 1 - the lane's own red",
                "hooks: the last green gate ran against DIFFERENT code",
            ],
        ),
        (
            claims,
            [
                "nothing halved, bisected or ejected",
                "the claims round did not finish in 20 min",
            ],
        ),
    ] {
        let b = bare("lane-attempt-green-stops");
        let err = ended(&b, 2, false, text, None).err().unwrap();
        for said in says {
            assert!(err.contains(said), "{err}");
        }
        assert!(!err.contains("already run again"), "{err}");
        assert_eq!(b.events(), ["run", "owed"]);
        assert_eq!(b.lines()[1][crate::lines::STOPPED], true);
        assert!(b.entries().is_empty());
    }
}

// What `make land` is given: its set's features and tasks, the subjects and the batch, and the environment that `run.rs`'s opening
// comment tells.
#[test]
fn the_landing_s_command_names_its_set_and_the_batch_and_drops_the_caller_s_variables() {
    let b = bare("lane-attempt-command");
    let (one, two) = (hand_in("461", &["T01"], "a"), hand_in("462", &["T01"], "b"));
    let args = LandArgs::of(&b.tree, "lane-1", &[&one, &two]).unwrap();
    assert_eq!((args.spec.as_str(), args.mixed), ("461-x", true));
    let c = args.command(&b.tree, "lane-1", &[("KARO_TOLD", "x")]);
    assert_eq!(c.get_program(), "make");
    let given: Vec<String> = c
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        given,
        [
            "--no-print-directory",
            "land",
            "F=461 462",
            "T=461:T01 462:T01",
            "NOTE= - landed by the lane, batch lane-1"
        ]
    );
    // Asserts UNLANDED_WORK_BACKED_UP.off_in_tool_trees.
    let env = |k: &str| {
        let of = c.get_envs().find(|(n, _)| *n == k).map(|(_, v)| v);
        of.map(|v| v.map(|v| v.to_string_lossy().into_owned()))
    };
    for (k, v) in [
        ("SPECIFY_FEATURE", "461-x"),
        ("SPECIFY_FEATURE_DIRECTORY", "specs/open/features/461-x"),
        ("KARO_LANE_BATCH", "lane-1"),
        ("KARO_LAND_ALONE", "1"),
        ("SYNC_BACKUP", "off"),
        ("LINT_OWN", "origin/main"),
        ("KARO_TOLD", "x"),
    ] {
        assert_eq!(env(k), Some(Some(v.to_owned())), "{k}");
    }
    for k in ["MAKEFLAGS", "MSG", "KARO_FEATURE_DIRECTORY"] {
        assert_eq!(env(k), Some(None), "{k}");
    }
    assert_eq!(
        note("lane-1", "461 T01: work\n461 T02: work\n"),
        "NOTE=461 T01: work; 461 T02: work - landed by the lane, batch lane-1"
    );
    let none = LandArgs::of(&b.tree, "lane-1", &[&one, &hand_in("499", &["T01"], "c")]);
    assert!(none.err().unwrap().contains("no single feature 499"));
}

#[test]
fn an_attempt_s_file_is_its_own_and_one_that_cannot_be_written_is_an_error_naming_it() {
    let b = bare("lane-attempt-file");
    let (at, _, _) = attempt_file(&b.lane(), "lane-1", 2).unwrap();
    assert_eq!(at, b.common.join("karo-lane/attempts/lane-1-2.log"));
    let b = bare("lane-attempt-file-none");
    std::fs::create_dir_all(b.common.join("karo-lane")).unwrap();
    std::fs::write(b.common.join("karo-lane/attempts"), "").unwrap();
    let err = attempt_file(&b.lane(), "lane-1", 1).err().unwrap();
    assert!(err.contains("attempts/lane-1-1.log"), "{err}");
}

// The point where a wind-down parks the batch stands before a gate's file is made.
#[test]
fn a_wind_down_parks_the_open_batch_before_its_gate_and_a_plain_hold_parks_nothing() {
    use karo_lane::lane_hold::{self, Hold};
    let b = bare("lane-attempt-park");
    let l = b.lane();
    let wound = |wind_down| {
        let h = Hold {
            utc: "2026-12-17T16:14:00Z".to_owned(),
            reason: "the GM's filesystem cutover".to_owned(),
            who: "the coordinator".to_owned(),
            wind_down,
        };
        lane_hold::write(&b.common, &h).unwrap();
    };
    wound(true);
    let none = park::before(&l, "a gate attempt").unwrap_err();
    assert!(park::parked(&none), "{none}");
    let unnamed = ": no batch parked before a gate attempt";
    assert!(none.contains(unnamed), "{none}");
    assert!(b.lines()[0].get("batch").is_none());
    b.append("batch", &json!({"batch": "lane-1", "changes": [sha("a")]}));
    let err = attempt_file(&l, "lane-1", 1).err().unwrap();
    assert_eq!(err, format!("{}: batch lane-1 parked before a gate attempt (the lane is wound down by make lane-hold WIND_DOWN=1 (by the coordinator: the GM's filesystem cutover)) - make lane-release starts the runner on it again", park::PARKED));
    let line = b.lines().pop().unwrap();
    assert_eq!(
        (&line["event"], &line["batch"], &line["before"]),
        (&json!("park"), &json!("lane-1"), &json!("a gate attempt"))
    );
    assert!(!b.common.join("karo-lane/attempts/lane-1-1.log").exists());
    wound(false);
    assert_eq!(park::before(&l, "a gate attempt"), Ok(()));
    karo_lane::pool_hold::pause(&b.common, "the GM's run stopped", "2026-12-17T16:00:00Z").unwrap();
    let err = park::before(&l, "a gate attempt").unwrap_err();
    let paused = "under the pool's pause (the GM's run stopped)";
    assert!(err.contains(paused), "{err}");
    lane_hold::remove(&b.common).unwrap();
    assert!(attempt_file(&l, "lane-1", 1).is_ok());
}

// Where the gate's own writer files a check's line in the lane's tree. A `Phase` line written through `append_row_with` with no
// task and no feature of its own, under the runner's `SPECIFY_FEATURE` and with a stale `feature.json` that names another feature,
// lands in the log the attribution reads: the lane's tree is no pool tree, so no holder files it. The tree is a linked worktree as
// git lays one out (its `.git` file and the common directory's `worktrees/land`), which is all of it that the writer and the reader
// read.
#[test]
fn a_check_s_phase_line_in_the_lane_s_tree_is_filed_where_the_attribution_reads_it() {
    use karo_event_log::guards::event_log_hooks::{append_row_with, now_stamp, phase_row};
    use karo_text::layout::log_path_in;
    let b = bare("lane-attempt-filed");
    let own = b.common.join("worktrees/land");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(b.tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let lane = karo_text::builder_pool::Tree {
        tree: b.tree.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&b.common, &[lane]).unwrap();
    let land = &b.tree;
    karo_gate_core::ci::fixtures::tasks(land, "specs/open/features/999-other", &["T01 x"]);
    std::fs::create_dir_all(land.join(".tooling")).unwrap();
    std::fs::write(
        land.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/999-other"}"#,
    )
    .unwrap();
    let env = |k: &str| (k == "SPECIFY_FEATURE").then(|| "461-x".to_owned());
    let t0 = now_stamp(std::time::SystemTime::now());
    let began = std::time::SystemTime::now();
    let mut row = phase_row(
        "rust",
        "test",
        (began, std::time::SystemTime::now()),
        101,
        "done",
        land,
    );
    row.insert("crates".into(), serde_json::json!(["lib/two"]));
    let filed = append_row_with(land, None, row, &env).unwrap();
    let read = log_path_in(land, "461-x", &env);
    assert_eq!(filed, read);
    assert!(read.starts_with(&b.common));
    let t1 = now_stamp(std::time::SystemTime::now() + std::time::Duration::from_millis(5));
    let events = crate::log::lines_of(&read);
    let place = crate::place::Place::read(land, &events);
    let units: Vec<String> = crate::attribute::reds(&events, (&t0, &t1), &place, "")
        .into_iter()
        .map(|r| r.unit)
        .collect();
    assert_eq!(units, ["lib/two test"]);
}

// The bar's ask runs `make arbiter-ask` in the batch's tree (here one with no Makefile, so it fails at once) and keeps its output
// beside the attempt's log, its reply the ask to make by hand.
#[test]
fn the_bar_s_ask_is_made_in_the_tree_and_its_output_kept_beside_the_attempt() {
    let t = TempDir::new("lane-attempt-bar-ask");
    let kept = t.path().join("lane-1-7.log").to_string_lossy().into_owned();
    let said = bar_asker(t.path(), "489-x", &kept)("lane-1-bar", "past its bar", "a.log");
    let by_hand = "make arbiter-ask SUBJECT=lane-1-bar";
    assert!(said.contains(by_hand), "{said}");
    assert!(std::path::Path::new(&format!("{kept}.arbiter.log")).is_file());
}
