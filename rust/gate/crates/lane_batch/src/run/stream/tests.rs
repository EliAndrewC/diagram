// The stream's reader and actor on a bare directory, its log and its attempt's file written by hand and the gate a real `true` or
// `sleep`. What the stream decides is tested in `step/tests.rs`.

use karo_gate_core::ci::fixtures::no_repo;
use serde_json::json;

use super::super::fixup::tests::{entry, lane, of, strings};
use super::*;

const A: &str = "2026-11-28T03:01:00.000Z";
const B: &str = "2026-11-28T03:02:00.000Z";

// The watch of batch `lane-9`'s attempt 1 in `tree`, its file `attempt`.
fn watch<'a>(tree: &'a Path, attempt: &'a Path) -> Watch<'a> {
    Watch {
        id: "lane-9",
        tree,
        todo: &[],
        n: 1,
        halving: false,
        attempt,
        t0: "2026-11-28T03:00:00.000Z",
        spec: "461-x",
        mixed: false,
        also: &[],
        beside: false,
    }
}

// The environment the paces are read from.
fn paced(key: &str) -> Option<String> {
    match key {
        KNOB => Some(" 0 ".to_owned()),
        WAKE_KNOB => Some("-1".to_owned()),
        MAIN_KNOB => Some("7".to_owned()),
        _ => None,
    }
}

#[test]
fn the_paces_are_the_environment_s_main_s_beside_the_review_alone_and_a_halving_or_a_spent_fix_up_reads_nothing(
) {
    let t = no_repo("lane-stream-described");
    let l = Lane {
        env: &paced,
        ..lane(t.path())
    };
    let w = watch(t.path(), t.path());
    let d = described(&l, &w);
    // a pace below 0 is no pace: the default
    assert_eq!((d.every, d.hold, d.main), (0.0, WAKE_S, f64::INFINITY));
    assert!(d.reads);
    let beside = Watch {
        beside: true,
        halving: true,
        ..watch(t.path(), t.path())
    };
    let d = described(&l, &beside);
    assert_eq!((d.main, d.reads), (7.0, false));
    l.append(fixup::KIND, &json!({"batch": "lane-9", "repair": "r1"}))
        .unwrap();
    assert!(!described(&l, &w).reads);
}

#[test]
fn a_green_gate_is_waited_for_and_its_status_given_back_with_nothing_written() {
    let t = no_repo("lane-stream-wait");
    let l = Lane {
        env: &paced,
        ..lane(t.path())
    };
    let gate = std::process::Command::new("true").spawn().unwrap();
    let w = watch(t.path(), t.path());
    assert!(wait(&l, &w, gate).unwrap().success());
    assert!(log::read(t.path()).is_empty());
}

// Tested here and not left to a real gate's length: whether an end-to-end gate runs past its first poll depends on the machine's
// load.
#[test]
fn a_reading_of_an_attempt_with_no_red_yet_owes_nothing() {
    let t = no_repo("lane-stream-none-yet");
    let l = Lane {
        env: &paced,
        ..lane(t.path())
    };
    let attempt = t.path().join("lane-9-1.log");
    assert_eq!(early(&l, &watch(t.path(), &attempt)), Ok(false));
    assert!(log::read(t.path()).is_empty());
}

// Would catch: a fix-up's builder started on the reds of a drive that went away.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_reading_with_the_external_drive_away_owes_nothing() {
    let w = karo_os::testkit::knobs::outside("lane-stream-drive", "land");
    karo_text::env::set("KARO_BUILDER_CACHE", &w.caches);
    assert!(crate::drive::begun(&w.tree).0.is_some());
    std::fs::remove_file(&w.marker).unwrap();
    let l = lane(&w.repo.common);
    let attempt = w.caches.join("lane-9-1.log");
    assert_eq!(early(&l, &watch(&w.tree, &attempt)), Ok(false));
}

// The `sleep` that is stopped is this test's own child, its pid from the spawn.
#[test]
fn a_gate_still_running_at_the_second_asked_is_due_and_stopped_it_is_reaped() {
    let t = no_repo("lane-stream-stop");
    let l = lane(t.path());
    let w = watch(t.path(), t.path());
    let mut gate = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let began = Instant::now();
    let due = act(&l, &w, (&mut gate, began), Do::Watch(0.0));
    let main = act(&l, &w, (&mut gate, began), Do::Main);
    let stopped = act(&l, &w, (&mut gate, began), Do::Stop);
    assert_eq!((due, main), (Ok(What::Due), Ok(What::Main(false))));
    assert_eq!(stopped, Ok(What::Stopped));
    assert!(!gate.wait().unwrap().success());
}

// [`later`] over a log, an attempt's file and a repair written by hand: the reds its repair lacks are added once, and the wake
// says them.
#[test]
fn a_later_reading_amends_the_early_fix_up_s_one_repair_and_its_wake_names_the_reds_and_their_root()
{
    let t = no_repo("lane-stream-later");
    let l = lane(t.path());
    let attempt = t.path().join("lane-9-1.log");
    std::fs::write(&attempt, "lib/a.txt - lines no test reaches: 3\n").unwrap();
    let w = watch(t.path(), &attempt);
    // no fix-up owed by this attempt: nothing to add to
    assert_eq!(later(&l, &w), Ok((String::new(), Vec::new())));
    let r = entry(t.path(), &["lib lint"]);
    let asked = json!({"batch": "lane-9", "n": 1, "repair": r, "early": true, "attempt": attempt});
    l.append(fixup::KIND, &asked).unwrap();
    let added = strings(&["lib/a.txt cover-run"]);
    assert_eq!(later(&l, &w), Ok((r.clone(), added.clone())));
    assert_eq!(later(&l, &w), Ok((r.clone(), Vec::new())));
    let units = fixup::units_of(&fixup::entry_of(&l, &r));
    assert_eq!(units, ["lib lint", "lib/a.txt cover-run"]);
    for (dir, deps) in [("lib", ""), ("a", "lib = { path = \"../lib\" }\n")] {
        std::fs::create_dir_all(t.path().join(dir)).unwrap();
        let manifest = format!("[package]\nname = \"{dir}\"\n\n[dependencies]\n{deps}");
        std::fs::write(t.path().join(dir).join("Cargo.toml"), manifest).unwrap();
    }
    fixup::amend(&l, &asked, &strings(&["a lint"])).unwrap();
    let held = Held {
        repair: r,
        units: strings(&["a lint"]),
        how: step::RUNNING,
    };
    assert_eq!(say(&l, &w, &held), Ok(()));
    let wake = of(t.path(), "owed").pop().unwrap();
    assert_eq!(
        (&wake["appended"], &wake["root"]),
        (&json!(["a lint"]), &json!("lib"))
    );
    let said = wake["line"].as_str().unwrap();
    assert!(said.starts_with("lane: batch lane-9 red again in what one pass fixes (a lint), its gate still running; likely one root: lib (every other red crate builds on it - mend it first) - appended to its one fix-up (repair r1)"), "{said}");
    assert!(said.ends_with("REPAIR=r1"), "{said}");
}

// `make done` can keep static's output back until the tests end, so the attempt's file shows no cover line. The step's own line
// names its kept log, which names the change's file.
#[test]
fn a_red_static_step_is_read_by_its_kept_log_though_the_attempt_shows_none_of_it() {
    let d = no_repo("lane-stream-static");
    let tree = d.path().to_string_lossy().into_owned();
    std::fs::create_dir_all(d.path().join("karo-static-failed")).unwrap();
    let kept = "rust-checks: cover FAILED on lib\nlib/a.txt - lines no test reaches: 3\n";
    std::fs::write(d.path().join("karo-static-failed/cover.log"), kept).unwrap();
    let events = [
        json!({"ev": "Phase", "src": "static", "step": "static", "name": "rust cover", "t0": A, "t1": B, "code": 1, "clone": tree, "log": "karo-static-failed/cover.log"}),
    ];
    let place = Place::read(d.path(), &events);
    let span = ("2026-11-28T03:00:00.000Z", "2026-11-28T03:10:00.000Z");
    let text = steps(d.path(), &events, span, &place);
    let read = attribute::reds(&events, span, &place, &text);
    assert!(read.iter().any(|r| r.unit == "lib/a.txt cover-run"));
}

#[test]
fn a_red_static_step_whose_kept_log_is_gone_is_read_by_its_first_findings() {
    let d = no_repo("lane-stream-findings");
    let tree = d.path().to_string_lossy().into_owned();
    let events = [
        json!({"ev": "Phase", "step": "static", "t0": A, "t1": B, "code": 1, "clone": tree, "log": "karo-static-failed/gone.log",
            "findings": ["rust-checks: cover FAILED on lib", "lib/a.txt - lines no test reaches: 3"]}),
        json!({"ev": "Phase", "step": "static", "t0": A, "t1": B, "code": 1, "clone": tree, "findings": ["x"]}),
    ];
    let span = ("2026-11-28T03:00:00.000Z", "2026-11-28T03:10:00.000Z");
    let text = steps(d.path(), &events, span, &Place::read(d.path(), &events));
    assert_eq!(
        text,
        "\nrust-checks: cover FAILED on lib\nlib/a.txt - lines no test reaches: 3\nx"
    );
}

// A `make hooks-test` that ended mid-run with one red suite kept: the attempt's file has no FAIL line, and the suite is in the
// repair.
#[test]
fn a_hooks_test_ended_mid_run_leaves_its_red_suite_in_the_one_repair() {
    let t = no_repo("lane-stream-ended");
    let l = lane(t.path());
    let attempt = t.path().join("lane-9-1.log");
    std::fs::write(&attempt, "lib/a.txt - lines no test reaches: 3\nmake[2]: *** [Makefile:368: hooks-test] Terminated\n\u{1b}[1mGATE FAILED: static hooks-test\u{1b}[0m (every phase ran)\n").unwrap();
    let w = watch(t.path(), &attempt);
    let r = entry(t.path(), &["lib lint"]);
    let asked = json!({"batch": "lane-9", "n": 1, "repair": r, "early": true, "attempt": attempt});
    l.append(fixup::KIND, &asked).unwrap();
    // the first of them red in the gate beside the review, before this attempt began; a line with no log names none
    let dir = t.path().join("hooks-test/reds");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lane-9-1"), "old.sh karo-hooks-failed/20261128T025959.999000000Z-old.sh-p1.log\ntorn\ng.sh.5 karo-hooks-failed/20261128T030100.000000000Z-g.sh.5-p2.log\n").unwrap();
    let log = t
        .path()
        .join("karo-hooks-failed/20261128T030100.000000000Z-g.sh.5-p2.log");
    let suite = format!("hooks g.sh.5 (log {})", log.display());
    let added = vec!["lib/a.txt cover-run".to_owned(), suite];
    assert_eq!(later(&l, &w), Ok((r.clone(), added)));
    // killed with no suite's log kept: the phase is said unread
    std::fs::remove_file(dir.join("lane-9-1")).unwrap();
    let (_, added) = later(&l, &w).unwrap();
    assert_eq!(
        added,
        ["phase hooks-test unread: it failed and named no red, so this list is not whole"]
    );
}

#[test]
fn a_wait_that_failed_says_its_error() {
    assert_eq!(words(std::io::Error::other("no child")), "no child");
}

#[test]
fn a_pace_that_is_no_finite_number_is_the_default() {
    let t = no_repo("lane-stream-seconds");
    let endless = |_: &str| Some("inf".to_owned());
    let l = Lane {
        env: &endless,
        ..lane(t.path())
    };
    assert!((seconds(&l, KNOB, 5.0) - 5.0).abs() < f64::EPSILON);
}
