//! `make pool-run` (477 T344), red first: a run list set in the GM's order with each task's depth, listed, ended by `CLEAR=1` or
//! `make pool-resume` (the tasks filed under it named, still held); setting it lifts a pause and the listed tasks' holds; refused
//! for a bad `FOLLOW=`, words naming no task, a knob that does not read, and outside a repository; unwritable, said.

use l7r_shared::pool_hold;

use super::{ended, run, Words};
use crate::builder_tree::tests::{common_of, layout_world};

fn words(tasks: &str, follow: &str) -> Words {
    Words {
        tasks: tasks.to_owned(),
        follow: follow.to_owned(),
        ..Words::default()
    }
}

#[test]
fn a_run_is_set_in_order_listed_and_ended() {
    let (_dir, root) = layout_world("pool-run-verb");
    let common = common_of(&root);
    let at = "2026-12-10T08:00:00Z";
    assert!(run(&root, &Words::default(), at)
        .stdout
        .starts_with("pool-run: no run list stands"));
    let clear = Words {
        clear: true,
        ..Words::default()
    };
    assert_eq!(
        run(&root, &clear, at).stdout,
        "pool-run: no run list stands - nothing to end\n"
    );
    // a pause and a hold of a listed task are lifted by the list, the GM's go
    pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    pool_hold::set(
        &common,
        &["9001 T02".to_owned(), "9001 T09".to_owned()],
        "the GM's go",
        "t",
    )
    .unwrap();
    let set = run(&root, &words("9001 T02:3 T01", ""), at);
    assert_eq!(set.code, 0, "{}", set.stderr);
    assert!(
        set.stdout
            .contains("the pause since t lifted (the GM stopped the run)"),
        "{}",
        set.stdout
    );
    assert!(
        set.stdout
            .contains("9001 T02 lifted from make pool-hold's hold"),
        "{}",
        set.stdout
    );
    assert!(
        set.stdout
            .contains("the run list set - 9001 T02, 9001 T01 - "),
        "{}",
        set.stdout
    );
    assert!(
        set.stdout.contains("each task filed meanwhile is held"),
        "{}",
        set.stdout
    );
    assert!(pool_hold::paused(&common).is_none());
    assert_eq!(pool_hold::read(&common).len(), 1);
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!(
        (r.reason.as_str(), r.follow, r.cap),
        ("the GM's run list", false, 10)
    );
    assert_eq!((r.depth["9001 T02"], r.depth["9001 T01"]), (3, 2));
    assert_eq!(
        run(&root, &Words::default(), at).stdout,
        "pool-run: a run list stands since 2026-12-10T08:00:00Z - the GM's run list (FOLLOW=0, cap 10; make pool-run CLEAR=1 ends it)\npool-run: 1. 9001 T02 (depth 3)\npool-run: 2. 9001 T01 (depth 2)\n"
    );
    // FOLLOW=1 with a reason: a follow-up joins, said in the listing; a filing of no listed task's builder held under it
    let mut w = words("9001 T02", "1");
    w.reason = "the GM's chosen pair".to_owned();
    let set = run(&root, &w, at);
    assert!(
        set.stdout
            .contains("FOLLOW=1: a listed task's follow-ups join its end, 2 level(s)"),
        "{}",
        set.stdout
    );
    pool_hold::hold_filed_by(&common, "9001 T30", "t", &["9001 T02".to_owned()]).unwrap();
    pool_hold::hold_filed_by(&common, "9001 T31", "t", &["9001 T77".to_owned()]).unwrap();
    let listed = run(&root, &Words::default(), at).stdout;
    let joined = listed.contains("pool-run: 2. 9001 T30 (depth 1, a follow-up joined)\n");
    assert!(joined, "{listed}");
    // the end names what it held, the follow-ups and the filing still held
    let done = run(&root, &clear, at);
    assert_eq!(
        done.stdout,
        "pool-run: the run list since 2026-12-10T08:00:00Z ended (9001 T02, 9001 T30; 1 follow-up(s) joined) - the scheduling policy hands out again\npool-run: 9001 T31 filed under it, still held for the GM's go - make pool-hold CLEAR=1 TASKS=\"9001 T31\" lifts them\npool-run: the pause since t the run lifted put back (the GM stopped the run) - make pool-resume gives the go\n"
    );
    assert!(pool_hold::run::read(&common).is_none());
    // the pause the first list lifted, carried by the second, is put back: CLEAR=1 never leaves the pool handing out everything
    assert_eq!(
        pool_hold::paused(&common).unwrap().reason,
        "the GM stopped the run"
    );
}

/// A plan review of 477 T344: a listed name with no open box (a typo, a wrong feature, a box ticked already) is refused, nothing
/// set - it would count done at once and the done line name it finished.
#[test]
fn a_name_with_no_open_box_is_refused() {
    let (_dir, root) = layout_world("pool-run-typo");
    let common = common_of(&root);
    let bad = run(&root, &words("9001 T02 9001 T999 9999 T01", ""), "u");
    assert_ne!(bad.code, 0);
    let said = format!("{}{}", bad.stdout, bad.stderr);
    let named = said.contains("pool-run: 9001 T999, 9999 T01 - no open box");
    assert!(named, "{said}");
    assert!(pool_hold::run::read(&common).is_none());
    // a repair's id is the lane's, no box: taken
    assert_eq!(run(&root, &words("9001 T02 r224", ""), "u").code, 0);
}

#[test]
fn a_follow_up_past_the_cap_is_held_the_run_listed_as_it_was() {
    let (_dir, root) = layout_world("pool-run-capped");
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T02").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "u"), (true, 2, 0)).unwrap();
    pool_hold::hold_filed_by(&common, "9001 T30", "t", &["9001 T02".to_owned()]).unwrap();
    let listed = run(&root, &Words::default(), "t").stdout;
    let unchanged = listed.ends_with("pool-run: 1. 9001 T02 (depth 2)\n");
    assert!(unchanged, "{listed}");
    let clear = Words {
        clear: true,
        ..Words::default()
    };
    let ended = run(&root, &clear, "t").stdout;
    let held = ended.contains("9001 T30 filed under it, still held");
    assert!(held, "{ended}");
}

#[test]
fn make_pool_resume_ends_a_run_and_a_pause() {
    let (_dir, root) = layout_world("pool-run-resume");
    let common = common_of(&root);
    assert_eq!(run(&root, &words("9001 T02", ""), "u").code, 0);
    pool_hold::hold_filed(&common, "9001 T40", "t").unwrap();
    // no pause: the run's end alone, no "not paused" line
    let resumed = super::super::resume(&root);
    assert_eq!(
        resumed.stdout,
        format!(
            "{}",
            ended(
                "pool-resume",
                &common,
                &pool_hold::run::Run {
                    tasks: vec!["9001 T02".to_owned()],
                    utc: "u".to_owned(),
                    ..pool_hold::run::Run::default()
                }
            )
        )
    );
    assert!(
        resumed.stdout.contains("9001 T40 filed under it"),
        "{}",
        resumed.stdout
    );
    // a run and a pause: both ended, both said
    assert_eq!(run(&root, &words("9001 T02", ""), "u").code, 0);
    pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    let resumed = super::super::resume(&root).stdout;
    let both = resumed.contains("ended (9001 T02") && resumed.contains("the pause since t lifted");
    assert!(both, "{resumed}");
    // unwritable: said
    assert_eq!(run(&root, &words("9001 T02", ""), "u").code, 0);
    std::fs::remove_file(pool_hold::path(&common)).unwrap();
    pool_hold::run::set(
        &common,
        &pool_hold::run::parse("9001 T02").unwrap(),
        ("a", "u"),
        (false, 2, 10),
    )
    .unwrap();
    // a task held keeps the file, so each write goes through the scratch file (an empty file is removed, never written)
    pool_hold::set(&common, &["9001 T50".to_owned()], "kept", "t").unwrap();
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let stuck = super::super::resume(&root);
    assert!(
        stuck.code == 1 && stuck.stderr.contains("pool-resume: not written"),
        "{}",
        stuck.stderr
    );
    let stuck = run(
        &root,
        &Words {
            clear: true,
            ..Words::default()
        },
        "u",
    );
    assert!(
        stuck.code == 1 && stuck.stderr.contains("pool-run: not written"),
        "{}",
        stuck.stderr
    );
    let stuck = run(&root, &words("9001 T03", ""), "u");
    assert!(
        stuck.code == 1 && stuck.stderr.contains("pool-run: not written"),
        "{}",
        stuck.stderr
    );
    std::fs::remove_dir_all(&scratch).unwrap();
    // a pause that cannot be lifted: said, nothing set
    pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let stuck = run(&root, &words("9001 T03", ""), "u");
    assert!(
        stuck.code == 1 && stuck.stderr.contains("pool-run: not written"),
        "{}",
        stuck.stderr
    );
    std::fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn a_bad_word_a_bad_knob_or_no_repository_is_refused() {
    let (_dir, root) = layout_world("pool-run-refused");
    let bad = run(&root, &words("9001 T02", "yes"), "u");
    assert!(
        bad.code == 2 && bad.stderr.contains("FOLLOW=yes - give FOLLOW=1"),
        "{}",
        bad.stderr
    );
    let bad = run(&root, &words("T02", ""), "u");
    assert!(
        bad.code == 2 && bad.stderr.contains("names no feature"),
        "{}",
        bad.stderr
    );
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    std::fs::write(
        root.join("docs/settings/switches.json"),
        "{\"run-follow-cap\": {\"state\": \"many\"}}\n",
    )
    .unwrap();
    let bad = run(&root, &words("9001 T02", "on"), "u");
    assert!(
        bad.code == 2 && bad.stderr.contains("run-follow-cap takes a whole number"),
        "{}",
        bad.stderr
    );
    let none = l7r_shared::tempdir::TempDir::new("pool-run-none");
    assert_eq!(run(&none, &Words::default(), "u").code, 2);
    // the binary's verb (no POOL_RUN_* in a test: the listing)
    assert_eq!(crate::cli("pool-run", &[], &root).code, 0);
}
