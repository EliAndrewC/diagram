//! 470 T19: a wait ends when its task is on origin/main, not at its hand-in (split from `tests.rs` at the 1,000-line bar).

use super::*;

/// 470 T19: a `waits=` on a task handed in but not landed keeps the line WAITING, naming the done commit, until that commit is on
/// origin/main - not merely once its done ref is gone (the carry onto `staging`). Found 2026-12-01: `make builder-next` offered
/// 469 T12 (waits=T10) while 469 T10's repair r114 (00624ffedc) still waited in the lane.
#[test]
fn a_wait_on_a_task_handed_in_but_not_on_origin_main_is_not_met() {
    let (_dir, clone) = world(
        "unlanded",
        "T3 fix files=a\nT8 fix files=c waits=T3\nT10 fix files=d waits=T3\n",
        POOL,
    );
    let common = clone.join(".git");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "base"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        &clone,
        &["commit", "-q", "--allow-empty", "-m", "451 T3: the change"],
    );
    let change = String::from_utf8(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_owned();
    // handed in and carried (no done ref): the old rule read the wait as met
    let done = format!(
        "{{\"event\":\"done\",\"detail\":\"451 T3\",\"commit\":\"{change}\",\"handed_in\":true}}\n"
    );
    put(&common.join(LOG), &done);
    let trees = crate::builder_pool::read(&common);
    let dir = clone.join("specs/451-x");
    let b = board(&clone, &common, &dir, &trees).unwrap();
    let short = &change[..10];
    let why = format!("T3 (its done commit {short} not yet on origin/main)");
    assert_eq!(b.states[1], State::Waiting(why.clone()), "{:?}", b.states);
    assert_eq!(b.states[2], State::Waiting(why));
    assert_eq!(b.facts.unlanded, [("T3".to_owned(), change.clone())].into());
    // a later done line (a repair) is the one read: its commit, not the first
    git(
        &clone,
        &["commit", "-q", "--allow-empty", "-m", "451 T3 repair"],
    );
    let repair = String::from_utf8(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_owned();
    let again = done.replace(&change, &repair);
    put(&common.join(LOG), &(done.clone() + &again));
    git(&clone, &["update-ref", "refs/remotes/origin/main", &change]);
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.facts.unlanded, [("T3".to_owned(), repair.clone())].into());
    // on origin/main: the wait is met
    git(&clone, &["update-ref", "refs/remotes/origin/main", &repair]);
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
    assert!(b.facts.unlanded.is_empty());
    // no origin/main to read: the safe side, waiting
    git(&clone, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert!(matches!(b.states[1], State::Waiting(_)), "{:?}", b.states);
    // ticked: met, whatever main holds
    put(
        &dir.join("tasks.md"),
        "- [x] T3 ticked\n- [ ] T8 open\n- [ ] T10 open\n",
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
}
