// `make prioritize T= F=`: the task goes first with what it waits on pulled ahead of it, each one's own waits ahead of that one, and its
// open follow-ups beside it. A wait is its line's `(waits: ...)`, `after T<n>` and `once T<n> lands` (another feature's too, `after 9002
// T01`), its queue entry's `waits=`, or a line that `lands before` it; one with no open box is said. A list set again later keeps the
// task at the head and says one it drops; with no run standing it is the policy's priority, and `CLEAR=1` ends it.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::pool_hold;

use super::super::prioritize::{asked, run as put_first};
use super::super::{run, Words};
use crate::told::layout_world;
use crate::world::common_of;

const TASKS: &str = "# Tasks\n\n\
- [ ] T01 the first\n\
- [ ] T02 the second\n\
- [ ] T03 (waits: T01-T02 land) the third\n\
- [ ] T04 (waits: T07 lands) the goal, after T06, after 9002 T01, once T05 lands\n\
- [ ] T05 a wait named by once, after T09\n\
- [ ] T06 a wait that itself comes after T08\n\
- [ ] T07 a wait by its clause\n\
- [ ] T08 the wait of a wait\n\
- [x] T09 done\n\
- [ ] T10 a task that lands before T04\n\
- [ ] T11 a fix (9001 T04's follow-up)\n\
- [ ] T12 a wait by the queue\n\
- [ ] T13 a follow-up of another feature's task (9002 T04's follow-up), after T01\n";

const QUEUE: &str = "# the queue\nT04 fix crates=- files=- waits=T12,GM\n";

fn words(tasks: &str) -> Words {
    Words {
        tasks: tasks.to_owned(),
        ..Words::default()
    }
}

fn prioritize(root: &std::path::Path, t: &str, f: &str) -> l7r_gate_core::Reply {
    put_first(root, (t, f, false), "u")
}

fn world(tag: &str) -> (crate::told::Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    put(
        &root,
        "specs/9002-y/tasks.md",
        "# Tasks\n\n- [ ] T01 another feature's wait\n- [ ] T02 a fix elsewhere (9001 T04's follow-up)\n- [ ] T03 lands before 9001 T04, elsewhere\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the waits"]);
    (dir, root)
}

#[test]
fn a_task_prioritized_goes_first_with_what_it_waits_on_ahead_and_its_follow_ups_beside() {
    let (_dir, root) = world("prioritize");
    let common = common_of(&root);
    assert_eq!(
        run(
            &root,
            &words("9001 T01 9001 T02 9001 T04 9001 T03 9002 T01"),
            "u"
        )
        .code,
        0
    );
    let got = prioritize(&root, "T04", "9001");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let r = pool_hold::run::read(&common).unwrap();
    let want = [
        "9001 T07", "9001 T08", "9001 T06", "9002 T01", "9001 T05", "9001 T12", "9001 T10",
        "9002 T03", "9001 T04", "9001 T11", "9002 T02", "9001 T01", "9001 T02", "9001 T03",
    ];
    assert_eq!(r.tasks, want);
    assert_eq!(r.priority, want[..11]);
    for line in [
        "prioritize: 9001 T04 put first on the run list, 10 pulled with it - 9001 T07, 9001 T08, 9001 T06, 9002 T01, 9001 T05, 9001 T12, 9001 T10, 9002 T03, 9001 T04, 9001 T11, 9002 T02",
        "prioritize: 9001 T07 ahead - 9001 T04 waits on it ((waits: T07 lands))",
        "prioritize: 9001 T08 ahead - 9001 T06 waits on it (after T08)",
        "prioritize: 9002 T01 ahead - 9001 T04 waits on it (after 9002 T01)",
        "prioritize: 9001 T05 ahead - 9001 T04 waits on it (once T05 lands)",
        "prioritize: 9001 T09 named as a wait of 9001 T05 (after T09) - no open box (ticked, or no such task), not pulled",
        "prioritize: 9001 T12 ahead - 9001 T04 waits on it (its queue entry's waits=T12)",
        "prioritize: 9001 T10 ahead - 9001 T04 waits on it (its line: lands before T04)",
        "prioritize: 9002 T03 ahead - 9001 T04 waits on it (9002 T03's line: lands before 9001 T04)",
        "prioritize: 9001 T11 beside it - a follow-up of 9001 T04",
        "prioritize: 9002 T02 beside it - a follow-up of 9001 T04",
    ] {
        assert!(got.stdout.contains(line), "{line}\n{}", got.stdout);
    }
    // a re-set by hand keeps the prioritized names it lists at its head, and says those it drops
    let set = run(&root, &words("9001 T01 9001 T03 9001 T04 9001 T11"), "v");
    assert_eq!(set.code, 0, "{}{}", set.stdout, set.stderr);
    assert_eq!(
        pool_hold::run::read(&common).unwrap().tasks,
        ["9001 T04", "9001 T11", "9001 T01", "9001 T03"]
    );
    for line in [
        "pool-run: 9001 T04, 9001 T11 kept at the head - prioritized (make prioritize)",
        "pool-run: 9001 T07, 9001 T08, 9001 T06, 9002 T01, 9001 T05, 9001 T12, 9001 T10, 9002 T03, 9002 T02 prioritized and left off the new list",
    ] {
        assert!(set.stdout.contains(line), "{line}\n{}", set.stdout);
    }
    // a re-set naming no prioritized name keeps its own order
    let set = run(&root, &words("9001 T01"), "w");
    assert!(!set.stdout.contains("kept at the head"), "{}", set.stdout);
}

#[test]
fn with_no_run_standing_the_priority_is_the_policy_s_and_a_run_set_later_keeps_it() {
    let (_dir, root) = world("prioritize-alone");
    let common = common_of(&root);
    let clear = put_first(&root, ("", "", true), "u");
    assert!(
        clear.stdout.contains("no priority stands with no run list"),
        "{}",
        clear.stdout
    );
    let got = prioritize(&root, "T06", "9001");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(
        got.stdout.contains("prioritize: 9001 T06 put first in the scheduling policy's order, 1 pulled with it - 9001 T08, 9001 T06; no run list stands, so nothing is passed over"),
        "{}",
        got.stdout
    );
    // a second goes ahead of the first
    prioritize(&root, "T02", "9001");
    assert_eq!(
        pool_hold::run::standing_priority(&common),
        ["9001 T02", "9001 T08", "9001 T06"]
    );
    // a run list set later takes the names it lists as its prioritized head
    let set = run(&root, &words("9001 T01 9001 T06 9001 T02"), "v");
    assert!(
        set.stdout
            .contains("pool-run: 9001 T02, 9001 T06 kept at the head - prioritized"),
        "{}",
        set.stdout
    );
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!(r.tasks, ["9001 T02", "9001 T06", "9001 T01"]);
    assert_eq!(r.priority, ["9001 T02", "9001 T06"]);
    // CLEAR=1 ends the priority with no run, said
    let clear = put_first(&root, ("", "", true), "u");
    assert!(
        clear
            .stdout
            .contains("prioritize: the priority ended (9001 T02, 9001 T08, 9001 T06)"),
        "{}",
        clear.stdout
    );
    assert!(pool_hold::run::standing_priority(&common).is_empty());
}

#[test]
fn a_ticked_unknown_or_unnamed_task_is_refused() {
    let (_dir, root) = world("prioritize-refused");
    assert_eq!(run(&root, &words("9001 T01"), "u").code, 0);
    for (t, f, said) in [
        ("T09", "9001", "9001 T09 is ticked"),
        ("T999", "9001", "9001 T999 - no open box"),
        ("T01", "9999", "9999 T01 - no open box"),
        ("", "9001", "usage: make prioritize T=<task> F=<feature>"),
    ] {
        let got = prioritize(&root, t, f);
        assert_ne!(got.code, 0, "{t}");
        assert!(got.stderr.contains(said), "{t}: {}", got.stderr);
    }
    // a task already first, waiting on nothing: put first again, nothing pulled
    let got = prioritize(&root, "T01", "9001");
    assert!(
        got.stdout
            .contains("prioritize: 9001 T01 put first on the run list, 0 pulled with it"),
        "{}",
        got.stdout
    );
    // a ranged wait pulls every open box in its range, one already ahead said once
    let got = prioritize(&root, "T03", "9001");
    assert!(
        got.stdout
            .contains("prioritize: 9001 T02 ahead - 9001 T03 waits on it ((waits: T01-T02 land))"),
        "{}",
        got.stdout
    );
    let common = common_of(&root);
    assert_eq!(
        pool_hold::run::read(&common).unwrap().tasks,
        ["9001 T01", "9001 T02", "9001 T03"]
    );
}

// A wait already pulled is said once and visited once, a follow-up already ahead as a wait pulled no second time, a wait in a
// feature that does not exist said with no open box, and the binary's verb with no `PRIORITIZE_*` set refused for its usage.
#[test]
fn a_wait_pulled_twice_or_in_no_feature_is_said_once_and_the_verb_wants_its_words() {
    let (_dir, root) = layout_world("prioritize-twice");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n\
- [ ] T01 the goal, after T02, after T03, after 9003 T01\n\
- [ ] T02 the shared wait\n\
- [ ] T03 a wait on the shared wait, after T02\n\
- [ ] T04 a follow-up that lands before T01 (9001 T01's follow-up)\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the waits"]);
    assert_eq!(run(&root, &words("9001 T01"), "u").code, 0);
    let got = prioritize(&root, "T01", "9001");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert_eq!(
        pool_hold::run::read(&common_of(&root)).unwrap().tasks,
        ["9001 T02", "9001 T03", "9001 T04", "9001 T01"]
    );
    assert_eq!(
        got.stdout.matches("9001 T02 ahead").count(),
        1,
        "{}",
        got.stdout
    );
    assert!(!got.stdout.contains("9001 T04 beside it"), "{}", got.stdout);
    assert!(
        got.stdout.contains(
            "prioritize: 9003 T01 named as a wait of 9001 T01 (after 9003 T01) - no open box"
        ),
        "{}",
        got.stdout
    );
    // the listing names a prioritized task so
    let listed = crate::pool_hold::run::cli(&root);
    assert!(
        listed.stdout.contains("9001 T02 (") && listed.stdout.contains(", prioritized)"),
        "{}",
        listed.stdout
    );
    let usage = super::super::prioritize::cli(&root);
    assert!(
        usage.stderr.contains("usage: make prioritize"),
        "{}",
        usage.stderr
    );
}

// No repository, a follow-up knob that is no number, and a priority or run list that cannot be written: each refused, said.
#[test]
fn no_repository_a_bad_knob_or_an_unwritable_priority_is_refused() {
    let none = l7r_os::tempdir::TempDir::new("prioritize-none");
    let got = put_first(&none, ("T01", "9001", false), "u");
    assert!(
        got.code != 0 && got.stderr.starts_with("prioritize: "),
        "{}",
        got.stderr
    );
    let (_dir, root) = world("prioritize-stuck");
    let common = common_of(&root);
    // a directory standing in the priority file's place: neither removed nor written
    let file = common.join(pool_hold::run::PRIORITY_FILE);
    std::fs::create_dir_all(file.join("x")).unwrap();
    let clear = put_first(&root, ("", "", true), "u");
    assert!(
        clear.code == 1 && clear.stderr.contains("prioritize: not written - "),
        "{}",
        clear.stderr
    );
    let got = prioritize(&root, "T01", "9001");
    assert!(
        got.code == 1 && got.stderr.contains("prioritize: not written - "),
        "{}",
        got.stderr
    );
    std::fs::remove_dir_all(&file).unwrap();
    // a run list whose write's scratch file is a directory
    assert_eq!(run(&root, &words("9001 T01"), "u").code, 0);
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let got = prioritize(&root, "T02", "9001");
    assert!(
        got.code == 1 && got.stderr.contains("prioritize: not written - "),
        "{}",
        got.stderr
    );
    std::fs::remove_dir_all(&scratch).unwrap();
    put(
        &root,
        "docs/settings/switches.json",
        "{\"run-follow-cap\": {\"state\": \"many\"}}\n",
    );
    let got = prioritize(&root, "T02", "9001");
    assert!(
        got.code == 2 && got.stderr.contains("run-follow-cap takes a whole number"),
        "{}",
        got.stderr
    );
}

// A task held as it was filed under the run list, then prioritized, would be put first and still be passed over as held for the GM's
// go. The priority is the go on the block it names, as a run list is on its tasks: each name's hold is lifted and said with the reason
// it was held for, with a run list standing and with none, and a name that is not held says nothing.
#[test]
fn a_prioritized_task_s_hold_is_lifted_and_said() {
    let (_dir, root) = world("prioritize-held");
    let common = common_of(&root);
    assert_eq!(run(&root, &words("9001 T01 9001 T02"), "u").code, 0);
    let reason = format!("{} - the run", pool_hold::run::FILED);
    pool_hold::set(
        &common,
        &["9001 T06".to_owned(), "9001 T07".to_owned()],
        &reason,
        "u",
    )
    .unwrap();
    let got = prioritize(&root, "T06", "9001");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert_eq!(
        pool_hold::run::read(&common).unwrap().tasks[..2],
        ["9001 T08", "9001 T06"]
    );
    let held: Vec<String> = pool_hold::read(&common)
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert_eq!(held, ["9001 T07"]);
    let said = format!("prioritize: 9001 T06 lifted from make pool-hold's hold ({reason}) - prioritized, its go given");
    assert!(got.stdout.contains(&said), "{said}\n{}", got.stdout);
    assert!(!got.stdout.contains("9001 T08 lifted"), "{}", got.stdout);
    // with no run list standing, the priority lifts its block's holds too
    let (_dir, root) = world("prioritize-held-alone");
    let common = common_of(&root);
    pool_hold::set(&common, &["9001 T08".to_owned()], "the GM's", "u").unwrap();
    let got = prioritize(&root, "T06", "9001");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(pool_hold::read(&common).is_empty());
    assert!(
        got.stdout.contains("prioritize: 9001 T08 lifted from make pool-hold's hold (the GM's) - prioritized, its go given"),
        "{}",
        got.stdout
    );
}

// A clause naming several tasks pulls each of them, the reading the scheduling policy passes the task over by.
#[test]
fn a_wait_clause_naming_several_tasks_pulls_each() {
    let (_dir, root) = layout_world("prioritize-several");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T38 one\n- [ ] T39 two\n- [ ] T40 [kind: docs/tooling] (waits: T38, T39 land) both\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the waits"]);
    let got = prioritize(&root, "T40", "9001");
    assert!(got.stdout.contains("9001 T38, 9001 T39, 9001 T40"));
}

// 511 T21: `NAMED=` marks a task with the GM's words and moves nothing; `CLEAR=1` with a task takes its mark off and leaves the priority.
#[test]
fn a_task_named_by_the_gm_is_marked_with_their_words_and_its_place_kept() {
    let (_dir, root) = world("prioritize-named");
    let common = common_of(&root);
    pool_hold::run::write_priority(&common, &["9001 T01".to_owned()], "u").unwrap();
    let ask = |t: &str, f: &str, clear: bool, words: &str| asked(&root, (t, f, clear), words, "u1");
    let said = ask("T02", "9001-x", false, " a high priority ");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("9001 T02 marked as named by the GM (\"a high priority\")"),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("No open box"), "{}", said.stdout);
    // one whose filing has not reached the branch read is marked, and said
    let filed = ask("T99", "9001", false, "this too");
    assert!(
        filed.stdout.contains("No open box of it"),
        "{}",
        filed.stdout
    );
    let marks = || {
        pool_hold::named::read(&common)
            .into_iter()
            .map(|n| (n.name, n.words))
            .collect::<Vec<_>>()
    };
    let pair = |n: &str, w: &str| (n.to_owned(), w.to_owned());
    assert_eq!(
        marks(),
        [
            pair("9001 T02", "a high priority"),
            pair("9001 T99", "this too")
        ]
    );
    for (t, f, clear, words, why) in [
        ("T09", "9001", false, "w", "9001 T09 is ticked"),
        ("", "9001", false, "w", "usage: make prioritize"),
        ("T02", "", false, "w", "usage: make prioritize"),
        (
            "T03",
            "9001",
            true,
            "",
            "9001 T03 is neither on the priority's list nor marked",
        ),
    ] {
        let no = ask(t, f, clear, words);
        assert_ne!(no.code, 0, "{why}");
        assert!(no.stderr.contains(why), "{}", no.stderr);
    }
    assert!(ask("T02", "9001", true, "")
        .stdout
        .contains("9001 T02 is no longer marked"));
    assert_eq!(marks(), [pair("9001 T99", "this too")]);
    assert_eq!(pool_hold::run::standing_priority(&common), ["9001 T01"]);
    // an entry of the list goes by the same words, its mark with it where it has one
    assert!(ask("T01", "9001", true, "")
        .stdout
        .contains("9001 T01 is off the priority's list\n"));
    assert!(pool_hold::run::standing_priority(&common).is_empty());
    pool_hold::run::write_priority(
        &common,
        &["9001 T01".to_owned(), "9001 T02".to_owned()],
        "u",
    )
    .unwrap();
    ask("T02", "9001", false, "w");
    assert!(ask("T02", "9001", true, "")
        .stdout
        .contains("9001 T02 is off the priority's list and no longer marked"));
    assert_eq!(pool_hold::run::standing_priority(&common), ["9001 T01"]);
    // with neither it is the priority, as before
    assert!(ask("", "", true, "")
        .stdout
        .contains("the priority ended (9001 T01)"));
    // a mark that cannot be written is said, made or taken off
    let file = common.join(pool_hold::named::FILE);
    let scratch = common.join(format!(
        "{}.{}.tmp",
        pool_hold::named::FILE,
        std::process::id()
    ));
    std::fs::create_dir(&scratch).unwrap();
    assert_eq!(ask("T02", "9001", false, "w").code, 1);
    assert_eq!(ask("T99", "9001", true, "").code, 1);
    assert!(file.is_file());
    // and no clone, no mark
    let nowhere = l7r_os::tempdir::TempDir::new("prioritize-named-nowhere");
    assert_ne!(
        asked(nowhere.path(), ("T02", "9001", false), "w", "u").code,
        0
    );
}

// A standalone task is put first by its id, what its file waits on pulled ahead of it: another standalone task, and a feature's.
#[test]
fn a_standalone_task_goes_first_with_what_its_file_waits_on() {
    let (_dir, root) = world("prioritize-standalone");
    let own = |id: &str, waits: &str| format!("---\nid: {id}\ntitle: own\n{waits}---\n");
    let at = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    put(&root, &at("S2"), &own("S2", "waits-on: S3, F9001.T01\n"));
    put(&root, &at("S3"), &own("S3", ""));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2, S3"]);
    assert_eq!(run(&root, &words("9001 T02 S3"), "u").code, 0);
    let got = prioritize(&root, "S2", "standalone");
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let r = pool_hold::run::read(&common_of(&root)).unwrap();
    assert_eq!(
        r.tasks,
        ["standalone S3", "9001 T01", "standalone S2", "9001 T02"]
    );
}
