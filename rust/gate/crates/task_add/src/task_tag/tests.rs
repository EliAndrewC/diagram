// Tests of `l7r-gate task-tag`: a tag written into an open box, blocking first; an already tagged box left alone; an ask for a
// ticked, a missing or an unknown one refused with nothing written.

use l7r_gate_core::ci::fixtures::put;

use super::{cli_with, with_tag};
use crate::held::repo;
use crate::tests::{env_of, root_of};

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn ask(root: &std::path::Path, a: &[&str]) -> crate::Reply {
    cli_with(&words(a), root, &env_of(&[]))
}

// The tag goes among the box's leading tags, `[blocking]` right after the id and `[bugfix]` after a leading `[blocking]`, so that
// the policy's own readers take it; the rest of the line and the file are kept.
#[test]
fn a_tag_goes_in_after_the_id_blocking_first() {
    let text = "# Tasks\n\n- [ ] T05 [perf] a slow thing\n      research: rendering\n- [ ] T06 plain\n- [ ] T07 [blocking] urgent\n";
    let out = with_tag(text, "T05", "[blocking]").unwrap().unwrap();
    assert_eq!(
        out,
        text.replace("- [ ] T05 [perf]", "- [ ] T05 [blocking] [perf]")
    );
    let out = with_tag(text, "T06", "[bugfix]").unwrap().unwrap();
    assert!(out.contains("- [ ] T06 [bugfix] plain\n"));
    let out = with_tag(text, "T07", "[bugfix]").unwrap().unwrap();
    assert!(out.contains("- [ ] T07 [blocking] [bugfix] urgent\n"));
    let line = |o: &str, id: &str| {
        o.lines()
            .find(|l| l.starts_with(&format!("- [ ] {id} ")))
            .unwrap()
            .split_once(&format!("{id} "))
            .unwrap()
            .1
            .to_owned()
    };
    let out = with_tag(text, "T05", "[blocking]").unwrap().unwrap();
    assert!(l7r_queue::builder_queue::policy::blocking(&line(
        &out, "T05"
    )));
    let out = with_tag(text, "T07", "[bugfix]").unwrap().unwrap();
    assert!(l7r_queue::builder_queue::policy::bugfix(&line(&out, "T07")));
    // already carrying it: nothing to write
    assert_eq!(with_tag(text, "T07", "[blocking]").unwrap(), None);
    // a box with no title takes the tag at its end
    assert_eq!(
        with_tag("- [ ] T08\n", "T08", "[bugfix]").unwrap().unwrap(),
        "- [ ] T08 [bugfix]\n"
    );
    // a file with no newline at its end keeps none
    assert_eq!(
        with_tag("- [ ] T08 x", "T08", "[bugfix]").unwrap().unwrap(),
        "- [ ] T08 [bugfix] x"
    );
}

// A ticked box and an id with no box are refused, each naming what to run; an id that only prefixes another's (T0 of T05) is none.
#[test]
fn a_ticked_or_missing_box_is_refused() {
    let text = "- [x] T01 done\n- [ ] T05 open\n- [ ] T050 longer\n";
    let why = with_tag(text, "T01", "[blocking]").unwrap_err();
    assert!(why.contains("ticked"), "{why}");
    let why = with_tag(text, "T09", "[blocking]").unwrap_err();
    assert!(why.contains("no open box"), "{why}");
    let out = with_tag(text, "T05", "[bugfix]").unwrap().unwrap();
    assert!(out.contains("- [ ] T050 longer\n") && out.contains("- [ ] T05 [bugfix] open\n"));
}

// The command over the fixture's feature: written and said, a second ask says nothing written, and every refusal exits 2 with the
// file as it was.
#[test]
fn the_command_tags_the_box_in_the_features_tasks() {
    let dir = repo("tag");
    let root = root_of(&dir);
    let path = root.join("specs/open/features/9001-x/tasks.md");
    let was = std::fs::read_to_string(&path).unwrap();
    let said = ask(&root, &["9001", "T02", "blocking"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.starts_with(
            "task-tag: 9001 T02 tagged [blocking] in specs/open/features/9001-x/tasks.md"
        ),
        "{}",
        said.stdout
    );
    let now = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        now,
        was.replace("- [ ] T02 the second", "- [ ] T02 [blocking] the second")
    );
    // a bracketed tag is taken too
    let said = ask(&root, &["9001", "T02", "[bugfix]"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("- [ ] T02 [blocking] [bugfix] the second\n"));
    let said = ask(&root, &["9001", "T02", "bugfix"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("already tagged [bugfix]: nothing written"),
        "{}",
        said.stdout
    );
    let before = std::fs::read_to_string(&path).unwrap();
    for (a, says) in [
        (vec!["9001", "T09", "blocking"], "ticked"),
        (
            vec!["9001", "T44", "blocking"],
            "make task-add F=9001 BLOCKING=1",
        ),
        (vec!["9001", "T02", "perf"], "TAG=blocking|bugfix"),
        (vec!["9001", "T02"], "usage"),
        (vec!["9001", "TX", "bugfix"], "usage"),
        (vec!["9001", "2", "bugfix"], "no task id"),
        (vec!["9001", "T2bc", "bugfix"], "no task id"),
        (vec!["9999", "T02", "bugfix"], "no single feature 9999"),
    ] {
        let said = ask(&root, &a);
        assert_eq!(said.code, 2, "{a:?}");
        assert!(said.stderr.contains(says), "{a:?}: {}", said.stderr);
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    put(&root, "specs/open/features/9001-x/tasks.md", &was);
    assert_eq!(crate::task_tag::cli(&[], &root).code, 2);
}

// At `hand-in-base` `staged` the reply says to file the tag onto staging, so that the queue reads it. The command's own entry is
// called, which reads the process's environment.
#[test]
fn at_staged_the_tag_is_filed_onto_staging() {
    let dir = repo("tag-staged");
    let root = root_of(&dir);
    put(
        &root,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged", "why": "a test"}}"#,
    );
    let said = crate::task_tag::cli(&words(&["9001", "T02", "bugfix"]), &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = said.stdout;
    assert!(out.contains("make file-staged MSG="), "{out}");
}

// Another filing holding the feature's lock: refused, nothing written; a tasks.md that is no UTF-8 is raised, as task-add raises it.
#[test]
fn a_held_lock_refuses_and_an_unreadable_file_raises() {
    let dir = repo("tag-lock");
    let root = root_of(&dir);
    let path = root.join("specs/open/features/9001-x/tasks.md");
    let was = std::fs::read_to_string(&path).unwrap();
    dir.held_lock(0, usize::MAX, || {});
    let said = cli_with(
        &words(&["9001", "T02", "blocking"]),
        &root,
        &env_of(&[("L7R_TASK_ADD_LOCK_WAIT", "0")]),
    );
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("still holds"), "{}", said.stderr);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), was);
    dir.held_lock(0, 0, || {});
    std::fs::write(&path, b"- [ ] T02 \xff\n").unwrap();
    let said = ask(&root, &["9001", "T02", "blocking"]);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("Traceback") && said.stderr.contains("UnicodeDecodeError"),
        "{}",
        said.stderr
    );
}

// A box a roll-over moved into a `tasks/` part is tagged there, tasks.md left as it stood.
#[test]
fn a_box_in_a_rolled_over_tasks_part_is_tagged_there() {
    let dir = repo("tag-parts");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    crate::tests::rolled(&d);
    let open = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let said = ask(&root, &["9001", "T03", "bugfix"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("tagged [bugfix] in specs/open/features/9001-x/tasks/02-t03.md"),
        "{}",
        said.stdout
    );
    let part = std::fs::read_to_string(d.join("tasks/02-t03.md")).unwrap();
    assert!(part.contains("- [ ] T03 [bugfix] three\n"), "{part}");
    assert_eq!(std::fs::read_to_string(d.join("tasks.md")).unwrap(), open);
}

// A task that is a file of its own is tagged in its header, and read as its class by the policy.
#[test]
fn a_task_s_own_file_is_tagged_in_its_header() {
    let dir = repo("task-tag-file");
    let root = root_of(&dir);
    let own = |id: &str| format!("---\nid: F9001.{id}\ntitle: a step\ntype: Lane\n---\n\nWhy.\n");
    put(
        &root,
        "specs/open/features/9001-x/tasks.md",
        "- [ ] T01 one\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T02.md",
        &own("T02"),
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks/closed/F9001.T03.md",
        &own("T03"),
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T04.md",
        "no header\n",
    );
    let tag = |task: &str, tag: &str| ask(&root, &["9001", task, tag]);
    for class in ["bugfix", "blocking"] {
        let said = tag("T02", class);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let told =
            format!("9001 T02 tagged [{class}] in specs/open/features/9001-x/tasks/F9001.T02.md");
        assert!(said.stdout.contains(&told), "{}", said.stdout);
    }
    let d = root.join("specs/open/features/9001-x");
    let text = std::fs::read_to_string(d.join("tasks/F9001.T02.md")).unwrap();
    assert!(text.contains("bugfix: yes\nblocking: yes\n---\n"), "{text}");
    let open = l7r_records::features::task_view::open_tasks(&d);
    let line = open.lines().find_map(|l| l.strip_prefix("- [ ] T02 "));
    assert!(l7r_queue::builder_queue::policy::blocking(line.unwrap()));
    assert!(tag("T02", "bugfix").stdout.contains("nothing written"));
    for (task, why) in [
        ("T03", "T03 is finished"),
        ("T04", "its first line is not `---`"),
    ] {
        let said = tag(task, "bugfix");
        assert_eq!(said.code, 2);
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
}

// A standalone task, of no feature, is tagged by its `S<n>` in its own header: the command the hold on a deferred defect names.
#[test]
fn a_standalone_task_is_tagged_in_its_header() {
    let dir = repo("task-tag-standalone");
    let root = root_of(&dir);
    let rel = "specs/open/standalone-tasks/S12.md";
    put(
        &root,
        rel,
        "---\nid: S12\ntitle: a fault\nbugfix: yes\n---\n\nWhy.\n",
    );
    let said = ask(&root, &["standalone", "S12", "blocking"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let told = format!("standalone S12 tagged [blocking] in {rel}");
    assert!(said.stdout.contains(&told), "{}", said.stdout);
    let text = std::fs::read_to_string(root.join(rel)).unwrap();
    assert!(text.contains("blocking: yes\n---\n"), "{text}");
    let missing = ask(&root, &["standalone", "S13", "blocking"]);
    assert_eq!(missing.code, 2);
    let why = "S13 has no open box in specs/open/standalone-tasks.";
    assert!(missing.stderr.contains(why), "{}", missing.stderr);
}
