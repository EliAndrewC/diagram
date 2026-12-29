// The seam's own programs, started for real: what `git` and `date` are asked, and what is read from their answers, is this module's
// to get right, and no value handed in can show it. The two repositories below tell the same story, one in `git` and one in
// [`Told`], so that every other test of the line and of `make lane` stands on answers that a real repository gives.

use std::path::Path;
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, repo as real, scratch};

use super::{checkout, commit, dated, merge, point, repo, tip, Told};
use crate::asks::{Asks, Programs};

// `main` with a side branch merged into `staging`, `develop` two commits behind it, and one hand-in carried to `main` under another
// sha. Answered: the hand-in, the side branch's commit and `develop`'s tip.
fn in_git(root: &Path) -> [String; 3] {
    let run = |args: &[&str]| git(root, args);
    let commit = |subject: &str| {
        run(&["commit", "-q", "--allow-empty", "-m", subject]);
        run(&["rev-parse", "HEAD"])
    };
    run(&["checkout", "-qb", "side"]);
    let hand_in = commit("461 T1: carried");
    let side = commit("461 T2: on the side");
    run(&["checkout", "-q", "main"]);
    // a commit of its own first, so that the carried one gets another sha
    commit("another");
    run(&["cherry-pick", "--allow-empty", &hand_in]);
    run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    run(&["checkout", "-qb", "staging"]);
    let develop = commit("461 T3: on develop");
    run(&["update-ref", "refs/heads/develop", &develop]);
    run(&["merge", "-q", "--no-ff", "-m", "take the side", "side"]);
    commit("461 T4: staged");
    run(&["update-ref", "refs/karo/done/461-T1", &hand_in]);
    [hand_in, side, develop]
}

fn in_told(root: &Path) -> [String; 3] {
    checkout(root, "side");
    let hand_in = commit(root, "461 T1: carried");
    let side = commit(root, "461 T2: on the side");
    checkout(root, "main");
    commit(root, "another");
    commit(root, "461 T1: carried");
    point(root, "refs/remotes/origin/main", "HEAD");
    checkout(root, "staging");
    let develop = commit(root, "461 T3: on develop");
    point(root, "refs/heads/develop", &develop);
    merge(root, "side", "take the side");
    commit(root, "461 T4: staged");
    point(root, "refs/karo/done/461-T1", &hand_in);
    assert_eq!(tip(root, "develop"), develop);
    [hand_in, side, develop]
}

// What `asks` answers over either repository, each sha said by its place among `known`.
fn answers(asks: &dyn Asks, known: &[String; 3]) -> Vec<String> {
    let name = |sha: &String| known.iter().position(|k| k == sha);
    let refs = asks.refs(&["refs/karo/done/", "refs/heads/develop", "refs/heads/gone"]);
    let refs: Vec<_> = refs.iter().map(|(r, sha)| (r, name(sha))).collect();
    let mut asked = known.to_vec();
    asked.push("f".repeat(40));
    let held = |rev: &str| {
        let (held, subjects) = asks.held(rev, &asked);
        let held: std::collections::BTreeSet<_> = held.iter().map(name).collect();
        let subjects: std::collections::BTreeMap<_, _> =
            subjects.iter().map(|(sha, s)| (name(sha), s)).collect();
        format!("{rev}: {held:?} {subjects:?}")
    };
    let holds = |branch: &str| known.each_ref().map(|c| asks.holds(branch, c));
    vec![
        format!("{refs:?}"),
        held("origin/main"),
        held("refs/heads/develop"),
        held("refs/heads/gone"),
        format!(
            "{:?} {:?} {:?}",
            holds("staging"),
            holds("develop"),
            holds("gone")
        ),
        format!(
            "{} {}",
            asks.staged_after("develop"),
            asks.staged_after("gone")
        ),
    ]
}

// What `asks` answers of the clone `root`, whose three commits are `of`, the same on the real git and on the values told.
fn answered(asks: &dyn Asks, root: &Path, of: &[String; 3]) -> Vec<String> {
    assert_eq!(asks.clone_dir(), Ok(Some(root.join(".git"))));
    assert_eq!(asks.tasks().get("461"), "");
    answers(asks, of)
}

#[test]
fn the_programs_answer_as_the_value_told_in_their_place() {
    let there = real("lane-asks-git");
    let of_git = in_git(there.path());
    let said = answered(&Programs(there.path()), there.path(), &of_git);
    assert!(said[1].starts_with("origin/main: {Some(0)} "), "{said:?}");
    assert_eq!(
        said[4],
        "[true, true, true] [false, false, true] [false, false, false]"
    );
    assert_eq!(said[5], "2 0");
    // last, since a clone told of has this thread's `git` answered from memory
    let nowhere = scratch("lane-asks-nowhere");
    assert_eq!(Programs(nowhere.path()).clone_dir(), Ok(None));
    let here = repo("lane-asks-told");
    let of_told = in_told(here.path());
    assert_eq!(said, answered(&Told(here.path()), here.path(), &of_told));
    assert_eq!(Told(nowhere.path()).clone_dir(), Ok(None));
    assert!((Programs(nowhere.path()).wait_s(5.0) - 5.0).abs() < f64::EPSILON);
}

// A start reads in the zone given, in the 12-hour form, with no date and no AM or PM; none where `date` cannot read it.
#[test]
fn a_time_reads_in_the_machine_s_zone_and_none_where_date_cannot_read_it() {
    let said = |zone: &str, utc: &str, format: &str| {
        crate::asks::dated(Command::new("date").env("TZ", zone), utc, format)
    };
    let (clock, day) = ("+%-I:%M", "+%a %-I:%M %p");
    let new_york = |utc: &str| said("America/New_York", utc, clock);
    assert_eq!(new_york("2026-12-05T16:55:00Z").as_deref(), Some("11:55"));
    assert_eq!(new_york("2026-12-05T18:05:00Z").as_deref(), Some("1:05"));
    for utc in [
        "2026-12-05T00:05:00Z",
        "2026-12-08T12:00:00Z",
        "@1796400000",
        "no time",
    ] {
        for format in [clock, day] {
            assert_eq!(
                said("UTC", utc, format),
                dated(utc, format),
                "{utc} {format}"
            );
        }
    }
    assert!(Programs(Path::new(".")).date("no time", clock).is_none());
}
