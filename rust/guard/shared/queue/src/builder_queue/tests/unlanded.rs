// 470 T19: a wait ends when its task is on origin/main, not at its hand-in (split from `tests.rs` at the 1,000-line bar).

use super::*;
use l7r_base::names::POOL_LOG;

// 470 T19: a `waits=` on a task handed in but not landed keeps the line WAITING, naming the done commit, until that commit is on
// origin/main - not merely once its done ref is gone (the carry onto `staging`). Found 2026-12-01: `make builder-next` offered
// 469 T12 (waits=T10) while 469 T10's repair r114 (00624ffedc) still waited in the lane.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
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
        l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["rev-parse", "HEAD"]),
        )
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
    put(&common.join(POOL_LOG), &done);
    let trees = l7r_base::builder_pool::read(&common);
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
        l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["rev-parse", "HEAD"]),
        )
        .unwrap()
        .stdout,
    )
    .unwrap()
    .trim()
    .to_owned();
    let again = done.replace(&change, &repair);
    // a done line carrying no commit names none (lane-74's fix-up r118)
    let bare = "{\"event\":\"done\",\"detail\":\"451 T3\"}\n";
    put(&common.join(POOL_LOG), &(done.clone() + bare + &again));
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

// A box an ejected change filed whose line also says `waits=` on that task names the task once (lane-74's fix-up r118).
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_filed_box_that_also_waits_on_its_ejected_task_names_it_once() {
    let mut f = Facts::default();
    f.ejected.insert("T3".to_owned(), "r2".to_owned());
    f.filed.insert("T7".to_owned(), "T3".to_owned());
    let e = Entry {
        tasks: vec!["T7".to_owned()],
        waits: vec!["T3".to_owned()],
        ..Entry::default()
    };
    assert_eq!(states(&[e], &f), [State::Waiting("T3".to_owned())]);
}

// 470 T37: a `waits=` task is its own feature's, and one that feature has no box for waits, saying so - never read as another
// feature's task of the same number. Found 2026-12-02: 472 T23's `waits=T27` meant 472's own T27, never filed, and T23 was resumed
// once 470 T27 landed. A done line's `<feature>:<task>` is read by its own feature: `451 451:T3,470:T27` ends 451's T3, not a T27.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_wait_on_a_task_its_feature_lacks_waits_naming_it_and_a_done_line_reads_each_task_by_its_feature(
) {
    let (_dir, clone) = world(
        "unboxed",
        "T3 fix files=a\nT8 fix files=c waits=T27,T3\n",
        POOL,
    );
    let common = clone.join(".git");
    let done = "{\"event\":\"done\",\"detail\":\"451 451:T3,470:T27\",\"repair_of\":\"r1\"}\n";
    put(&common.join(POOL_LOG), done);
    let trees = l7r_base::builder_pool::read(&common);
    let b = board(&clone, &common, &clone.join("specs/451-x"), &trees).unwrap();
    assert_eq!(b.facts.dones, [("T3".to_owned(), 1)].into());
    assert!(matches!(b.states[0], State::Built(_)), "{:?}", b.states);
    let why = "T27 (no box of 451's: a waits= task is its own feature's - file it with make task-add F=451, or name the task meant)";
    assert_eq!(
        b.states[1],
        State::Waiting(why.to_owned()),
        "{:?}",
        b.states
    );
    assert_eq!(b.facts.unboxed, ["T27".to_owned()].into());
}

// 477 T22: at `hand-in-base` `staged` a `waits=` task landed and archived - its box moved, ticked, from `tasks.md` to
// `tasks-done.md` by `make land` on `staging` - is met while the clone's own files still lag `staging`: the queue reads both files
// as `staging` holds them, never `staging`'s `tasks.md` beside the clone's `tasks-done.md`, and says "no box" only where neither
// holds one. Found 2026-12-06 (476 shakedown): `make queue F=476` read T60 "waiting on T12 (no box of 476's ...)" with T12 ticked in
// `staging`'s tasks-done.md, the coordinator's tree not yet fast-forwarded.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn at_staged_a_wait_on_a_task_staging_archived_is_met_before_the_clone_catches_up() {
    let (_dir, clone) = world(
        "archived-wait",
        "T3 fix files=a\nT8 fix files=c waits=T12\nT10 fix files=d waits=T12,T27\n",
        POOL,
    );
    let common = clone.join(".git");
    let spec = clone.join("specs/451-x");
    put(&spec.join("tasks.md"), "- [ ] T3 open\n- [ ] T12 to land\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "base"]);
    // staging: T12 landed, its box archived by the tick
    put(&spec.join("tasks.md"), "- [ ] T3 open\n");
    put(
        &spec.join("tasks-done.md"),
        "- [x] T9 archived by its tick\n- [x] T12 landed, archived\n",
    );
    git(&clone, &["commit", "-q", "-am", "T12 ticked (make land)"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    // promoted: develop holds the tick too, where a wait reads it (486 T04)
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    // the clone's tree lags staging
    git(&clone, &["checkout", "-q", "HEAD~1", "--", "specs"]);
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    let trees = l7r_base::builder_pool::read(&common);
    let b = board(&clone, &common, &spec, &trees).unwrap();
    assert!(b.facts.ticked.contains("T12"), "{:?}", b.facts.ticked);
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
    let why = "T27 (no box of 451's: a waits= task is its own feature's - file it with make task-add F=451, or name the task meant)";
    assert_eq!(
        b.states[2],
        State::Waiting(why.to_owned()),
        "{:?}",
        b.states
    );
    assert_eq!(b.facts.unboxed, ["T27".to_owned()].into());
    // a ranking reads it once, a later ask answered from the first
    let reads = facts::Reads::of(&clone, &common);
    let first = reads.done(&spec);
    assert!(first.contains("- [x] T12 landed"), "{first}");
    assert_eq!(reads.done(&spec), first);
}

// 477 T61: a `waits=` on a task handed in is met once its done commit is in the tree a builder starts from - at `start-base`
// `develop`, `develop`'s tip, which alone decides it (494 T83) - not only once it reaches
// origin/main. Found 2026-12-07 ~05:00Z: `make builder-next` held 479 T03 and T04 (waits=T02), "T02's done commit 84b1a1e7f6 not
// yet on origin/main", while `make builder-brief T=T03 F=479` handed out tree b3, which held 84b1a1e7f6 - at `staging`'s tip,
// T03's line naming T02 (develop first held it at dcb720b4e5, 05:00:13Z): that case is [`a_wait_a_staging_start_holds_is_met`].
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn at_start_base_develop_a_wait_on_a_task_develop_holds_is_met() {
    let (_dir, clone) = world(
        "on-develop",
        "T3 fix files=a\nT8 fix files=c waits=T3\n",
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
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"]),
    )
    .unwrap();
    let change = String::from_utf8(ran.stdout).unwrap().trim().to_owned();
    let done = format!(
        "{{\"event\":\"done\",\"detail\":\"451 T3\",\"commit\":\"{change}\",\"handed_in\":true}}\n"
    );
    put(&common.join(POOL_LOG), &done);
    let trees = l7r_base::builder_pool::read(&common);
    let dir = clone.join("specs/451-x");
    // start-base origin (the default): a tree starts at origin/main, which lacks it - waiting, as 470 T19 has it
    let b = board(&clone, &common, &dir, &trees).unwrap();
    let short = &change[..10];
    let why = format!("T3 (its done commit {short} not yet on origin/main)");
    assert_eq!(b.states[1], State::Waiting(why), "{:?}", b.states);
    // start-base develop: develop's tip holds it - met
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"start-base\": {\"state\": \"develop\"}}\n",
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
    assert!(b.facts.unlanded.is_empty(), "{:?}", b.facts.unlanded);
    // on neither develop nor origin/main: waiting, naming develop
    git(
        &clone,
        &[
            "update-ref",
            "refs/heads/develop",
            "refs/remotes/origin/main",
        ],
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    let why = format!("T3 (its done commit {short} not yet on develop)");
    assert_eq!(b.states[1], State::Waiting(why), "{:?}", b.states);
    // on origin/main alone: waiting still, the tree standing at develop's tip with nothing of main in it (494 T83)
    git(&clone, &["update-ref", "refs/remotes/origin/main", &change]);
    let b = board(&clone, &common, &dir, &trees).unwrap();
    let why = format!("T3 (its done commit {short} not yet on develop)");
    assert_eq!(b.states[1], State::Waiting(why), "{:?}", b.states);
}

// 477 T61's redo (lane-259 f329): at `start-base` `develop` an entry whose handout starts at `staging`'s tip (its line names the
// waited-on task, whose done commit `staging` holds and `develop` lacks: [`staging_start::staging_start`]) meets its wait on
// `staging`, the test `make builder-brief` applies; another entry waiting on the same commit, whose tree starts at `develop`, still
// waits (470 T19). The case found: 479 T03 ("after T02") handed out b3 at `staging`'s tip holding T02's 84b1a1e7f6, while
// `make builder-next` still held it.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_wait_a_staging_start_holds_is_met() {
    let (_dir, clone) = world(
        "on-staging",
        "T3 fix files=a\nT8 fix files=c waits=T3\nT10 fix files=d waits=T3\n",
        POOL,
    );
    let common = clone.join(".git");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "base"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    let dir = clone.join("specs/451-x");
    put(
        &dir.join("tasks.md"),
        "- [ ] T3 open\n- [ ] T8 after T3\n- [ ] T10 open\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "451 T3: the change"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"]),
    )
    .unwrap();
    let change = String::from_utf8(ran.stdout).unwrap().trim().to_owned();
    let done = format!(
        "{{\"event\":\"done\",\"detail\":\"451 T3\",\"commit\":\"{change}\",\"handed_in\":true}}\n"
    );
    put(&common.join(POOL_LOG), &done);
    let trees = l7r_base::builder_pool::read(&common);
    let short = &change[..10];
    // start-base origin: no staging start - both wait
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert!(b.facts.staged.is_empty(), "{:?}", b.facts.staged);
    assert!(matches!(b.states[1], State::Waiting(_)), "{:?}", b.states);
    // start-base develop: T8 starts at staging's tip, which holds it, its line naming T3 - met; T10's line names none, but its
    // entry waits on T3, so it starts there too (477 T167: 484 T11, "after (a)", started at develop without T10) - met
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"start-base\": {\"state\": \"develop\"}}\n",
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
    assert_eq!(b.states[2], State::Ready, "{:?}", b.states);
    assert_eq!(
        b.facts.staged,
        [(2, ["T3".to_owned()].into()), (3, ["T3".to_owned()].into())].into(),
        "{:?}",
        b.facts.staged
    );
    // staging no longer holds it: both wait
    git(
        &clone,
        &["update-ref", "refs/heads/staging", "refs/heads/develop"],
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert!(b.facts.staged.is_empty(), "{:?}", b.facts.staged);
    assert!(matches!(b.states[1], State::Waiting(_)), "{:?}", b.states);
    let why = format!("T3 (its done commit {short} not yet on develop)");
    assert_eq!(b.states[2], State::Waiting(why), "{:?}", b.states);
}

// 486 T04 (plan D6; spec US1 scenario 6, FR-006, SC-006): at `hand-in-base` `staged` a `waits=` reads its task's box on `develop`,
// its tasks and archive, not `staging`'s: a task handed in - its box ticked on `staging` - but not promoted leaves the line
// waiting, named so, and the task's own line is not offered again (`staging`'s box ticked); once the promotion brings the tick to
// `develop`, archived there, the wait is met.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_wait_on_a_task_ticked_on_staging_is_met_once_develop_holds_its_tick() {
    let (_dir, clone) = world(
        "promoted-wait",
        "T3 fix files=a\nT8 fix files=c waits=T3\n",
        POOL,
    );
    let common = clone.join(".git");
    let spec = clone.join("specs/451-x");
    put(&spec.join("tasks.md"), "- [ ] T3 open\n- [ ] T8 after T3\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "base"]);
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    // staging: T3 handed in, its box ticked there
    put(
        &spec.join("tasks.md"),
        "- [x] T3 handed in\n- [ ] T8 after T3\n",
    );
    git(
        &clone,
        &["commit", "-q", "-am", "451 T3: the change, ticked"],
    );
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    let trees = l7r_base::builder_pool::read(&common);
    let b = board(&clone, &common, &spec, &trees).unwrap();
    assert_eq!(b.states[0], State::Landed, "{:?}", b.states);
    let why = "T3 (ticked on staging, not yet promoted to develop)";
    assert_eq!(
        b.states[1],
        State::Waiting(why.to_owned()),
        "{:?}",
        b.states
    );
    assert!(b.facts.unboxed.is_empty(), "{:?}", b.facts.unboxed);
    // promoted: develop holds the tick, archived there - met
    put(&spec.join("tasks.md"), "- [ ] T8 after T3\n");
    put(
        &spec.join("tasks-done.md"),
        "- [x] T9 archived by its tick\n- [x] T3 promoted, archived\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "451 T3 promoted"]);
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    let b = board(&clone, &common, &spec, &trees).unwrap();
    assert_eq!(b.states[0], State::Landed, "{:?}", b.states);
    assert_eq!(b.states[1], State::Ready, "{:?}", b.states);
    assert!(b.facts.promoted.contains("T3"), "{:?}", b.facts.promoted);
    // a queue line with no waits= still waits on its task line's `after T3` (477 T526), read on develop
    put(&spec.join("queue.txt"), "T8 fix files=c\n");
    let b = board(&clone, &common, &spec, &trees).unwrap();
    assert!(b.facts.promoted.contains("T3"), "{:?}", b.facts.promoted);
    // a queue that waits on nothing, its line naming none, reads no develop
    put(&spec.join("tasks.md"), "- [ ] T8 open\n");
    git(&clone, &["commit", "-q", "-am", "T8's line names no wait"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let b = board(&clone, &common, &spec, &trees).unwrap();
    assert!(b.facts.promoted.is_empty(), "{:?}", b.facts.promoted);
}
