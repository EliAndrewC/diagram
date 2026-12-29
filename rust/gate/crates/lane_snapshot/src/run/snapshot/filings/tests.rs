// The filings step's road on descriptions, and its lines on a bare directory, where every git call fails and what is then written
// is the case.

use karo_os::tempdir::TempDir;

use super::*;
use crate::run::bare::{bare, lane, lane_at, of};
use crate::tier::TIER;

const D: &str = "0123456789abcdef";

// A `develop` two filings ahead of a main it holds, its tip moved to by the tier.
fn ready() -> Desc {
    Desc {
        ahead: 2,
        holds: true,
        said: false,
        own: false,
        ran: true,
    }
}

#[test]
fn a_develop_of_filings_the_tier_ran_is_pushed_and_one_not_ahead_or_behind_main_left() {
    assert_eq!(road(&ready()), Road::Push);
    let level = Desc {
        ahead: 0,
        ..ready()
    };
    // main moved by another route since `staging` took it
    let behind = Desc {
        holds: false,
        own: true,
        said: true,
        ..ready()
    };
    assert_eq!(road(&level), Road::Nothing);
    assert_eq!(road(&behind), Road::Nothing);
}

#[test]
fn a_tip_said_held_or_no_tier_run_moved_to_is_held_and_one_with_code_of_its_own_goes_alone() {
    let said = Desc {
        said: true,
        own: true,
        ..ready()
    };
    let unchecked = Desc {
        ran: false,
        ..ready()
    };
    let code = Desc {
        own: true,
        ran: false,
        ..ready()
    };
    assert_eq!(road(&said), Road::Held);
    assert_eq!(road(&unchecked), Road::Held);
    assert_eq!(road(&code), Road::Alone);
}

#[test]
fn a_tip_is_said_held_until_the_bound_has_passed_and_a_line_with_no_time_once_again() {
    let line = |d: &str, at: Value| json!({"event": "owed", "why": HELD, "snapshot": d, "at": at});
    let lane = [line(D, json!(1000.0))];
    assert!(said(&lane, D, 1000.0 + HOLD_WAIT_S - 1.0));
    assert!(!said(&lane, D, 1000.0 + HOLD_WAIT_S));
    assert!(!said(&lane, "f00", 1000.0));
    assert!(!said(&[line(D, Value::Null)], D, 5000.0));
    let mut other = line(D, json!(1000.0));
    other["why"] = json!("unbuilt");
    assert!(!said(&[other], D, 1000.0));
}

// The tier ran the tip itself green, or a bisection's prefix it then moved to; never a snapshot or a prefix merged with a filing
// made during its run.
#[test]
fn the_tier_ran_a_tip_only_where_its_move_names_it_as_what_it_ran() {
    let line = |v: Value| {
        let mut m = json!({"tier": TIER, "event": "moved"});
        m.as_object_mut()
            .unwrap()
            .extend(v.as_object().unwrap().clone());
        m
    };
    let is = |v: Value| ran(&[line(v)], D);
    assert!(!ran(&[], D));
    assert!(is(json!({"snapshot": D})));
    assert!(is(json!({"snapshot": D, "to": D})));
    assert!(!is(json!({"snapshot": "a", "to": D})));
    assert!(!is(json!({"snapshot": "a"})));
    assert!(is(json!({"snapshot": "a", "prefix": 1, "ran": D, "to": D})));
    assert!(!is(
        json!({"snapshot": D, "prefix": 1, "ran": "b", "to": D})
    ));
    assert!(!ran(
        &[json!({"tier": TIER, "event": "red", "snapshot": D})],
        D
    ));
    // another tier's move of the same tip
    assert!(!is(json!({"tier": "landing", "snapshot": D})));
}

#[test]
fn a_step_over_a_develop_nothing_is_ahead_of_writes_nothing_and_a_held_one_holds_the_clock() {
    let dir = TempDir::new("lane-filings-level");
    let l = lane(dir.path());
    assert_eq!(step(&l, D, &[], true), Ok(false));
    let held = Desc {
        ran: false,
        ..ready()
    };
    assert_eq!(act(&l, D, &[], true, (&held, &[], &[])), Ok(true));
    assert!(crate::log::read(dir.path()).is_empty());
}

// The push refused (here for want of a repository): the batch ends and the tip is held, so no poll pushes it again under the bound.
#[test]
fn a_filings_push_that_fails_ends_its_batch_and_holds_the_tip() {
    let dir = TempDir::new("lane-filings-push");
    let now = || 1000.0;
    let l = lane_at(dir.path(), &now);
    assert_eq!(act(&l, D, &[], true, (&ready(), &[], &[])), Ok(true));
    let lane = crate::log::read(dir.path());
    let b = crate::log::batches(&lane).pop().unwrap();
    assert!(!b.open() && b.changes.is_empty());
    assert_eq!(
        (&b.lines[0]["mode"], &b.lines[0][FILINGS]),
        (&json!(MODE), &json!(2))
    );
    assert_eq!(of(dir.path(), "push")[0]["failed"], true);
    assert!(of(dir.path(), "landed")[0]["why"].is_string());
    // no gate: no `run` line
    assert!(of(dir.path(), "run").is_empty());
    let owed = of(dir.path(), "owed");
    assert_eq!(owed.len(), 1);
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line.contains("was refused or failed"), "{line}");
    assert_eq!(owed[0]["batch"], b.id.as_str());
    assert!(said(&lane, D, 1000.0));
}

// Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
#[test]
fn a_filings_batch_pushed_ends_owing_the_session_nothing_its_mirror_s_refresh_said() {
    for (mirror, went) in [(Ok(()), true), (Err("no script".to_owned()), false)] {
        let dir = TempDir::new("lane-filings-landed");
        let l = lane(dir.path());
        ended(&l, D, "lane-1", 2, Ok(mirror)).unwrap();
        let landed = &of(dir.path(), "landed")[0];
        assert_eq!(
            (&landed["mirror"], &landed[FILINGS]),
            (&json!(went), &json!(2))
        );
        assert_eq!(landed["mirror_why"].is_null(), went);
        let owed = &of(dir.path(), "owed")[0];
        assert!(owed["line"]
            .as_str()
            .unwrap()
            .contains("2 filing commit(s)"));
        assert_eq!(owed["info"], true);
    }
}

// An engine file `develop` moves out of the engine is an engine path it changes.
#[test]
fn an_engine_file_moved_out_of_the_engine_is_named() {
    let dir = karo_os::tempdir::TempDir::new("filings-moved");
    let git = |args: &[&str]| {
        let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
        assert!(said.ok(), "{args:?}: {}", said.err);
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(dir.join("rust")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("rust/a.rs"), "fn f() {}\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&["mv", "rust/a.rs", "docs/a.rs"]);
    git(&["commit", "-qm", "moved"]);
    assert_eq!(super::engine(&dir, "HEAD"), ["rust/a.rs"]);
}

#[test]
fn a_hold_names_the_batch_that_ended_on_the_tip_only_where_one_did() {
    let b = bare("lane-filings-hold");
    let l = b.lane();
    hold(&l, D, None, "no run").unwrap();
    hold(&l, D, Some("lane-1"), "no run").unwrap();
    let lines = b.lines();
    assert!(lines[0].get("batch").is_none());
    assert_eq!(lines[1]["batch"], "lane-1");
    assert!(said(&lines, D, 1000.0));
}

// Catches a batch of filings formed and pushed by a runner that is no longer its tree's build.
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_batch_of_filings() {
    let b = bare("lane-filings-moved");
    assert_eq!(form(&b.lane(), D, ("lane-1", 1), true), Ok(false));
    assert!(b.lines().is_empty());
}
