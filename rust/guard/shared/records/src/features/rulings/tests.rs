use karo_os::tempdir::TempDir;
use serde_json::json;

use super::*;

const HOME: &str = "specs/open/standalone-tasks";
const X: &str = "specs/open/features/498-x";

fn task(id: &str) -> String {
    format!("---\nid: {id}\ntitle: a task\ntype: Lane\n---\n\n### {id} (it)\n\n- the plan\n")
}

// A tree of the new layout: feature 498 with one task's file, closed, and one standalone task's, open.
fn world(name: &str) -> TempDir {
    let root = TempDir::new(&format!("rulings-{name}"));
    let put = |path: String, text: String| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put(format!("{X}/tasks/closed/F498.T06.md"), task("F498.T06"));
    put(format!("{HOME}/S5.md"), task("S5"));
    std::fs::create_dir_all(root.join(".git")).unwrap();
    root
}

fn ruling(trigger: &str, utc: &str) -> (Value, String) {
    let row = json!({"trigger": trigger, "ruling": "accept", "utc": utc});
    (row.clone(), row.to_string())
}

fn git(root: &Path, args: &[&str]) {
    let mut git = std::process::Command::new("git");
    let ran = karo_os::spawn::output(git.arg("-C").arg(root).args(args));
    assert!(ran.unwrap().status.success(), "{args:?}");
}

// Catches a search for a ruling that passes over the standalone tasks, or that answers from them before a feature.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
#[test]
fn the_places_of_rulings_are_the_features_then_the_standalone_tasks() {
    let root = world("homes");
    std::fs::create_dir_all(root.join("specs/open/features/477-lane")).unwrap();
    let all = ["specs/open/features/477-lane", X, HOME].map(|d| root.join(d));
    assert_eq!(homes(root.path()), all);
    std::fs::remove_dir_all(root.join(HOME)).unwrap();
    assert_eq!(homes(root.path()), all[..2]);
    assert!(homes(Path::new("/nonexistent")).is_empty());
}

// Catches a ruling that takes its task's file past the Markdown size bar, which then turns the change that carries it red, and a fix put
// apart from such a ruling.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
#[test]
fn a_ruling_its_task_s_file_has_no_room_for_stands_beside_it() {
    let root = world("room");
    let d = root.join(HOME);
    let long = "w".repeat(MD_BOUND / 2);
    let mut put = Vec::new();
    for n in 1..4 {
        let trigger = format!("ask:S5-{n}");
        let row =
            json!({"trigger": trigger, "why": long, "utc": format!("2026-12-26T00:00:0{n}Z")});
        put.push(append(&d, &row, &row.to_string()).unwrap());
    }
    let fix = json!({"fix_of": "ask:S5-3", "utc": "2026-12-26T00:00:09Z"});
    put.push(append(&d, &fix, &fix.to_string()).unwrap());
    let beside = d.join("rulings/S5.jsonl");
    assert_eq!(
        put,
        [d.join("S5.md"), beside.clone(), beside.clone(), beside]
    );
    assert!(std::fs::read_to_string(d.join("S5.md")).unwrap().len() <= MD_BOUND);
    assert_eq!(text(&d).lines().count(), 4);
    let at = (format!("{HOME}/rulings/S5.jsonl"), 2);
    assert_eq!(found(&d, "ask:S5-3"), Some(at));
}

// Catches a ruling written in a file that the feature's tasks share, or one about a task put where its reader would not look.
#[test]
fn a_ruling_stands_with_its_task_or_its_subject() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let root = world("place");
    let (x, home) = (root.join(X), root.join(HOME));
    let closed = "tasks/closed/F498.T06.md";
    let of = |t: &str| json!({ "trigger": t });
    for (d, row, at) in [
        (&x, of("round:spec-fidelity|plan:498-x#T06@3"), closed),
        (&x, of("round:spec-fidelity|plan:498-x#T06-r640@3"), closed),
        (&x, of("ask:498-T06-third-round"), closed),
        // named by its unit, its question, its own field
        (
            &x,
            json!({"trigger": "ask:stuck", "unit": "plan:498-x#T06"}),
            closed,
        ),
        (
            &x,
            json!({"trigger": "ask:stuck", "asked": "498 T06's work is done, T06 waits"}),
            closed,
        ),
        (
            &x,
            json!({"trigger": "ask:stuck", "asked": "F498.T06 waits"}),
            closed,
        ),
        (&x, json!({"kind": "known-drift", "task": "T06"}), closed),
        // a line of tasks.md, two tasks, another feature's, none
        (&x, of("ask:498-T07-stuck"), "rulings/498-T07-stuck.jsonl"),
        (
            &x,
            json!({"kind": "known-drift", "task": "T07"}),
            "rulings/T07.jsonl",
        ),
        (&x, of("ask:498-T06-or-T07"), "rulings/498-T06-or-T07.jsonl"),
        (
            &x,
            json!({"trigger": "ask:stuck", "asked": "485 T06 waits"}),
            "rulings/stuck.jsonl",
        ),
        (
            &x,
            of("round:quote-check|q:0047 a/b@3"),
            "rulings/round-quote-check-q-0047-a-b.jsonl",
        ),
        (
            &home,
            of("round:spec-fidelity|plan:standalone-tasks#S5@3"),
            "S5.md",
        ),
        (
            &home,
            json!({"trigger": "ask:stuck", "asked": "485 T48 (a close-out)"}),
            "rulings/stuck.jsonl",
        ),
        (&home, of("ask:..."), "rulings/unnamed.jsonl"),
    ] {
        assert_eq!(place(d, &row), d.join(at), "{row}");
    }
    let long = place(&x, &of(&"w".repeat(300)));
    assert_eq!(long.file_name().unwrap().len(), NAMED + ".jsonl".len());
}

// Catches a fix's row apart from the ruling it answers, or written in the old file with it.
#[test]
fn a_fix_stands_with_its_ruling() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let root = world("fix");
    let home = root.join(HOME);
    let fix = |of: &str| json!({"fix_of": of, "status": "done"});
    let mut asked = ruling("ask:late", "2026-12-25").0;
    asked["asked"] = json!("S5 is stuck");
    let to = append(&home, &asked, &asked.to_string()).unwrap();
    assert_eq!(to, home.join("S5.md"));
    assert_eq!(place(&home, &fix("ask:late")), to);
    asked["trigger"] = json!("ask:early");
    std::fs::write(home.join(OLD), format!("{asked}\n")).unwrap();
    assert_eq!(place(&home, &fix("ask:early")), to);
    assert_eq!(
        place(&home, &fix("ask:none")),
        home.join("rulings/none.jsonl")
    );
}

// Catches a row lost between the writer and a reader, a task's text that takes its rulings in, or an old file no longer read.
#[test]
fn every_row_is_read_in_its_time_and_the_plan_text_never_holds_one() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let root = world("read");
    let home = root.join(HOME);
    assert_eq!(text(&home), "");
    let old = ruling("ask:old", "2026-12-30").1;
    // the last line of the old file has no line break
    std::fs::write(home.join(OLD), &old).unwrap();
    let own = [
        ("ask:S5-one", "2026-12-25"),
        ("ask:promote", "2026-12-26"),
        ("ask:S5-two", "2026-12-27"),
    ];
    let [first, second, third] = own.map(|(trigger, utc)| {
        let (row, line) = ruling(trigger, utc);
        append(&home, &row, &line).unwrap();
        line
    });
    assert_eq!(text(&home), format!("{old}\n{first}\n{second}\n{third}\n"));
    let file = std::fs::read_to_string(home.join("S5.md")).unwrap();
    let whole = task("S5");
    assert_eq!(
        file,
        format!("{whole}\n{HEADING}\n\n{OPENING}\n{first}\n{third}\n{FENCE}\n")
    );
    assert_eq!(above(&file), whole);
    let read = |text: &str| super::super::task_file::read("S5.md", text).unwrap();
    assert_eq!(read(&file), read(&whole));
    let line = file.lines().position(|l| l == third).unwrap() + 1;
    assert_eq!(
        found(&home, "ask:S5-two"),
        Some((format!("{HOME}/S5.md"), line))
    );
    assert_eq!(found(&home, "ask:none"), None);
    assert_eq!(std::fs::read_to_string(home.join(OLD)).unwrap(), old);
}

// Catches a revision read otherwise than the disk, as a repair's open fixes are asked of `staging`.
#[test]
fn a_revision_is_read_as_the_disk_is() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let root = world("rev");
    let x = root.join(X);
    std::fs::remove_dir(root.join(".git")).unwrap();
    git(&root, &["init", "-q", "."]);
    std::fs::write(x.join(OLD), ruling("ask:498-a", "2026-12-01").1 + "\n").unwrap();
    for (trigger, utc) in [("ask:498-T06-b", "2026-12-25"), ("ask:498-c", "2026-12-24")] {
        let (row, line) = ruling(trigger, utc);
        append(&x, &row, &line).unwrap();
    }
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    assert_eq!(text(&x).lines().count(), 3);
    assert_eq!(text_at(&root, "HEAD", "498"), text(&x));
    assert_eq!(text_at(&root, "HEAD", "499"), "");
}

// Catches a row put after a hand's own words, or rows without a block lost.
#[test]
fn a_row_goes_in_the_block_that_stands() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let bare = format!("top\n\n{HEADING}\n\n{{\"a\":1}}\n");
    let now = with_row(&bare, "{\"b\":2}");
    assert_eq!(rows(&now), ["{\"a\":1}", "{\"b\":2}"]);
    // the section is the file's whole text
    assert_eq!(above(&format!("{HEADING}\n")), "");
}

// Catches a file that cannot be read written over, or its fault passed in silence.
#[test]
fn a_file_that_cannot_be_read_is_left() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let root = world("bad");
    let home = root.join(HOME);
    std::fs::write(home.join("S5.md"), b"\xff").unwrap();
    let why = append(&home, &json!({"task": "S5"}), "{}").unwrap_err();
    assert!(why.contains("S5.md"), "{why}");
    assert_eq!(std::fs::read(home.join("S5.md")).unwrap(), b"\xff");
}

// Catches a path of another record taken for a ruling's.
#[test]
fn a_rulings_place_is_known_by_its_path() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    for (path, is) in [
        ("specs/open/features/451-x/arbiter.jsonl", true),
        ("specs/open/features/498-x/rulings/a.jsonl", true),
        ("specs/open/standalone-tasks/S5.md", true),
        ("specs/open/features/498-x/tasks/closed/F498.T06.md", true),
        ("specs/open/features/451-x/tasks.md", false),
        ("specs/open/features/451-x/gm-review.jsonl", false),
        ("docs/arbiter.jsonl", false),
    ] {
        assert_eq!(is_place(path), is, "{path}");
    }
    let file = with_row("top\n", "{\"a\":1}");
    assert_eq!(
        in_file("specs/open/standalone-tasks/S5.md", &file),
        "{\"a\":1}\n"
    );
    assert_eq!(in_file("specs/x/arbiter.jsonl", "{}\n"), "{}\n");
    assert_eq!(in_file("specs/x/plan.md", &file), "");
}

// Catches an unticked fix whose row stays, or a row of another's taken with it.
#[test]
fn a_row_is_taken_out_and_an_empty_section_with_it() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let path = "specs/open/standalone-tasks/S5.md";
    let one = with_row("top\n", "{\"a\":1}");
    let two = with_row(&one, "{\"b\":2}");
    let gone = |r: &str| r == "{\"b\":2}";
    assert_eq!(without(path, &two, &gone), one);
    assert_eq!(without(path, &one, &|r| r == "{\"a\":1}"), "top\n");
    assert_eq!(without(path, "top\n{\"b\":2}\n", &gone), "top\n{\"b\":2}\n");
    let old = "specs/x/arbiter.jsonl";
    assert_eq!(without(old, "{\"a\":1}\n{\"b\":2}\n", &gone), "{\"a\":1}\n");
}

// Catches a hand-in that stops, or drops a side's words, where a builder wrote its plan and a session a ruling.
#[test]
fn a_plan_edit_and_a_ruling_of_two_trees_are_both_kept() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let path = "specs/open/standalone-tasks/S5.md";
    let none = |_: [&str; 3]| -> Result<String, String> { Err("both changed".to_owned()) };
    let (base, planned) = (task("S5"), task("S5").replace("the plan", "a new plan"));
    let (a, b) = ("{\"a\":1}", "{\"b\":2}");
    let ruled = with_row(&base, a);
    let want = with_row(&planned, a);
    assert_eq!(
        merged(path, [&base, &planned, &ruled], &none),
        Some(Ok(want.clone()))
    );
    assert_eq!(
        merged(path, [&base, &ruled, &planned], &none),
        Some(Ok(want))
    );
    // two rulings, then one that both sides hold
    let (both, other) = (with_row(&ruled, b), with_row(&base, b));
    assert_eq!(
        merged(path, [&base, &ruled, &other], &none),
        Some(Ok(both.clone()))
    );
    // a row one side took out
    assert_eq!(merged(path, [&ruled, &base, &both], &none), Some(Ok(other)));
    assert_eq!(
        merged(path, [&ruled, &base, &ruled], &none),
        Some(Ok(base.clone()))
    );
    // both sides' plans are the caller's to merge, and its stop is the merge's
    let theirs = ruled.replace("the plan", "x");
    let said = merged(path, [&base, &planned, &theirs], &none);
    assert_eq!(said, Some(Err("both changed".to_owned())));
    let worded = format!("{ruled}by hand\n");
    let said = merged(path, [&base, &worded, &ruled], &none).unwrap();
    assert!(said.unwrap_err().contains("words beside"));
    // no ruling, or no task's file
    assert_eq!(merged(path, [&base, &planned, &base], &none), None);
    assert_eq!(
        merged("specs/x/plan.md", [&base, &ruled, &base], &none),
        None
    );
}

// Would catch: a finished task put back among the open ones without the ruling recorded on it since.
#[test]
fn a_task_s_text_takes_the_rulings_of_another() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
    let (one, two) = (r#"{"trigger":"a"}"#, r#"{"trigger":"b"}"#);
    let bare = task("S5");
    let file = with_row(&bare, one);
    assert_eq!(carried(&file, &bare), file);
    assert_eq!(carried(&bare, &file), file);
    assert_eq!(carried(&file, &with_row("", two)), with_row(&bare, two));
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
// Would catch: the section taken at a line that only holds the heading's words, or at an earlier one of two.
#[test]
fn the_rulings_open_at_the_last_line_that_is_the_heading() {
    let heads = [
        ("## Rulings", Some(0)),
        ("a\n## Rulings \r\nb\n", Some(2)),
        ("## Rulings\nb\n## Rulings\n", Some(13)),
        ("## Rulings\n### Rulings\n## Rulings of old\n", Some(0)),
        ("a ## Rulings\n", None),
        ("", None),
    ];
    for (text, at) in heads {
        assert_eq!(super::opens(text), at, "{text:?}");
    }
}
