//! THE WAKES OUTSIDE THE LANE'S LOG (470 T114): 2026-12-04 13:24Z to 12-05 00:43Z the tooling run stalled 11 hours - every handout
//! refused (develop lacked take-main repair r213's merge), the coordinator stopped with `POOL_IDLE_OK`, no builder running, and its
//! one `make lane-wait` woke on nothing: develop moving, lane-163/164/165 landing (informational lines) and owed #158 coming due
//! reached the session only at its next prompt. These tests run that sequence on a scratch common directory and the wait's own clock.

use std::cell::{Cell, RefCell};
use std::path::Path;

use l7r_shared::base_refused;
use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::owed_due;
use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{line, tick, HOLD_S};

const DEVELOP_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const DEVELOP_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const MAIN: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// `develop` at `sha` under `common`, as a loose ref.
fn develop(common: &Path, sha: &str) {
    let at = common.join(base_refused::DEVELOP);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, format!("{sha}\n")).unwrap();
}

/// The 13:24Z state: develop at A, main at M, the handout's merge refused over that pair; the lane's landed lines (`info`) past the
/// mark; the owed list's rows as given.
fn refused_at_a(common: &Path, owed: &[serde_json::Value]) {
    develop(common, DEVELOP_A);
    let main = common.join(base_refused::MAIN);
    std::fs::create_dir_all(main.parent().unwrap()).unwrap();
    std::fs::write(main, format!("{MAIN}\n")).unwrap();
    base_refused::record(common, DEVELOP_A, MAIN, "CONFLICT (content): Makefile").unwrap();
    for b in ["lane-163", "lane-164", "lane-165"] {
        let said = format!("lane: batch {b} landed - 468 T1 (1 change(s), 1 run(s), 3.0 minutes)");
        line(
            common,
            "owed",
            &json!({"batch": b, "info": true, "line": said}),
        );
    }
    let rows: Vec<String> = owed.iter().map(ToString::to_string).collect();
    std::fs::write(common.join(owed_due::FILE), rows.join("\n") + "\n").unwrap();
}

/// A wait on `common` whose clock starts at 1000 s and moves 5 s a sleep, the runner dead and the lane quiet, the pool idle as
/// `idle` says, `at_sleep` run at each sleep; the lines it returned and the sleeps it took.
fn run(common: &Path, idle: &dyn Fn() -> bool, at_sleep: &dyn Fn(usize)) -> (Vec<String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = || false;
    let w = Wait {
        common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: Some(idle),
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    (wait(&w).unwrap(), sleeps.get())
}

fn item(note: &str, when: &str) -> serde_json::Value {
    json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": when, "state": "open", "reminded": 0})
}

/// RED FIRST, the incident's first wake: the pool idle over a refused base wakes nothing; develop moved by the correctness tier, the
/// refusal no longer stands, and the wait returns at once, naming the handout and the landed lines it held.
#[test]
fn develop_moving_past_a_refused_base_wakes_the_wait_with_the_pool_idle() {
    let t = TempDir::new("lane-wake-base-moved");
    let c = t.path();
    refused_at_a(c, &[item("#158's check", "2026-12-05T10:00")]);
    let asked = Cell::new(0);
    let idle = || {
        asked.set(asked.get() + 1);
        true
    };
    let (lines, sleeps) = run(c, &idle, &|n| {
        if n == 20 {
            develop(c, DEVELOP_B);
        }
    });
    assert_eq!(sleeps, 20, "{lines:?}");
    assert_eq!(asked.get(), 1, "the pool asked only at the refusal's end");
    assert!(
        lines[0].starts_with("lane: meanwhile, owing nothing: batch lane-163 landed"),
        "{lines:?}"
    );
    assert!(
        lines[1].contains("develop moved to bbbbbbbbbb") && lines[1].contains("make builder-next"),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 2);
}

/// RED FIRST, the incident's second wake: owed #158 coming due wakes the wait, with nothing else owed; an item due when the wait
/// started (the session saw it, and the Stop rule names it hourly) and one dated later do not.
#[test]
fn an_owed_item_coming_due_wakes_the_wait_once() {
    let t = TempDir::new("lane-wake-owed-due");
    let c = t.path();
    // 1000 s is 00:16:40; the second item is due at 00:20, the 40th sleep (1200 s)
    let rows = [
        item("already due", "1970-01-01T00:10"),
        item("#158 the trial's check", "1970-01-01T00:20"),
        item("later", "1970-01-02T00:00"),
        item("an event", "when T12 lands"),
    ];
    refused_at_a(c, &rows);
    // the pool never idle: the refusal's end (develop moved) wakes nothing
    let (lines, sleeps) = run(c, &|| false, &|n| {
        if n == 3 {
            develop(c, DEVELOP_B);
        }
    });
    assert_eq!(sleeps, 40, "{lines:?}");
    assert_eq!(
        lines.last().unwrap(),
        "owed: #2 #158 the trial's check (when: 1970-01-01T00:20) is due - make owed lists it, make owed-done ID=2 closes it"
    );
    assert_eq!(lines.len(), 2, "{lines:?}");
}

/// A refusal already stale when the wait started (develop moved before it) wakes nothing: the session's next Stop is the pool-idle
/// guard's, and a stale record must not wake every wait armed after it. Ended by an owed item, so the test does not spin.
#[test]
fn a_refusal_stale_before_the_wait_wakes_nothing() {
    let t = TempDir::new("lane-wake-stale");
    let c = t.path();
    refused_at_a(c, &[item("ends it", "1970-01-01T00:17")]);
    develop(c, DEVELOP_B);
    let said = RefCell::new(0);
    let (lines, _) = run(
        c,
        &|| {
            *said.borrow_mut() += 1;
            true
        },
        &|_| {},
    );
    assert_eq!(*said.borrow(), 0);
    assert!(
        lines.last().unwrap().starts_with("owed: #1 ends it"),
        "{lines:?}"
    );
}

/// RED FIRST (the tier review's f226 of lane-169): a lane landing moves `origin/main` while `develop` still lacks the merge - the
/// file that stopped the handout still conflicts, so the wait records the refusal over the new pair and wakes nothing; main then
/// moving to a tip that holds develop's side merges cleanly, and the wait wakes once.
#[test]
fn a_landing_moving_main_over_a_refusal_that_still_stands_wakes_nothing() {
    use super::super::pair::tests::{commit, git, repo};
    let t = TempDir::new("lane-wake-landing");
    let (repo, base) = repo(&t);
    let c = repo.join(".git");
    let dev = commit(&repo, Some(&base), &[("Makefile", "develop\n")]);
    let main = commit(&repo, Some(&base), &[("Makefile", "main\n")]);
    let landed = commit(&repo, Some(&main), &[("other", "landing\n")]);
    git(&repo, &["update-ref", base_refused::DEVELOP, &dev]);
    git(&repo, &["update-ref", base_refused::MAIN, &main]);
    let said = "merge-main: origin/main NOT merged onto develop - the merge stops in Makefile (a file the carry has no rule for) - aborted, the tree back at develop\n";
    base_refused::record(&c, &dev, &main, said).unwrap();
    // main's next tip holds develop's side: a merge of develop onto the landing, its Makefile resolved
    git(&repo, &["checkout", "-q", "--detach", &landed]);
    git(&repo, &["merge", "-q", "--no-commit", "-s", "ours", &dev]);
    git(&repo, &["commit", "-q", "-m", "develop taken"]);
    let holds = git(&repo, &["rev-parse", "HEAD"]);
    let asked = Cell::new(0);
    let idle = || {
        asked.set(asked.get() + 1);
        true
    };
    let (lines, sleeps) = run(&c, &idle, &|n| {
        if n == 3 {
            git(&repo, &["update-ref", base_refused::MAIN, &landed]);
        }
        if n == 6 {
            git(&repo, &["update-ref", base_refused::MAIN, &holds]);
        }
    });
    assert_eq!(sleeps, 6, "{lines:?}");
    assert_eq!(asked.get(), 1, "the pool asked only once the pair merged");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let (was, now) = (
        format!("origin/main {}", &landed[..10]),
        format!("origin/main moved to {}", &holds[..10]),
    );
    assert!(lines[0].contains(&was) && lines[0].contains(&now));
    // the landing's pair was recorded as still refused, so the pool-idle Stop stayed quiet meanwhile
    let kept = std::fs::read_to_string(base_refused::path(&c)).unwrap();
    assert!(kept.contains(&landed) && kept.contains("checked again by make lane-wait"));
}

/// The tier review's f225 of lane-169: the wait's "pool idle" reads the coordinator's tree the registry names, as the pool-idle
/// Stop does, not the common directory's parent (the main checkout, whose tasks lag the coordinator's filings).
#[test]
fn the_pool_idle_reads_the_coordinator_s_tree() {
    use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
    let t = TempDir::new("lane-wake-pool-tree");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(super::super::pool_tree(&common), t.path().join("repo"));
    let coordinator = t.path().join("repo").join(".worktrees").join(COORDINATOR);
    std::fs::create_dir_all(&coordinator).unwrap();
    let entry = Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: "2026-12-04T00:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(super::super::pool_tree(&common), coordinator);
    // a tree with no queue and no pick is not idle
    assert!(!super::super::pool_idle(&common)());
}

// 468 T184: a pick offered with no builder in flight, no refusal standing
mod offer;
// 468 T275: a lane drained while the wait runs
mod drained;
