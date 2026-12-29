// THE DEPARTURE REFUSAL: a brief below the scheduling policy's pick is refused naming the pick; a bundle is asked member by member;
// and the refusal says how a pick that waits is quieted.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use karo_text::builder_pool;

use super::{common_of, env, pool_of, run, words, world};
use crate::builder_tree::Env;

// With the record giving feature 9002 every builder, a brief of 9001's T01 is refused BEFORE any tree is taken, naming the pick
// (9002's T05) and the command it owes; `SCHED_OK` with a ground of two words or more passes it, said on stderr and logged
// on the brief's line; a re-brief of the tasks a tree already holds spends no free builder and is no departure; and the pick
// `make builder-next` names is never a brief this refusal turns away.
#[test]
fn a_brief_that_departs_from_the_policy_is_refused_with_the_policy_s_pick() {
    let (dir, root) = world("brief-departs");
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T05 the work given every builder\n- [ ] T06 more of it\n",
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    put(
        &common_of(&root),
        "pool-features.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let mut e = env(&dir);
    let brief = |e: &Env, t: &str, f: &str| run(&words(&[t, f, "fix"]), &root, e, "");
    let no = brief(&e, "T01", "9001");
    assert_eq!(no.code, 2);
    let said = "builder-brief: refused - 9001 T01 departs from the scheduling policy (.settings/builder-policy.toml, FR-011): its pick is 9002 T05 (feature 9002 (all: every builder it can use)), and 9001 T01 ranks below it (feature 9001 (share)). Brief it instead:\n  make builder-brief T=T05 F=9002 KIND=fix\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"9001 T01 past 9002 T05: <why that pick cannot run now: 2+ words, 8+ characters>\"; where it waits, quiet it for every later brief instead: on a task, by waits-on in its own file; on the GM, a lane batch or the session:\n  make pool-hold TASKS=\"9002 T05\" ON=\"<GM:<f>#<row> lane:<batch|repair> session>\" REASON=\"<why>\"\nTo put 9001 T01 first of all: make prioritize T=T01 F=9001\n";
    assert_eq!(no.stderr, said);
    // a departure clears as its pick is taken, so the runner tries it again
    assert!(!karo_lane_facts::builder_brief::stands(&no.stderr));
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a ground of one word is none
    e.sched = "later".to_owned();
    assert_eq!(brief(&e, "T01", "9001").code, 2);
    // nor is one that names another start or another pick
    for other in [
        "9001 T03 past 9002 T05: T05 waits on the GM",
        "9001 T01 past 9002 T06: T06 waits on the GM",
    ] {
        e.sched = other.to_owned();
        assert_eq!(brief(&e, "T01", "9001").code, 2, "{other}");
    }
    e.sched = "9001 T01 past 9002 T05: T05 waits on the GM's answer".to_owned();
    let past = brief(&e, "T01", "9001");
    assert_eq!(past.code, 0, "{}", past.stderr);
    assert!(past.stderr.contains("builder-brief: 9001 T01 departs from the scheduling policy's pick, 9002 T05, on SCHED_OK: 9001 T01 past 9002 T05: T05 waits on the GM's answer\n"), "{}", past.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"sched_ok\":\"9001 T01 past 9002 T05: T05 waits on the GM's answer\""));
    // the tree T01 holds, briefed again with no ground: no free builder spent, no departure
    e.sched.clear();
    let again = brief(&e, "T01", "9001");
    assert_eq!(again.code, 0, "{}", again.stderr);
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // the same text by hand again: it served its one start
    e.sched = "9001 T01 past 9002 T05: T05 waits on the GM's answer".to_owned();
    let spent = brief(&e, "T01", "9001");
    assert_eq!(spent.code, 2, "{}", spent.stdout);
    let head =
        "builder-brief: refused - SCHED_OK serves one start, and this text passed a brief at ";
    let ends = "say why 9002 T05 cannot run now, or brief it instead:\n  make builder-brief T=T05 F=9002 KIND=fix\nTo put 9001 T01 first of all: make prioritize T=T01 F=9001\n";
    let once = spent.stderr.starts_with(head) && spent.stderr.ends_with(ends);
    assert!(once, "{}", spent.stderr);
    // the runner's own brief, its walk's text made afresh for each pick, is asked no earlier use
    e.lane_agent = true;
    assert_eq!(brief(&e, "T01", "9001").code, 0);
    e.lane_agent = false;
    e.sched.clear();
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // what make builder-next names first is never refused: 9002 T05 is the pick, by its brief, and that brief departs from
    // nothing; 9001's tasks are named after all of 9002's
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        crate::tests::OPEN_SPEC,
    );
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
    let briefs: Vec<&str> = next
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("make builder-brief"))
        .collect();
    let want = Some("make builder-brief T=T05 F=9002 KIND=fix");
    assert_eq!(briefs.first().copied(), want, "{next}");
    let after = briefs.iter().skip(2).all(|b| b.contains("F=9001"));
    assert!(after && briefs.len() > 2, "{next}");
    let t06 = next.contains("make builder-brief T=T06 F=9002 KIND=fix   (9002 T06: ");
    assert!(t06, "{next}");
    // a malformed record ranks as the default and every reader says each bad line
    put(
        &common_of(&root),
        "pool-features.txt",
        "9002 bogus note=a test\n",
    );
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
    let bad = "pool-features.txt: `bogus` is no form";
    assert!(next.contains(bad), "{next}");
    put(
        &common_of(&root),
        "pool-features.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let taken = brief(&e, "T05", "9002");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    drop(dir);
}

// A pick that WAITS is quieted for every later brief by one command, where `SCHED_OK` would be given again at each. The refusal
// names it beside `SCHED_OK` - the pick's `make pool-hold ON=`. Held so, the pick moves on.
#[test]
fn a_departure_names_the_command_that_quiets_a_pick_that_waits() {
    let (dir, root) = world("brief-departs-waits");
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T05 the work given every builder\n- [ ] T06 more of it\n",
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    put(
        &common_of(&root),
        "pool-features.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let e = env(&dir);
    let brief = |t: &str, f: &str| run(&words(&[t, f, "fix"]), &root, &e, "");
    let no = brief("T01", "9001").stderr;
    let quiet = "Or, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"9001 T01 past 9002 T05: <why that pick cannot run now: 2+ words, 8+ characters>\"; where it waits, quiet it for every later brief instead: on a task, by waits-on in its own file; on the GM, a lane batch or the session:\n  make pool-hold TASKS=\"9002 T05\" ON=\"<GM:<f>#<row> lane:<batch|repair> session>\" REASON=\"<why>\"\nTo put 9001 T01 first of all: make prioritize T=T01 F=9001\n";
    assert!(no.ends_with(quiet), "{no}");
    // the command run, the pick is held on the question with its line as it was, and the next is named
    let asked = "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"T05?\"}\n";
    put(&root, "specs/open/features/9002-y/gm-review.jsonl", asked);
    karo_records::gm_questions::sync(&root).unwrap();
    let line =
        karo_records::features::tasks::open_text(&root.join("specs/open/features/9002-y")).unwrap();
    let hold = ["9002 T05".to_owned()];
    let on = ["GM:9002#0".to_owned()];
    let p = crate::builder_tree::pool(&root).unwrap();
    crate::pool_hold::on::set(&p, &hold, &on, ("the GM's to approve", "u")).unwrap();
    let after =
        karo_records::features::tasks::open_text(&root.join("specs/open/features/9002-y")).unwrap();
    assert_eq!(after, line);
    let no = brief("T01", "9001").stderr;
    assert!(no.contains("its pick is 9002 T06"), "{no}");
    drop(dir);
}

// A BUNDLE is asked member by member: asked as one piece of work it would take the class of any member, so a member of a class
// would hide the departure of one of none. With 9001 T02 the bugfix pick, a brief of T01 (no class) with T03 (a bugfix) is refused
// naming T01 as the member below the pick; T03 alone, and a bundle holding the pick, are no departure.
#[test]
fn a_bundle_s_brief_is_asked_member_by_member() {
    let (dir, root) = world("brief-bundle-departs");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 the plain work\n- [ ] T02 [bugfix] the pick\n- [ ] T03 [bugfix] another\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        crate::tests::OPEN_SPEC,
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    let e = env(&dir);
    let brief = |t: &str| run(&words(&[t, "9001", "fix"]), &root, &e, "");
    let no = brief("T01,T03");
    assert_eq!(no.code, 2, "{}", no.stderr);
    let said = "builder-brief: refused - 9001 T01,T03 departs from the scheduling policy (.settings/builder-policy.toml, FR-011): its pick is 9001 T02 (class bugfix first, then feature 9001 (share)), and 9001 T01 ranks below it (feature 9001 (share)). Brief it instead:\n  make builder-brief T=T02 F=9001 KIND=fix\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"9001 T01,T03 past 9001 T02: <why that pick cannot run now: 2+ words, 8+ characters>\"; where it waits, quiet it for every later brief instead: on a task, by waits-on in its own file; on the GM, a lane batch or the session:\n  make pool-hold TASKS=\"9001 T02\" ON=\"<GM:<f>#<row> lane:<batch|repair> session>\" REASON=\"<why>\"\nTo put 9001 T01,T03 first of all: make prioritize T=T01,T03 F=9001\n";
    assert_eq!(no.stderr, said);
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    let one = brief("T03");
    assert_eq!(one.code, 0, "{}", one.stderr);
    crate::builder_tree::run(&words(&["release", "T03", "9001"]), &root, &e);
    let holding = brief("T01,T02");
    assert_eq!(holding.code, 0, "{}", holding.stderr);
    drop(dir);
}

// Catches a brief refused for a pick that waits on a date: the runner passed over the priority's first task, whose line names a time
// still ahead, and the brief of the next one was refused for it, so no builder started. The time past, the task is the pick again.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn a_dated_task_first_in_the_priority_is_the_pick_only_once_its_time_has_come() {
    for (time, waits) in [("2999-01-01T00:00Z", true), ("2026-01-01T00:00Z", false)] {
        let (dir, root) = world("brief-departs-dated");
        let tasks = format!("- [ ] T05 [kind: mechanism/tooling] (waits: {time}) counted first\n- [ ] T06 the next of it\n");
        task_files(&root.join("specs/open/features/9002-y"), &tasks);
        karo_gate_task_tree::world::filed_on_develop(&root);
        let common = common_of(&root);
        let record = "9002 all note=the GM, 2026-11-28, a test's words\n";
        put(&common, "pool-features.txt", record);
        let first = ["9002 T05".to_owned()];
        karo_lane::pool_hold::run::write_priority(&common, &first, "2026-12-24T03:00:00Z").unwrap();
        // the ranking the runner walks, and the brief of what it picks there
        let r = karo_queue::builder_queue::policy::ranked(&root, "");
        let pick = r.work.first().map(|w| w.work.name());
        let named = if waits { "9002 T06" } else { "9002 T05" };
        assert_eq!(pick.as_deref(), Some(named));
        let brief = run(&words(&["T06", "9002", "fix"]), &root, &env(&dir), "");
        let refused = brief.stderr.contains("its pick is 9002 T05");
        assert_eq!(
            (brief.code == 0, refused),
            (waits, !waits),
            "{}",
            brief.stderr
        );
        drop(dir);
    }
}
