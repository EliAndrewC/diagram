// `make designate`: the set named, changed, listed and ended; the GM's words lifting a hold, a pause left standing, and a run list never
// beside it.

use karo_gate_core::ci::fixtures::{put, task_files};
use karo_lane::pool_hold::{self, designated};
use karo_os::tempdir::TempDir;

use super::{run, Words};
use crate::told::layout_world;
use crate::world::common_of;

const UTC: &str = "2026-12-27T15:00:00Z";

fn none(_: &str) -> Option<String> {
    None
}

fn work(names: &str) -> Words {
    Words {
        work: names.to_owned(),
        ..Words::default()
    }
}

// A checkout whose feature 9001 has seven open tasks, one of them a showstopper and one a bug of the status line.
fn world(tag: &str) -> (crate::told::Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 after T02\n- [ ] T04 [blocking] stood before\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 [bugfix] the status line miscounts\n- [x] T09 done\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    (dir, root)
}

fn ask(root: &std::path::Path, w: &Words) -> String {
    let r = run(root, w, &none, UTC);
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

fn no(root: &std::path::Path, w: &Words) -> String {
    let r = run(root, w, &none, UTC);
    assert_eq!(r.code, 2, "{}", r.stdout);
    r.stderr
}

// Would catch: a name that stays held without its hold said, a hold lifted with no word of the GM's or for LAST= alone kept, a hold on
// a member he did not name lifted, a member or its reason not listed, and an end that leaves something behind.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn work_is_set_changed_listed_and_ended() {
    let (_dir, root) = world("designate-verb");
    let common = common_of(&root);
    let nothing = ask(&root, &Words::default());
    assert!(nothing.starts_with("designate: nothing is designated"));
    let clear = Words {
        clear: true,
        ..Words::default()
    };
    assert!(ask(&root, &clear).contains("nothing to end"));
    let hold = |t: &[&str]| {
        let t: Vec<String> = t.iter().map(|t| format!("9001 {t}")).collect();
        pool_hold::set(&common, &t, "wait for the go", "t").unwrap();
    };
    hold(&["T01", "T02", "T05"]);
    let set = ask(&root, &work("9001 T01 T03"));
    assert!(set.contains(
        "9001 T01 stays held (wait for the go) - GM=\"<his words>\" beside its name lifts"
    ));
    assert!(set.contains("  9001 T01 (designated) - HELD: wait for the go"));
    assert!(set.contains("  9001 T02 (9001 T03 waits on it) - HELD: wait for the go"));
    assert!(set.contains("outside it, which stood before: 9001 T04, 9001 T07 - "));
    assert!(set.contains("which the first usage reading gives"), "{set}");
    assert!(!set.contains("9001 T06"), "{set}");
    // his words lift what he names, by ADD= and by LAST= alike, and nothing else
    let gm = |add: &str, last: &str| Words {
        add: add.to_owned(),
        last: last.to_owned(),
        gm: "do T01".to_owned(),
        ..Words::default()
    };
    let lifted = ask(&root, &gm("9001 T01", "9001 T05"));
    assert!(lifted.contains(
        "9001 T01, 9001 T05 lifted from make pool-hold's hold - designated in the GM's words"
    ));
    assert!(lifted.contains("designate: last, 9001 T05"), "{lifted}");
    assert!(lifted.contains("  9001 T05 (designated) - last, waits until every other one"));
    assert!(lifted.contains("  9001 T02 (9001 T03 waits on it) - HELD"));
    // moved from the last ones to the rest, and what is dropped takes what was in on its account with it
    assert!(!ask(&root, &gm("9001 T05", "9001 T05")).contains("designate: last"));
    let drop = Words {
        drop: "9001 T03".to_owned(),
        ..Words::default()
    };
    let left = ask(&root, &drop);
    assert!(!left.contains("9001 T02"), "{left}");
    assert_eq!(
        designated::read(&common).unwrap().names,
        ["9001 T01", "9001 T05"]
    );
    // named for the end alone, with the rest held, they wait for nothing
    ask(&root, &work("9001 T01"));
    hold(&["T01"]);
    let last = ask(
        &root,
        &Words {
            last: "9001 T06".to_owned(),
            ..Words::default()
        },
    );
    assert!(last.contains("  9001 T06 (designated) - last\n"), "{last}");
    let ended = ask(&root, &clear);
    assert!(ended.contains("ended (9001 T01, 9001 T06)"), "{ended}");
    assert!(designated::recorded(&common).is_none());
    let log = std::fs::read_to_string(common.join("builder-pool.log")).unwrap();
    assert!(log.contains("\"event\":\"designated\"") && log.contains("\"ended\""));
}

// Would catch: a category's hold said to be lifted by his words, a feature whose tasks are done listed as open work, and a list that an
// older tree set beside the designation not named.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_category_s_hold_stays_and_a_done_set_and_an_older_tree_s_list_are_said() {
    let (_dir, root) = world("designate-category");
    let common = common_of(&root);
    let category = |k: &str| match k {
        "CATEGORY" => "F9001".to_owned(),
        "REASON" => "the category waits".to_owned(),
        _ => String::new(),
    };
    let r = super::super::category::cli(&root, &category, (false, UTC));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let mut w = work("9001 T01");
    w.gm = "T01".to_owned();
    let said = ask(&root, &w);
    assert!(said.contains("its category is on hold, which no designation lifts"));
    let names = [("9001 T02".to_owned(), None)];
    pool_hold::run::set(&common, &names, ("older", "u"), (false, 0, 0)).unwrap();
    assert!(ask(&root, &Words::default()).contains("a run list since u stands under it"));
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 one\n");
    let done = ask(&root, &Words::default());
    assert!(done.contains("every task of it is done"), "{done}");
}

// Would catch: a pause lifted by designating, the designation ended by the pause's end, and either command taking the other's place.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_pause_stands_beside_it_and_a_run_list_does_not() {
    let (_dir, root) = world("designate-pause");
    let common = common_of(&root);
    pool_hold::pause(&common, "the soft cap", "t").unwrap();
    let set = ask(&root, &work("9001"));
    assert!(set.contains("the pool stays paused since t (the soft cap)"));
    assert!(pool_hold::paused(&common).is_some());
    let on = super::super::resume(&root);
    assert!(on.stdout.contains("the pause since t lifted"));
    assert_eq!(designated::read(&common).unwrap().names, ["9001"]);
    let list = |tasks: &str, clear| {
        let w = super::super::run::Words {
            tasks: tasks.to_owned(),
            clear,
            ..super::super::run::Words::default()
        };
        super::super::run::run(&root, &w, UTC)
    };
    let refused = list("9001 T01", false);
    assert!(refused.stderr.contains("make designate CLEAR=1"));
    designated::change(&common, |d| *d = None).unwrap();
    assert_eq!(list("9001 T01", false).code, 0);
    let refused = no(&root, &work("9001"));
    assert!(refused.contains("make pool-run CLEAR=1"), "{refused}");
}

// Would catch: a reset moved by a later reading, or the week's end passed with the old set still said to stand.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn the_reading_at_hand_gives_the_reset_and_a_past_one_ends_it() {
    let (_dir, root) = world("designate-reset");
    let common = common_of(&root);
    let caps = TempDir::new("designate-caps");
    let env = |k: &str| (k == "USAGE_CAP_DIR").then(|| caps.path().to_string_lossy().into_owned());
    let reading = |at: u64| {
        let v = serde_json::json!({"seven_day": 40.0, "seven_day_resets_at": at, "account": {"uuid": "a", "name": "n"}});
        std::fs::write(caps.path().join("latest-s.json"), v.to_string()).unwrap();
    };
    reading(4_000_000_000);
    let set = run(&root, &work("9001"), &env, UTC).stdout;
    assert!(set.contains("it ends at the week's usage reset, 2096-"));
    reading(4_100_000_000);
    let mut add = Words::default();
    add.add = "9001 T01".to_owned();
    run(&root, &add, &env, UTC);
    let reset = || designated::recorded(&common).and_then(|d| d.reset);
    assert_eq!(reset(), Some(4_000_000_000));
    designated::change(&common, |d| d.as_mut().unwrap().reset = Some(1)).unwrap();
    let past = ask(&root, &Words::default());
    assert!(past.contains("ended with its week's usage reset"), "{past}");
    assert!(past.contains("nothing is designated") && reset().is_none());
}

// Would catch: a word that names nothing written down, and a record that cannot be written passed off as set or ended.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_word_that_names_nothing_is_refused_and_a_failed_write_is_said() {
    let (_dir, root) = world("designate-no");
    let common = common_of(&root);
    for (name, why) in [
        ("word", "word is no task and no feature"),
        ("777", "777 is no feature"),
        ("9001 T09", "9001 T09 is done"),
        ("9001 T77", "9001 T77 has no open box"),
    ] {
        let said = no(&root, &work(name));
        assert!(said.contains(why) && said.contains("nothing set"), "{said}");
    }
    let drop = Words {
        drop: "9001 T01".to_owned(),
        ..Words::default()
    };
    assert!(no(&root, &drop).contains("nothing is designated to change"));
    let nowhere = TempDir::new("designate-nowhere");
    assert!(no(nowhere.path(), &work("9001")).starts_with("designate: "));
    assert!(super::cli(nowhere.path()).code != 0);
    // a directory where the lock would be
    std::fs::create_dir(common.join(format!("{}.lock", designated::FILE))).unwrap();
    let clear = Words {
        clear: true,
        ..Words::default()
    };
    for w in [&work("9001"), &clear] {
        let r = run(&root, w, &none, UTC);
        assert_eq!(r.code, 1, "{}", r.stdout);
        assert!(r.stderr.contains("designate: not written - "));
    }
}

// Would catch: a goal that sets work by itself, a task that serves it not shown, one left out with no reason, or shown as open once it was
// taken or left; a listing that ranks unasked, or says a task can start that no ranking was asked about.
// Asserts POOL_TREES_KEPT_BUSY.designated_for_a_goal.
#[test]
fn a_goal_prints_what_serves_it_to_take_or_leave() {
    let (_dir, root) = world("designate-goal");
    let common = common_of(&root);
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T1 fewer tokens\n- [ ] T2 tokens again\n- [ ] T3 token three\n- [ ] T4 none of it\n",
    );
    let goal = |goal: &str, w: Words| Words {
        goal: goal.to_owned(),
        ..w
    };
    let leave = |leave: &str| Words {
        leave: leave.to_owned(),
        ..Words::default()
    };
    let shown = ask(&root, &goal("token savings", Words::default()));
    assert!(shown.contains("so nothing set") && shown.contains("  9002 T1 ("));
    assert!(!shown.contains("9002 T4"), "{shown}");
    assert!(shown.contains("found by token, saving in a task's type"));
    assert!(designated::read(&common).is_none());
    ask(&root, &work("9002 T1"));
    assert!(no(&root, &leave("9002 T2: small")).contains("none is named: GOAL="));
    let set = ask(&root, &goal("token savings", work("9002 T1")));
    assert!(set.contains("\"token savings\": 3 open tasks serve it, 1 of them in"));
    assert!(set.contains("2 neither taken nor left"), "{set}");
    assert!(set.contains("found by token, saving in"));
    assert!(!set.contains("  9002 T1 (can"), "{set}");
    assert!(set.contains("  9002 T2 (c") && !set.contains("says which can start"));
    let plain = ask(&root, &Words::default());
    assert!(plain.contains("leaves, GOAL=\"token savings\" says which can start:"));
    assert!(plain.contains("  9002 T2 - "), "{plain}");
    assert!(!plain.contains("can start)") && !plain.contains("cannot start"));
    let g = || designated::read(&common).unwrap().goal;
    assert_eq!(g().unwrap().said.len(), 3);
    for (bad, why) in [
        ("9002 T2", "gives no reason"),
        ("9002: small", "9002 is a feature"),
        ("x: small", "x is no task"),
    ] {
        assert!(no(&root, &leave(bad)).contains(why), "{bad}");
    }
    let small = goal("for the", Words::default());
    assert!(no(&root, &small).contains("holds no word"));
    let left = ask(&root, &leave("9002 T2: small; 9002 T3: later"));
    assert!(left.contains("left out, 9002 T2: small"), "{left}");
    assert!(!left.contains("neither taken"), "{left}");
    // the same goal keeps what was left, and one taken after all is left no more
    let add = Words {
        add: "9002 T2".to_owned(),
        ..Words::default()
    };
    let taken = ask(&root, &goal("token savings", add));
    assert!(taken.contains("left out, 9002 T3") && !taken.contains("left out, 9002 T2"));
    ask(&root, &goal("none", Words::default()));
    assert!(g().is_none());
}

// Would catch: a task under way lost with its feature taken off, or one that no DROP= takes off.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_task_under_way_finishes_until_it_is_dropped_by_name() {
    let (_dir, root) = world("designate-finishing");
    let common = common_of(&root);
    ask(&root, &work("9001"));
    let b1 = karo_text::builder_pool::Tree {
        tree: root.join("b1"),
        feature: "9001".to_owned(),
        tasks: vec!["T05".to_owned()],
        since: UTC.to_owned(),
    };
    // beside the coordinator's own entry, by which the clone is found
    let mut trees = karo_text::builder_pool::read_all(&common);
    trees.push(b1);
    karo_text::builder_pool::write(&common, &trees).unwrap();
    let drop = |names: &str| Words {
        drop: names.to_owned(),
        ..Words::default()
    };
    let off = ask(&root, &drop("9001"));
    assert!(off.contains("9001 T05 under way, so in until done"));
    assert!(off.contains("  9001 T05 (under way as its work was taken off, it finishes)"));
    assert!(!off.contains("  9001 T06"), "{off}");
    let gone = ask(&root, &drop("9001 T05"));
    assert!(!gone.contains("T05 (under way"), "{gone}");
    assert!(designated::read(&common).unwrap().finishing.is_empty());
}
