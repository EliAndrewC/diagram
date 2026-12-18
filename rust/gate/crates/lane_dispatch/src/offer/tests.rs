// The pick the wait asks (468 T184): none while a builder is in flight or under a pause, and named as the pool-idle Stop names it.

use std::path::PathBuf;

use l7r_shared::builder_pool::{self, Tree};
use l7r_shared::builder_queue::{Idle, Unlisted, Verdict};
use l7r_shared::tempdir::TempDir;

use super::{free_pick, named, pick};

fn idle(tasks: &str, unlisted: &[&str]) -> Verdict {
    idle_next(tasks, unlisted, &[])
}

fn idle_next(tasks: &str, unlisted: &[&str], next: &[&str]) -> Verdict {
    Verdict::Idle(Idle {
        tree: PathBuf::from("/b1"),
        tasks: tasks.to_owned(),
        command: String::new(),
        flag: String::new(),
        why: String::new(),
        unlisted: unlisted
            .iter()
            .map(|t| Unlisted {
                tasks: (*t).to_owned(),
                kind: "fix".to_owned(),
                command: String::new(),
            })
            .collect(),
        next: next.iter().map(|n| (*n).to_owned()).collect(),
        pick: l7r_shared::handout::Pick::default(),
        passed: Vec::new(),
        owed: Vec::new(),
    })
}

#[test]
fn an_idle_verdict_names_its_pick_then_its_next_and_any_other_names_none() {
    let none: Vec<String> = Vec::new();
    assert_eq!(named(Verdict::Quiet), none);
    assert_eq!(named(Verdict::Unread("q".to_owned())), none);
    assert_eq!(named(idle("468 T184", &[])), ["468 T184"]);
    assert_eq!(named(idle("", &["463 T159", "463 T163"])), ["463 T159"]);
    assert_eq!(named(idle("", &[])), none);
    // 468 T185: the next picks follow the pick
    assert_eq!(
        named(idle_next("468 T184", &[], &["468 T185", "470 T120"])),
        ["468 T184", "468 T185", "470 T120"]
    );
    // 468 T187: a repair pick is named as the next picks name it, its decoration dropped
    assert_eq!(
        named(idle_next(
            "461 T13 (repair r3), a FRESH builder",
            &[],
            &["468 T184"]
        )),
        ["461 T13", "468 T184"]
    );
}

#[test]
fn no_pick_is_offered_with_a_builder_in_flight_under_a_pause_or_with_no_queue() {
    let t = TempDir::new("lane-wake-offer-pick");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    // no pool, no queue: nothing offered
    assert!(pick(&common)().is_empty());
    // a pause of the GM's
    l7r_shared::pool_hold::pause(&common, "the GM's pause", "2026-12-05T12:00:00Z").unwrap();
    assert!(pick(&common)().is_empty());
    // a builder in flight
    let held = Tree {
        tree: t.path().join("b1"),
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T184".to_owned()],
        since: "2026-12-05T12:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    assert!(pick(&common)().is_empty());
}

// RED FIRST (470 T164): the offer named the ranking's first pick unasked, so over a refused base (`origin/main` not merging onto
// `develop`) the fix ranked first, whose handout starts at `develop`, was offered while the one below it - its line naming a commit
// `staging` holds and `develop` lacks, so its handout starts at `staging`'s tip - went unoffered. It now walks the ranking as the
// pool-idle Stop does (470 T160) and offers the first pick the handout serves.
#[test]
fn over_a_refused_base_the_pick_starting_at_stagings_tip_below_the_first_is_offered() {
    use l7r_gate_core::ci::fixtures::{git, put};
    use l7r_shared::base_refused::{record, DEVELOP, MAIN};
    let t = TempDir::new("lane-wake-offer-walk");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let id = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    let commit = |m: &str| {
        git(&repo, &["add", "-A"]);
        git(&repo, &[&id[..], &["commit", "-qm", m]].concat());
    };
    git(&repo, &["init", "-q", "-b", "staging"]);
    put(&repo, "staged.txt", "staged\n");
    commit("staged");
    let sha = git(&repo, &["rev-parse", "--short=10", "HEAD"]);
    put(
        &repo,
        "specs/451-x/tasks.md",
        &format!("- [ ] T3 open\n- [ ] T4 repairs {sha}\n"),
    );
    put(
        &repo,
        "specs/451-x/queue.txt",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    commit("tasks");
    let common = repo.join(".git");
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let free = Tree {
        tree: t.path().join("repo-b1"),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    builder_pool::write(&common, &[free]).unwrap();
    // no refusal standing: the ranking's first, then the next
    assert_eq!(pick(&common)(), ["451 T3", "451 T4"]);
    let (d, m) = (
        "1111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222",
    );
    put(&common, DEVELOP, &format!("{d}\n"));
    put(&common, MAIN, &format!("{m}\n"));
    record(&common, d, m, "merge-main: stops in scripts/both.py\n").unwrap();
    assert_eq!(pick(&common)(), ["451 T4"]);
}

// RED FIRST (477 T134): while `make builder-tree` stands refused for the clone's own commits (`l7r_shared::clone_refused`, 477
// T133) every take is refused until `staging` or `origin/main` moves, yet the offer named the ranking's first. It now offers
// nothing while the refusal stands, and the pick again once `staging` moves.
#[test]
fn no_pick_is_offered_while_every_take_is_refused_for_the_clone_s_own_commits() {
    use l7r_gate_core::ci::fixtures::{git, put};
    let t = TempDir::new("lane-wake-offer-clone");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    put(&repo, "specs/451-x/tasks.md", "- [ ] T3 open\n");
    put(
        &repo,
        "specs/451-x/queue.txt",
        "T3 fix crates=rust/guard files=-\n",
    );
    git(&repo, &["add", "-A"]);
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "tasks",
        ],
    );
    let common = repo.join(".git");
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let free = Tree {
        tree: t.path().join("repo-b1"),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    builder_pool::write(&common, &[free]).unwrap();
    assert_eq!(pick(&common)(), ["451 T3"]);
    l7r_shared::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    assert!(pick(&common)().is_empty());
    // staging moved: the record holds nothing
    put(
        &common,
        l7r_shared::clone_refused::STAGING,
        "4444444444444444444444444444444444444444\n",
    );
    assert_eq!(pick(&common)(), ["451 T3"]);
}

// 477 T398: the coordinator watchdog's "a free tree with work offered" - a free tree is offered the pick with a builder in flight
// beside it (where [`pick`], the no-builder offer, names nothing), and nothing with no free tree, under a pause or with every
// take refused.
#[test]
fn a_free_tree_is_offered_the_pick_with_a_builder_in_flight_beside_it() {
    use l7r_gate_core::ci::fixtures::{git, put};
    let t = TempDir::new("lane-wake-offer-free");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    put(
        &repo,
        "specs/451-x/tasks.md",
        "- [ ] T3 open\n- [ ] T5 held\n",
    );
    put(
        &repo,
        "specs/451-x/queue.txt",
        "T3 fix crates=rust/guard files=-\n",
    );
    git(&repo, &["add", "-A"]);
    let id = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    git(&repo, &[&id[..], &["commit", "-qm", "tasks"]].concat());
    let common = repo.join(".git");
    // no pool: no free tree
    assert!(free_pick(&common).is_empty());
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let tree = |name: &str, tasks: &[&str]| Tree {
        tree: t.path().join(name),
        feature: if tasks.is_empty() {
            String::new()
        } else {
            "451-x".to_owned()
        },
        tasks: tasks.iter().map(|s| (*s).to_owned()).collect(),
        since: if tasks.is_empty() {
            String::new()
        } else {
            "2026-12-12T12:00:00Z".to_owned()
        },
    };
    builder_pool::write(&common, &[tree("repo-b1", &[]), tree("repo-b2", &["T5"])]).unwrap();
    assert!(pick(&common)().is_empty());
    assert_eq!(free_pick(&common), ["451 T3"]);
    l7r_shared::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    assert!(free_pick(&common).is_empty());
    std::fs::remove_file(common.join(l7r_shared::clone_refused::FILE)).unwrap();
    l7r_shared::pool_hold::pause(&common, "the GM's pause", "2026-12-12T12:00:00Z").unwrap();
    assert!(free_pick(&common).is_empty());
    // 477 T419: a run list the lane's runner takes (run-dispatch=runner, its lock held) - the watchdog's free tree is offered
    // nothing, where the runner's own walk (free_verdict) names the pick it briefs
    l7r_shared::pool_hold::resume(&common).unwrap();
    let names = l7r_shared::pool_hold::run::parse("451 T3").unwrap();
    l7r_shared::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = l7r_shared::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    l7r_shared::tiers::set(&repo, l7r_shared::tiers::RUN_DISPATCH, "runner", by).unwrap();
    assert_eq!(free_pick(&common), ["451 T3"]);
    let lane = l7r_shared::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lock = lane.join(l7r_shared::lane_wake::RUNNER_LOCK);
    let held = l7r_shared::tool::flock_within(&lock, 1.0).unwrap();
    let held = held.unwrap();
    assert!(free_pick(&common).is_empty());
    assert_eq!(
        super::free_verdict(&common, &|_| false)
            .map(named)
            .unwrap_or_default(),
        ["451 T3"]
    );
    // 477 T453: a pick the runner holds back is passed over as a refused one; the only one held, none is named
    let back = |p: &l7r_shared::handout::Pick| p.key == "451" && p.tasks.iter().any(|t| t == "T3");
    assert_eq!(super::free_verdict(&common, &back), None);
    assert!(crate::dispatch::run::pick(&common, &["451 T3".to_owned()]).is_none());
    assert_eq!(
        crate::dispatch::run::pick(&common, &["451 T9".to_owned()]).map(|(n, _)| n),
        Some("451 T3".to_owned())
    );
    assert!(l7r_shared::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
}

// 477 T602: the watchdog's free tree is offered no pick `make builder-brief` refuses as built already (its line names a guard
// message key the record holds PASS) - the next pick is named, as `make builder-next` names it.
#[test]
fn a_free_tree_is_offered_no_pick_the_brief_refuses_as_built() {
    use l7r_gate_core::ci::fixtures::{git, put};
    let t = TempDir::new("lane-wake-offer-built");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    put(
        &repo,
        "specs/451-x/tasks.md",
        "- [ ] T3 red on key ff8983905809d86d; bundle it\n- [ ] T4 open\n",
    );
    put(
        &repo,
        "specs/451-x/queue.txt",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/phases files=-\n",
    );
    git(&repo, &["add", "-A"]);
    let id = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    git(&repo, &[&id[..], &["commit", "-qm", "tasks"]].concat());
    let common = repo.join(".git");
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let free = Tree {
        tree: t.path().join("repo-b1"),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    builder_pool::write(&common, &[free]).unwrap();
    assert_eq!(
        free_pick(&common).first().map(String::as_str),
        Some("451 T3")
    );
    put(
        &repo,
        "docs/records/guard-messages.tsv",
        "key\tverdict\nff8983905809d86d\tPASS\n",
    );
    assert_eq!(
        free_pick(&common).first().map(String::as_str),
        Some("451 T4")
    );
}
