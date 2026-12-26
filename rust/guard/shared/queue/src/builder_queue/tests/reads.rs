// The queue read from a clone: an open performance task, `staging`'s tasks at `staged`, the develop layout's pool, what is held or passed
// over, and the walk to the first pick the handout serves.

use super::*;
use crate::testkit::OPEN_SPEC;
use l7r_text::names::POOL_LOG;

const STARTED: &str =
    "{\"feature\": \"451-x\", \"task\": \"T3\", \"utc\": \"2026-11-27T01:00:00Z\"}\n";

// An open performance task of an active feature is named first, with the command that briefs it, its KIND by `builder_brief::mechanism`; one
// of a feature never started, or whose start log cannot be read, is not.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn an_open_performance_task_is_named_first_with_the_command_that_briefs_it() {
    let (_dir, clone) = world("unlisted", OPEN, POOL);
    let common = clone.join(".git");
    put(&common.join("task-starts.jsonl"), STARTED);
    put(&clone.join("Makefile"), "land:\n");
    l7r_os::testkit::tasks::put(&clone.join("specs/open/features/451-x"), "- [x] T3 landed\n- [ ] T6 [perf] trace the faster gate\n- [ ] T7 [perf] a new command for the pool\n- [ ] T8 the slow one\n");
    // T6's line implies a measurement, so its brief names KIND=measurement MEASURES=
    let names = |prefer: &str| -> Vec<String> {
        unlisted(&clone, &common, prefer)
            .iter()
            .map(|u| format!("{} {} | {}", u.tasks, u.kind, u.command))
            .collect()
    };
    let both = vec![
        "451 T6 measurement | make builder-brief T=T6 F=451 KIND=measurement MEASURES=1".to_owned(),
        "451 T7 build-half | make builder-brief T=T7 F=451 KIND=build-half".to_owned(),
    ];
    assert_eq!(names(""), both);
    assert_eq!(names("451"), both);
    // the idle rule: they are its picks, before the feature's other task
    let want = Idle {
        // the pick, a measurement, is a light builder's, so the tree named is the next light one
        tree: clone.with_file_name("c-light1"),
        tasks: String::new(),
        command: String::new(),
        // T6, a measurement, is the pick by class measurement, which the default ranks ahead of class perf
        why: "class measurement first, then share".to_owned(),
        // the first is the pick, each by the brief that hands it out
        unlisted: [
            ("T6", "measurement", " MEASURES=1"),
            ("T7", "build-half", ""),
            ("T8", "fix", ""),
        ]
        .iter()
        .map(|(t, k, m)| Unlisted {
            tasks: format!("451 {t}"),
            kind: (*k).to_owned(),
            command: format!("make builder-brief T={t} F=451 KIND={k}{m}"),
        })
        .collect(),
        next: ["451 T7", "451 T8"].map(str::to_owned).to_vec(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::handout::Pick {
            key: "451".to_owned(),
            tasks: vec!["T6".to_owned()],
            repair: false,
        },
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(want));
    std::fs::remove_file(clone.join("specs/open/features/451-x/spec.md")).unwrap();
    // a feature never started is not active; a start log that cannot be read names none
    put(&common.join("task-starts.jsonl"), "");
    assert!(names("").is_empty());
    assert_eq!(names("451").len(), 2);
    std::fs::write(common.join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(names("").is_empty());
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
}

// At `hand-in-base` `staged` the queue reads a feature's tasks.md and plan.md as `staging` holds them, as the brief does, or the two
// would disagree on a filing not yet promoted: a task filed onto `staging` alone is offered, one only in the clone is not. At every
// other setting it reads the clone's own files.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn at_staged_the_queue_reads_staging_s_tasks_as_the_brief_does_and_the_clone_s_own_files_otherwise()
{
    let tmp = TempDir::new("queue-staging");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let dir = clone.join("specs/open/features/451-x");
    l7r_os::testkit::tasks::put(&dir, "- [ ] T1 promoted\n");
    put(&dir.join("plan.md"), "### T1\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    l7r_os::testkit::tasks::put(
        &dir,
        "- [x] T1 promoted\n- [ ] T2 [bugfix] filed onto staging, not promoted\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "filed"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    l7r_os::testkit::tasks::put(&dir, "- [x] T1 promoted\n- [ ] T2 [bugfix] filed onto staging, not promoted\n- [ ] T3 [bugfix] only in the clone\n");
    // no record: the clone's own file
    let none = std::collections::BTreeMap::new();
    assert!(policy::asked(&clone, "451", &["T3".to_owned()], &none).bugfix);
    // a ranking's held text is read before the file
    let held = [(dir.join("tasks.md"), "- [ ] T3 held\n".to_owned())].into();
    assert!(!policy::asked(&clone, "451", &["T3".to_owned()], &held).bugfix);
    assert!(facts::spec_text(&dir, "tasks.md").contains("only in the clone"));
    let common = clone.join(".git");
    assert!(facts_in(&dir, &Reads::of(&clone, &common))
        .ticked
        .contains("T1"));
    // staged: staging's, as the brief reads it
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(
        facts::spec_text(&dir, "tasks.md"),
        "- [ ] T2 [bugfix] [touches: none] filed onto staging, not promoted\n"
    );
    assert_eq!(facts::spec_text(&dir, "plan.md"), "### T1\n");
    assert!(facts_in(&dir, &Reads::of(&clone, &common))
        .ticked
        .contains("T1"));
    assert_eq!(facts::spec_text(&dir, "nothing.md"), "");
    let w = policy::asked(&clone, "451", &["T2".to_owned()], &none);
    assert!(w.bugfix, "{w:?}");
    let w = policy::asked(&clone, "451", &["T3".to_owned()], &none);
    assert!(!w.bugfix, "{w:?}");
}

// In the develop branch layout the coordinator's tree is a worktree (`.worktrees/coordinator` of the checkout) whose `.git` is a file,
// so `<tree>/.git/builder-pool.json` is nothing there: the queue resolves the common directory (the checkout's `.git`)
// and reads the pool's registry from it, and the idle rule and the policy's ranking see the free tree.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn in_the_new_layout_the_coordinator_s_tree_reads_the_pool_of_the_checkout() {
    let dir = TempDir::new("builder-queue-layout");
    let checkout = std::fs::canonicalize(dir.path()).unwrap().join("diagram");
    std::fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q"]);
    git(&checkout, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let coord = checkout.join(".worktrees/coordinator");
    git(
        &checkout,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &coord.to_string_lossy(),
        ],
    );
    assert!(coord.join(".git").is_file());
    l7r_os::testkit::tasks::put(
        &coord.join("specs/open/features/451-x"),
        "- [x] T1 landed\n- [ ] T3 open\n",
    );
    put(&coord.join("specs/open/features/451-x/spec.md"), OPEN_SPEC);
    let b1 = checkout.join(".worktrees/b1");
    std::fs::create_dir_all(&b1).unwrap();
    let common = checkout.join(".git");
    let entry = |t: &Path, tasks: &[&str]| tree(&t.to_string_lossy(), "", tasks);
    l7r_text::builder_pool::write(
        &common,
        &[
            entry(&coord, &[l7r_text::builder_pool::COORDINATOR]),
            entry(&checkout.join(".worktrees/b0"), &["T5"]),
            entry(&b1, &[]),
        ],
    )
    .unwrap();
    let got = idle(&coord, 3);
    let ok = matches!(&got, Verdict::Idle(i) if (i.tree.as_path(), picked(i)) == (b1.as_path(), "451 T3".to_owned()));
    assert!(ok, "{got:?}");
    let r = policy::ranked(&coord, "");
    assert_eq!(
        r.work.first().map(|w| w.work.name()),
        Some("451 T3".to_owned())
    );
    // the coordinator's reserved tree is outside the count, as the lane's and the check's are: one tree is held
    assert!(matches!(idle(&coord, 2), Verdict::Idle(_)));
    assert_eq!(idle(&coord, 1), Verdict::Quiet);
    assert_eq!(common_of(&coord), common);
    // the checkout: its own `.git` directory; a tree with none is never resolved upward
    assert_eq!(common_of(&checkout), common);
    let bare = dir.join("bare");
    assert_eq!(common_of(&bare), bare.join(".git"));
}

// A task held for the GM's go (`make pool-hold`) is no pick - the next is, the held one passed over with its reason - and
// a lane repair is never held; the idle verdict names the work after the pick, at most the builder count.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_task_held_for_the_gm_s_go_is_passed_over_and_the_next_picks_are_named() {
    let (dir, clone) = world("pool-hold", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 open\n- [ ] T6 open\n- [ ] T7 open\n- [ ] T8 open\n",
    );
    let common = clone.join(".git");
    let tasks = |v: &Verdict| match v {
        Verdict::Idle(i) => (picked(i), i.next.join(" ")),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        tasks(&idle(&clone, 3)),
        ("451 T3".to_owned(), "451 T6 451 T7 451 T8".to_owned())
    );
    // the count 2: at most two next
    assert_eq!(tasks(&idle(&clone, 2)).1, "451 T6 451 T7");
    l7r_lane::pool_hold::set(&common, &["451 T3".to_owned()], "a round-two pick", "t").unwrap();
    assert_eq!(
        tasks(&idle(&clone, 3)),
        ("451 T6".to_owned(), "451 T7 451 T8".to_owned())
    );
    let r = policy::ranked(&clone, "");
    let held: Vec<_> = r.passed.iter().filter(|p| p.name == "451 T3").collect();
    assert_eq!(held.len(), 1);
    assert!(held[0].why.contains("a round-two pick"), "{}", held[0].why);
    assert_eq!(policy::passed::gm_held(&r.passed), 1);
    // Held until a time ahead, it is passed over with that time and waits on no go; once the time has come it is offered again
    let until = |t: Option<u64>| {
        let names = ["451 T3".to_owned()];
        l7r_lane::pool_hold::set_until(&common, &names, ("the samples' days", "t"), t).unwrap();
        policy::ranked(&clone, "")
    };
    let r = until(Some(32_472_144_000));
    let why = r.passed.iter().find(|p| p.name == "451 T3");
    assert_eq!(
        why.map(|p| p.why.as_str()),
        Some("held until 2999-01-01T00:00:00Z, make pool-hold (the samples' days; it lifts itself then, make pool-hold CLEAR=1 before)")
    );
    assert_eq!(policy::passed::gm_held(&r.passed), 0);
    let r = until(Some(1));
    assert!(r.passed.iter().all(|p| p.name != "451 T3"));
    assert_eq!(tasks(&idle(&clone, 3)).0, "451 T3");
    // and the ranking took it out of the hold's file, for make builder-next to say; a hold filed under a run list now over too,
    // while one of a second condition still unmet stands
    // Asserts POOL_TREES_KEPT_BUSY.decision_clears.
    let on = |n: &str, on: &[&str]| {
        let on: Vec<String> = on.iter().map(|w| (*w).to_owned()).collect();
        l7r_lane::pool_hold::set_as(&common, &[n.to_owned()], ("the list", "t"), (None, &on))
            .unwrap();
    };
    on("451 T6", &["run"]);
    on("451 T7", &["run", "session"]);
    let r = policy::ranked(&clone, "");
    assert!(r.passed.iter().all(|p| p.name != "451 T6"));
    let left = l7r_lane::pool_hold::recorded(&common);
    assert_eq!((left.len(), left[0].name.as_str()), (1, "451 T7"));
    let said = l7r_lane::pool_hold::ended::take(&common);
    assert_eq!(said[0].0, "451 T3");
    assert_eq!(said[1], ("451 T6".to_owned(), "run".to_owned()));
    let _ = dir;
}

// A task a process reviewer's note says is held is passed over as a pool hold, said with its note, or its builder would stop on reading
// the hold with nothing done; a task the same line names in another clause, and one a note says is no longer held, stay offered.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_task_a_reviewer_note_holds_is_passed_over() {
    let (_dir, clone) = world("reviewer-hold", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 open\n- [ ] T6 open\n- [ ] T7 open\n",
    );
    put(
        &clone.join("docs/process/reviewer-notes/part-14.md"),
        "# Part 14\n\nA case (the GM, 2026-12-07): 451 T6 reached main (3 changes held 24.4 min); 451 T3 (land past a red) is \
         held for this. 451 T7 is no longer held for it.\n",
    );
    let r = policy::ranked(&clone, "");
    let held: Vec<_> = r
        .passed
        .iter()
        .filter(|p| p.name.starts_with("451 "))
        .collect();
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].name, "451 T3");
    assert!(held[0].why.contains("process reviewer"), "{}", held[0].why);
    assert!(
        held[0].why.contains("reviewer-notes/part-14.md"),
        "{}",
        held[0].why
    );
    match idle(&clone, 3) {
        Verdict::Idle(i) => assert_eq!(
            (picked(&i), i.next.join(" ")),
            ("451 T6".to_owned(), "451 T7".to_owned())
        ),
        other => panic!("{other:?}"),
    }
}

// A held task whose box is ticked - in its own file, or archived in `tasks-done.md` - is lifted from the hold at the next
// ranking, or it would stand held though done; an open task, a lane repair's id and a feature the clone lacks stay held.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_ticked_task_s_hold_is_lifted_at_the_next_ranking() {
    let (_dir, clone) = world("pool-hold-ticked", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 open\n- [x] T4 done\n- [X] T9 done\n",
    );
    put(
        &clone.join("specs/open/features/451-x/tasks-done.md"),
        "- [x] T5 done\n",
    );
    let common = clone.join(".git");
    let names = |w: &str| {
        w.split(' ')
            .collect::<Vec<_>>()
            .chunks(2)
            .map(|c| c.join(" "))
            .collect::<Vec<_>>()
    };
    l7r_lane::pool_hold::set(
        &common,
        &names("451 T3 451 T4 451 T5 451 T9 999 T1"),
        "the GM's go",
        "t",
    )
    .unwrap();
    l7r_lane::pool_hold::set(&common, &["r7".to_owned()], "the GM's go", "t").unwrap();
    let _ = policy::ranked(&clone, "");
    let held: Vec<String> = l7r_lane::pool_hold::read(&common)
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert_eq!(held, ["451 T3", "999 T1", "r7"]);
    // a ticked task's SCHED_OK pass is dropped as its hold is; an open one's kept
    crate::sched_pass::record(
        &common,
        &[
            ("451 T3".to_owned(), "s".to_owned()),
            ("451 T5".to_owned(), "s".to_owned()),
        ],
        "both wait",
        "t",
    )
    .unwrap();
    let _ = policy::ranked(&clone, "");
    let kept: Vec<String> = crate::sched_pass::read(&common)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(kept, ["451 T3"]);
    // nothing more ticked: the file is left as it was
    let before = std::fs::read_to_string(l7r_lane::pool_hold::path(&common)).unwrap();
    let _ = policy::ranked(&clone, "");
    assert_eq!(
        std::fs::read_to_string(l7r_lane::pool_hold::path(&common)).unwrap(),
        before
    );
}

// One asking reads the lane's log and the pool's log once (`lane_wake::Reading`), its ranking (`facts::Reads`) among the readers. It
// keeps no `SCHED_OK`, so the next asking names the pick again, each log still parsed once.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_pool_idle_stop_parses_each_log_once_and_keeps_no_sched_ok() {
    let (_dir, clone) = world("stop-reads", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 open\n- [ ] T6 open\n",
    );
    let common = clone.join(".git");
    let count = |name: &str| {
        l7r_lane::lane_log::PARSED.with_borrow(|p| {
            p.iter()
                .filter(|f| f.file_name().is_some_and(|n| n == name))
                .count()
        })
    };
    let stop = |skip: &str| {
        l7r_lane::lane_log::PARSED.with_borrow_mut(Vec::clear);
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        let v = idle_past_in(&clone, 3, skip, &read);
        let _ = (read.lane().len(), read.pool().len());
        (v, count("lane.jsonl"), count(POOL_LOG))
    };
    // a `SCHED_OK` naming the pick passes it over
    let (v, lane, pool) = stop("451 T3 waits on its hand-in");
    assert!(
        matches!(&v, Verdict::Idle(i) if picked(i) == "451 T6"),
        "{v:?}"
    );
    assert_eq!((lane, pool), (1, 1));
    // the next asking names it again: nothing was kept
    assert!(!common.join(crate::sched_pass::FILE).exists());
    let (v, lane, pool) = stop("");
    assert!(
        matches!(&v, Verdict::Idle(i) if picked(i) == "451 T3"),
        "{v:?}"
    );
    assert_eq!((lane, pool), (1, 1));
}

// The walk asks each ranked pick in turn and names the first its question clears, the picks above it said passed with
// their refusal; where it refuses every one, the ranking's first is the verdict and its refusal the walk's.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn the_walk_names_the_first_pick_its_question_clears() {
    let (_dir, clone) = world("walk", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 open\n- [ ] T6 open\n",
    );
    let read = l7r_lane::lane_wake::Reading::new(clone.join(".git"));
    let refuse = |which: &'static [&'static str]| {
        move |p: &crate::handout::Pick| {
            p.tasks
                .iter()
                .any(|t| which.contains(&t.as_str()))
                .then(|| format!("{} refused", p.tasks.join(",")))
        }
    };
    let w = idle_walk_in(&clone, 3, "", &read, refuse(&["T3"]));
    assert!(
        matches!(&w.verdict, Verdict::Idle(i) if picked(i) == "451 T6"),
        "{w:?}"
    );
    assert_eq!(
        (w.passed, w.refused),
        (vec![("451 T3".to_owned(), "T3 refused".to_owned())], None)
    );
    // every pick refused: the first named, its refusal the walk's
    let w = idle_walk_in(&clone, 3, "", &read, refuse(&["T3", "T6"]));
    assert!(
        matches!(&w.verdict, Verdict::Idle(i) if picked(i) == "451 T3"),
        "{w:?}"
    );
    assert_eq!(
        (w.passed, w.refused),
        (Vec::new(), Some("T3 refused".to_owned()))
    );
    // nothing to hand out: quiet, nothing asked
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [x] T3 landed\n",
    );
    let w = idle_walk_in(&clone, 3, "", &read, refuse(&["T3"]));
    assert_eq!((w.verdict, w.refused), (Verdict::Quiet, None));
}

// The walk over no work at all asks nothing and names no pick.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn the_walk_over_no_work_asks_nothing_and_names_no_pick() {
    let mut asked = 0;
    let got = served(&[], &mut |_: &crate::handout::Pick| {
        asked += 1;
        Some(String::new())
    });
    assert!(got.is_none());
    assert_eq!(asked, 0);
}

// The Rust set and the light set are filled apart. With the Rust count full, or no Rust tree free, the walk names the first
// light pick, the Rust work above it passed over and the light tree it would be made at named; with the light set full it names the
// first Rust pick; with both full it is quiet.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn the_walk_fills_the_rust_set_and_the_light_set_apart() {
    let (_dir, clone) = world("walk-light", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 [kind: local/tooling] code\n- [ ] T6 [kind: docs/tooling] a guide\n",
    );
    let common = clone.join(".git");
    let at = |name: &str| {
        let p = clone.join(".worktrees").join(name);
        std::fs::create_dir_all(&p).unwrap();
        p.to_string_lossy().into_owned()
    };
    let named = |trees: &[Tree], builders: usize| {
        l7r_text::builder_pool::write(&common, trees).unwrap();
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        let walk = |v: Verdict| match v {
            Verdict::Idle(i) => {
                let tree = i.tree.file_name().unwrap_or_default();
                (picked(&i), tree.to_string_lossy().into_owned())
            }
            _ => (String::new(), String::new()),
        };
        let session = walk(idle_walk_in(&clone, builders, "", &read, |_| None::<String>).verdict);
        let runner = walk(
            runner_walk_in(
                &clone,
                (builders, l7r_lane::tiers::lights(&common)),
                &read,
                |_| None::<String>,
            )
            .verdict,
        );
        (session, runner)
    };
    let (b1, b2) = (at("b1"), at("b2"));
    let (l1, l2) = (at("light1"), at("light2"));
    let code = ("451 T3".to_owned(), "b1".to_owned());
    let light = |n: &str| ("451 T6".to_owned(), n.to_owned());
    let quiet = (String::new(), String::new());
    let busy = |p: &str| tree(p, "461", &["T81"]);
    let free = |p: &str| tree(p, "", &[]);
    // both open: the ranking's first
    assert_eq!(named(&[free(&b1)], 3), (code.clone(), code.clone()));
    // the Rust count full, a Rust tree free: the session's walk names the light pick, the runner's asks the handout of each
    assert_eq!(
        named(&[busy(&b2), free(&b1)], 1),
        (light("c-light1"), code.clone())
    );
    // no Rust tree free, fewer than the count: a new one is room, so both name the first Rust pick, at no tree yet
    let new = ("451 T3".to_owned(), String::new());
    assert_eq!(named(&[busy(&b2)], 3), (new.clone(), new));
    // as many as the count: both name the light pick, at a free light tree where one is on disk
    assert_eq!(
        named(&[busy(&b2)], 1),
        (light("c-light1"), light("c-light1"))
    );
    assert_eq!(
        named(&[busy(&b2), free(&l1)], 1),
        (light("light1"), light("light1"))
    );
    // the light set full is no place of the Rust count's: the Rust pick
    let full = [busy(&l1), busy(&l2), free(&b1)];
    assert_eq!(named(&full, 1), (code.clone(), code));
    // both full
    let full = [busy(&l1), busy(&l2), busy(&b2)];
    assert_eq!(named(&full, 1), (quiet.clone(), quiet.clone()));
    // a light count of 0: the docs task is a Rust builder's, and a full Rust set is quiet
    crate::builder_queue::light::record(&common, 0);
    assert_eq!(named(&[busy(&b2)], 1), (quiet.clone(), quiet.clone()));
    let (session, _) = named(&[busy(&b2), free(&b1)], 1);
    assert_eq!(session, quiet);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [x] T3 [kind: local/tooling] code\n- [ ] T6 [kind: docs/tooling] a guide\n",
    );
    assert_eq!(named(&[free(&b1)], 3).0, light("b1"));
}

// A light task's owed repair is named at a light tree with the light count reached, as a Rust task's passes the Rust count.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_light_task_s_owed_repair_is_walked_past_the_light_count() {
    let (_dir, clone) = world("walk-light-repair", OPEN, POOL);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        "- [ ] T3 [kind: docs/tooling] a guide\n- [ ] T9 [kind: docs/tooling] a guide sent back\n",
    );
    let common = clone.join(".git");
    crate::builder_queue::light::record(&common, 1);
    let at = |name: &str| {
        let p = clone.join(".worktrees").join(name);
        std::fs::create_dir_all(&p).unwrap();
        p.to_string_lossy().into_owned()
    };
    let trees = [
        tree(&at("light1"), "461", &["T81"]),
        tree(&at("b1"), "", &[]),
    ];
    l7r_text::builder_pool::write(&common, &trees).unwrap();
    let walk = || {
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        match runner_walk_in(&clone, (3, 1), &read, |_| None::<String>).verdict {
            Verdict::Idle(i) => (picked(&i), i.tree.file_name().unwrap().to_owned()),
            _ => (String::new(), std::ffi::OsString::new()),
        }
    };
    // the light count reached: the docs task waits, the free Rust tree no place of its own
    assert_eq!(walk().0, "");
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"repair\": \"r9\", \"feature\": \"451-x\", \"tasks\": [\"T9\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234569\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}\n",
    );
    put(
        &common.join("l7r-lane/lane.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234569\", \"repair\": \"r9\", \"why\": \"red\"}\n",
    );
    let (tasks, at) = walk();
    assert!(tasks.contains("T9"), "{tasks}");
    // the light tree it would be made at, as this layout names one
    assert_eq!(at, "c-light1");
}
