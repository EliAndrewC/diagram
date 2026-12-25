// Tests of `l7r-gate specs-move`: one small repository moved whole, by the real git, and the readings it is made of.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::plan_text::task_sections;
use l7r_base::sha256;
use l7r_base::tempdir::TempDir;
use l7r_records::features::archive::plan_parts;
use l7r_records::features::lookup::{path, At};
use l7r_records::features::task_view;
use serde_json::{json, Value};

use super::refs::{relisted, Refs};
use super::{general, git, gone, unfielded, BAR};

fn put(root: &Path, file: &str, text: &str) {
    let at = root.join(file);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn read(root: &Path, file: &str) -> String {
    std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

// `text` holds `words`.
fn has(text: &str, words: &str) {
    assert!(text.contains(words), "{words}: {text}");
}

fn moved(root: &Path, args: &[&str]) -> crate::Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    super::cli(&args, root)
}

const PAGE: &str = "docs/guidance/maps/building-programs/part-8.md";
const TYPES: &str = "l7r/diagram/buildings/types.json";
const WHY: &str = "measured (specs/498-real/research.md R3)";

const SPEC: &str = "# Feature\n\n**Status**: Open\n\n**Affects**: tooling\n";

// A general feature with a held task, a real one with a reviewed section and a queue entry, and a closed one.
fn world(dir: &TempDir) -> std::path::PathBuf {
    let root = dir.path().join("tree");
    put(&root, "specs/477-lane-builder-followups/spec.md", SPEC);
    put(&root, "specs/477-lane-builder-followups/tasks.md", "# Tasks\n\n- [ ] T01 [kind: local/tooling] the lane waits; see T02\n- [ ] T02 (waits: T01 lands) a hook in rust/guard/src/lib.rs\n- [ ] T03 the lane, held\n");
    put(
        &root,
        "specs/477-lane-builder-followups/plan.md",
        "# Plan\n\n### T01 (why)\n\nAs T02 says, in specs/498-real/spec.md.\n",
    );
    put(&root, "specs/498-real/spec.md", SPEC);
    put(&root, "specs/498-real/tasks.md", "# Tasks\n\nWhat is no task.\n\n- [ ] T04 a hook read by specs/498-real/plan.md\n      research: rendering\n- [ ] T05 a lint\n- [x] T06 ticked by hand, in specs/499-, 498- and docs/a.md\n- [x] T07 Withdrawn: folded into T05\n");
    let plan = "# Plan\n\n**D1 - a decision**.\n\n### T04 (why)\n\nA step.\n";
    put(&root, "specs/498-real/plan.md", plan);
    let sha = sha256::hex(task_sections(plan)["T04"].as_bytes());
    let review = json!({"feature": "498-real", "tasks": {"T04": {"section_sha256": sha}, "T05": {"section_sha256": "stale"}}, "blocks": {}});
    put(
        &root,
        "specs/498-real/plan-review.json",
        &review.to_string(),
    );
    put(
        &root,
        "specs/498-real/queue.txt",
        "T04 fix crates=- files=docs/a.md waits=477:T01\n",
    );
    put(&root, "specs/499-no-plan/spec.md", SPEC);
    // filed as files before the move, one with its type
    for (id, more) in [("S1", ""), ("S2", "type: Map\n")] {
        let own = format!(
            "---\nid: {id}\ntitle: a flaky test\n{more}---\n\nSee specs/498-real/spec.md.\n"
        );
        put(&root, &format!("specs/open/standalone-tasks/{id}.md"), &own);
    }
    put(
        &root,
        "specs/100-old/spec.md",
        &SPEC.replace("Open", "Done"),
    );
    put(
        &root,
        "specs/100-old/tasks.md",
        "- [ ] T01 left; specs/498-real/spec.md\n",
    );
    put(
        &root,
        "docs/guide.md",
        "Read specs/498-real/spec.md and specs/100-old/gone.md.\n",
    );
    put(
        &root,
        "docs/settings/md-size-baseline.jsonl",
        "{\"file\":\"specs/100-old/spec.md\",\"bytes\":9}\n",
    );
    // a page's table, and the declaration it is rendered from
    put(&root, PAGE, &format!("| altar | {WHY} |\n"));
    put(&root, TYPES, &format!("{{\"why\": \"{WHY}\"}}\n"));
    git(dir.path(), &["init", "-q", "tree"]).unwrap();
    for (key, value) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&root, &["config", key, value]).unwrap();
    }
    committed(&root);
    put(
        &root,
        ".git/pool-hold.json",
        "{\"tasks\":[],\"run\":{\"tasks\":[\"477 T01\"]}}",
    );
    let trees =
        json!({"trees": [{"tree": "/x/b1", "feature": "477", "tasks": ["T03"], "since": ""}]});
    put(&root, ".git/builder-pool.json", &trees.to_string());
    let repair = json!({"repair": "r1", "utc": "2026-12-24T00:00:00Z", "kind": "fix", "feature": "477-lane-builder-followups", "tasks": ["T01"],
        "ejected": ["abcdef0123"], "batch": "check-1", "why": "red", "units": ["a"], "attempt": ""});
    put(&root, ".git/l7r-lane/repairs.jsonl", &format!("{repair}\n"));
    let eject = json!({"event": "eject", "utc": "2026-12-24T00:00:00Z", "repair": "r1", "change": "abcdef0123"});
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{eject}\n"));
    root
}

fn committed(root: &Path) {
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", "a"]).unwrap();
}

// Every task is found once by its old reference: a general one as a standalone task, a held one and a real feature's as files of their own;
// a review of the old text is one of the new, and a stale one stays stale; what is left of the lists is no task; and references are numbers
// but in a closed feature. The dry run before it says the same counts and writes nothing.
#[test]
fn a_repository_is_moved_whole_and_its_dry_run_says_the_same_and_writes_nothing() {
    let dir = TempDir::new("specs-move");
    let root = world(&dir);
    let dry = moved(&root, &["--dry-run"]);
    assert_eq!(dry.code, 0, "{}{}", dry.stdout, dry.stderr);
    assert_eq!(git(&root, &["status", "--porcelain"]).unwrap(), "");
    assert!(read(&root, ".git/pool-hold.json").contains("477 T01"));
    let done = moved(&root, &[]);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    for said in [&dry.stdout, &done.stdout] {
        has(said, "4 features after: 3 open, 1 closed");
        has(
            said,
            "5 open tasks after: 2 standalone, 3 in their features",
        );
        has(said, "4 features and 5 open tasks before");
        has(said, "477 T03 stays in its feature");
        has(said, "docs/guide.md:1: specs/100-old/gone.md");
    }
    let own = |id: &str| read(&root, &format!("specs/open/standalone-tasks/{id}.md"));
    has(&own("S1"), "\ntype: Check\n");
    has(&own("S1"), "See F498/spec.md.");
    has(&own("S2"), "\ntype: Map\n");
    let first = read(&root, "specs/open/standalone-tasks/S3.md");
    has(&first, "id: S3\n");
    has(&first, "type: Lane\n");
    has(&first, "moved-from: F477.T01\n");
    has(&first, "see S4");
    has(&first, "### S3 (why)");
    has(&first, "As S4 says, in F498/spec.md.");
    let second = read(&root, "specs/open/standalone-tasks/S4.md");
    has(&second, "waits-on: S3\n");
    has(&second, "touches: rust/guard");
    for (old, file) in [
        ("477 T01", "specs/open/standalone-tasks/S3.md"),
        (
            "477 T03",
            "specs/open/features/477-lane-builder-followups/tasks/F477.T03.md",
        ),
        ("498 T04", "specs/open/features/498-real/tasks/F498.T04.md"),
    ] {
        assert_eq!(path(At::Tree(&root), old).unwrap(), file);
    }
    // the records outside git are renamed in a copy, and take the change as the branches do, with what was written meanwhile kept
    assert!(read(&root, ".git/pool-hold.json").contains("477 T01"));
    let meanwhile = r#"{"tasks":[{"name":"498 T05"}],"run":{"tasks":["477 T01"]}}"#;
    put(&root, ".git/pool-hold.json", meanwhile);
    super::records::put(&root.join(".git")).unwrap();
    let holds: Value = serde_json::from_str(&read(&root, ".git/pool-hold.json")).unwrap();
    assert_eq!(holds["run"]["tasks"], json!(["standalone S3"]));
    assert_eq!(holds["tasks"][0]["name"], "498 T05");
    has(&read(&root, ".git/l7r-lane/repairs.jsonl"), "\"S3\"");
    let real = "specs/open/features/498-real";
    let own = read(&root, &format!("{real}/tasks/F498.T04.md"));
    has(&own, "title: a hook read by F498/plan.md\n");
    has(&own, "waits-on: F477.T01\n");
    has(&own, "touches: F498/plan.md, docs/a.md\n");
    // a ticked box with no verify line is a closed task, not an open one in the wrong folder
    let shut = |t: &str| read(&root, &format!("{real}/tasks/closed/F498.{t}.md"));
    has(&shut("T06"), "\nverify: closed before the move");
    // a path the prose cut short names no file, so it is no file the task touches
    has(&shut("T06"), "\ntouches: docs/a.md\n");
    has(&shut("T07"), "\nwithdrawn: closed before the move");
    assert!(task_view::of_dir(&root.join(real))
        .iter()
        .all(|f| f.task.is_ok()));
    assert_eq!(
        read(&root, &format!("{real}/queue.txt")),
        "T04 fix crates=- files=-\n"
    );
    assert_eq!(
        read(&root, &format!("{real}/tasks.md")),
        "# Tasks\n\nWhat is no task.\n"
    );
    assert!(read(&root, &format!("{real}/plan.md")).contains("D1 - a decision"));
    let review: Value = serde_json::from_str(
        &l7r_records::features::review_record::text(&root.join(real)).unwrap(),
    )
    .unwrap();
    let now = task_sections(&plan_parts::full(&root.join(real)));
    assert_eq!(
        review["tasks"]["T04"]["section_sha256"],
        sha256::hex(now["T04"].as_bytes())
    );
    assert_eq!(review["tasks"]["T05"]["section_sha256"], "stale");
    assert!(read(&root, "docs/guide.md").starts_with("Read F498/spec.md and F100/gone.md"));
    assert!(read(&root, "docs/settings/md-size-baseline.jsonl").contains("\"F100/spec.md\""));
    // the page still says what its source does
    for file in [PAGE, TYPES] {
        has(&read(&root, file), "measured (F498/research.md R3)");
    }
    assert!(
        read(&root, "specs/closed/features/100-old/tasks.md").contains("specs/498-real/spec.md")
    );
    committed(&root);
    let again = moved(&root, &[]);
    assert_eq!(again.code, 1);
    has(&again.stdout, "the move is made once");
}

// Catches a tree in which a move cannot be made again, or undone again, once one was thrown away in it: git leaves the folders that the move
// emptied, and each read as a feature moved already, or as one that stands in the way.
#[test]
fn folders_that_a_move_left_empty_are_no_features() {
    let dir = TempDir::new("specs-move-empties");
    let root = world(&dir);
    let left = root.join("specs/open/features/498-real/plan");
    std::fs::create_dir_all(&left).unwrap();
    let none = moved(&root, &["--undo"]);
    has(&none.stderr, "there is no move to undo");
    std::fs::create_dir_all(&left).unwrap();
    let done = moved(&root, &[]);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    committed(&root);
    std::fs::create_dir_all(root.join("specs/498-real/plan")).unwrap();
    let undone = moved(&root, &["--undo"]);
    assert_eq!(undone.code, 0, "{}", undone.stderr);
}

// A task no sign fits stops the move until its type is given by hand, a tree with changes is refused before anything is read, and neither
// writes anything.
#[test]
fn a_task_with_no_type_and_a_changed_tree_stop_the_move() {
    let dir = TempDir::new("specs-move-stops");
    let root = world(&dir);
    put(
        &root,
        "specs/498-real/tasks.md",
        "- [ ] T04 nothing says what this is\n",
    );
    let own = "---\nid: S1\ntitle: nor this\n---\n";
    put(&root, "specs/open/standalone-tasks/S1.md", own);
    let changed = moved(&root, &[]);
    assert_eq!(changed.code, 2);
    has(&changed.stderr, "not committed");
    committed(&root);
    let untyped = moved(&root, &[]);
    assert_eq!(untyped.code, 1);
    has(&untyped.stdout, "498 T04 has no type");
    has(&untyped.stdout, "S1 has no type");
    assert_eq!(git(&root, &["status", "--porcelain"]).unwrap(), "");
    put(dir.path(), "types", "498 T04\tHook, Move\nS1\tcheck\n");
    let types = dir.path().join("types");
    let given = moved(&root, &["--dry-run", "--types", &types.to_string_lossy()]);
    assert_eq!(given.code, 0, "{}{}", given.stdout, given.stderr);
    put(dir.path(), "types", "498 T04\tOther\n");
    let bad = moved(&root, &["--dry-run", "--types", &types.to_string_lossy()]);
    has(&bad.stdout, "the types given do not read");
    assert_eq!(moved(&root, &["--no"]).code, 2);
}

// The general features are the two kinds alone, with or without a number; and a queue entry keeps its place, its note and a wait in no
// task's form.
#[test]
fn the_general_features_and_the_entries_are_read() {
    assert!(general("477-lane-builder-followups") && general("495-task-procedures-by-kind-3"));
    assert!(!general("452-building-plan-followups") && !general("498-standalone-tasks"));
    let (left, said) = unfielded(
        "T1,T2 fix crates=a files=b,c waits=T3,489:T7,S4,later note=files=x",
        "498",
    );
    assert_eq!(left, "T1,T2 fix crates=a files=- waits=later note=files=x");
    assert_eq!(said.waits, ["F498.T3", "F489.T7", "S4"]);
    assert_eq!(said.files, ["b", "c"]);
}

// A reference to a part of a list that the move took away becomes one to the list; one whose file stood before the move and stands nowhere
// after it is told from one that found no file before either; and a glob, a line number and an anchor are read past.
#[test]
fn a_reference_to_a_removed_part_is_one_to_its_list_and_a_lost_file_is_told() {
    let paths =
        |all: &[&str]| -> BTreeSet<String> { all.iter().map(|p| (*p).to_owned()).collect() };
    let part = "specs/498-y/plan/04-t12.md";
    let before = paths(&[
        "docs/a.md",
        "specs/498-y/plan.md",
        part,
        "specs/498-y/tasks/F498.T02.md",
        "specs/498-y/spec.md",
        "specs/12-z/plan/01-t1.md",
        "specs/12-z/note.md",
    ]);
    let after = paths(&[
        "docs/a.md",
        "specs/open/features/498-y/plan.md",
        "specs/open/features/498-y/spec.md",
        "specs/closed/features/12-z/plan/01-t1.md",
    ]);
    let parts = gone((&before, &after));
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[part], "specs/498-y/plan.md");
    let body = format!("See {part}.\n`specs/12-z/note.md:4` and specs/498-y/spec.md#top\nspecs/12-z/no.md, specs/498-y/*.md, specs/498-y/plan/\n");
    let body = relisted(&body, &parts);
    assert!(body.starts_with("See specs/498-y/plan.md.\n"));
    let mut refs = Refs::default();
    refs.judge("docs/a.md", &body, (&before, &after));
    assert_eq!(refs.broken, ["docs/a.md:3: specs/12-z/no.md"]);
    let lost = [
        "docs/a.md:2: specs/12-z/note.md:4",
        "docs/a.md:3: specs/498-y/plan/",
    ];
    assert_eq!(refs.lost, lost);
}

// A git that fails after the dry run, here on a lock another git left, leaves the tree half moved, and the command says so and how it is
// undone; what it says does undo it.
#[test]
fn a_move_stopped_part_of_the_way_says_how_it_is_undone() {
    let dir = TempDir::new("specs-move-half");
    let root = world(&dir);
    put(&root, ".git/index.lock", "");
    let half = moved(&root, &[]);
    assert_eq!(half.code, 2);
    has(&half.stderr, "STOPPED PART OF THE WAY");
    has(&half.stderr, "git clean -fd specs");
    assert!(root.join("specs/open/features").is_dir());
    std::fs::remove_file(root.join(".git/index.lock")).unwrap();
    git(&root, &["reset", "-q", "--hard"]).unwrap();
    git(&root, &["clean", "-fdq", "specs"]).unwrap();
    assert_eq!(git(&root, &["status", "--porcelain"]).unwrap(), "");
    assert!(root.join("specs/498-real/spec.md").is_file());
    assert!(!root.join("specs/open/features").exists());
}

// A file the move would take past the size bar, which the landing refuses, stops it while it can still be shortened: a task whose line and
// section make one, and a document that a glob's longer form pushes over; one under the bar, and one past it that does not grow, do not.
#[test]
fn a_file_the_move_takes_past_the_size_bar_stops_it() {
    let dir = TempDir::new("specs-move-bar");
    let root = world(&dir);
    let long = "word ".repeat(BAR / 5);
    let plan = format!("# Plan\n\n### T04 (why)\n\n{long}\n");
    put(&root, "specs/498-real/plan.md", &plan);
    let edge = |words: &str| format!("{words}{}\n", "x".repeat(BAR - words.len() - 1));
    put(&root, "docs/edge.md", &edge("specs/*/plan.md\n"));
    put(
        &root,
        "docs/over.md",
        &format!("specs/498-real/spec.md\n{long}"),
    );
    committed(&root);
    let stopped = moved(&root, &["--dry-run"]);
    assert_eq!(stopped.code, 1);
    has(&stopped.stdout, "498 T04 makes a file of ");
    has(
        &stopped.stdout,
        "shorten docs/edge.md, 20000 bytes and then",
    );
    let bars = stopped.stdout.matches("-byte bar").count();
    assert_eq!(bars, 2, "{}", stopped.stdout);
}

// The undoing after a day's work: a task filed since, one closed since and a feature opened since all stand, in `specs/` as every other,
// and a second undoing finds nothing to do. It is refused on a tree with changes and where a feature's old place is taken.
#[test]
fn an_undone_move_keeps_what_was_done_since() {
    let dir = TempDir::new("specs-move-undo");
    let root = world(&dir);
    let none = moved(&root, &["--undo"]);
    has(&none.stderr, "there is no move to undo");
    assert_eq!(moved(&root, &[]).code, 0);
    has(&moved(&root, &["--undo"]).stderr, "not committed");
    let task = |id: &str| format!("---\nid: {id}\ntitle: filed since\ntype: Hook\n---\n");
    let real = "specs/open/features/498-real";
    put(
        &root,
        &format!("{real}/tasks/F498.T08.md"),
        &task("F498.T08"),
    );
    put(&root, "specs/open/standalone-tasks/S5.md", &task("S5"));
    put(&root, "specs/open/features/500-new/spec.md", SPEC);
    std::fs::rename(
        root.join(real).join("tasks/F498.T04.md"),
        root.join(real).join("tasks/closed/F498.T04.md"),
    )
    .unwrap();
    put(&root, "specs/498-real/stray.md", "a\n");
    committed(&root);
    let taken = moved(&root, &["--undo"]);
    has(&taken.stderr, "make them one");
    git(&root, &["reset", "-q", "--hard"]).unwrap();
    git(&root, &["clean", "-fdq", "specs"]).unwrap();
    std::fs::remove_dir_all(root.join("specs/498-real")).unwrap();
    committed(&root);
    let undone = moved(&root, &["--undo"]);
    assert_eq!(undone.code, 0, "{}", undone.stderr);
    has(
        &undone.stdout,
        "5 features are in specs/ again and 8 open tasks",
    );
    committed(&root);
    assert!(
        !root.join("specs/open/features").exists() && !root.join("specs/closed/features").exists()
    );
    for (old, file) in [
        ("498 T08", "specs/498-real/tasks/F498.T08.md"),
        ("498 T04", "specs/498-real/tasks/closed/F498.T04.md"),
        ("477 T01", "specs/open/standalone-tasks/S3.md"),
        ("S5", "specs/open/standalone-tasks/S5.md"),
        ("F500/spec.md", "specs/500-new/spec.md"),
        ("F100/tasks.md", "specs/100-old/tasks.md"),
    ] {
        assert_eq!(path(At::Tree(&root), old).unwrap(), file);
    }
}
