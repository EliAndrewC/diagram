// Under `make designate` the ranking offers the designated work alone, in its own order: what was named, what it waits on, what came of it,
// each repair and each new showstopper. Everything else is passed over and nothing is held.

use super::*;
use crate::builder_queue::policy::ahead::Lines;
use crate::builder_queue::policy::designated::{self, standing, LAST, OFF, OUTSIDE, REPAIR};
use karo_lane::pool_hold;
use karo_lane::pool_hold::designated::{change, filed, Designated, OF_REPAIR, SHOWSTOPPER};

pub(super) const UTC: &str = "2026-12-27T15:00:00Z";

pub(super) fn designate(clone: &Path, names: &[&str], last: &[&str]) {
    let of = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
    let d = Designated {
        names: of(names),
        last: of(last),
        utc: UTC.to_owned(),
        changed: UTC.to_owned(),
        ..Designated::default()
    };
    change(&clone.join(".git"), |was| *was = Some(d)).unwrap();
}

pub(super) fn tasks(clone: &Path, feature: &str, lines: &str) {
    let dir = clone.join("specs/open/features").join(feature);
    karo_os::testkit::tasks::put(&dir, lines);
    put(&dir.join("spec.md"), OPEN_SPEC);
}

fn why_of(r: &Ranking, name: &str) -> Option<String> {
    let of = r.passed.iter().find(|p| p.name == name);
    of.map(|p| p.why.clone())
}

fn why_in(clone: &Path, name: &str) -> Option<String> {
    standing(clone)?.member(name).map(|m| m.why.clone())
}

fn come_of(clone: &Path, name: &str, of: &[&str], why: Option<&str>) {
    let of: Vec<String> = of.iter().map(|n| (*n).to_owned()).collect();
    assert!(filed(&clone.join(".git"), name, &of, why).unwrap());
}

// SC-001. Would catch: any way in that is missed, an unrelated task of a higher class offered or held, a showstopper that stood before
// taken in, and the members ordered by how they were named.
// Asserts POOL_TREES_KEPT_BUSY.designated_only, BUILDER_SCHEDULING_POLICY.rank_order.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn only_the_designated_work_and_what_comes_of_it_is_offered() {
    let (_dir, clone) = world("designated", "");
    let git = clone.join(".git");
    tasks(
        &clone,
        "462-efficiency-backlog",
        "- [ ] T533 [waits-on: F470.T1] disk\n- [ ] T550 [perf] faster\n- [ ] T301 disk\n",
    );
    tasks(&clone, "470-dep", "- [ ] T1 needed\n- [ ] T2 [blocking] stood before\n- [ ] T3 a follow-up\n- [ ] T4 its own follow-up\n- [ ] T5 [perf] unrelated\n- [ ] T6 [blocking] tagged since\n- [ ] T7 of a repair\n- [ ] T8 needed by a member\n- [ ] T9 unrelated\n");
    let before = names(&ranked(&clone, "").work);
    assert!(before.contains(&"470 T5".to_owned()), "{before:?}");
    designate(&clone, &["461 T81", "462"], &[]);
    // one filed after, in the designated feature
    tasks(&clone, "462-efficiency-backlog", "- [ ] T533 [waits-on: F470.T1] disk\n- [ ] T550 [perf] faster\n- [ ] T301 disk\n- [ ] T560 filed since\n");
    come_of(&clone, "470 T3", &["461 T81"], None);
    come_of(&clone, "470 T4", &["470 T3"], None);
    come_of(&clone, "470 T6", &[], Some(SHOWSTOPPER));
    come_of(&clone, "470 T7", &[], Some(OF_REPAIR));
    come_of(&clone, "470 T8", &["462 T533"], None);
    assert_eq!(pool_hold::hold_filed(&git, "470 T9", UTC).unwrap(), None);
    assert!(pool_hold::read(&git).is_empty());
    let r = ranked(&clone, "");
    let all = names(&r.work);
    // the repair, then the policy's own order: the showstopper, performance, and the rest
    assert_eq!(all[..3], ["462 T301", "470 T6", "462 T550"], "{all:?}");
    let mut rest = all[3..].to_vec();
    rest.sort();
    assert_eq!(
        rest,
        ["461 T81", "462 T301", "462 T560", "470 T1", "470 T3", "470 T4", "470 T7", "470 T8"]
    );
    assert_eq!(why_of(&r, "470 T2").as_deref(), Some(OFF));
    assert_eq!(why_of(&r, "470 T5").as_deref(), Some(OFF));
    assert_eq!(
        why_in(&clone, "470 T1").as_deref(),
        Some("462 T533 waits on it")
    );
    assert_eq!(why_in(&clone, "470 T4").as_deref(), Some("come of 470 T3"));
    assert_eq!(why_in(&clone, "470 T9"), None);
    let run = r.run.unwrap();
    assert!(run.standing().unwrap().contains("make designate"));
    assert!(run.done().is_none());
    // the priority puts a member first after the showstopper, and one outside is dropped like any other
    let first = ["470 T9".to_owned(), "462 T560".to_owned()];
    pool_hold::run::write_priority(&git, &first, UTC).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert_eq!(all[1..3], ["470 T6", "462 T560"], "{all:?}");
    assert!(!all.contains(&"470 T9".to_owned()));
    // a brief's line says why its task is in, or that it is not
    let why = |t: &str, repair| designated::why(&clone, "470", &[t.to_owned()], repair).unwrap();
    assert_eq!(why("T6", false), SHOWSTOPPER);
    assert_eq!(why("T9", false), OUTSIDE);
    assert_eq!(why("T9", true), REPAIR);
    // the end leaves the ordinary ranking and no hold
    change(&git, |d| d.as_mut().unwrap().reset = Some(1)).unwrap();
    assert!(names(&ranked(&clone, "").work).contains(&"470 T5".to_owned()));
    assert!(standing(&clone).is_none() && pool_hold::read(&git).is_empty());
    assert!(designated::why(&clone, "470", &["T6".to_owned()], false).is_none());
}

// Would catch: a ring of waits walked for ever, a done member's follow-up lost, a task dropped with its cause still in, and a wait on a
// whole feature, or a line that lands before a member, not followed.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn waits_are_followed_to_their_end_and_a_dropped_cause_takes_its_own_out() {
    let (_dir, clone) = world("designated-walk", "");
    tasks(&clone, "470-dep", "- [x] T1 done\n- [x] T2 done (after T1)\n- [ ] T3 of T1\n- [ ] T4 (waits: T5) a ring\n- [ ] T5 (waits: T4) a ring\n- [ ] T6 lands before F480.T1\n- [ ] T7 plain\n");
    tasks(&clone, "480-other", "- [ ] T1 plain\n- [ ] T2 more\n");
    tasks(&clone, "490-more", "- [x] T1 done\n- [ ] T2 of 470 T1\n");
    designate(&clone, &["470 T4", "480", "490", "470 T2"], &[]);
    come_of(&clone, "470 T3", &["470 T1"], None);
    let names_in = |clone: &Path| -> Vec<String> {
        let set = standing(clone).unwrap();
        set.members.into_iter().map(|m| m.name).collect()
    };
    assert_eq!(
        names_in(&clone),
        ["470 T3", "470 T4", "470 T5", "470 T6", "480 T1", "480 T2", "490 T2"]
    );
    designate(&clone, &["470 T4"], &[]);
    assert_eq!(names_in(&clone), ["470 T4", "470 T5"]);
    // every task done is said, and nothing else handed out
    designate(&clone, &["470 T1"], &[]);
    answered(&clone);
    let r = ranked(&clone, "");
    assert!(r.work.is_empty(), "{:?}", names(&r.work));
    let done = r.run.unwrap().done().unwrap();
    assert!(
        done.contains("the designated work is done (470 T1)"),
        "{done}"
    );
}

// SC-005. Would catch: last work handed out while other work is to be done, or held back for good by a held task and one that waits on it.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only, BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_last_ones_wait_for_every_other_member_but_a_held_one() {
    let (_dir, clone) = world("designated-last", "");
    let git = clone.join(".git");
    answered(&clone);
    tasks(&clone, "470-dep", "- [ ] T1 plain\n- [ ] T2 held\n- [ ] T3 (waits: T2) behind it\n- [ ] T4 needed by both\n- [ ] T5 (after T4) plain\n");
    tasks(
        &clone,
        "480-other",
        "- [ ] T1 [perf] faster\n- [ ] T2 (after F470.T4) more\n",
    );
    designate(&clone, &["470"], &["480"]);
    pool_hold::set(&git, &["470 T2".to_owned()], "the GM's go", UTC).unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    assert_eq!(all, ["470 T1", "470 T4"], "{all:?}");
    assert_eq!(why_of(&r, "480 T1").as_deref(), Some(LAST));
    let set = standing(&clone).unwrap();
    assert!(set.waits && set.member("480 T1").unwrap().last);
    assert!(!set.member("470 T4").unwrap().last);
    tasks(&clone, "470-dep", "- [x] T1 plain\n- [ ] T2 held\n- [ ] T3 (waits: T2) behind it\n- [x] T4 needed\n- [x] T5 plain\n");
    assert_eq!(names(&ranked(&clone, "").work), ["480 T1", "480 T2"]);
}

// D8. Would catch: a member kept from starting by a tree whose builder stopped, for work nobody starts again; and a crate shared with a
// builder still at work.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_tree_left_by_work_outside_the_set_holds_no_member_back() {
    let (_dir, clone) = world("designated-left", "");
    let git = clone.join(".git");
    answered(&clone);
    let touching = "[touches: rust/guard/shared/lane/src/a.rs]";
    tasks(
        &clone,
        "470-dep",
        &format!("- [ ] T1 {touching} a member\n"),
    );
    tasks(&clone, "480-other", &format!("- [ ] T1 {touching} left\n"));
    let at = clone.join(".worktrees/b0");
    let mut held = tree(&at.to_string_lossy(), "480", &["T1"]);
    held.since = "2026-12-27T01:00:00Z".to_owned();
    karo_text::builder_pool::write(&git, &[held]).unwrap();
    designate(&clone, &["470"], &[]);
    let brief = |utc: &str, more: &str| {
        let line = format!(
            "{{\"utc\": \"{utc}\", \"event\": \"brief\", \"tree\": \"{}\"{more}}}\n",
            at.display()
        );
        put(&git.join("builder-pool.log"), &line);
    };
    // just briefed, its builder is being started
    let now = karo_os::iso::utc(karo_os::iso::now() as u64);
    brief(&now, "");
    assert!(names(&ranked(&clone, "").work).is_empty());
    brief("2026-12-27T01:00:01Z", "");
    assert_eq!(names(&ranked(&clone, "").work), ["470 T1"]);
    // a lane repair's tree is the lane's own work
    brief("2026-12-27T01:00:01Z", ", \"repair\": \"r9\"");
    assert!(names(&ranked(&clone, "").work).is_empty());
}

// Would catch: a way of writing a task or a feature read as another, and a filing's place read before its box is on staging.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn the_names_are_read_as_tasks_and_features() {
    let of = |t: &str| designated::names(t);
    assert_eq!(
        of("530 T09 T10, 503 F461.T81 S2117 531-designated-work").unwrap(),
        [
            "530 T09",
            "530 T10",
            "503",
            "461 T81",
            "standalone S2117",
            "531"
        ]
    );
    assert_eq!(
        of("T9").unwrap_err(),
        "T9 names no feature: give <feature> T9"
    );
    assert!(of("S2117 T9").is_err());
    assert_eq!(of("word").unwrap_err(), "word is no task and no feature");
    let (_dir, clone) = world("designated-takes", "");
    designate(&clone, &["462", "461 T81"], &[]);
    let set = standing(&clone).unwrap();
    assert!(set.takes("462 T999", &[]) && set.takes("470 T1", &["461 T81".to_owned()]));
    assert!(!set.takes("470 T1", &["461 T82".to_owned()]));
    assert!(
        set.outside(&tree("b0", "461", &["T76"])) && !set.outside(&tree("b0", "498", &["461:T81"]))
    );
}

// Would catch: a priority or an empty tree of work outside the set told of, or one of a member, open or done, kept quiet.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn what_stands_still_is_told_of_the_members_alone() {
    let (_dir, clone) = world("designated-told", "");
    tasks(
        &clone,
        "470-dep",
        "- [ ] T1 a member\n- [x] T2 done\n- [ ] T3 outside\n",
    );
    tasks(&clone, "480-other", "- [ ] T1 a last one\n");
    designate(&clone, &["470 T1", "470 T2"], &["480"]);
    let set = standing(&clone).unwrap();
    let told = |n: &str| set.told(n);
    assert!(told("470 T1") && told("470 T2"));
    assert!(!told("470 T3") && !told("480 T1"));
    let tree = |feature: &str, tasks: &[&str]| karo_text::builder_pool::Tree {
        tree: "/w/b1".into(),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: UTC.to_owned(),
    };
    assert!(set.untold(&tree("470", &["T3"])));
    for in_it in [&["T3", "T1"][..], &["T2"], &["480:T1"]] {
        assert!(!set.untold(&tree("470", in_it)), "{in_it:?}");
    }
    // a tool's tree is no task's
    let lane = karo_text::builder_pool::Tree {
        tree: "/w/land".into(),
        ..tree("", &["lane"])
    };
    assert_eq!(set.untold(&lane), !lane.reserved());
}

// Would catch a wait that names another feature's task by its whole id, `F480.T3`, read as none.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only, BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_wait_on_a_whole_id_is_read() {
    let mut lines = Lines::new(&|_| None);
    let said = lines.said(
        "470",
        "(waits: F480.T3) x, once F490.T4 lands, after F500.T5",
    );
    let on: Vec<String> = said.iter().map(|(k, t, _)| format!("{k} {t}")).collect();
    assert_eq!(on, ["480 T3", "500 T5", "490 T4"]);
}

// A finished task's whole text is read for what it waited on, line by line. Would catch: a wait past the text's first line lost, one beside
// words that name no task, or a name read across the end of a line.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_wait_is_read_on_any_line_of_a_text() {
    let mut lines = Lines::new(&|_| None);
    let said = lines.said(
        "470",
        "x\nafter all of it, after S7 and\nonce T8 lands; once Fred is in, after 490 T9\nlooked at after\nT10, after",
    );
    let on: Vec<String> = said.iter().map(|(k, t, _)| format!("{k} {t}")).collect();
    assert_eq!(on, ["standalone S7", "490 T9", "470 T8"]);
}

// Would catch: a box not found by its id written another way, the later of two that write one id taken, or a line that lands before a task
// lost from the lines looked through.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_box_is_found_by_its_id_and_the_first_of_two_is_taken() {
    let load = |key: &str| {
        let line = |id: &str, text: &str| (id.to_owned(), text.to_owned());
        (key == "470").then(|| {
            vec![
                line("T05", "the first"),
                line("T5", "the second"),
                line("T6", "lands before T5"),
                line("T7", "lands before noon"),
            ]
        })
    };
    let mut lines = Lines::new(&load);
    let first = Some(("T05".to_owned(), "the first".to_owned()));
    assert_eq!(lines.boxed("470", "T5"), first);
    assert_eq!(lines.boxed("470", "S5"), None);
    assert_eq!(lines.boxed("480", "T5"), None);
    let ahead = lines.ahead("470", "T5");
    let on: Vec<String> = ahead.iter().map(|(k, t, _)| format!("{k} {t}")).collect();
    assert_eq!(on, ["470 T6"]);
}

// Would catch: a task under way dropped with its feature, one nobody is at kept in, and what comes of a finishing one taken in.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_task_under_way_as_its_work_is_taken_off_finishes() {
    use crate::builder_queue::policy::designated::{cut_off, FINISHING};
    let (_dir, clone) = world("designated-finishing", "");
    tasks(&clone, "470-dep", "- [ ] T1 comes of it\n- [ ] T2 other\n");
    let of = |names: &[&str]| Designated {
        names: names.iter().map(|n| (*n).to_owned()).collect(),
        ..Designated::default()
    };
    // b0 holds 461 T76
    let (was, mut now) = (of(&["461", "470 T2"]), of(&["470 T2"]));
    assert_eq!(cut_off(&clone, &was, &now), ["461 T76"]);
    assert!(cut_off(&clone, &was, &was).is_empty());
    now.finishing = vec!["461 T76".to_owned()];
    now.parents
        .insert("470 T1".to_owned(), vec!["461 T76".to_owned()]);
    change(&clone.join(".git"), |d| *d = Some(now)).unwrap();
    let set = standing(&clone).unwrap();
    assert_eq!(set.member("461 T76").unwrap().why, FINISHING);
    assert!(set.member("461 T81").is_none() && set.member("470 T1").is_none());
    assert!(!set.takes("470 T9", &["461 T76".to_owned()]));
    std::fs::remove_file(clone.join(".git/builder-pool.json")).unwrap();
    assert!(cut_off(&clone, &was, &of(&[])).is_empty());
}

// Would catch: the set asking git for each feature handed in, or for the task files again at each done task it names, which with some
// hundred features and thousands of standalone files made `make designate` take 39 s to 3 min (S2672).
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn the_set_asks_git_no_more_for_more_features_and_done_tasks() {
    use karo_os::testkit::git::asked;
    let asks = |tag: &str, many: usize| {
        let (_dir, clone) = world(tag, "");
        let common = clone.join(".git");
        let mut log = String::new();
        let own = |at: &str, n: usize| {
            put(
                &clone.join(format!("specs/{at}/standalone-tasks/S{n}.md")),
                &format!("---\nid: S{n}\ntitle: own work\ntype: Lane\n---\n\nWhy.\n"),
            );
        };
        own("open", 9);
        for n in 0..many {
            let key = 600 + n;
            tasks(
                &clone,
                &format!("{key}-f"),
                "- [x] T1 done\n- [ ] T2 more\n",
            );
            log += &format!("{{\"utc\": \"2026-11-29T03:49:40Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"{key} T1\", \"commit\": \"{key}\", \"handed_in\": true}}\n");
            own("closed", 700 + n);
        }
        crate::testkit::git(&clone, &["add", "-A"]);
        crate::testkit::git(&clone, &["commit", "-q", "-m", "the tasks"]);
        crate::testkit::git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
        std::fs::write(common.join(karo_text::names::POOL_LOG), log).unwrap();
        let named: Vec<String> = (0..many)
            .map(|n| format!("standalone S{}", 700 + n))
            .collect();
        let named: Vec<&str> = named.iter().map(String::as_str).collect();
        designate(&clone, &named, &[]);
        come_of(&clone, "standalone S9", &[named[0]], None);
        let before = asked();
        let set = standing(&clone).unwrap();
        assert!(set.member("standalone S9").is_some(), "{set:?}");
        asked() - before
    };
    let few = asks("designated-few", 2);
    let more = asks("designated-more", 12);
    // ten more of each, so one question apiece of either would be ten more
    assert!(few > 0 && more < few + 10, "{few} then {more}");
}
