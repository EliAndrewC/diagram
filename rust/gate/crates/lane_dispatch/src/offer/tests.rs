// The pick the wait asks: none while a builder is in flight or under a pause, and named as the pool-idle Stop names it.

use std::path::PathBuf;

use karo_gate_task_base::testkit::OPEN_SPEC;
use karo_gate_task_tree::told;
use karo_queue::builder_queue::{Idle, Unlisted, Verdict};
use karo_text::builder_pool::{self, Tree};

use super::{free_pick, named, pick, Offer, Seen};

// `at` and all under it last changed an hour ago.
fn dated_back(at: &std::path::Path) {
    for one in std::fs::read_dir(at).into_iter().flatten() {
        dated_back(&one.unwrap().path());
    }
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file = std::fs::File::open(at).unwrap();
    file.set_modified(hour_ago).unwrap();
}

fn idle(tasks: &str, unlisted: &[&str]) -> Verdict {
    idle_next(tasks, unlisted, &[])
}

fn idle_next(tasks: &str, unlisted: &[&str], next: &[&str]) -> Verdict {
    Verdict::Idle(Idle {
        tree: PathBuf::from("/b1"),
        tasks: tasks.to_owned(),
        command: String::new(),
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
        pick: karo_queue::handout::Pick::default(),
        passed: Vec::new(),
        owed: Vec::new(),
    })
}

// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn an_idle_verdict_names_its_pick_then_its_next_and_any_other_names_none() {
    let none: Vec<String> = Vec::new();
    assert_eq!(named(Verdict::Quiet), none);
    assert_eq!(named(idle("468 T184", &[])), ["468 T184"]);
    assert_eq!(named(idle("", &["463 T159", "463 T163"])), ["463 T159"]);
    assert_eq!(named(idle("", &[])), none);
    // The next picks follow the pick.
    assert_eq!(
        named(idle_next("468 T184", &[], &["468 T185", "470 T120"])),
        ["468 T184", "468 T185", "470 T120"]
    );
    // A repair pick is named as the next picks name it, its decoration dropped.
    assert_eq!(
        named(idle_next(
            "461 T13 (repair r3), a FRESH builder",
            &[],
            &["468 T184"]
        )),
        ["461 T13", "468 T184"]
    );
}

// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn no_pick_is_offered_with_a_builder_in_flight_under_a_pause_or_with_no_queue() {
    let t = told::dir("lane-wake-offer-pick");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    // no pool, no queue: nothing offered
    assert!(pick(&common)().is_empty());
    // a pause of the GM's
    karo_lane::pool_hold::pause(&common, "the GM's pause", "2026-12-05T12:00:00Z").unwrap();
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

// While `make builder-tree` stands refused for the clone's own commits (`karo_lane::clone_refused`), every take is refused until
// `staging` or `origin/main` moves: nothing is offered then, and the pick again once `staging` moves.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn no_pick_is_offered_while_every_take_is_refused_for_the_clone_s_own_commits() {
    use karo_gate_core::ci::fixtures::{git, put};
    let t = told::dir("lane-wake-offer-clone");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    karo_gate_core::ci::fixtures::tasks(&repo, "specs/open/features/451-x", &["T3 open"]);
    put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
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
    karo_lane::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    assert!(pick(&common)().is_empty());
    // staging moved: the record holds nothing
    put(
        &common,
        karo_lane::clone_refused::STAGING,
        "4444444444444444444444444444444444444444\n",
    );
    assert_eq!(pick(&common)(), ["451 T3"]);
}

// The coordinator watchdog's "a free tree with work offered": a free tree is offered the pick with a builder in flight beside it
// (where [`pick`], the no-builder offer, names nothing), and nothing with no free tree, under a pause or with every take refused.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_free_tree_is_offered_the_pick_with_a_builder_in_flight_beside_it() {
    use karo_gate_core::ci::fixtures::{git, put};
    let t = told::dir("lane-wake-offer-free");
    t.real_locks();
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    karo_gate_core::ci::fixtures::tasks(
        &repo,
        "specs/open/features/451-x",
        &["T3 open", "T5 held"],
    );
    put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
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
    // nor a light builder's place, nor a fix's tree outside the count: no room, so no walk
    assert!(super::free_walk(&common, None, 0, false).is_none());
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let tree = |name: &str, tasks: &[&str]| Tree {
        tree: t.path().join(name),
        feature: if tasks.is_empty() {
            String::new()
        } else {
            "451".to_owned()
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
    karo_lane::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    assert!(free_pick(&common).is_empty());
    std::fs::remove_file(common.join(karo_lane::clone_refused::FILE)).unwrap();
    karo_lane::pool_hold::pause(&common, "the GM's pause", "2026-12-12T12:00:00Z").unwrap();
    assert!(free_pick(&common).is_empty());
    // Of a run list promotion's runner takes (run-dispatch=runner, its lock held), the watchdog's free tree is offered nothing, where the
    // runner's own walk (free_verdict) names the pick it briefs.
    karo_lane::pool_hold::resume(&common).unwrap();
    let names = karo_lane::pool_hold::run::parse("451 T3").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = karo_lane::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    karo_lane::tiers::set(&repo, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    assert_eq!(free_pick(&common), ["451 T3"]);
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lock = lane.join(karo_lane::lane_wake::CHECK_LOCK);
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap();
    let held = held.unwrap();
    assert!(free_pick(&common).is_empty());
    assert_eq!(
        super::free_verdict(&common, &|_| false, false)
            .map(named)
            .unwrap_or_default(),
        ["451 T3"]
    );
    // A pick the runner holds back is passed over as a refused one is; the only one held, none is named.
    let back = |p: &karo_queue::handout::Pick| p.key == "451" && p.tasks.iter().any(|t| t == "T3");
    assert_eq!(super::free_verdict(&common, &back, false), None);
    assert!(crate::dispatch::run::pick(&common, &["451 T3".to_owned()], false).is_none());
    assert_eq!(
        crate::dispatch::run::pick(&common, &["451 T9".to_owned()], false).map(|(n, _)| n),
        Some("451 T3".to_owned())
    );
    // the runner's kept walk names the same picks
    let kept = |back: &str| crate::dispatch::run::pick_kept(&common, &[back.to_owned()]);
    assert_eq!(kept("451 T9").as_deref(), Some("451 T3"));
    assert_eq!(kept("451 T3"), None);
    assert!(karo_os::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
}

// At a full builder count the watchdog's free tree is offered what the handout serves past it, the task building its feature's open
// round-arbiter tooling fix, and no ordinary pick beside it; with no fix open, nothing.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn at_a_full_count_a_free_tree_is_offered_only_what_passes_it() {
    use karo_gate_core::ci::fixtures::{git, put};
    let t = told::dir("lane-wake-offer-count");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    karo_gate_core::ci::fixtures::tasks(
        &repo,
        "specs/open/features/451-x",
        &[
            "T3 rust/guard",
            "T4 the round arbiter's fix (ask:x-stuck)",
            "T5 held",
        ],
    );
    put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
    let commit = |fix: &str| {
        put(&repo, "specs/open/features/451-x/arbiter.jsonl", fix);
        git(&repo, &["add", "-A"]);
        let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(&repo, &[&id[..], &["commit", "-qm", "tasks"]].concat());
        git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    };
    commit("");
    let common = repo.join(".git");
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let tree = |name: &str, feature: &str, tasks: &[&str], since: &str| Tree {
        tree: t.path().join(name),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|s| (*s).to_owned()).collect(),
        since: since.to_owned(),
    };
    let by = karo_lane::tiers::By {
        why: "495 T15's test",
        who: "test",
        utc: "2026-12-21T12:00:00Z",
    };
    karo_lane::tiers::set(&repo, "builders", "1", by).unwrap();
    let held = tree("repo-b2", "451", &["T5"], "2026-12-21T12:00:00Z");
    builder_pool::write(&common, &[tree("repo-b1", "", &[], ""), held]).unwrap();
    assert!(free_pick(&common).is_empty());
    commit(
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    assert_eq!(free_pick(&common), ["451 T4"]);
}

// The watchdog's free tree is offered no pick `make builder-brief` refuses as built already (its line names a guard message key the
// record holds PASS): the next pick is named, as `make builder-next` names it.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_free_tree_is_offered_no_pick_the_brief_refuses_as_built() {
    use karo_gate_core::ci::fixtures::{git, put};
    let t = told::dir("lane-wake-offer-built");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    karo_gate_core::ci::fixtures::tasks(
        &repo,
        "specs/open/features/451-x",
        &["T3 red on key ff8983905809d86d; bundle it", "T4 open"],
    );
    put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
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
        ".tooling/logs/guard-messages.tsv",
        "key\tverdict\nff8983905809d86d\tPASS\n",
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &[&id[..], &["commit", "-qm", "judged"]].concat());
    assert_eq!(
        free_pick(&common).first().map(String::as_str),
        Some("451 T4")
    );
}

// A name offered since the wait started is said once it has stood the grace, the longest-standing first. One the wait started on never
// is, and one that went starts its clock again.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_newly_offered_name_is_said_once_it_has_stood_its_grace() {
    let offered = std::cell::RefCell::new(vec!["468 T1".to_owned()]);
    let pick = || offered.borrow().clone();
    let o = Offer {
        pick: &pick,
        grace_s: 600.0,
    };
    let mut seen = Seen::start(Some(&o));
    assert_eq!(seen.poll(&o, 0.0), None);
    offered.borrow_mut().push("468 T2".to_owned());
    assert_eq!(seen.poll(&o, 10.0), None);
    // gone, then back: its clock starts again
    offered.borrow_mut().truncate(1);
    assert_eq!(seen.poll(&o, 20.0), None);
    offered.borrow_mut().push("468 T2".to_owned());
    assert_eq!(seen.poll(&o, 30.0), None);
    offered.borrow_mut().insert(0, "468 T3".to_owned());
    assert_eq!(seen.poll(&o, 620.0), None);
    let said = seen.poll(&o, 630.0).unwrap();
    assert_eq!(said, "lane: make builder-next offers 468 T2 with no builder in flight (10 minutes; as this wait started it offered 468 T1) - make builder-next names it");
    // a watch that goes on is told the next one, and neither again while it stands
    assert!(seen.poll(&o, 1220.0).unwrap().contains("offers 468 T3"));
    assert_eq!(seen.poll(&o, 1225.0), None);
    // a wait that asked nothing at its start
    let mut bare = Seen::start(None);
    assert_eq!(bare.poll(&o, 0.0), None);
    let said = bare.poll(&o, 600.0).unwrap();
    let held = said.contains("468 T3") && said.contains("it offered nothing)");
    assert!(held, "{said}");
}

// The pick named below one held back carries the SCHED_OK its brief's departure test asks, in an unlisted pick's command or an
// entry's; a lane repair's command is as it was.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_pick_below_one_held_back_is_briefed_on_its_ground() {
    use karo_queue::builder_queue::{Idle, Unlisted};
    let brief = "make builder-brief T=T77 F=494 KIND=fix";
    let idle = |unlisted: bool, repair: bool| Idle {
        tree: "/b1".into(),
        tasks: "494 T77".to_owned(),
        command: brief.to_owned(),
        why: String::new(),
        unlisted: unlisted
            .then(|| Unlisted {
                tasks: "494 T77".to_owned(),
                kind: "fix".to_owned(),
                command: brief.to_owned(),
            })
            .into_iter()
            .collect(),
        next: Vec::new(),
        pick: karo_queue::handout::Pick {
            repair,
            ..Default::default()
        },
        passed: Vec::new(),
        owed: Vec::new(),
    };
    let asked = |mut i: Idle| {
        super::grounded(&mut i, &["495 T71"]);
        i.unlisted.first().map_or(i.command, |u| u.command.clone())
    };
    let ground = format!("{brief} SCHED_OK=\"494 T77 past 495 T71: refused by the handout\"");
    assert_eq!(asked(idle(true, false)), ground);
    assert_eq!(asked(idle(false, false)), ground);
    assert_eq!(asked(idle(false, true)), brief);
    // the runner's walk: grounded below the picks it held back, as it was where it held none back
    let walked = |passed: Vec<(String, Option<karo_queue::handout::Refusal>)>| {
        let walk = karo_queue::builder_queue::Walk {
            verdict: karo_queue::builder_queue::Verdict::Idle(idle(false, false)),
            passed,
            refused: None,
            run_done: None,
        };
        format!("{:?}", super::on_ground(walk))
    };
    let back = |t: &str| (t.to_owned(), None);
    let on_ground = walked(vec![back("495 T71"), back("495 T72")]);
    let grounded = on_ground.contains("494 T77 past 495 T71, 495 T72: refused by the handout");
    assert!(grounded, "{on_ground}");
    assert!(!walked(Vec::new()).contains("SCHED_OK"));
}

// The offer's walk asks the queue's own rule of a fix's tree's room (`karo_queue`'s tests hold its cases): a pool whose held tree is no
// repair's or fix-up's has room for a new tree only below the builder count.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_held_tree_no_fix_holds_makes_room_only_below_the_count() {
    let t = told::dir("lane-offer-fix-room");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let held = |n: usize| Tree {
        tree: t.path().join(format!("repo-b{n}")),
        feature: "451".to_owned(),
        tasks: vec!["T3".to_owned()],
        since: "2026-12-21T05:50:00Z".to_owned(),
    };
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(&common)));
    let trees: Vec<Tree> = (0..builders).map(held).collect();
    assert!(!super::fix_room(&common, &trees));
    assert!(super::rust_room(&common, &trees[1..]));
}

// With no run list the runner takes a documentation task where a light place is free, whatever the Rust trees hold, and leaves a research
// task to the research places and a task that only ticks others to the session: either, at the head of the ranking, would stop every
// sweep. The research one is not named in the escape, since the brief ranks a Rust task among Rust tasks alone; the tick is, since the brief
// ranks it first.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_research_pick_is_passed_over_unnamed_in_the_escape_and_a_documentation_one_taken() {
    use karo_gate_core::ci::fixtures::{git, put};
    use karo_lane::tiers::{set, By, RUN_DISPATCH};
    let t = told::dir("lane-offer-light");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    let by = By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    set(&repo, RUN_DISPATCH, "runner", by).unwrap();
    let common = repo.join(".git");
    let commit = |tasks: &[&str]| {
        let _ = std::fs::remove_dir_all(repo.join("specs"));
        karo_gate_core::ci::fixtures::tasks(&repo, "specs/open/features/451-x", tasks);
        put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
        git(&repo, &["add", "-A"]);
        let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(&repo, &[&id[..], &["commit", "-qm", "tasks"]].concat());
    };
    let b1 = t.path().join("repo-b1");
    std::fs::create_dir_all(&b1).unwrap();
    let free = Tree {
        tree: b1,
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    builder_pool::write(&common, &[free]).unwrap();
    let picked = || crate::dispatch::run::pick(&common, &[], false);
    commit(&[
        "T3 [kind: docs/map] a page",
        "T4 [kind: mechanism/tooling] code",
    ]);
    let (name, cmd) = picked().unwrap();
    assert_eq!(name, "451 T4");
    assert!(!cmd.contains("SCHED_OK"), "{cmd}");
    commit(&[
        "T3 [kind: mechanism/tooling] tick T1 and T2 (make tick)",
        "T4 [kind: mechanism/tooling] code",
    ]);
    let (name, cmd) = picked().unwrap();
    assert_eq!((name.as_str(), cmd.contains("451 T3")), ("451 T4", true));
    // a documentation task alone, taken; a research one alone, nothing to start
    commit(&["T3 [kind: docs/tooling] a page"]);
    assert_eq!(picked().unwrap().0, "451 T3");
    commit(&["T3 [kind: docs/map] a page"]);
    assert_eq!(picked(), None);
    // a run list that names it asks for it
    let names = karo_lane::pool_hold::run::parse("451 T3").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    assert_eq!(picked().unwrap().0, "451 T3");
}

// The runner's kept answer ends when the builder count moves: the sampler's stepped count, in a file no print holds, refuses the pick at a
// busy machine's count, and the pick is named once it steps back up, or once its sampler is gone.
// Would catch: trees left idle on an answer made at a count the sampler has since raised.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_s_kept_answer_ends_as_the_builder_count_moves() {
    use karo_gate_core::ci::fixtures::{git, put};
    use karo_lane::builder_auto;
    let t = told::dir("lane-wake-offer-stepped");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    karo_gate_core::ci::fixtures::tasks(
        &repo,
        "specs/open/features/451-x",
        &["T3 open", "T5 held"],
    );
    put(&repo, "specs/open/features/451-x/spec.md", OPEN_SPEC);
    let common = repo.join(".git");
    let by = |why| karo_lane::tiers::By {
        why,
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    karo_lane::tiers::set(&repo, "builders", "2", by("the count's test")).unwrap();
    let runner = by("the runner's test");
    karo_lane::tiers::set(&repo, karo_lane::tiers::RUN_DISPATCH, "runner", runner).unwrap();
    git(&repo, &["add", "-A"]);
    let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&repo, &[&id[..], &["commit", "-qm", "tasks"]].concat());
    let tree = |name: &str, tasks: &[&str], (feature, since): (&str, &str)| Tree {
        tree: t.path().join(name),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|s| (*s).to_owned()).collect(),
        since: since.to_owned(),
    };
    std::fs::create_dir_all(t.path().join("repo-b1")).unwrap();
    let held = tree("repo-b2", &["T5"], ("451-x", "2026-12-23T12:00:00Z"));
    builder_pool::write(&common, &[tree("repo-b1", &[], ("", "")), held]).unwrap();
    let names = karo_lane::pool_hold::run::parse("451 T3").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let pid = std::process::id();
    let began = builder_auto::began(std::path::Path::new("/proc"), pid).unwrap();
    let step = |count: &str| put(&common, builder_auto::FILE, count);
    put(
        &common,
        builder_auto::SAMPLER_PID,
        &format!("{pid} {began}"),
    );
    step("{\"count\": 1}");
    // every file dated back, or the answer is never kept
    dated_back(&repo);
    let kept = || crate::dispatch::run::pick_kept(&common, &[]);
    assert_eq!((kept(), kept()), (None, None), "one builder at work of one");
    step("{\"count\": 2}");
    assert_eq!(kept().as_deref(), Some("451 T3"), "stepped up");
    step("{\"count\": 1}");
    assert_eq!(kept(), None, "stepped down");
    std::fs::remove_file(common.join(builder_auto::SAMPLER_PID)).unwrap();
    assert_eq!(kept().as_deref(), Some("451 T3"), "its sampler gone");
}
