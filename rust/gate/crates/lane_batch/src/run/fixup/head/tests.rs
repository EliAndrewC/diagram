// The head start's actor where there is no repository to act on: nothing made, nothing taken, no line written. Its decisions are
// tested in `step/tests.rs`; the commit, its ref and the side tree end to end (`lane_snapshot/src/run/tests/e2e/stream.rs`).

use l7r_gate_core::ci::fixtures::{git, put, repo};
use l7r_os::tempdir::TempDir;
use serde_json::json;

use super::super::tests::{entry, lane, of as lines, strings};
use super::*;
use crate::log::BatchState;

#[test]
fn no_red_crate_or_no_side_tree_makes_no_head_start() {
    let t = TempDir::new("lane-head-none");
    let l = lane(t.path());
    let none = Ok(Head::Words(String::new()));
    let on = |lint: &Lint| {
        let at = t.path().join("land");
        (
            start(&l, ("lane-9", "r1"), (&at, &Lint::default()), "/a/x", true),
            beside(&l, ("lane-9", "r1"), (&at, lint), "/a/x", true),
        )
    };
    let red = Lint {
        crates: strings(&["lib"]),
        ..Lint::default()
    };
    assert_eq!(on(&Lint::default()), (none.clone(), none.clone()));
    assert_eq!(on(&red), (none.clone(), none));
    assert!(log::read(t.path()).is_empty());
}

// Batch lane-9 awaiting its fix-up, as its log under `common` has it.
fn batch() -> log::Batch {
    log::Batch {
        id: "lane-9".to_owned(),
        changes: Vec::new(),
        lines: Vec::new(),
        state: BatchState::Fixing,
    }
}

#[test]
fn a_held_head_start_is_the_batch_s_turn_while_its_gate_runs_and_none_where_its_ref_cannot_move() {
    let t = TempDir::new("lane-head-held");
    let l = lane(t.path());
    assert_eq!(held(&l, &batch()), Ok(false));
    let r = entry(t.path(), &["x lint"]);
    let at = "/a/lane-9.beside-1.log";
    let early = json!({"batch": "lane-9", "repair": r, "early": true, "attempt": at});
    l.append(super::super::KIND, &early).unwrap();
    let kept = json!({"batch": "lane-9", "repair": r, "held": true, "units": ["x lint"], "commit": "c1", "base": "b0"});
    l.append(EVENT, &kept).unwrap();
    assert_eq!(held(&l, &batch()), Ok(true));
    let end = json!({"batch": "lane-9", "attempt": at});
    l.append("beside", &end).unwrap();
    assert_eq!(held(&l, &batch()), Ok(false));
    assert_eq!(lines(t.path(), EVENT).len(), 1);
}

fn desc() -> Desc {
    Desc {
        batch: "lane-9".to_owned(),
        repair: "r1".to_owned(),
        dirty: false,
        base: "b0".to_owned(),
        lint: Lint {
            crates: strings(&["lib"]),
            ..Lint::default()
        },
        cap: CAP,
        free: true,
        take: true,
    }
}

#[test]
fn a_head_start_made_comes_to_its_end() {
    let d = desc();
    let made = |end: End| step::Made {
        commit: "c0ffee".to_owned(),
        failed: Vec::new(),
        end,
    };
    let pick = made(End::Pick);
    assert_eq!(came(&d, &pick), Head::Words(step::words(&d, &pick)));
    assert_eq!(came(&d, &made(End::Taken)), Head::Taken);
    assert_eq!(came(&d, &made(End::Held)), Head::Held);
}

#[test]
fn the_cap_is_the_environment_s_where_it_is_a_count() {
    let t = TempDir::new("lane-head-cap");
    let with = |value: Option<&'static str>| {
        let env = move |_: &str| value.map(str::to_owned);
        let l = Lane {
            env: &env,
            ..lane(t.path())
        };
        cap(&l)
    };
    assert_eq!(
        (with(Some("3")), with(Some("x")), with(None)),
        (3, CAP, CAP)
    );
}

// A take whose ref cannot move took nothing: the head start stays the builder's first pick.
#[test]
fn a_take_where_the_ref_cannot_move_is_not_taken() {
    let t = TempDir::new("lane-head-take");
    let l = lane(t.path());
    let d = desc();
    let mut making = Making {
        l: &l,
        desc: &d,
        tree: t.path(),
        log: String::new(),
        said: String::new(),
    };
    let took = making.act(Do::Take("c0ffee".to_owned()));
    assert_eq!(took, Outcome::Took(false));
}

// Its builder is told to pick the commit from its ref: one the ref would not take is no head start, and one it took is there.
#[test]
fn a_head_start_its_ref_would_not_keep_is_none() {
    let t = repo("lane-head-unkept");
    let common = t.path().join(".git");
    let l = lane(&common);
    let d = Desc {
        base: git(t.path(), &["rev-parse", "HEAD"]),
        ..desc()
    };
    let name = format!("{KEPT}lane-9");
    let lock = common.join(format!("{name}.lock"));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let commit = || {
        put(t.path(), "map-data/m.py", "x = 2\n");
        let mut making = Making {
            l: &l,
            desc: &d,
            tree: t.path(),
            log: String::new(),
            said: String::new(),
        };
        making.act(Do::Commit("the lint".to_owned()))
    };
    assert_eq!(commit(), Outcome::Committed(None));
    std::fs::remove_file(&lock).unwrap();
    let made = commit();
    let at = git(t.path(), &["rev-parse", &name]);
    assert_eq!(made, Outcome::Committed(Some(at)));
}
