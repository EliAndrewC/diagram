//! `make queue`, `make queue-add` and `make builder-next` on a real repository and its pool (feature 451 T313, T395, T297): the
//! queue listed with each state computed, an entry appended or refused, the next entry named with what it passed over and why.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::Reply;

use super::run;
use crate::builder_tree::tests::{common_of, env, layout_world, words};
use crate::builder_tree::{self, Env};

const QUEUE: &str = "# the order\nT01 fix crates=rust/guard files=-\nT02 fix files=rust/guard/src/lib.rs\nT03 fix files=docs/a.md waits=T05\nT05 measurement measures=2 files=- waits=GM\nT08 fix files=docs/b.md\n";

/// An open GM question naming T01 and T05, row 0 of 9001's `gm-review.jsonl` (468 T90: a `waits=GM` holds only while one does).
const ASKED: &str =
    "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"may T01 and T05 go?\"}\n";

fn ask(verb: &str, args: &[&str], root: &Path) -> Reply {
    run(verb, &words(args), root, "", 3)
}

/// The fixture's clone with [`QUEUE`], T08 ticked, and T01 holding a pool tree.
fn queued(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    put(&root, "specs/9001-x/gm-review.jsonl", ASKED);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T05 open\n- [x] T08 landed\n"),
    );
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

#[test]
fn the_queue_is_listed_with_each_state_computed() {
    let (_dir, root, _e, tree) = queued("queue-list");
    let said = ask("queue", &["9001"], &root);
    assert_eq!(said.code, 0);
    let want = format!(
        "queue: specs/9001-x/queue.txt - 5 entries: 1 landed, 0 built, 1 in flight, 2 waiting, 1 READY\n  line   2  T01            fix           in flight ({})\n  line   3  T02            fix           READY\n  line   4  T03            fix           waiting on T05\n  line   5  T05            measurement   waiting on the GM (question 9001#0)\n  line   6  T08            fix           landed\n",
        tree.display()
    );
    assert_eq!(said.stdout, want);
    // no feature named: every queue of this repository, from a pool tree too
    assert_eq!(ask("queue", &[], &tree).stdout, want);
    assert_eq!(ask("queue", &[""], &root).stdout, want);
    // an entry whose make builder-done commit is on the pool's log reads built, its landing owed
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let mut lines = std::fs::read_to_string(&log).unwrap();
    lines.push_str("{\"event\":\"done\",\"detail\":\"9001 T02\"}\n");
    std::fs::write(&log, lines).unwrap();
    let said = ask("queue", &["9001"], &root).stdout;
    assert!(said.contains("1 landed, 1 built, 1 in flight, 2 waiting, 0 READY\n"));
    assert!(said
        .contains("  line   3  T02            fix           built (carried, its landing owed)\n"));
}

#[test]
fn the_next_entry_is_named_with_its_command_and_what_it_passed_over() {
    let (_dir, root, e, _tree) = queued("queue-next");
    // T02 overlaps T01 in flight; nothing else is ready
    let said = ask("builder-next", &["9001"], &root);
    assert_eq!(said.code, 0);
    assert_eq!(
        said.stdout,
        "builder-next: no entry of specs/9001-x/queue.txt to hand out - every READY entry is held back by a task in flight\n  passed over: T02 (line 3) - it overlaps T01 in flight at rust/guard\n  (two entries overlap where a crate or path of one is the other's, or lies under it by whole path components)\nbuilder-next: no pick - no queue has a READY entry free (each queue's line above), no lane repair is ready, and no open task of an open FAITHFUL feature stands outside a queue line, a held tree, a hand-in or its tick\nbuilder-next: 1 of 3 builders in flight (L7R_BUILDERS), 0 pool tree(s) free\n"
    );
    // T01's tree released, a tree held for a task the queue does not list: T01 is next, the other tree named
    builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    let said = ask("builder-next", &[], &root);
    assert_eq!(
        said.stdout,
        "builder-next: 9001 T01, line 2 of specs/9001-x/queue.txt, the scheduling policy's pick (feature 9001 (share)), overlapping no task in flight:\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/guard\" ENTRY=1\n  not checked: 9001 T07 holds a tree and the queue lists no entry in flight for it - its files are unknown\nbuilder-next: 1 of 3 builders in flight (L7R_BUILDERS), 0 pool tree(s) free\n"
    );
    // the count reached is said, and (470 T67) that the next handout to tasks holding no tree is refused at it
    let full = run("builder-next", &words(&["9001"]), &root, "", 1);
    assert!(full.stdout.ends_with(
        "builder-next: 1 of 1 builders in flight (L7R_BUILDERS), 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1: the next handout to tasks holding no tree is refused until a builder hands in (make builder-done), a repair or fix-up the lane owes excepted (470 T66)\n"
    ), "{}", full.stdout);
    // under the count: nothing said
    assert!(!ask("builder-next", &["9001"], &root)
        .stdout
        .contains("at the count"));
    // 470 T61: the living sampler's stepped count holding the pool under the recorded one is said, with its reading and age
    let common = common_of(&root);
    let pid = std::process::id();
    let start = l7r_shared::builder_auto::began(Path::new("/proc"), pid).unwrap();
    std::fs::write(
        common.join(l7r_shared::builder_auto::SAMPLER_PID),
        format!("{pid} {start}"),
    )
    .unwrap();
    std::fs::write(
        common.join(l7r_shared::builder_auto::FILE),
        r#"{"count": 1, "at": 1, "utc": "1970-01-01T00:00:01Z", "why": "the containers' shared memory cap"}"#,
    )
    .unwrap();
    let held = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    assert!(held.contains("builder-next: the sampler's stepped count 1 holds the pool under the recorded 4 since 1970-01-01T00:00:01Z ("), "{held}");
    // the count the caller was given at the recorded one (L7R_BUILDERS over both): nothing said
    let given = run("builder-next", &words(&["9001"]), &root, "", 4).stdout;
    assert!(!given.contains("stepped count"), "{given}");
}

/// 470 T68: with no pick, each open task the ranking passed over is said by reason - on 2026-12-02 `make builder-next` named only
/// its queues' lines while some 80 open tasks stood.
#[test]
fn with_no_pick_the_open_tasks_passed_over_are_said_by_reason() {
    let (_dir, root, _e, _tree) = queued("queue-no-pick");
    put(
        &root,
        "specs/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T1 the guard's lib, rust/guard/src/lib.rs\n",
    );
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(said.contains("builder-next: no pick - no queue has a READY entry free (each queue's line above), no lane repair is ready, and 1 open task(s) passed over, by reason:\n  1 passed over - overlaps 9001 T01's held tree at rust/guard: 9002 T1\n"), "{said}");
    // 470 T153: an open box of a feature its spec's Status closes is named too - 467 T60 and T61 and 464 T179 and T180 (Done) sat
    // unnamed on 2026-12-05, the newest feature first
    for (name, status) in [
        ("9003-z", "Done 2026-12-04"),
        ("9004-w", "Withdrawn - the GM's word"),
    ] {
        put(
            &root,
            &format!("specs/{name}/spec.md"),
            &format!("# Z\n\n**Status**: {status}\n\n## Review history\n\n- round 1: FAITHFUL.\n"),
        );
        put(&root, &format!("specs/{name}/tasks.md"), "- [x] T1 landed\n- [ ] T2 [bugfix] filed after the close\n- [ ] GM review (make gm-reviewed F=9003)\n");
    }
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(said.contains("and 3 open task(s) passed over, by reason:\n") && said.contains("  2 passed over - its feature's spec Status closes it (Done, Superseded by or Withdrawn), so no walk offers it: reopen the Status (a spec amendment), or tick, withdraw or move the box: 9004 T2, 9003 T2\n"), "{said}");
}

#[test]
fn a_queue_that_is_missing_or_malformed_is_an_error_naming_the_line() {
    let (_dir, root) = layout_world("queue-bad");
    for verb in ["queue", "builder-next"] {
        // no queue in the clone, none in the feature named, no such feature
        let none = ask(verb, &[], &root);
        assert_eq!(none.code, 2);
        assert!(none.stderr.contains("no specs/*/queue.txt in"));
        assert!(none.stderr.contains("make queue-add T=<task(s)> KIND="));
        let missing = ask(verb, &["9001"], &root);
        assert_eq!(missing.code, 2);
        assert!(missing.stderr.contains("specs/9001-x/queue.txt: "));
        let nowhere = ask(verb, &["77"], &root);
        assert!(nowhere.stderr.contains("no specs/77-* directory"));
    }
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T01 fix files=-\nT02 mend files=-\nT03 fix\n",
    );
    let bad = ask("queue", &["9001"], &root);
    assert_eq!((bad.code, bad.stdout.as_str()), (2, ""));
    assert_eq!(
        bad.stderr.lines().next().unwrap(),
        "queue: specs/9001-x/queue.txt line 2: `mend` is no kind (fix, measurement, build-half, closing-half): T02 mend files=-"
    );
    assert!(bad
        .stderr
        .contains("specs/9001-x/queue.txt line 3: 2 field(s) found, at least 3 expected"));
    // outside a repository
    let out = l7r_shared::tempdir::TempDir::new("task-queue-nowhere");
    assert_eq!(
        ask("queue", &[], &out).stderr,
        "queue: not in a git repository\n"
    );
}

#[test]
fn a_wait_on_an_archived_task_is_no_refusal() {
    // 470 T37: a waited-on task ticked and archived in tasks-done.md is the feature's
    let (_dir, root) = layout_world("queue-add-archived");
    put(
        &root,
        "specs/9001-x/tasks-done.md",
        "# done\n- [x] T26 archived\n",
    );
    let said = ask(
        "queue-add",
        &["T01", "9001", "fix", "", "", "", "", "T26"],
        &root,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.ends_with(" waits=T26\n"), "{}", said.stdout);
}

#[test]
fn an_entry_is_appended_as_one_line_or_refused() {
    let (dir, root) = layout_world("queue-add");
    put(&root, "specs/9001-x/gm-review.jsonl", ASKED);
    // the first entry starts the file under its header
    let args = [
        "T01,T02",
        "9001",
        "build-half",
        "2",
        "",
        "rust/gate/crates/task rust/guard/",
        "Makefile, docs/guards.md",
        "T03 GM alone",
        "",
    ];
    let said = run(
        "queue-add",
        &words(&args),
        &root,
        " the pool\n kept full ",
        3,
    );
    assert_eq!(said.code, 0);
    let line = "T01,T02 build-half jobs=2 crates=rust/gate/crates/task,rust/guard files=Makefile,docs/guards.md waits=T03,GM,alone note=the pool kept full";
    let text = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap();
    assert!(text.starts_with("# The builders' queue"));
    assert_eq!(text.lines().count(), 6);
    assert_eq!(text.lines().last().unwrap(), line);
    assert_eq!(
        said.stdout,
        format!("queue-add: specs/9001-x/queue.txt line 6: {line}\n")
    );
    // the second after it, a file left without its last newline healed
    put(&root, "specs/9001-x/queue.txt", text.trim_end());
    let said = run(
        "queue-add",
        &words(&[
            "T03",
            "specs/9001-x",
            "measurement",
            "",
            "3",
            "",
            "",
            "",
            "1",
        ]),
        &root,
        "",
        3,
    );
    assert_eq!(said.stdout, "queue-add: specs/9001-x/queue.txt line 7: T03 measurement measures=3 load=1 crates=- files=-\n");
    let listed = ask("queue", &["9001"], &root);
    assert!(listed
        .stdout
        .starts_with("queue: specs/9001-x/queue.txt - 2 entries: "));
    // refused, the file untouched: a malformed field, no task, a task with no box, no feature
    let before = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap();
    let bad = [
        (vec!["T01", "9001", "mend"], "`mend` is no kind"),
        (vec!["T01", "9001", "fix", "9"], "`jobs=9` is no field"),
        (vec!["", "9001", "fix"], "usage: make queue-add"),
        (vec!["#T01", "9001", "fix"], "usage: make queue-add"),
        (
            vec!["T01,T777", "9001", "fix"],
            "T777 has no box in specs/9001-x/tasks.md",
        ),
        // 470 T37: a waited-on task the feature lacks (T01 has its box, so a wait on it is no refusal)
        (
            vec!["T01", "9001", "fix", "", "", "", "", "T01,T27"],
            "waits=T27: T27 has no box in specs/9001-x/tasks.md or tasks-done.md - a waits= task is its own feature's: file it first (make task-add F=9001)",
        ),
        (vec!["T01", "77", "fix"], "no specs/77-* directory"),
        (vec!["T01", "", "fix"], "F=<feature> (or SPECIFY_FEATURE)"),
    ];
    for (args, why) in bad {
        let said = ask("queue-add", &args, &root);
        assert_eq!(said.code, 2);
        let refused = said.stderr.starts_with("queue-add: refused - ") && said.stderr.contains(why);
        assert!(refused, "{}", said.stderr);
    }
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap(),
        before
    );
    // from a pool tree: the queue is the clone's
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let from_tree = ask(
        "queue-add",
        &["T01", "9001", "fix"],
        Path::new(took.stdout.trim()),
    );
    assert_eq!(from_tree.code, 2);
    assert!(from_tree
        .stderr
        .starts_with("queue-add: refused - run it in the clone, "));
    // a file that cannot be written
    std::fs::remove_file(root.join("specs/9001-x/queue.txt")).unwrap();
    std::fs::create_dir(root.join("specs/9001-x/queue.txt")).unwrap();
    let said = ask("queue-add", &["T01", "9001", "fix"], &root);
    assert_eq!(said.code, 1);
    assert!(said
        .stderr
        .starts_with("queue-add: specs/9001-x/queue.txt: "));
}

/// 477 T64: `make queue-add` refuses a second line of an entry already open in the queue (its tasks and kind, not landed or built),
/// naming the line; another kind of the same task (a closing half after its build half) is still appended. WHY: 479 T18 run twice
/// on 2026-12-07 left `T18 fix ... waits=T17` twice in its queue.txt.
#[test]
fn a_second_line_of_an_entry_already_open_is_refused_naming_its_line() {
    let (_dir, root) = layout_world("queue-add-twice");
    let at = root.join("specs/9001-x/queue.txt");
    let first = ask("queue-add", &["T01", "9001", "fix"], &root);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let before = std::fs::read_to_string(&at).unwrap();
    let again = ask(
        "queue-add",
        &["T01", "9001", "fix", "", "", "", "docs/g.md"],
        &root,
    );
    assert_eq!(again.code, 2, "{}", again.stdout);
    assert!(again.stderr.starts_with("queue-add: refused - T01 fix is already queued, READY, at specs/9001-x/queue.txt line 6: T01 fix crates=- files=-; mend that line in queue.txt by hand, or add another once it is built\n"), "{}", again.stderr);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), before);
    // the same task's other kind is a line of its own, and its own second line is refused in turn, waiting as it is
    let half = ask("queue-add", &["T01", "9001", "closing-half"], &root);
    assert_eq!(half.code, 0, "{}", half.stderr);
    let twice = ask("queue-add", &["T01", "9001", "closing-half"], &root);
    assert_eq!(twice.code, 2);
    assert!(twice.stderr.contains("T01 closing-half is already queued, waiting on T01's earlier entry, line 6, at specs/9001-x/queue.txt line 7: "), "{}", twice.stderr);
    // 477 T67: an entry whose tasks overlap an open one of its kind is refused too, a bundle over a single and a single under a bundle
    let bundle = ask("queue-add", &["T01,T02", "9001", "fix"], &root);
    assert_eq!(bundle.code, 2, "{}", bundle.stdout);
    assert!(bundle.stderr.starts_with("queue-add: refused - T01,T02 fix overlaps T01 fix, already queued, READY, at specs/9001-x/queue.txt line 6: T01 fix crates=- files=-; mend that line in queue.txt by hand, or add another once it is built\n"), "{}", bundle.stderr);
    let pair = ask("queue-add", &["T02,T03", "9001", "fix"], &root);
    assert_eq!(pair.code, 0, "{}", pair.stderr);
    let single = ask("queue-add", &["T03", "9001", "fix"], &root);
    assert_eq!(single.code, 2, "{}", single.stdout);
    assert!(single.stderr.starts_with("queue-add: refused - T03 fix overlaps T02,T03 fix, already queued, READY, at specs/9001-x/queue.txt line 8: T02,T03 fix crates=- files=-; "), "{}", single.stderr);
    let after = std::fs::read_to_string(&at).unwrap();
    assert_eq!(after.lines().count(), 8, "{after}");
}

/// The started feature 9001 with an open `[perf]` task T06 on top of [`queued`]'s fixture.
fn with_perf(tag: &str, queue: &str) -> (l7r_shared::tempdir::TempDir, PathBuf, Env) {
    let (dir, root, e, _tree) = queued(tag);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T06 [perf] the faster gate\n"),
    );
    put(&root, "specs/9001-x/queue.txt", queue);
    put(
        &common_of(&root),
        "task-starts.jsonl",
        "{\"feature\": \"9001-x\", \"task\": \"T02\", \"utc\": \"2026-11-27T01:00:00Z\"}\n",
    );
    (dir, root, e)
}

/// A printed `make <verb> K=V ...` command's values by name, as make would hand them over.
fn values(command: &str) -> std::collections::BTreeMap<String, String> {
    command
        .split_whitespace()
        .filter_map(|w| w.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.trim_matches('"').to_owned()))
        .collect()
}

/// 451 T313's round-3 ruling (T421): `make builder-next` and `make queue` name an open performance task no queue line names FIRST;
/// since 461 T178 it is the policy's pick, offered as a READY entry is, by the `make builder-brief` command that briefs it (FR-012's
/// builder tier queues nothing), and that command runs as printed. A line written for it, `make queue-add`'s, makes it an entry.
#[test]
fn an_open_performance_task_with_no_line_is_the_pick_and_its_brief_runs_as_printed() {
    let (dir, root, mut e) = with_perf("queue-unlisted", QUEUE);
    e.prewarm = false;
    let block = "builder-next: 9001 T06, open in specs/9001-x/tasks.md with no queue line, the scheduling policy's pick (class perf first, then feature 9001 (share)); no line names its files, so they are unchecked against the tasks in flight:\n  make builder-brief T=T06 F=9001 KIND=fix\n";
    let next = ask("builder-next", &["9001"], &root).stdout;
    assert!(next.starts_with(block), "{next}");
    let listed = ask("queue", &["9001"], &root).stdout;
    let same = listed.contains(&block.replace("builder-next: ", "queue: "));
    assert!(same, "{listed}");
    // with no feature named, as the session asks it: the same pick (the 2026-11-29 case named the queues empty)
    assert!(ask("builder-next", &[], &root).stdout.starts_with(block));
    // the command as printed
    let v = values(block.lines().nth(1).unwrap().trim());
    let brief = crate::builder_brief::run(&words(&[&v["T"], &v["F"], &v["KIND"]]), &root, &e, "");
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    assert!(brief
        .stdout
        .starts_with("BUILDER-BRIEF 9001 T06 KIND=fix JOBS=1 TREE="));
    crate::builder_tree::run(&words(&["release", "T06", "9001"]), &root, &e);
    let added = ask("queue-add", &["T06", "9001", "fix"], &root);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let next = ask("builder-next", &["9001"], &root).stdout;
    let entry = next.contains("  make builder-brief T=T06 F=9001 KIND=fix ENTRY=1\n");
    assert!(entry, "{next}");
    assert!(!next.contains("with no queue line"), "{next}");
    drop(dir);
}

/// The reviewer's "not assumed" point (451 T313's round 3): the `make builder-brief` command the queue names for a performance entry,
/// run as named, takes its tree, and that task's `make task-start` meets no FR-013 refusal - builder-brief itself runs no task-start
/// (neither it nor builder-tree calls it), and the refusal passes any task FR-013's own test calls performance work. Since 461 T104
/// the start asks the scheduling policy, whose pick is work a FREE builder could take: once the brief holds T06's tree, T06 is no
/// pick, and a start of T02 beside it departs from nothing (the converse, a start below an open pick, is task-start's own test).
#[test]
fn the_named_brief_for_performance_work_meets_no_performance_first_refusal() {
    let (dir, root, mut e) = with_perf(
        "queue-perf-start",
        "T02 fix files=docs/a.md\nT06 fix files=docs/b.md\n",
    );
    e.prewarm = false;
    let next = ask("builder-next", &["9001"], &root).stdout;
    let command = next
        .lines()
        .find(|l| l.trim_start().starts_with("make builder-brief"))
        .unwrap()
        .trim();
    assert_eq!(command, "make builder-brief T=T06 F=9001 KIND=fix ENTRY=1");
    let over =
        "passed over: T02 (line 1) - T06 (line 2) is performance work, offered first (FR-013)";
    assert!(next.contains(over), "{next}");
    let v = values(command);
    let args = words(&[
        &v["T"],
        &v["F"],
        &v["KIND"],
        "",
        "",
        "",
        "",
        "",
        &v["ENTRY"],
    ]);
    let brief = crate::builder_brief::run(&args, &root, &e, "");
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    assert!(brief
        .stdout
        .starts_with("BUILDER-BRIEF 9001 T06 KIND=fix JOBS=1 TREE="));
    let tree = root.to_string_lossy().into_owned();
    let env = crate::tests::env_of(&[("L7R_GATE_TREE", &tree)]);
    let started = crate::task_start::cli_with(&words(&["9001", "T06"]), &root, &env);
    assert_eq!(started.code, 0, "{}", started.stderr);
    let other = crate::task_start::cli_with(&words(&["9001", "T02"]), &root, &env);
    assert_eq!(other.code, 0, "{}", other.stderr);
    drop(dir);
}

/// 451 T408: a tree handed out by hand - `make builder-tree`, or `make builder-brief T=<a task picked by hand>` through it -
/// names on stderr each task in flight its queue entry overlaps, a notice and never a refusal; nothing where it overlaps none or
/// the task has no entry.
#[test]
fn a_handout_by_hand_names_the_tasks_in_flight_its_entry_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-overlap");
    e.cap = 4;
    // another feature's file of that name in another form is passed, as `make builder-done`'s step 1 passes it
    put(&root, "specs/9002-y/queue.txt", "not a queue line\n");
    let took = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T02's queue entry (line 3 of specs/9001-x/queue.txt) overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // its own entry, in flight in the tree just taken, is not named against itself; asked again, the notice again
    let again = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(again.stderr.contains(&notice), "{}", again.stderr);
    // no overlap, a landed entry, no entry, a feature with no queue: nothing
    for (task, feature) in [
        ("T03", "9001"),
        ("T08", "9001"),
        ("T09", "9001"),
        ("T01", "77"),
    ] {
        let quiet = builder_tree::run(&words(&["take", task, feature]), &root, &e);
        assert!(!quiet.stderr.contains("NOTICE"), "{task}: {}", quiet.stderr);
        builder_tree::run(&words(&["release", task, feature]), &root, &e);
    }
    drop(dir);
}

/// 470 T30: the notice reads every held tree by the paths `policy::held` reads (470 T27) - a task no queue line names by its box line's
/// paths, a held tree no entry in flight names by its tasks' lines' - so an unlisted task briefed by hand beside a held tree says so.
#[test]
fn a_handout_by_hand_names_the_held_trees_its_task_line_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-unlisted");
    // five builders: the count bounds the trees held (470 T66)
    (e.cap, e.builders) = (5, 5);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T20 fix rust/guard/src/x.rs's reader\n- [ ] T21 fix `docs/a.md`\n- [ ] T22 fix (docs/a.md, docs/c.md)\n- [ ] T23 fix docs/z.md\n- [ ] T24 no path at all\n"),
    );
    // an unlisted task whose line names a file of the crate an entry in flight holds
    let took = builder_tree::run(&words(&["take", "T20", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T20's task line overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // a held tree no queue entry names: an unlisted task, and a queue entry, beside it say so
    let t21 = PathBuf::from(
        builder_tree::run(&words(&["take", "T21", "9001"]), &root, &e)
            .stdout
            .trim(),
    );
    let took = builder_tree::run(&words(&["take", "T22", "9001"]), &root, &e);
    let notice = format!("builder-tree: NOTICE - 9001 T22's task line overlaps 9001 T21 in flight at docs/a.md ({}): ", t21.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    builder_tree::run(&words(&["release", "T22", "9001"]), &root, &e);
    let took = builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    let notice = format!("builder-tree: NOTICE - 9001 T03's queue entry (line 4 of specs/9001-x/queue.txt) overlaps 9001 T21 in flight at docs/a.md ({}): ", t21.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    builder_tree::run(&words(&["release", "T03", "9001"]), &root, &e);
    // a line overlapping none, a line naming no path: nothing
    for task in ["T23", "T24"] {
        let quiet = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        assert!(!quiet.stderr.contains("NOTICE"), "{task}: {}", quiet.stderr);
        builder_tree::run(&words(&["release", task, "9001"]), &root, &e);
    }
    drop(dir);
}

/// 470 T35: a held tree whose task lines name no path is read by its brief's crates, kept on its registry entry, as the ranking
/// reads it (`policy::held`).
#[test]
fn a_handout_by_hand_names_a_held_tree_its_brief_s_crates_overlap() {
    let (dir, root, mut e, _held) = queued("queue-take-brief-crates");
    e.cap = 5;
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T23 fix docs/z.md\n- [ ] T24 no path at all\n"),
    );
    let t24 = PathBuf::from(
        builder_tree::run(&words(&["take", "T24", "9001"]), &root, &e)
            .stdout
            .trim(),
    );
    let quiet = builder_tree::run(&words(&["take", "T23", "9001"]), &root, &e);
    assert!(!quiet.stderr.contains("NOTICE"), "{}", quiet.stderr);
    builder_tree::run(&words(&["release", "T23", "9001"]), &root, &e);
    l7r_shared::builder_pool::set_crates(&common_of(&root), &t24, &["docs".to_owned()]).unwrap();
    let took = builder_tree::run(&words(&["take", "T23", "9001"]), &root, &e);
    let notice = format!(
        "builder-tree: NOTICE - 9001 T23's task line overlaps 9001 T24 in flight at docs ({}): ",
        t24.display()
    );
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    drop(dir);
}

/// The fixture's clone with a queue whose fix entries' task lines name a new mechanism (451 T412): T10 by a phrase, T12 by a
/// `make -C` the mechanism test misreads (451 T431's half), T11 typed a measurement, T02 named by no line, and a bundle behind T10.
fn mechanisms(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf) {
    let (dir, root) = layout_world(tag);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T10 a new guard on rm\n- [ ] T11 a new command, measured first\n- [ ] T12 the lint: make -C rust lint\n"),
    );
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T02 fix files=docs/e.md\nT10 fix files=docs/c.md\nT11 measurement measures=1 files=-\nT02,T10 fix files=docs/f.md\nT12 fix files=docs/d.md\nT09 fix files=-\n",
    );
    (dir, root)
}

const FLAG10: &str = "FLAG: T10 is typed fix but names a new mechanism (\"a new guard\"), which KIND=fix refuses. Retype its line in queue.txt build-half and add a closing-half line after it, then";
const HALF10: &str = "make builder-brief T=T10 F=9001 KIND=build-half ENTRY=1";
const MISREAD: &str = "or, where the test misreads the line (a quoted refusal phrase, `make -C`):";
const FIX10: &str =
    "make builder-brief T=T10 F=9001 KIND=fix ENTRY=1 SIZING_OK=\"<why, two words or more>\"";

/// 451 T412: `make queue` and `make builder-next` flag a fix entry `make builder-brief` would refuse, by the brief's own mechanism
/// test, naming what it read, the build-half command and the escape a misread line takes; the entry stays READY and is still named.
#[test]
fn a_fix_entry_whose_task_line_names_a_mechanism_is_flagged_with_the_build_half_command() {
    let (dir, root) = mechanisms("queue-flag");
    let listed = ask("queue", &["9001"], &root);
    assert_eq!(listed.code, 0);
    let pad = "              ";
    let want = format!("  line   2  T10            fix           READY\n{pad}{FLAG10}\n{pad}  {HALF10}\n{pad}  {MISREAD}\n{pad}  {FIX10}\n  line   3  T11");
    assert!(listed.stdout.contains(&want), "{}", listed.stdout);
    // the bundle behind T10, waiting, flagged; `make -C rust lint` no longer misread since 451 T431 reads past make's flags, so T12 is
    // not, nor the plain fix, the measurement and the landed T09
    assert!(listed.stdout.contains("FLAG: T10 is typed fix but names"));
    assert!(!listed.stdout.contains("FLAG: T12"));
    assert_eq!(listed.stdout.matches("FLAG: ").count(), 2);
    // builder-next names T02 first, unflagged; with T02 landed, T10 with its flag under its command
    let first = ask("builder-next", &["9001"], &root).stdout;
    assert!(first.contains("KIND=fix ENTRY=1\n") && !first.contains("FLAG"));
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &tasks.replace("- [ ] T02 ", "- [x] T02 "),
    );
    let next = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("  make builder-brief T=T10 F=9001 KIND=fix ENTRY=1\n  {FLAG10}\n    {HALF10}\n    {MISREAD}\n    {FIX10}\n");
    assert!(next.contains(&want), "{next}");
    // the flag is the brief's refusal: the fix command printed is refused for the mechanism, the build-half command taken
    let mut e = env(&dir);
    e.prewarm = false;
    let brief = |kind: &str, ok: &str| {
        let args = words(&["T10", "9001", kind, "", "", "", "", "", "1"]);
        crate::builder_brief::run(&args, &root, &e, ok)
    };
    let fix = brief("fix", "");
    assert_eq!(fix.code, 2);
    let refusal = "T10's line names a new mechanism (\"a new guard\")";
    assert!(fix.stderr.contains(refusal), "{}", fix.stderr);
    assert_eq!(brief("build-half", "").code, 0);
    drop(dir);
}

/// 451 T412: `make queue-add` says the same flag when the entry it writes is a fix its brief would refuse, and writes it.
#[test]
fn queue_add_flags_a_fix_entry_whose_task_line_names_a_mechanism() {
    let (_dir, root) = mechanisms("queue-add-flag");
    // 477 T64, T67: T10's, T02's and their bundle's lines retyped, so the fix lines added below overlap no open fix entry
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T02 measurement measures=1 files=docs/e.md\nT10 build-half files=docs/c.md\nT11 measurement measures=1 files=-\nT02,T10 measurement measures=1 files=docs/f.md\nT12 fix files=docs/d.md\nT09 fix files=-\n",
    );
    let said = ask(
        "queue-add",
        &["T10", "9001", "fix", "", "", "", "docs/g.md"],
        &root,
    );
    assert_eq!(said.code, 0);
    // 477 T64: the line written is said before the FLAG, so the FLAG is never read as a refusal and the command run again
    let want = "queue-add: specs/9001-x/queue.txt line 7: T10 fix crates=- files=docs/g.md\n  written - the FLAG below is a notice, not a refusal: mend line 7 in queue.txt as it says, never by a second make queue-add\n  FLAG: T10 is typed fix but names a new mechanism (\"a new guard\"), which KIND=fix refuses. Retype its line in queue.txt build-half and add a closing-half line after it, then\n    make builder-brief T=T10 F=9001 KIND=build-half ENTRY=3\n";
    assert!(said.stdout.starts_with(want), "{}", said.stdout);
    let plain = ask(
        "queue-add",
        &["T02", "9001", "fix", "", "", "", "docs/h.md"],
        &root,
    );
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert!(!plain.stdout.contains("FLAG"), "{}", plain.stdout);
}

/// 451 T418: with no feature named, `make queue` and `make builder-next` pass over another feature's `queue.txt` of another form
/// (a page session's, features 269 and 280), saying so once on stderr, and list the builders' queues; named, it is still an error,
/// and where no queue parses the first one's error stands.
#[test]
fn with_no_feature_named_a_queue_of_another_form_is_passed_over_once() {
    let (_dir, root, _e, _tree) = queued("queue-foreign");
    put(
        &root,
        "specs/269-research-backfill/queue.txt",
        "/c/briefs/h1-write.md then:/c/briefs/h1-checks.sh /c/briefs/v1-write.md then:/c/briefs/v1-checks.sh\n/c/x.md then:/c/y.sh\n",
    );
    let passed = "passed over specs/269-research-backfill/queue.txt: it does not parse as a builders' queue (2 line(s) refused; make queue F=269 names each)\n";
    for verb in ["queue", "builder-next"] {
        let said = ask(verb, &[], &root);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert_eq!(said.stderr, format!("{verb}: {passed}"));
        assert!(said.stdout.contains("specs/9001-x/queue.txt"));
        let named = ask(verb, &["269"], &root);
        assert_eq!(named.code, 2);
        assert!(named
            .stderr
            .contains("specs/269-research-backfill/queue.txt line 1: "));
    }
    std::fs::remove_file(root.join("specs/9001-x/queue.txt")).unwrap();
    let none = ask("queue", &[], &root);
    assert_eq!(none.code, 2);
    let first = "queue: specs/269-research-backfill/queue.txt line 1: ";
    assert!(none.stderr.starts_with(first), "{}", none.stderr);
}

/// The lane's repair entries for 9001: r1 (T02, READY), r2 (T01, in flight in [`queued`]'s tree), r3 (`integrate`) and r4 (T05,
/// READY after r1), each ejected.
fn repaired(root: &Path) {
    let entry = |id: &str, task: &str, kind: &str| {
        format!("{{\"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"{kind}\", \"batch\": \"9001-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a-{id}.log\"}}\n")
    };
    let eject = |id: &str| {
        format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"event\": \"eject\", \"change\": \"c-{id}\", \"repair\": \"{id}\"}}\n")
    };
    let all = ["r1", "r2", "r3", "r4"];
    put(
        &common_of(root),
        "l7r-lane/repairs.jsonl",
        &(entry("r1", "T02", "fix")
            + &entry("r2", "T01", "fix")
            + &entry("r3", "T03", "integrate")
            + &entry("r4", "T05", "fix")),
    );
    put(
        &common_of(root),
        "l7r-lane/lane.jsonl",
        &all.map(eject).concat(),
    );
}

/// 461 T16 (D7), T82: `make builder-next`, `make queue` and `make builder-done`'s step 1 name the lane's open repair entry where the
/// scheduling policy ranks it first - its own feature's oldest built work, before its queue's entries (T81 D6; `LANE_REPAIR_FIRST`
/// is retired) - each other open entry passed over with why; and with no queue to read, alone.
#[test]
fn an_open_repair_entry_is_named_where_the_policy_ranks_it_first() {
    let (_dir, root, _e, tree) = queued("queue-repair");
    repaired(&root);
    let one = "T03 fix files=docs/a.md\n";
    put(&root, "specs/9001-x/queue.txt", one);
    let r1 = "make builder-brief T=T02 F=9001 KIND=fix REPAIR=r1";
    let about = "9001 T02 (repair r1), the lane ejected c-r1 from batch 9001-1 (red); the gate's output /a-r1.log - a FRESH builder, never one kept past its report";
    // an integrate entry is briefed as a fix (461 T95), no longer passed over as no brief's kind
    let rest = format!(
        "  repair passed over: 9001 T01 (repair r2) - in flight (9001 T01 holds {})\n",
        tree.display()
    );
    let next = ask("builder-next", &["9001"], &root).stdout;
    let head = |verb: &str| {
        format!("{verb}: {about}, the scheduling policy's pick (an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share)), overlapping no task in flight:\n  {r1}\n{rest}")
    };
    let want = head("builder-next") + "builder-next: ";
    assert!(next.starts_with(&want), "{next}");
    let listed = ask("queue", &["9001"], &root).stdout;
    let at = listed.starts_with("queue: specs/9001-x/queue.txt");
    assert!(at && listed.ends_with(&head("queue")), "{listed}");
    // no queue to read: the repairs alone, the queue's error on stderr
    std::fs::remove_file(root.join("specs/9001-x/queue.txt")).unwrap();
    let alone = ask("builder-next", &["9001"], &root);
    assert_eq!(alone.code, 0);
    assert!(
        alone.stdout.starts_with(&head("builder-next")),
        "{}",
        alone.stdout
    );
    assert!(
        alone.stderr.starts_with("builder-next: "),
        "{}",
        alone.stderr
    );
    // builder-done's step 1: with no queue the repair still, the missing queue no error (470 T17)
    let p = crate::builder_tree::pool(&root).unwrap();
    let step = super::dispatch(&p, "9001");
    let rest = rest.replace("  repair", "     repair");
    let line =
        format!("{r1}   ({about}: the scheduling policy's pick - an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share))\n{rest}");
    assert_eq!(step, line);
    // with a queue: the repair first all the same, the queue's entry after it in the ranking
    put(&root, "specs/9001-x/queue.txt", one);
    let step = super::dispatch(&p, "9001");
    assert!(step.starts_with(&line), "{step}");
    // every open entry answered: nothing of the lane said, the queue's entry the pick - each by a `moot` line, which answers an
    // entry whole (468 T200: a done line answers only the tasks its detail names, and one naming T03 builds the queue's T03)
    let answered = ["r1", "r2", "r3", "r4"]
        .map(|r| format!("{{\"event\":\"moot\",\"repair_of\":\"{r}\"}}\n"))
        .concat();
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let logged = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, logged + &answered).unwrap();
    let quiet = ask("builder-next", &["9001"], &root).stdout;
    assert!(!quiet.contains("repair"), "{quiet}");
    assert!(super::dispatch(&p, "9001").starts_with("make builder-brief T=T03 F=9001 KIND=fix ENTRY=1   (9001 T03, line 1 of specs/9001-x/queue.txt: the scheduling policy's pick - feature 9001 (share))\n"));
}

/// 464 T37: a task whose hand-in is already on origin/main, its box open, is passed over and listed apart as owed its tick.
#[test]
fn a_task_whose_hand_in_is_on_origin_main_is_listed_as_owed_its_tick() {
    let (_dir, root, _e, _tree) = queued("queue-owed");
    let git = |args: &[&str]| {
        let o = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args),
        )
        .unwrap();
        assert!(o.status.success());
        String::from_utf8_lossy(&o.stdout).trim().to_owned()
    };
    let sha = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let lines = std::fs::read_to_string(&log).unwrap()
        + &format!(
            "{{\"event\":\"done\",\"detail\":\"9001 T05\",\"commit\":\"{sha}\",\"handed_in\":true}}\n"
        );
    std::fs::write(&log, lines).unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("  owed its tick, passed over - its hand-in already on develop or origin/main, its box open:\n    make tick F=9001 T=T05 NOTE=\"<what was verified>\"   (9001 T05: its done line's {} is on origin/main)\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
}

/// 464 T80: a task whose hand-in is on staging, not origin/main, its box open, is passed over and listed apart - owed its promotion
/// since 477 T198 ticks a box when its work reaches develop (477 T203); once develop holds it, its box still open, it is owed its tick.
#[test]
fn a_task_whose_hand_in_is_on_staging_is_owed_its_promotion_and_on_develop_its_tick() {
    let (_dir, root, _e, _tree) = queued("queue-landing");
    let git = |args: &[&str]| {
        let o = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args),
        )
        .unwrap();
        assert!(o.status.success());
        String::from_utf8_lossy(&o.stdout).trim().to_owned()
    };
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "9001 T05: handed in",
    ]);
    let sha = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let lines = std::fs::read_to_string(&log).unwrap()
        + &format!(
            "{{\"event\":\"done\",\"detail\":\"9001 T05\",\"commit\":\"{sha}\",\"handed_in\":true}}\n"
        );
    std::fs::write(&log, lines).unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("  handed in, owed its promotion, passed over - its hand-in on staging alone, its box ticked when it reaches develop:\n    9001 T05: its done line's {} is on staging, not yet on develop\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("make tick F=9001 T=T05"), "{said}");
    // develop takes it, its box still open: the promotion's tick was refused, so it is owed its tick
    git(&["update-ref", "refs/heads/develop", "HEAD"]);
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("    make tick F=9001 T=T05 NOTE=\"<what was verified>\"   (9001 T05: its done line's {} is on develop)\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("owed its promotion"), "{said}");
}

/// 461 T200: an entry whose own brief the sizing refuses (a measurement past `MEASURES_MAX`) is never named the next dispatch -
/// `make builder-next` names the next entry the brief takes, and lists the one set aside with its command and why, so its line
/// is mended or the task split; the brief refuses that command as listed.
#[test]
fn an_entry_whose_brief_the_sizing_refuses_is_set_aside_and_said() {
    let (dir, root) = layout_world("queue-oversized");
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T01 measurement measures=8 files=docs/a.md\nT02 fix files=docs/b.md\n",
    );
    let next = ask("builder-next", &["9001"], &root).stdout;
    let first = next
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("make builder-brief"));
    assert_eq!(
        first,
        Some("make builder-brief T=T02 F=9001 KIND=fix ENTRY=1"),
    );
    let said = "  set aside, its own brief refused by the sizing rule - mend its queue line (make queue-add) or split the task:\n    make builder-brief T=T01 F=9001 KIND=measurement MEASURES=8 ENTRY=1   (9001 T01: MEASURES=8: a measurement brief measures at most 6 things)\n";
    assert!(next.contains(said), "{next}");
    let mut e = env(&dir);
    e.prewarm = false;
    let args = words(&["T01", "9001", "measurement", "", "8", "", "", "", "1"]);
    assert_eq!(crate::builder_brief::run(&args, &root, &e, "").code, 2);
    drop(dir);
}

/// 468 T90: `make queue-add` refuses a `waits=GM` no open GM question names, and `make queue` says how long each waiting line with
/// `waits=` has held, by its line's last commit. Found 2026-12-03: 468 T87 sat ~4 h on a `waits=GM` written for a lane condition.
#[test]
fn a_gm_wait_with_no_question_is_refused_and_a_waiting_line_says_how_long() {
    let (_dir, root) = layout_world("queue-gm");
    let args = ["T01", "9001", "fix", "", "", "", "", "GM", ""];
    let said = ask("queue-add", &args, &root);
    let why =
        "queue-add: refused - waits=GM: no open GM question names T01 (make gm-review lists them)";
    assert_eq!((said.code, said.stderr.starts_with(why)), (2, true));
    // 468 T102: a lane condition is sent to `waits=lane:`, in the refusal and the usage line both
    let lane = "a lane condition is no GM wait: WAITS=\"lane:lane-<n>\" or WAITS=\"lane:r<n>\"";
    assert!(said.stderr.contains(lane), "{}", said.stderr);
    assert!(
        said.stderr.contains(" lane:<batch|repair> alone session>"),
        "{}",
        said.stderr
    );
    assert!(!root.join("specs/9001-x/queue.txt").exists());
    // by id: the row must be an open question
    put(&root, "specs/9001-x/gm-review.jsonl", ASKED);
    let by_id = ["T01", "9001", "fix", "", "", "", "", "GM:9001#1", ""];
    assert_eq!(ask("queue-add", &by_id, &root).code, 2);
    let by_id = ["T01", "9001", "fix", "", "", "", "", "GM:9001#0", ""];
    let said = ask("queue-add", &by_id, &root).stdout;
    assert!(said.ends_with(" waits=GM:9001#0\n"), "{said}");
    // committed, a waiting line says its age; uncommitted, nothing
    let listed = ask("queue", &["9001"], &root).stdout;
    assert!(listed.contains("on the GM (question 9001#0)\n"), "{listed}");
    let git = |a: &[&str]| {
        let mut c = std::process::Command::new("git");
        c.arg("-C")
            .arg(&root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(a);
        assert!(c.status().unwrap().success());
    };
    git(&["add", "specs/9001-x/queue.txt"]);
    git(&["commit", "-q", "-m", "queue"]);
    let listed = ask("queue", &["9001"], &root).stdout;
    let aged = listed.contains("(question 9001#0) (held 0h0");
    let why = listed.contains("m, by its line's last change)\n");
    assert!(aged && why, "{listed}");
}

/// 468 T94: a lane wait holds while its batch (a repair's, its own) is not landed, ends on its own, and says how long it has held.
#[test]
fn a_lane_wait_on_no_batch_is_refused_and_one_on_an_open_batch_waits_and_says_how_long() {
    let (_dir, root) = layout_world("queue-lane");
    let args = ["T01", "9001", "fix", "", "", "", "", "lane:r7", ""];
    let said = ask("queue-add", &args, &root);
    let why = "queue-add: refused - waits=lane:r7: the lane's log names no such batch or repair";
    let first = (said.code, said.stderr.starts_with(why));
    assert_eq!(first, (2, true), "{}", said.stderr);
    let common = common_of(&root);
    put(
        &common,
        "l7r-lane/repairs.jsonl",
        "{\"repair\":\"r7\",\"batch\":\"lane-3\"}\n",
    );
    put(
        &common,
        "l7r-lane/lane.jsonl",
        "{\"event\":\"batch\",\"batch\":\"lane-3\",\"changes\":[]}\n",
    );
    let said = ask("queue-add", &args, &root).stdout;
    assert!(said.ends_with(" waits=lane:r7\n"), "{said}");
    let git = |a: &[&str]| {
        let mut c = std::process::Command::new("git");
        c.arg("-C")
            .arg(&root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(a);
        assert!(c.status().unwrap().success());
    };
    git(&["add", "specs/9001-x/queue.txt"]);
    git(&["commit", "-q", "-m", "queue"]);
    let listed = ask("queue", &["9001"], &root).stdout;
    let aged = listed.contains("on the lane (repair r7's batch lane-3 carrying) (held 0h0");
    assert!(aged, "{listed}");
}

#[test]
fn a_blame_whose_git_did_not_start_ages_no_line() {
    // 475 T06: the crate's git given as a program that cannot start ([`crate::with_git`]), so the blame's unstarted arm is reached
    let (_dir, root, _e, _tree) = queued("queue-ages-unstarted");
    let p = builder_tree::pool(&root).unwrap();
    let at = "specs/9001-x/queue.txt";
    let mut add = std::process::Command::new("git");
    add.arg("-C").arg(&root).args(["add", at]);
    assert!(add.status().unwrap().success());
    // a tracked file git starts to blame: a line's age each, uncommitted ones none
    assert!(!super::ages(&p, at).is_empty());
    let none = crate::with_git(root.join("no-such-git"), || super::ages(&p, at));
    assert!(none.is_empty());
    // the program given is this thread's alone, and put back after
    assert!(!super::ages(&p, at).is_empty());
}

#[test]
fn the_lane_s_runners_builders_are_said_outside_the_count() {
    // 468 T219: a tree the runner's fix-up builder holds is no place of the count's, said apart
    let (_dir, root, e, _tree) = queued("queue-next-runner");
    l7r_shared::tiers::set(
        &root,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
    put(&common_of(&root), "l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common_of(&root), "l7r-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true}\n");
    let took = builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    assert!(said.contains("builder-next: 1 of 1 builders in flight (L7R_BUILDERS) (+1 the lane's runners started, outside the count), 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1"), "{said}");
}

mod staged_box;
mod walk;
