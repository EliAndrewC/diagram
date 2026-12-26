// The tick taken back with its work. An eject of a change whose task was ticked since unticks the box: its block is back in tasks.md as
// it stood open and gone from the archive, where a part that held nothing else is removed and the index and note are written again.
// The round arbiter's fix that the tick settled is reopened, its `done` row taken out.

use std::fmt::Write as _;

use super::super::eject;
use super::super::untick::put;
use super::{World, NOW, TASKS_MD};

const PART: &str = "specs/open/features/451-x/archive/tasks-done/001-T2-T2.md";
const INDEX: &str = "specs/open/features/451-x/archive/index.json";
const NOTE: &str = "specs/open/features/451-x/archive/INDEX.md";
const ARBITER: &str = "specs/open/features/451-x/arbiter.jsonl";

const OPEN: &str = "# Tasks\n\n## Tasks\n\n- [ ] T1 a\n      research: rendering\n- [ ] T2 c\n      research: rendering\n- [ ] T3 d\n      research: rendering\n- [ ] GM review (make gm-reviewed F=451) [lands-open]\n";
// A task open beside them, a file of its own, by which the feature is still an open one.
const BESIDE: (&str, &str) = (
    "specs/open/features/451-x/tasks/F451.T5.md",
    "---\nid: F451.T5\ntitle: f\ntype: Lane\n---\n\nWhy.\n",
);
const RULING: &str = "{\"trigger\": \"ask:t2-fix\", \"ruling\": \"continue\", \"tooling_fix\": \"build T2\", \"fix\": \"open\"}\n";
// A `done` row in the older form, as a landing's tick once wrote it for the fix `ask:<t>-fix` of `t`, a task of the spec directory
// `dir`: its note ends `(landed with <dir> <t>)`. Rows of this form still stand in the records.
fn done(dir: &str, t: &str) -> String {
    format!("{{\"fix_of\":\"ask:{}-fix\",\"status\":\"done\",\"note\":\"built (landed with {dir} {t})\"}}\n", t.to_lowercase())
}
const HEAD: &str = "# 451-x - tasks-done.md, part 1 (T2 to T2), cut by `make archive-split` (451 T537); what is where: archive/INDEX.md\n\n";

// The world after a change of T2 (and of T3 where `ticked` names both), the tick of `ticked`, and then a filing that rewrites T3's line
// and adds T4, so that the reverse of the tick's diff would no longer apply. Returns the change's sha.
fn ticked_world(tag: &str, ticked: &[&str]) -> (World, String) {
    let w = World::new(tag, &[(TASKS_MD, OPEN), (ARBITER, RULING), BESIDE]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let mut open = OPEN.to_owned();
    let mut part = HEAD.to_owned();
    let mut rows = RULING.to_owned();
    for t in ticked {
        rows += &done("451-x", t);
        let words = if *t == "T2" { "c" } else { "d" };
        open = open.replace(
            &format!("- [ ] {t} {words}\n      research: rendering\n"),
            "",
        );
        let _ = write!(part, "- [x] {t} {words}\n      research: rendering\n      verify: DONE. reached develop by check-1\n");
    }
    let tasks: Vec<String> = ticked
        .iter()
        .map(|t| format!("\"{t}\": [\"tasks-done/001-T2-T2.md\"]"))
        .collect();
    let index = format!(
        "{{\n  \"bound\": 20000,\n  \"parts\": {{\n    \"tasks-done.md\": [\n      \"tasks-done/001-T2-T2.md\"\n    ]\n  }},\n  \"tasks\": {{\n    \"tasks-done.md\": {{{}}}\n  }}\n}}\n",
        tasks.join(", ")
    );
    w.on_staging(
        &format!("451 {} ticked (promoted onto develop, check-1)", ticked.join(", 451 ")),
        &[
            (TASKS_MD, &open),
            (PART, &part),
            (INDEX, &index),
            (NOTE, "| tasks-done.md | 1 | 99 | `tasks-done/001-T2-T2.md` | `tasks-done/001-T2-T2.md` |\n"),
            (ARBITER, &rows),
        ],
    );
    let filed = open
        .replace("- [ ] T3 d", "- [ ] T3 [kind: local/tooling] d")
        .replace(
            "- [ ] GM review",
            "- [ ] T4 e\n      research: rendering\n- [ ] GM review",
        );
    w.on_staging("451: T4 filed", &[(TASKS_MD, &filed)]);
    (w, change)
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_of_a_ticked_task_unticks_its_box_and_reopens_the_fix_its_tick_settled() {
    let (w, change) = ticked_world("eject-untick", &["T2"]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.at(&revert, "rust/c.rs"), None, "the code reverted");
    assert_eq!(
        w.at(&revert, TASKS_MD).as_deref(),
        Some("# Tasks\n\n## Tasks\n\n- [ ] T1 a\n      research: rendering\n- [ ] T2 c\n      research: rendering\n- [ ] T3 [kind: local/tooling] d\n      research: rendering\n- [ ] T4 e\n      research: rendering\n- [ ] GM review (make gm-reviewed F=451) [lands-open]\n"),
        "the box open again where it stood, the later filing kept"
    );
    assert_eq!(w.at(&revert, PART), None, "the part it alone held removed");
    let index: serde_json::Value = serde_json::from_str(&w.at(&revert, INDEX).unwrap()).unwrap();
    assert_eq!(index["parts"]["tasks-done.md"], serde_json::json!([]));
    assert!(index["tasks"]["tasks-done.md"].get("T2").is_none());
    assert!(
        !w.at(&revert, NOTE).unwrap().contains("001-T2-T2"),
        "the note written again"
    );
    assert_eq!(
        w.at(&revert, ARBITER).as_deref(),
        Some(RULING),
        "the fix open again"
    );
    let line = &w.log()[1];
    assert_eq!(line["unticked"], "T2");
    assert_eq!(line["reopened"], serde_json::json!(["ask:t2-fix"]));
    assert_eq!(
        line["ticked"], "T2",
        "the tick the eject found, so the repair stays open (477 T264)"
    );
    let message =
        super::super::super::unfinished::git(&w.tree, &["log", "-1", "--format=%B", &revert])
            .unwrap()
            .1;
    assert!(message.contains("T2 unticked"), "{message}");
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_tick_of_another_task_beside_it_stays_and_only_the_ejected_task_s_fix_reopens() {
    let (w, change) = ticked_world("eject-untick-two", &["T2", "T3"]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    let tasks = w.at(&revert, TASKS_MD).unwrap();
    assert!(
        tasks.contains("- [ ] T1 a\n      research: rendering\n- [ ] T2 c\n"),
        "{tasks}"
    );
    assert!(!tasks.contains("T3"), "{tasks}");
    let part = w.at(&revert, PART).unwrap();
    assert!(
        part.contains("- [x] T3 d") && !part.contains("- [x] T2"),
        "{part}"
    );
    let index: serde_json::Value = serde_json::from_str(&w.at(&revert, INDEX).unwrap()).unwrap();
    assert!(index["tasks"]["tasks-done.md"].get("T2").is_none());
    assert!(index["tasks"]["tasks-done.md"].get("T3").is_some());
    assert_eq!(
        w.at(&revert, ARBITER),
        Some(format!("{RULING}{}", done("451-x", "T3"))),
        "T2's row taken out, T3's kept"
    );
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!(["ask:t2-fix"]));
}

// A task of another feature, which the change names as `<key>:<id>`, is unticked in that feature's own spec directory, and its fix is
// reopened there.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_task_of_another_feature_is_unticked_in_its_own_spec_directory() {
    let (tasks, arbiter) = (
        "specs/open/features/452-y/tasks.md",
        "specs/open/features/452-y/arbiter.jsonl",
    );
    let w = World::new(
        "eject-untick-other",
        &[(TASKS_MD, OPEN), (tasks, "- [ ] T5 e\n"), (arbiter, RULING)],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "452 T5 ticked (promoted onto develop, check-1)",
        &[
            (tasks, "# Tasks\n"),
            ("specs/open/features/452-y/tasks-done.md", "- [x] T5 e\n"),
            (arbiter, &format!("{RULING}{}", done("452-y", "T5"))),
        ],
    );
    let mut ejection = w.ejection(&change);
    ejection.tasks = vec!["T2".to_owned(), "452:T5".to_owned()];
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    let revert = w.staging();
    assert_eq!(
        w.at(&revert, tasks).as_deref(),
        Some("# Tasks\n- [ ] T5 e\n")
    );
    assert_eq!(w.at(&revert, arbiter).as_deref(), Some(RULING));
    assert_eq!(w.log()[1]["unticked"], "452:T5");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!(["ask:t5-fix"]));
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_task_ticked_before_the_change_stays_ticked() {
    let w = World::new("eject-untick-before", &[(TASKS_MD, "- [ ] T2 c\n")]);
    w.on_staging("451 T2 ticked", &[(TASKS_MD, "- [x] T2 c\n")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(
        w.at(&w.staging(), TASKS_MD).as_deref(),
        Some("- [x] T2 c\n")
    );
    assert_eq!(w.log()[1]["unticked"], "");
    assert_eq!(w.log()[1]["ticked"], "T2");
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_flat_tasks_done_gives_its_block_back_to_the_end_of_a_tasks_md_with_no_last_line_break() {
    let done = "specs/open/features/451-x/tasks-done.md";
    let w = World::new(
        "eject-untick-flat",
        &[(TASKS_MD, "- [ ] T1 a\n- [ ] T2 c\n")],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "451 T2 ticked",
        &[(TASKS_MD, "- [ ] T1 a"), (done, "- [x] T2 c\n")],
    );
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(
        w.at(&revert, TASKS_MD).as_deref(),
        Some("- [ ] T1 a\n- [ ] T2 c\n")
    );
    assert_eq!(w.at(&revert, done).as_deref(), Some(""));
    assert_eq!(w.log()[1]["unticked"], "T2");
}

// Two tasks of the change ticked by one commit are both unticked: that tick is taken back once, and both their fixes are reopened.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn two_tasks_of_the_change_ticked_by_one_commit_are_both_unticked() {
    let (w, change) = ticked_world("eject-untick-both", &["T2", "T3"]);
    let mut ejection = w.ejection(&change);
    ejection.tasks = vec!["T2".to_owned(), "T3".to_owned()];
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    let revert = w.staging();
    let tasks = w.at(&revert, TASKS_MD).unwrap();
    assert!(
        tasks.contains("- [ ] T2 c\n      research: rendering\n- [ ] T3 d\n"),
        "{tasks}"
    );
    assert_eq!(w.at(&revert, ARBITER).as_deref(), Some(RULING));
    assert_eq!(w.log()[1]["unticked"], "T2 T3");
    assert_eq!(
        w.log()[1]["reopened"],
        serde_json::json!(["ask:t2-fix", "ask:t3-fix"])
    );
    let message = git_message(&w, &revert);
    assert!(message.contains("T2 T3 unticked, its tick "), "{message}");
}

// The revert commit's message.
fn git_message(w: &World, rev: &str) -> String {
    let out = crate::held::asked(&w.root, &["log", "-1", "--format=%B", rev]);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// A block that is put back takes its order among lettered ids (`T1a`) too. A torn line that a tick wrote to `arbiter.jsonl` is no row of
// its task and is kept, so nothing is reopened.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_lettered_id_orders_the_block_and_a_torn_arbiter_line_reopens_nothing() {
    let done = "specs/open/features/451-x/tasks-done.md";
    let w = World::new(
        "eject-untick-lettered",
        &[
            (TASKS_MD, "- [ ] T1a a\n- [ ] T2 c\n- [ ] T3b d\n"),
            (ARBITER, RULING),
        ],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let torn = format!("{RULING}{{\"fix_of\": torn\n");
    w.on_staging(
        "451 T2 ticked",
        &[
            (TASKS_MD, "- [ ] T1a a\n- [ ] T3b d\n"),
            (done, "- [x] T2 c\n"),
            (ARBITER, &torn),
        ],
    );
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(
        w.at(&revert, TASKS_MD).as_deref(),
        Some("- [ ] T1a a\n- [ ] T2 c\n- [ ] T3b d\n")
    );
    assert_eq!(w.at(&revert, ARBITER), Some(torn));
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!([]));
}

// A tick whose open block cannot be found stays, and the task is named as `ticked`: the tick changed no tasks.md, or the tasks.md that
// it took the block from is gone at the tip.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_tick_whose_open_block_or_its_file_is_gone_stays_ticked() {
    let done = "specs/open/features/451-x/tasks-done.md";
    // the tick changed tasks-done.md and a new part of the tasks alone, neither of which held T2 open: there is no block to put back
    let w = World::new("eject-untick-no-block", &[(TASKS_MD, "- [ ] T2 c\n")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let part = "specs/open/features/451-x/tasks/002.md";
    w.on_staging(
        "451 T2 ticked",
        &[(done, "- [x] T2 c\n"), (part, "- [ ] T9 z\n")],
    );
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(w.at(&w.staging(), done).as_deref(), Some("- [x] T2 c\n"));
    assert_eq!(w.log()[1]["unticked"], "");
    assert_eq!(w.log()[1]["ticked"], "T2");
    // the tasks.md that the tick took the block from was removed since
    let w = World::new("eject-untick-no-file", &[(TASKS_MD, "- [ ] T2 c\n")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "451 T2 ticked",
        &[(TASKS_MD, "# Tasks\n"), (done, "- [x] T2 c\n")],
    );
    w.on_staging("451: tasks.md gone", &[(TASKS_MD, "")]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(w.at(&w.staging(), done).as_deref(), Some("- [x] T2 c\n"));
    assert_eq!(w.log()[1]["unticked"], "");
}

// An untick that cannot write, the archive's note being a directory, stops the eject: nothing has moved, and the tree is back at the
// tip.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_untick_that_cannot_write_stops_the_eject_and_moves_nothing() {
    let w = World::new("eject-untick-unwritable", &[(TASKS_MD, OPEN)]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let open = OPEN.replace("- [ ] T2 c\n      research: rendering\n", "");
    let index = "{\n  \"parts\": {\"tasks-done.md\": [\"tasks-done/001-T2-T2.md\"]},\n  \"tasks\": {\"tasks-done.md\": {\"T2\": [\"tasks-done/001-T2-T2.md\"]}}\n}\n";
    w.on_staging(
        "451 T2 ticked",
        &[
            (TASKS_MD, &open),
            (
                PART,
                &format!("{HEAD}- [x] T2 c\n      research: rendering\n"),
            ),
            (INDEX, index),
            (
                "specs/open/features/451-x/archive/INDEX.md/held",
                "a directory where the note goes\n",
            ),
        ],
    );
    let tip = w.staging();
    let why = eject(&w.tree, NOW, &w.ejection(&change)).unwrap_err();
    assert!(why.contains("INDEX.md"), "{why}");
    assert_eq!(w.staging(), tip);
    let status = git_status(&w);
    assert!(status.is_empty(), "{status}");
}

// The tree's `git status --porcelain`.
fn git_status(w: &World) -> String {
    let out = crate::held::asked(&w.tree, &["status", "--porcelain"]);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_write_that_fails_is_named_with_its_path() {
    let dir = l7r_os::tempdir::TempDir::new("eject-untick-put");
    let why = put(dir.path(), "no/such/dir/tasks.md", "x").unwrap_err();
    assert!(why.starts_with("no/such/dir/tasks.md: "), "{why}");
}

// An ejection that names its task by its old reference, `451 T2`, which the task map moved to `452 T7`, unticks the box where the task
// stands now. Its old feature's directory is gone at the tip.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_naming_a_moved_task_unticks_its_box_where_it_stands_now() {
    const MOVED: &str = "specs/open/features/452-y/tasks.md";
    const DONE: &str = "specs/open/features/452-y/tasks-done.md";
    let open = "# Tasks\n\n## Tasks\n\n- [ ] T6 a\n      research: rendering\n- [ ] T7 c\n      research: rendering\n";
    let w = World::new(
        "eject-untick-moved",
        &[
            (MOVED, open),
            (
                l7r_records::features::moved::MAP,
                "451 T2\t452 T7\t2026-12-17\n",
            ),
        ],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "452 T7 ticked (promoted onto develop, check-1)",
        &[
            (
                MOVED,
                "# Tasks\n\n## Tasks\n\n- [ ] T6 a\n      research: rendering\n",
            ),
            (DONE, "- [x] T7 c\n      research: rendering\n"),
        ],
    );
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.at(&revert, MOVED).as_deref(), Some(open));
}

// A task that is a file of its own stands among the open ones again as it was before its tick, and no list is touched.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_of_a_ticked_task_s_own_file_puts_it_back_among_the_open() {
    const FILE: &str = "specs/open/features/451-x/tasks/F451.T7.md";
    const CLOSED: &str = "specs/open/features/451-x/tasks/closed/F451.T7.md";
    let text = "---\nid: F451.T7\ntitle: g\ntype: Lane\n---\n\nWhy.\n";
    let done = "---\nid: F451.T7\ntitle: g\ntype: Lane\nverify: DONE. seen\n---\n\nWhy.\n";
    let w = World::new("eject-untick-file", &[(TASKS_MD, OPEN), (FILE, text)]);
    let change = w.on_staging("451 T7: g", &[("rust/g.rs", "fn g() {}\n")]);
    w.on_staging("451 T7 ticked", &[(FILE, ""), (CLOSED, done)]);
    let mut e = w.ejection(&change);
    e.tasks = vec!["T7".to_owned()];
    assert!(eject(&w.tree, NOW, &e).is_ok());
    let revert = w.staging();
    assert_eq!(w.at(&revert, "rust/g.rs"), None);
    assert_eq!(w.at(&revert, FILE).as_deref(), Some(text));
    assert_eq!(w.at(&revert, CLOSED), None);
    assert_eq!(w.at(&revert, TASKS_MD).as_deref(), Some(OPEN));
}

// Would catch: a fix read as settled after its task's work was ejected, its done row standing in the task's own file, which the tick moved.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_reopens_the_fix_whose_done_row_stands_in_the_task_s_own_file() {
    const FILE: &str = "specs/open/features/451-x/tasks/F451.T7.md";
    const CLOSED: &str = "specs/open/features/451-x/tasks/closed/F451.T7.md";
    let ruling = RULING.replace("t2-fix", "451-T7-fix").replace("T2", "T7");
    let settled = "{\"fix_of\":\"ask:451-T7-fix\",\"status\":\"done\",\"task\":\"451 T7\"}\n";
    let file = |verify: &str, rows: &str| {
        format!("---\nid: F451.T7\ntitle: g\n{verify}---\n\nWhy.\n\n## Rulings\n\n```jsonl\n{rows}```\n")
    };
    let open = file("", &ruling);
    let w = World::new(
        "eject-untick-ruled",
        &[(TASKS_MD, OPEN), (FILE, open.as_str())],
    );
    let change = w.on_staging("451 T7: g", &[("rust/g.rs", "fn g() {}\n")]);
    let done = |more: &str| file("verify: DONE. seen\n", &format!("{ruling}{settled}{more}"));
    w.on_staging("451 T7 ticked", &[(FILE, ""), (CLOSED, &done(""))]);
    // and a ruling recorded on the finished task since, which the eject keeps
    let since = "{\"trigger\": \"ask:451-T7-red\", \"ruling\": \"continue\"}\n";
    w.on_staging("arbiter: ask:451-T7-red", &[(CLOSED, &done(since))]);
    let mut e = w.ejection(&change);
    e.tasks = vec!["T7".to_owned()];
    assert!(eject(&w.tree, NOW, &e).is_ok());
    let revert = w.staging();
    let kept = file("", &format!("{ruling}{since}"));
    assert_eq!(w.at(&revert, FILE), Some(kept));
    assert_eq!(w.at(&revert, CLOSED), None);
    assert_eq!(
        w.log()[1]["reopened"],
        serde_json::json!(["ask:451-T7-fix"])
    );
}
