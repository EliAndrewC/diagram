// `make queue` and `make builder-next` on a real repository and its pool: the queue listed with each state computed,
// an entry appended or refused, the next entry named with what it passed over and why.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::Reply;

use super::run;
use crate::builder_tree::{self, Env};
use crate::tests::OPEN_SPEC;
use crate::told::layout_world;
use crate::world::{common_of, env, words};

// 9001's open tasks: T01 on `rust/guard`, T02 on a file of it, T03 waiting on T05, T05 with no path of its own, T08 landed.
const TASKS: &str = "- [ ] T01 [touches: rust/guard] the guard, rust/guard\n- [ ] T02 [touches: rust/guard/src/lib.rs] its lib, rust/guard/src/lib.rs\n- [ ] T03 (waits: T05 lands) docs/a.md\n- [ ] T05 [measurement] what it costs, docs/m.md\n- [x] T08 docs/b.md\n";

fn ask(verb: &str, args: &[&str], root: &Path) -> Reply {
    run(verb, &words(args), root, 3)
}

// The fixture's clone with [`TASKS`] in the open feature 9001, T01 holding a pool tree.
fn queued(tag: &str) -> (crate::told::Told, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "specs/open/features/9001-x/spec.md", OPEN_SPEC);
    task_files(&root.join("specs/open/features/9001-x"), TASKS);
    karo_gate_task_tree::world::filed_on_develop(&root);
    let e = env(&dir);
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn the_pick_is_named_with_its_command_and_the_count_after_it() {
    let (_dir, root, e, _tree) = queued("queue-next");
    let said = ask("builder-next", &["9001"], &root);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let t05 = "9001 T05, open in specs/open/features/9001-x/tasks/F9001.T05.md, the scheduling policy's pick (class measurement first, then feature 9001 (share)), overlapping no task in flight:\n  make builder-brief T=T05 F=9001 KIND=measurement MEASURES=1\n";
    assert_eq!(
        said.stdout,
        format!(
            "builder-next: {t05}builder-next: 1 of 3 builders in flight, 0 pool tree(s) free\n"
        )
    );
    // `make queue`: all that is free, in order, then the same pick; a waiting task, one overlapping the held tree and a landed one not
    let listed = ask("queue", &["9001"], &root).stdout;
    let want = format!("queue: 1 free to hand out, in order\n    1  9001 T05       class measurement first, then feature 9001 (share)\nqueue: {t05}");
    assert_eq!(listed, want);
    // T01's tree released, it and T02 are offered too, the measurement still first
    builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    let listed = ask("queue", &[], &root).stdout;
    let whole = listed.starts_with("queue: 3 free to hand out, in order\n");
    assert!(whole, "{listed}");
    builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    // the count reached is said, and that the next handout to tasks holding no tree is refused at it
    let full = run("builder-next", &words(&["9001"]), &root, 1);
    assert!(full.stdout.ends_with(
        "builder-next: 1 of 1 builders in flight, 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1: the next handout to tasks holding no tree is refused until a builder hands in (make builder-done), a repair or fix-up the lane owes excepted (470 T66)\n"
    ), "{}", full.stdout);
    // under the count: nothing said
    assert!(!ask("builder-next", &["9001"], &root)
        .stdout
        .contains("at the count"));
    // the living sampler's stepped count holding the pool under the recorded one is said, with its reading and age
    let common = common_of(&root);
    let pid = std::process::id();
    let start = karo_lane::builder_auto::began(Path::new("/proc"), pid).unwrap();
    std::fs::write(
        common.join(karo_lane::builder_auto::SAMPLER_PID),
        format!("{pid} {start}"),
    )
    .unwrap();
    std::fs::write(
        common.join(karo_lane::builder_auto::FILE),
        r#"{"count": 1, "at": 1, "utc": "1970-01-01T00:00:01Z", "why": "the containers' shared memory cap"}"#,
    )
    .unwrap();
    let held = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    assert!(held.contains("builder-next: the sampler's stepped count 1 holds the pool under the recorded 4 since 1970-01-01T00:00:01Z ("), "{held}");
    // the count the caller was given at the recorded one: nothing said
    let given = run("builder-next", &words(&["9001"]), &root, 4).stdout;
    assert!(!given.contains("stepped count"), "{given}");
}

// Catches a feature that is none answered as an empty ranking, or refused where there is a pick to name all the same.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_feature_that_is_none_is_refused_only_where_nothing_else_is_to_say() {
    let (_dir, root) = layout_world("queue-bad");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    for verb in ["queue", "builder-next"] {
        let nowhere = ask(verb, &["77"], &root);
        assert_eq!((nowhere.code, nowhere.stdout.as_str()), (2, ""));
        assert!(nowhere.stderr.contains("no feature 77 in this tree"));
        assert_eq!(ask(verb, &["9001"], &root).code, 0);
    }
    assert_eq!(
        ask("queue", &[], &root).stdout,
        "queue: 0 free to hand out, in order\n"
    );
    put(&root, "specs/open/features/9001-x/spec.md", OPEN_SPEC);
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 open\n");
    let picked = ask("queue", &["77"], &root);
    assert_eq!(picked.code, 0);
    assert!(picked.stderr.contains("no feature 77 in this tree"));
    assert!(
        picked
            .stdout
            .contains("make builder-brief T=T01 F=9001 KIND=fix"),
        "{}",
        picked.stdout
    );
    // outside a repository
    let out = karo_os::tempdir::TempDir::new("task-queue-nowhere");
    assert_eq!(
        ask("queue", &[], &out).stderr,
        "queue: not in a git repository\n"
    );
}

// With no pick, each open task the ranking passed over is said by reason.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn with_no_pick_the_open_tasks_passed_over_are_said_by_reason() {
    let (_dir, root, _e, _tree) = queued("queue-no-pick");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 [touches: rust/guard] the guard, rust/guard\n",
    );
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T1 [touches: rust/guard/src/lib.rs] the guard's lib, rust/guard/src/lib.rs\n",
    );
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(said.contains("builder-next: no pick - no lane repair is ready, and 1 open task(s) passed over, by reason:\n  1 passed over - overlaps 9001 T01's held tree at rust/guard, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it): 9002 T1\n"), "{said}");
    // an open box of a feature its spec's Status closes is named too, the newest feature first
    for (name, status) in [
        ("9003-z", "Done 2026-12-04"),
        ("9004-w", "Withdrawn - the GM's word"),
    ] {
        put(
            &root,
            &format!("specs/open/features/{name}/spec.md"),
            &format!("# Z\n\n**Status**: {status}\n\n## Review history\n\n- round 1: FAITHFUL.\n"),
        );
        task_files(&root.join(format!("specs/open/features/{name}")), "- [x] T1 landed\n- [ ] T2 [bugfix] filed after the close\n- [ ] GM review (make gm-reviewed F=9003)\n");
    }
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(said.contains("and 3 open task(s) passed over, by reason:\n") && said.contains("  2 passed over - its feature's spec Status closes it (Done, Superseded by or Withdrawn), so no walk offers it: reopen the Status (a spec amendment), or tick, withdraw or move the box: 9004 T2, 9003 T2\n"), "{said}");
}

// The started feature 9001 with an open `[perf]` task T06 on top of [`queued`]'s fixture.
fn with_perf(tag: &str) -> (crate::told::Told, PathBuf, Env) {
    let (dir, root, e, _tree) = queued(tag);
    task_files(
        &root.join("specs/open/features/9001-x"),
        &format!(
            "{}- [ ] T06 [perf] the faster gate\n",
            TASKS.replace("[measurement] ", "")
        ),
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    put(
        &common_of(&root),
        "task-starts.jsonl",
        "{\"feature\": \"9001-x\", \"task\": \"T02\", \"utc\": \"2026-11-27T01:00:00Z\"}\n",
    );
    (dir, root, e)
}

// A printed `make <verb> K=V ...` command's values by name, as make would hand them over.
fn values(command: &str) -> std::collections::BTreeMap<String, String> {
    command
        .split_whitespace()
        .filter_map(|w| w.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.trim_matches('"').to_owned()))
        .collect()
}

// `make builder-next` and `make queue` name an open performance task first: it is the policy's pick, offered by the `make
// builder-brief` command that briefs it, and that command runs as printed.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn an_open_performance_task_is_the_pick_and_its_brief_runs_as_printed() {
    let (dir, root, e) = with_perf("queue-unlisted");
    let block = "builder-next: 9001 T06, open in specs/open/features/9001-x/tasks/F9001.T06.md, the scheduling policy's pick (class perf first, then feature 9001 (share)), overlapping no task in flight:\n  make builder-brief T=T06 F=9001 KIND=fix\n";
    let next = ask("builder-next", &["9001"], &root).stdout;
    assert!(next.starts_with(block), "{next}");
    let listed = ask("queue", &["9001"], &root).stdout;
    let same = listed.contains(&block.replace("builder-next: ", "queue: "));
    assert!(same, "{listed}");
    // with no feature named, as the session asks it: the same pick
    assert!(ask("builder-next", &[], &root).stdout.starts_with(block));
    // the command as printed
    let v = values(block.lines().nth(1).unwrap().trim());
    let brief = crate::builder_brief::run(&words(&[&v["T"], &v["F"], &v["KIND"]]), &root, &e, "");
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    assert!(brief
        .stdout
        .starts_with("BUILDER-BRIEF 9001 T06 KIND=fix JOBS=1 TREE="));
    drop(dir);
}

// Catches a standalone task said to stand in a tasks.md its home has not.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_standalone_task_is_named_by_its_own_file() {
    let (_dir, root, _e, _tree) = queued("queue-unlisted-standalone");
    let file = "specs/open/standalone-tasks/S6.md";
    let text = "---\nid: S6\ntitle: the faster gate\ntype: Lane\nkind: speed/tooling\nblocking: yes\n---\n";
    put(&root, file, text);
    karo_gate_task_tree::world::filed_on_develop(&root);
    let next = ask("builder-next", &["standalone"], &root);
    let at = format!("S6, open in {file},");
    assert!(next.stdout.contains(&at), "{} {}", next.stdout, next.stderr);
}

// Catches a task the GM called out left standing behind other work with nobody told.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn the_queue_names_what_the_gm_called_out_behind_other_work() {
    let (_dir, root, _e, _tree) = queued("queue-called-out");
    let now = karo_gate_core::record::repo::utc_now();
    let title = format!("it goes (the GM, {}, in chat - 'why hide it?')", &now[..10]);
    let file = |title: &str| {
        let text = format!("---\nid: S6\ntitle: {title}\ntype: Lane\nkind: local/tooling\n---\n");
        put(&root, "specs/open/standalone-tasks/S6.md", &text);
        karo_gate_task_tree::world::filed_on_develop(&root);
        ask("queue", &["9001"], &root).stdout
    };
    assert!(!file(&title).contains("called out"));
    let said = file(&title.replace("chat -", "chat:"));
    let want = "queue: 1 task(s) the GM called out in the last 7 days stand behind other work; each goes first unless he put it off:\n    2  make prioritize T=S6 F=standalone\nqueue: ";
    assert!(said.contains(want), "{said}");
}

// The `make builder-brief` command named for a performance task, run as named, takes its tree, and that task's `make
// task-start` is not refused for performance work coming first. The start asks the scheduling policy, whose pick is work a free builder
// could take: once the brief holds T06's tree, T06 is no pick, and a start of T02 beside it departs from nothing (the converse, a start
// below an open pick, is task-start's own test).
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn the_named_brief_for_performance_work_meets_no_performance_first_refusal() {
    let (dir, root, e) = with_perf("queue-perf-start");
    let next = ask("builder-next", &["9001"], &root).stdout;
    let command = next
        .lines()
        .find(|l| l.trim_start().starts_with("make builder-brief"))
        .unwrap()
        .trim();
    assert_eq!(command, "make builder-brief T=T06 F=9001 KIND=fix");
    let v = values(command);
    let args = words(&[&v["T"], &v["F"], &v["KIND"]]);
    let brief = crate::builder_brief::run(&args, &root, &e, "");
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    assert!(brief
        .stdout
        .starts_with("BUILDER-BRIEF 9001 T06 KIND=fix JOBS=1 TREE="));
    let tree = root.to_string_lossy().into_owned();
    let env = crate::tests::env_of(&[("KARO_GATE_TREE", &tree)]);
    let started = karo_gate_task_tick::task_start::cli_with(&words(&["9001", "T06"]), &root, &env);
    assert_eq!(started.code, 0, "{}", started.stderr);
    let other = karo_gate_task_tick::task_start::cli_with(&words(&["9001", "T02"]), &root, &env);
    assert_eq!(other.code, 0, "{}", other.stderr);
    drop(dir);
}

// The lane's repair entries for 9001: r1 (T02, READY), r2 (T01, in flight in [`queued`]'s tree), r3 (`integrate`) and r4 (T05,
// READY after r1), each ejected.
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
        "karo-lane/repairs.jsonl",
        &(entry("r1", "T02", "fix")
            + &entry("r2", "T01", "fix")
            + &entry("r3", "T03", "integrate")
            + &entry("r4", "T05", "fix")),
    );
    put(
        &common_of(root),
        "karo-lane/lane.jsonl",
        &all.map(eject).concat(),
    );
}

// `make builder-next`, `make queue` and `make builder-done`'s step 1 name the lane's open repair entry where the scheduling policy
// ranks it first, before its feature's tasks, each other open entry passed over with why; and with no task to offer, alone.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn an_open_repair_entry_is_named_where_the_policy_ranks_it_first() {
    let (_dir, root, _e, tree) = queued("queue-repair");
    repaired(&root);
    let one = "- [ ] T03 docs/a.md\n";
    task_files(&root.join("specs/open/features/9001-x"), one);
    let r1 = "make builder-brief T=T02 F=9001 KIND=fix REPAIR=r1";
    let about = "9001 T02 (repair r1), the lane ejected c-r1 from batch 9001-1 (red); the gate's output /a-r1.log - a FRESH builder, never one kept past its report";
    // an integrate entry is briefed as a fix, so it is not passed over as no brief's kind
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
    let all = listed.starts_with("queue: 4 free to hand out, in order\n");
    assert!(all && listed.contains(&head("queue")), "{listed}");
    // no task to offer: the repairs alone
    std::fs::remove_dir_all(root.join("specs/open/features/9001-x/tasks")).unwrap();
    let alone = ask("builder-next", &["9001"], &root);
    assert_eq!((alone.code, alone.stderr.as_str()), (0, ""));
    assert!(alone.stdout.starts_with(&want), "{}", alone.stdout);
    // builder-done's step 1: the same
    let p = crate::builder_tree::pool(&root).unwrap();
    let rest = rest.replace("  repair", "     repair");
    let line =
        format!("{r1}   ({about}: the scheduling policy's pick - an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share))\n{rest}");
    assert_eq!(super::dispatch(&p, "9001"), line);
    task_files(&root.join("specs/open/features/9001-x"), one);
    // every open entry answered: nothing of the lane said, the open task the pick. Each is answered by a `moot` line, which answers
    // an entry whole, where a done line answers only the tasks its detail names, and one naming T03 would build that task
    let answered = ["r1", "r2", "r3", "r4"]
        .map(|r| format!("{{\"event\":\"moot\",\"repair_of\":\"{r}\"}}\n"))
        .concat();
    let log = common_of(&root).join(karo_text::names::POOL_LOG);
    let logged = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, logged + &answered).unwrap();
    let quiet = ask("builder-next", &["9001"], &root).stdout;
    assert!(!quiet.contains("repair"), "{quiet}");
    assert!(super::dispatch(&p, "9001").starts_with("make builder-brief T=T03 F=9001 KIND=fix   (9001 T03, open in specs/open/features/9001-x/tasks/F9001.T03.md: the scheduling policy's pick - feature 9001 (share))\n"));
}

mod outside;
mod owed_tick;
mod run_passed;
mod said;
mod walk;
