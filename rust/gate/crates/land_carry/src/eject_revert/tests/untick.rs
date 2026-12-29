// The tick taken back with its work. An eject of a change whose task was ticked since puts the task's own file back among the open ones as
// it stood. The round arbiter's fix that the tick settled is reopened, its `done` row taken out. No list of tasks is written.

use super::super::eject;
use super::super::untick::put;
use super::{World, NOW, TASKS_MD};

const ARBITER: &str = "specs/open/features/451-x/arbiter.jsonl";
const RULING: &str = "{\"trigger\": \"ask:t2-fix\", \"ruling\": \"continue\", \"tooling_fix\": \"build T2\", \"fix\": \"open\"}\n";

// Where the file of `id`, a task of the feature `dir`, stands open, and where finished.
fn open_at(dir: &str, id: &str) -> String {
    format!("specs/open/features/{dir}/tasks/F{}.{id}.md", &dir[..3])
}
fn closed_at(dir: &str, id: &str) -> String {
    format!(
        "specs/open/features/{dir}/tasks/closed/F{}.{id}.md",
        &dir[..3]
    )
}

// The file of `id` as it stands open, and as its tick leaves it.
fn open(dir: &str, id: &str) -> String {
    format!(
        "---\nid: F{}.{id}\ntitle: a task\ntype: Lane\n---\n\nWhy.\n",
        &dir[..3]
    )
}
fn finished(dir: &str, id: &str) -> String {
    open(dir, id).replace("type: Lane\n", "type: Lane\nverify: DONE. seen\n")
}

// A `done` row in the older form, as a landing's tick once wrote it for the fix `ask:<t>-fix` of `t`, a task of the spec directory
// `dir`: its note ends `(landed with <dir> <t>)`. Rows of this form still stand in the records.
fn done(dir: &str, t: &str) -> String {
    format!("{{\"fix_of\":\"ask:{}-fix\",\"status\":\"done\",\"note\":\"built (landed with {dir} {t})\"}}\n", t.to_lowercase())
}

// A world of the tasks `ids`, each `<feature> <id>`, open, with the feature 451's ruling.
fn world(tag: &str, ids: &[(&str, &str)]) -> World {
    let mut files = vec![(ARBITER.to_owned(), RULING.to_owned())];
    files.extend(ids.iter().map(|(d, t)| (open_at(d, t), open(d, t))));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    World::new(tag, &files)
}

// A tick on `staging` of `ids`, tasks of the feature `dir`, whose file of rulings reads `rows` after it.
fn tick(w: &World, dir: &str, ids: &[&str], rows: &str) -> String {
    let mut files = vec![(
        format!("specs/open/features/{dir}/arbiter.jsonl"),
        rows.to_owned(),
    )];
    for t in ids {
        files.push((open_at(dir, t), String::new()));
        files.push((closed_at(dir, t), finished(dir, t)));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    w.on_staging(&format!("{} {} ticked", &dir[..3], ids.join(" ")), &files)
}

// The world after a change of T2, the tick of `ticked`, and then an edit of T1 and a filing of T4. Returns the change's sha.
fn ticked_world(tag: &str, ticked: &[&str]) -> (World, String) {
    let w = world(tag, &[("451-x", "T1"), ("451-x", "T2"), ("451-x", "T3")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let rows: String = ticked.iter().map(|t| done("451-x", t)).collect();
    tick(&w, "451-x", ticked, &format!("{RULING}{rows}"));
    w.on_staging(
        "451: T4 filed",
        &[(&open_at("451-x", "T4"), &open("451-x", "T4"))],
    );
    (w, change)
}

// Whether `id` of `dir` stands open at `rev`, its file as it was before its tick, and not among the finished ones.
fn is_open(w: &World, rev: &str, dir: &str, id: &str) -> bool {
    w.at(rev, &open_at(dir, id)) == Some(open(dir, id)) && w.at(rev, &closed_at(dir, id)).is_none()
}

// Would catch: a task left finished over work that was taken out, or a list of tasks written into an open feature.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_of_a_ticked_task_puts_its_file_back_and_reopens_the_fix_its_tick_settled() {
    let (w, change) = ticked_world("eject-untick", &["T2"]);
    let list = w.at(&w.staging(), TASKS_MD);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.at(&revert, "rust/c.rs"), None, "the code reverted");
    for t in ["T1", "T2", "T3", "T4"] {
        assert!(is_open(&w, &revert, "451-x", t), "{t}");
    }
    assert_eq!(w.at(&revert, TASKS_MD), list, "no list is written");
    assert_eq!(w.at(&revert, ARBITER).as_deref(), Some(RULING));
    let line = &w.log()[1];
    assert_eq!(line["unticked"], "T2");
    assert_eq!(line["reopened"], serde_json::json!(["ask:t2-fix"]));
    // the tick the eject found, so the repair stays open (477 T264)
    assert_eq!(line["ticked"], "T2");
    assert!(git_message(&w, &revert).contains("T2 unticked"));
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_tick_of_another_task_beside_it_stays_and_only_the_ejected_task_s_fix_reopens() {
    let (w, change) = ticked_world("eject-untick-two", &["T2", "T3"]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert!(is_open(&w, &revert, "451-x", "T2"));
    assert_eq!(w.at(&revert, &open_at("451-x", "T3")), None);
    assert_eq!(
        w.at(&revert, &closed_at("451-x", "T3")),
        Some(finished("451-x", "T3"))
    );
    // T2's row taken out, T3's kept
    assert_eq!(
        w.at(&revert, ARBITER),
        Some(format!("{RULING}{}", done("451-x", "T3")))
    );
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!(["ask:t2-fix"]));
}

// A task of another feature, which the change names as `<key>:<id>`, is unticked in that feature's own spec directory, and its fix is
// reopened there.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_task_of_another_feature_is_unticked_in_its_own_spec_directory() {
    let w = world("eject-untick-other", &[("451-x", "T2"), ("452-y", "T5")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    tick(&w, "452-y", &["T5"], &done("452-y", "T5"));
    let mut ejection = w.ejection(&change);
    ejection.tasks = vec!["T2".to_owned(), "452:T5".to_owned()];
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    let revert = w.staging();
    assert!(is_open(&w, &revert, "452-y", "T5"));
    assert_eq!(
        w.at(&revert, "specs/open/features/452-y/arbiter.jsonl")
            .as_deref(),
        Some("")
    );
    assert_eq!(w.log()[1]["unticked"], "452:T5");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!(["ask:t5-fix"]));
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_task_ticked_before_the_change_stays_ticked() {
    let w = world("eject-untick-before", &[("451-x", "T2")]);
    tick(&w, "451-x", &["T2"], RULING);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(
        w.at(&w.staging(), &closed_at("451-x", "T2")),
        Some(finished("451-x", "T2"))
    );
    assert_eq!(w.log()[1]["unticked"], "");
    assert_eq!(w.log()[1]["ticked"], "T2");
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
    assert!(is_open(&w, &revert, "451-x", "T2") && is_open(&w, &revert, "451-x", "T3"));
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

// A torn line that a tick wrote to `arbiter.jsonl` is no row of its task and is kept, so nothing is reopened.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_torn_arbiter_line_reopens_nothing() {
    let w = world("eject-untick-torn", &[("451-x", "T2")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let torn = format!("{RULING}{{\"fix_of\": torn\n");
    tick(&w, "451-x", &["T2"], &torn);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(w.at(&w.staging(), ARBITER), Some(torn));
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.log()[1]["reopened"], serde_json::json!([]));
}

// A task whose finished file its tick's parent held nowhere open, as one filed finished, has nothing to go back to and stays ticked.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_tick_whose_open_file_is_not_found_stays_ticked() {
    let w = world("eject-untick-no-file", &[("451-x", "T1")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let (closed, text) = (closed_at("451-x", "T2"), finished("451-x", "T2"));
    w.on_staging("451 T2 ticked", &[(&closed, &text)]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert_eq!(w.at(&w.staging(), &closed), Some(text));
    assert_eq!(w.log()[1]["unticked"], "");
    assert_eq!(w.log()[1]["ticked"], "T2");
}

// An untick that cannot write, a directory standing where the open file goes, stops the eject: nothing has moved, and the tree is back
// at the tip.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_untick_that_cannot_write_stops_the_eject_and_moves_nothing() {
    let (w, change) = ticked_world("eject-untick-unwritable", &["T2"]);
    let held = format!("{}/held", open_at("451-x", "T2"));
    w.on_staging("a directory where the file goes", &[(&held, "x\n")]);
    let tip = w.staging();
    let why = eject(&w.tree, NOW, &w.ejection(&change)).unwrap_err();
    assert!(why.contains("F451.T2.md: "), "{why}");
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
    let dir = karo_os::tempdir::TempDir::new("eject-untick-put");
    let why = put(dir.path(), "no/such/dir/tasks.md", "x").unwrap_err();
    assert!(why.starts_with("no/such/dir/tasks.md: "), "{why}");
}

// An ejection that names its task by its old reference, `451 T2`, which the task map moved to `452 T7`, unticks it where it stands
// now. Its old feature's directory is gone at the tip.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_eject_naming_a_moved_task_unticks_it_where_it_stands_now() {
    let (file, text) = (open_at("452-y", "T7"), open("452-y", "T7"));
    let map = "451 T2\t452 T7\t2026-12-17\n";
    let w = World::new(
        "eject-untick-moved",
        &[(&file, &text), (karo_records::features::moved::MAP, map)],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    tick(&w, "452-y", &["T7"], RULING);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    assert!(is_open(&w, &w.staging(), "452-y", "T7"));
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
    let w = World::new("eject-untick-ruled", &[(FILE, open.as_str())]);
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
