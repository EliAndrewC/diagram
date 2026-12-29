// The landing on [`crate::testkit`]'s scratch repositories.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use karo_gate_core::ci::fixtures::{git, plan_files, put, scratch};
use karo_os::tempdir::TempDir;

pub use crate::testkit::*;

// The landing's fixture, its repositories and its stub tools held in memory; one on git itself is [`crate::testkit::fx`].
pub fn fx(tag: &str) -> Fx {
    held(tag)
}

use super::inproc::Inproc;
use super::{Group, Land};

mod bundle;
pub(super) mod fix;
pub(super) mod layout;
mod mixed;
mod snapshot_box;
mod ticked;
mod tickless;
mod unfinished;
mod untick;

// The real clock the landing runs on, every fixture standing [`Stepped`] in its place.
#[test]
fn the_real_clock_reads_the_time_and_sleeps() {
    use super::Clock as _;
    let before = super::RealClock.now();
    super::RealClock.sleep(Duration::from_millis(1));
    assert!(super::RealClock.now() > before);
}

// The stand-in ledger's write dirties [`Answers::ledger_writes`]'s path, as a real write would: so the first-pass tests that set it
// and find no `review-ledger` change would see one were a write asked.
#[test]
fn the_stand_in_ledger_write_dirties_its_path() {
    let dir = TempDir::new("land-fake-ledger-write");
    let at = dir.path().join(".tooling/logs/review-ledger/2026-11.md");
    let answers = Rc::new(Answers::default());
    *answers.ledger_writes.borrow_mut() = Some(at.clone());
    let said = Fake(answers).ledger(&["--write".to_owned()], dir.path());
    assert_eq!(said.code, 0);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), "| a | b |\n");
}

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

// The landing of `T1`, start to end.
fn land(fx: &Fx) -> Result<i32, String> {
    fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1"]),
        NOTE,
    )
}

// The line a landing of `T1` says of its open box.
pub(super) const OWED_T1: &str = "land: T1 not ticked - a landing ticks nothing (486 T07, plan D3): a box ticks inside the hand-in that carries its work, so one handed in before that is owed its tick (make tick F= T= NOTE=)\n";

// A landing ticks nothing: T1's box stays open, said as owed, and no tick commit is made.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_clean_landing_pushes_once_and_ticks_nothing() {
    let fx = fx("land-clean");
    assert_eq!(land(&fx), Ok(0));
    let (out, err) = fx.said();
    has(&out, OWED_T1);
    assert!(out.ends_with("land: T1 landed, nothing ticked\n"), "{out}");
    let open = listed(&fx.root, "specs/open/features/449-x");
    assert_eq!(open, TASKS);
    assert!(!fx
        .root
        .join("specs/open/features/449-x/tasks-done.md")
        .exists());
    assert!(!fx.subjects().contains("ticked (make land)"));
    assert!(err.is_empty(), "{err}");
    let log = fx.log();
    assert!(log.contains("sync-with-main.sh done"));
    assert!(log.contains("stamp --check origin/main"));
    let asked = fx.answers.asked.borrow().join("\n");
    assert!(asked.contains("holding"));
    // the claims rows are re-keyed by the hand-in that moved their unit, never the landing
    assert!(!asked.contains("claims rekey"));
}

#[test]
fn every_cheap_refusal_is_said_together_and_nothing_runs_long() {
    let fx = fx("land-refused");
    // uncommitted work in the tree is refused with the rest
    put(&fx.root, "untracked.txt", "x");
    *fx.answers.holding.borrow_mut() =
        "T9 nine  <- the active task\n  its second line\n".to_owned();
    *fx.answers.ledger.borrow_mut() = "| ? | owed |\n".to_owned();
    fx.answer(&tool("gates/review-gate.sh"), "rc", "1");
    fx.answer(
        &tool("gates/review-gate.sh"),
        "out",
        "a review is owed\npre-existing x\n",
    );
    assert_eq!(land(&fx), Ok(2));
    let err = fx.said().1;
    assert!(err.starts_with("land: refused before anything ran"));
    assert!(err.contains("uncommitted changes in the clone, not this landing's: ?? untracked.txt"));
    assert!(err.contains("held by T9 nine"));
    assert!(err.contains("review passes with no ledger row"));
    // a row's own further lines four spaces deeper than the rows, so the lane reads it as one refusal
    let row = "\n  held by T9 nine  <- the active task\n      its second line - and T1 cannot land";
    assert!(err.contains(row));
    let asked = fx.answers.asked.borrow().join("\n");
    assert!(asked.contains("/.tooling/logs/review-ledger --refuse --landing 449-x --tasks T1"));
    // the landing writes no ledger row: its tasks' rows ride in their hand-ins, and with no `staging` nothing is filed there either
    // (`rows_filed.rs`)
    assert!(!asked.contains("ledger --write"), "{asked}");
    assert!(err.contains("review-gate.sh: a review is owed"));
    assert!(!fx.log().contains("stamp --check"));
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_first_pass_alone_runs_no_gate_and_ticks_nothing() {
    // the lane's gated attempt asks the first pass beside its own `make done`: clean, it ends 0 having run nothing long
    let mut fx = fx("land-first-pass");
    fx.land.first_pass_only = true;
    assert_eq!(land(&fx), Ok(0));
    let (out, err) = fx.said();
    assert!(out.contains("land: the first pass is clean"), "{out}");
    assert!(err.is_empty());
    assert!(!fx.log().contains("stamp --check"));
    assert!(!fx.log().contains("sync-with-main.sh done"));
    assert!(!fx.subjects().contains("ticked (make land)"));
    // ...and refused, its rows said as a landing's are, the same exit
    put(&fx.root, "untracked.txt", "x");
    assert_eq!(land(&fx), Ok(2));
    assert!(fx.said().1.contains("land: refused before anything ran"));
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits.
#[test]
fn a_claims_round_owed_runs_beside_the_gate_and_its_wait_can_stop_the_landing() {
    let fx = fx("land-claims-owed");
    fx.answers.flight.borrow_mut().push("bundle".to_owned());
    fx.answer(&tool("gates/claims-gate.sh"), "rc", "1");
    fx.answer(
        &tool("gates/claims-gate.sh"),
        "out",
        "claims-gate: REFUSED owed (impl-drift) k\n",
    );
    assert_eq!(land(&fx), Ok(2));
    let (out, err) = fx.said();
    assert!(out
        .starts_with("land: the claims round is owed (claims-gate.sh: claims-gate: REFUSED owed"));
    assert!(err.contains("did not finish in 20 min"));
}

#[test]
fn a_red_long_run_stops_before_the_push() {
    let fx = fx("land-red");
    fx.answer(
        &format!("{} stamp --check origin/main", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    fx.answer("make --no-print-directory done", "rc", "2");
    assert_eq!(land(&fx), Ok(1));
    assert!(fx.said().1.contains("land: make done is red"));
    assert!(!fx.log().contains("sync-with-main.sh"));
}

// The gate is told the landing it runs for, so a second red names that landing and its ruling is filed there, not under the feature
// the clone's `.tooling/feature.json` names.
#[test]
fn the_gate_is_told_the_landing_it_runs_for() {
    let fx = fx("land-gate-told");
    fx.answer(
        &format!("{} stamp --check origin/main", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    let seen = fx.root.join(".git/t84-told");
    let told = seen.clone();
    fx.does("make --no-print-directory done", move |cmd| {
        let landing = given(cmd, "KARO_GATE_FEATURE") + "|" + &given(cmd, "KARO_GATE_TASKS");
        std::fs::write(&told, landing).unwrap();
        String::new()
    });
    fx.answer("make --no-print-directory done", "rc", "2");
    assert_eq!(
        fx.land.land(
            &fx.root.join("specs/open/features/449-x"),
            &tasks(&["T1"]),
            NOTE
        ),
        Ok(1)
    );
    assert_eq!(std::fs::read_to_string(&seen).unwrap(), "449-x|T1");
}

// The landing's gate lints only the crates whose own files changed since main (`make static LINT_OWN=`), its make told by the
// environment so the gate's command line stays as the fixtures answer it.
#[test]
fn the_landing_gate_lints_only_its_own_crates() {
    let fx = fx("land-gate-lint-own");
    fx.answer(
        &format!("{} stamp --check origin/main", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    let seen = fx.root.join(".git/t609-lint-own");
    let told = seen.clone();
    fx.does("make --no-print-directory done", move |cmd| {
        std::fs::write(&told, given(cmd, "LINT_OWN")).unwrap();
        String::new()
    });
    fx.answer("make --no-print-directory done", "rc", "2");
    assert_eq!(
        fx.land.land(
            &fx.root.join("specs/open/features/449-x"),
            &tasks(&["T1"]),
            NOTE
        ),
        Ok(1)
    );
    assert_eq!(std::fs::read_to_string(&seen).unwrap(), "origin/main");
}

// A change a tick would refuse, made after the first pass asked everything - T2's closing tick, its report gone - meets no tick:
// the landing ticks nothing, so it lands, both boxes open.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_change_after_the_first_pass_meets_no_tick() {
    let fx = fx("land-tick");
    let root = fx.root.clone();
    after_first_pass(&fx, move || {
        git(&root, &["rm", "-q", "specs/open/features/449-x/report.md"]);
        git(&root, &["commit", "-qm", "the report gone"]);
    });
    let d = fx.root.join("specs/open/features/449-x");
    let rc = fx.land.land(&d, &tasks(&["T1", "T2"]), NOTE);
    let said = fx.said();
    assert_eq!(rc, Ok(0), "{said:?}");
    has(&said.0, "land: T1, T2 not ticked - a landing ticks nothing");
    assert_eq!(listed(&fx.root, "specs/open/features/449-x"), TASKS);
    assert!(!d.join("tasks-done.md").exists());
}

#[test]
fn a_push_that_merged_says_so() {
    let fx = fx("land-push");
    fx.answer(&format!("{} done", tool("sync-with-main.sh")), "rc", "3");
    assert_eq!(land(&fx), Ok(3));
    assert!(fx
        .said()
        .1
        .contains("the pull merged other sessions' edits"));
}

// A failed push lands nothing, and the landing has no commit of its own to revert.
#[test]
fn a_push_that_failed_lands_nothing() {
    let fx = fx("land-push-failed");
    fx.answer(&format!("{} done", tool("sync-with-main.sh")), "rc", "1");
    assert_eq!(land(&fx), Ok(1));
    assert!(fx.said().1.contains(
        "land: the push failed (exit 1) - nothing landed; fix it and run make land again"
    ));
}

#[test]
fn an_engine_landing_starts_the_fresh_block_and_shows_the_work_budget() {
    let fx = fx("land-engine");
    fx.in_delta("map-data/a.py", "x = 1\n");
    fx.answer(
        &format!("{} cohort rust-owed", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    fx.answer(
        &format!("{} cohort counter-only", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    assert_eq!(land(&fx), Ok(0));
    let out = fx.said().0;
    assert!(out.contains("land: the cohort's fresh block started after the push"));
    assert!(out.contains("work budget: its standing"));
    // the fresh block's `make cohort`, started in the background, logs into the test's directory, so it must have run before that
    // goes
    let ran = (0..10_000).any(|_| {
        std::thread::sleep(Duration::from_millis(1));
        fx.log().contains("make --no-print-directory cohort N=0")
    });
    assert!(ran, "the fresh block never ran");
}

// The landing after [`an_engine_landing_starts_the_fresh_block_and_shows_the_work_budget`]'s, a test of its own: the two landings
// together run past the tenth of a second a test may take.
#[test]
fn a_work_budget_that_cannot_be_read_fails_the_landing_after_its_push() {
    let fx = fx_engine_with_budget("land-engine-budget", "{}");
    *fx.answers.budget_fails.borrow_mut() = true;
    assert_eq!(land(&fx).err().as_deref(), Some("no JSON"));
}

pub(super) fn fx_engine_with_budget(tag: &str, run: &str) -> Fx {
    let fx = fx(tag);
    fx.in_delta("map-data/a.py", "x = 1\n");
    put(
        &fx.root,
        "docs/generated/work-budget.md",
        "| stage | status |\n|---|---|\n",
    );
    put(&fx.root, ".tooling/logs/work-budget/1.json", run);
    put(&fx.root, ".tooling/logs/work-budget/2.json", run);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "budget"]);
    fx.answer(
        &format!("{} cohort rust-owed", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    fx.answer(
        &format!("{} cohort port", tool("gates/karo-gate.sh")),
        "out",
        "rust-only\n",
    );
    fx
}

#[test]
fn the_fresh_block_follows_only_an_engine_landing_that_adds_more_than_counters() {
    let fx = fx("land-fresh");
    assert_eq!(fx.land.fresh_block_after(false, false), Ok(String::new()));
    assert!(fx
        .land
        .fresh_block_after(true, true)
        .unwrap()
        .contains("counter-only"));
    fx.answer(
        &format!("{} cohort port", tool("gates/karo-gate.sh")),
        "out",
        "rust-only\n",
    );
    assert_eq!(fx.land.fresh_block_after(true, false), Ok(String::new()));
    assert!(fx.land.counter_only().unwrap());
    fx.answer(
        &format!("{} cohort counter-only", tool("gates/karo-gate.sh")),
        "rc",
        "1",
    );
    assert!(!fx.land.counter_only().unwrap());
    // a git directory the log cannot be opened in
    let mut broken = fx;
    broken.land.root = broken.land.root.at(broken.dir.join("no-such"));
    assert!(broken.land.start_fresh_block().is_err());
}

#[test]
fn the_helpers_read_as_the_python_did() {
    assert_eq!(super::head("abcdef", 3), "abc");
    assert_eq!(super::rel_of(Path::new("/a"), Path::new("/a/b/c")), "b/c");
    assert_eq!(super::name_of(Path::new("/")), "");
    assert!(super::decode(&[0xff]).is_err());
    assert!(super::spawn_error("p", &std::io::Error::other("x")).contains("'p'"));
    let blank = karo_text::env::Rooted::with(".", &[("LAND_BOXES", "  ")]);
    assert!(!super::set(&blank, "LAND_BOXES"));
    let dir = scratch("land-read");
    put(&dir, "a.txt", "a\r\nb\rc");
    assert_eq!(super::py_read(&dir.join("a.txt")).unwrap(), "a\nb\nc");
    std::fs::write(dir.join("b.txt"), [0xff]).unwrap();
    assert!(super::py_read(&dir.join("b.txt")).is_err());
    assert!(super::py_read(&dir.join("none")).is_err());
}

#[test]
fn main_refuses_what_land_py_refused_before_it_landed() {
    let fx = fx("land-main");
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        super::main(
            &args(&["449"]),
            &fx.root,
            NOTE,
            &scripts,
            &nothing,
            &karo_text::env::Rooted::with(".", &[])
        ),
        Ok(2)
    );
    assert_eq!(
        super::main(
            &args(&["449", " "]),
            &fx.root,
            NOTE,
            &scripts,
            &nothing,
            &karo_text::env::Rooted::with(".", &[])
        ),
        Ok(2)
    );
    assert_eq!(
        super::main(
            &args(&["449", "T1"]),
            &fx.root,
            "  ",
            &scripts,
            &nothing,
            &karo_text::env::Rooted::with(".", &[])
        ),
        Ok(2)
    );
    assert_eq!(
        super::main(
            &args(&["7", "T1"]),
            &fx.root,
            NOTE,
            &scripts,
            &nothing,
            &karo_text::env::Rooted::with(".", &[])
        ),
        Ok(2)
    );
    // a landing from main, in the lane's tree, whose tasks.md cannot be read: the first pass raises before any tool runs
    super::route::tests::adopt(&fx.root, &fx.root);
    std::fs::write(fx.root.join("specs/open/features/449-x/tasks.md"), [0xff]).unwrap();
    assert!(super::main(
        &args(&["449", "T1"]),
        &fx.root,
        NOTE,
        &scripts,
        &nothing,
        &karo_text::env::Rooted::with(".", &[])
    )
    .is_err());
}

#[test]
fn the_command_line_records_its_run_and_reports_a_raise() {
    let fx = fx("land-cli");
    assert_eq!(super::reply(3).code, 3);
    let r = super::raised("why");
    assert_eq!((r.code, r.stderr.ends_with("why\n")), (1, true));
    super::record(&fx.root, 0);
    super::record(&fx.root, 2);
    super::record(&fx.dir, 0);
    let usage = std::fs::read_to_string(fx.root.join(".git/tool-usage.jsonl")).unwrap();
    assert!(usage.contains("\"passed\"") && usage.contains("\"refused\""));
    assert_eq!(super::cli(&["only-one".to_owned()], &fx.root).code, 2);
    // `--stop` with no landing running in the tree
    assert_eq!(super::cli(&["--stop".to_owned()], &fx.root).code, 0);
    assert_eq!(super::finish(Err("why".to_owned()), &fx.root).code, 1);
    assert_eq!(super::finish(Ok(0), &fx.root).code, 0);
    assert!(super::scripts_of(&fx.root).ends_with("scripts"));
    super::print_line("a landing's line");
    assert_eq!(super::io(std::io::Error::other("gone")), "gone");
}

// A TERM catch the tests never install.
pub(super) fn nothing() {}

#[test]
fn a_landing_with_nothing_captured_prints_its_lines() {
    let fx = fx("land-print");
    let mut land = Land::new_in(
        &karo_text::env::Rooted::with(fx.root.clone(), &[]),
        &fx.dir.join("tree/scripts"),
    );
    land.said = None;
    land.say("a line on stdout");
    land.warn("a line on stderr");
    land.pass_through(&crate::Reply {
        stdout: "a tick's stdout\n".to_owned(),
        stderr: "a tick's stderr\n".to_owned(),
        code: 0,
    });
    assert!(land.said.is_none());
}

#[test]
fn a_command_that_cannot_start_or_speaks_no_text_is_a_raise() {
    let fx = fx("land-run");
    assert!(fx.land.run(&["/no/such/tool"], &[]).is_err());
    assert!(fx.land.loud(&["/no/such/tool"], &[]).is_err());
    assert!(fx.land.run(&["printf", "\\377"], &[]).is_err());
    assert_eq!(fx.land.run(&["sh", "-c", "kill -9 $$"], &[]).unwrap().0, -9);
    assert_eq!(fx.land.dirty().unwrap(), "");
}

// The process's landing reads the process's environment, its root as given; every other test reads its own.
#[test]
fn the_process_landing_keeps_its_root() {
    let land = Land::new(Path::new("/r"), Path::new("/r/scripts"));
    assert_eq!(land.root.path(), Path::new("/r"));
}

// The census's entries holding `needle`.
fn census_holding(needle: &str) -> usize {
    let dir = quiet_census();
    let entries = std::fs::read_dir(dir).unwrap().flatten();
    entries
        .filter(|e| {
            std::fs::read_to_string(e.path())
                .unwrap_or_default()
                .contains(needle)
        })
        .count()
}

// A landing's escapes are its root's environment, never the process's - a test's own map, so a session's exported `PLAN_REVIEW_OK`,
// `ARBITER_OK` or `BOXES=1` reaches no test - and its tick checks' firings go to the census, never `~/.claude/guard-log`.
#[test]
fn a_landing_reads_its_own_escapes_and_logs_to_the_census() {
    let mut fx = fx("land-own-escapes");
    let d = fx.root.join("specs/open/features/449-x");
    // T1's own section written since the review: the tick asks it and no block outside it
    plan_files(&d, "# Plan\n\nThe fixture's plan, reviewed CLEAR.\n\n## T1 one\n\nT1's own section, written since its review.\n");
    let pass = |fx: &Fx| {
        fx.land
            .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &super::Pass::Landing, None)
            .unwrap()
            .join("\n")
    };
    // the first pass asks the tick's checks of a hand landing, the one place a landing asks them
    let refused = pass(&fx);
    has(&refused, "plan decisions have no current CLEAR review");
    // read before this test names the census itself: the fixture's own build set it, or the check wrote the live log
    let logged = karo_os::log::dir();
    let census = quiet_census();
    assert_eq!(logged, census);
    let why = "a test's own escape, 451 T94 pin";
    fx.land.root = karo_text::env::Rooted::with(fx.root.clone(), &[("PLAN_REVIEW_OK", why)]);
    let passed = pass(&fx);
    assert!(!passed.contains("no current CLEAR review"), "{passed}");
    let escaped = census_holding(why);
    assert_eq!(escaped, 1);
    let named = [("LAND_BOXES", "1"), ("ARBITER_OK", "a test's own")];
    let own = Land::new_in(
        &karo_text::env::Rooted::with(fx.root.clone(), &named),
        Path::new("/s"),
    );
    let none = Land::new_in(
        &karo_text::env::Rooted::with(fx.root.clone(), &[]),
        Path::new("/s"),
    );
    let read = (own.boxes, own.arbiter_ok, none.boxes, none.arbiter_ok);
    assert_eq!(read, (true, true, false, false));
}

// Catches a landing on the tree's own tools that still passes on the hand-in's tool pins: each pin is taken out of what it runs.
#[test]
fn a_landing_on_its_own_tools_inherits_no_tool_pin() {
    let t = karo_os::tempdir::TempDir::new("land-own-tools");
    let land = crate::Land::own_tools(t.path());
    assert_eq!(
        std::path::PathBuf::from(land.gate()),
        t.path().join("scripts/gates/karo-gate.sh")
    );
    let c = land.command(&["true"]);
    let removed: Vec<_> = c
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_owned())
        .collect();
    let kept: Vec<_> = crate::TOOL_PINS
        .iter()
        .filter(|p| !removed.iter().any(|k| k == *p))
        .collect();
    assert!(kept.is_empty(), "{kept:?}");
}

// While a landing waits on a command it runs, its own freed memory has been given back to the system.
#[test]
fn a_landing_waits_with_freed_memory_given_back() {
    let fx = fx("land-freed");
    assert!(karo_gate_core::given_back(|script| {
        fx.land.run(&["sh", "-c", script], &[]).unwrap().1
    }));
}

// A map moved out of the pool is an engine delta, its old path named beside its new one.
#[test]
fn a_map_moved_out_of_the_pool_is_an_engine_delta() {
    let fx = fx("long-moved");
    fx.in_delta("pool/a.json", "{\"a\": 1}\n");
    git(&fx.root, &["push", "-q", "origin", "HEAD:main"]);
    std::fs::remove_file(fx.root.join("pool/a.json")).unwrap();
    fx.in_delta("docs/a.json", "{\"a\": 1}\n");
    assert_eq!(
        fx.land.delta_names().unwrap(),
        ["docs/a.json", "pool/a.json"]
    );
    assert_eq!(fx.land.engine_delta(), Ok(true));
}

// Catches a landing that takes the project's failed program for "no engine code changed", and one that, run again once the program is
// mended, leaves out a commit of the several it was given.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_landing_the_project_s_program_stopped_pushes_nothing_and_lands_whole_when_run_again() {
    let fx = fx("land-engine-asked-again");
    fx.in_delta("docs/a.md", "a\n");
    fx.in_delta("docs/b.md", "b\n");
    let pushed = || fx.log().contains("sync-with-main.sh done");
    *fx.answers.engine_fails.borrow_mut() = true;
    assert_eq!(land(&fx).err().as_deref(), Some("no such file"));
    assert!(!pushed());
    *fx.answers.engine_fails.borrow_mut() = false;
    assert_eq!(land(&fx), Ok(0));
    assert!(pushed());
    let given = fx.land.delta_names().unwrap();
    assert!(["docs/a.md", "docs/b.md"]
        .iter()
        .all(|f| given.contains(&(*f).to_owned())));
}
