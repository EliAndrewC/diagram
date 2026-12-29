// The command over one small repository whose bug's commit is known, then each reader of text alone.

use std::path::Path;
use std::sync::Mutex;

use karo_gate_core::ci::fixtures::{git, put, repo};
use serde_json::Value;

use super::blame::{ranges, Line};
use super::fixes::{file_of, promotions, tasks_of, Commit, Task};
use super::read::{prompt, said, Reader};
use super::{cli, counted, last_of, put as put_json, End, DIR, LAST};
use crate::Reply;

const CODE: &str = "rust/a/src/lib.rs";

fn commit(root: &Path, subject: &str, files: &[(&str, &str)]) -> String {
    for (path, text) in files {
        put(root, path, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", subject]);
    git(root, &["rev-parse", "HEAD"]).trim().to_owned()
}

fn promote(root: &Path, utc: &str) {
    let sha = git(root, &["rev-parse", "HEAD"]);
    let log = root.join(".git/karo-lane/lane.jsonl");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let kept = std::fs::read_to_string(&log).unwrap_or_default();
    let sha = sha.trim();
    let line = format!("{{\"utc\":\"{utc}\",\"event\":\"promoted\",\"develop\":\"{sha}\"}}\n");
    std::fs::write(log, kept + &line).unwrap();
}

fn task(id: &str, more: &str, text: &str) -> String {
    format!("---\nid: {id}\ntitle: the title of {id}\ntype: Lane\n{more}---\n\n{text}")
}

fn closed(id: &str) -> String {
    format!("specs/closed/standalone-tasks/{id}.md")
}

fn ask(root: &Path, args: &[&str], reader: Reader) -> Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    cli(&args, root, reader)
}

fn json_of(root: &Path, rel: &str) -> Value {
    let text = std::fs::read_to_string(root.join(".git").join(DIR).join(rel)).unwrap();
    serde_json::from_str(&text).unwrap()
}

// The world: S1 writes the wrong line, S2 moves it to another file, S9 rewrites it and is ejected, and S3 mends it. S4 mends nothing,
// S5 only adds, S6 changes its own record alone, a commit made by hand belongs to no task, S8 is still open, and one commit
// changes a setting.
struct World {
    dir: karo_os::tempdir::TempDir,
    wrote: String,
    by_hand: String,
}

fn world(tag: &str) -> World {
    let dir = repo(tag);
    let root: &Path = &dir;
    let wrong = "pub fn total(a: u32, b: u32) -> u32 {\n    let sum_of_the_two = a - b;\n    sum_of_the_two\n}\n";
    let small = task("S1", "", "### S1 Total\n\n**Small change.** a sum\n");
    let wrote = commit(
        root,
        "S1: a total",
        &[(CODE, wrong), (&closed("S1"), &small)],
    );
    std::fs::remove_file(root.join(CODE)).unwrap();
    let moved = "rust/a/src/total.rs";
    commit(root, "S2: the total in its own file", &[(moved, wrong)]);
    let other = wrong.replace("a - b", "a - b - 0");
    let out = commit(root, "S9: a total less nothing", &[(moved, &other)]);
    let eject = format!(
        "eject: revert standalone-tasks S9 ({}) of snapshot x - red",
        &out[..10]
    );
    commit(root, &eject, &[(moved, wrong)]);
    promote(root, "2026-12-24T10:00:00Z");
    let right = wrong.replace("a - b", "a + b");
    let says = "12. **Before any fix.** the total is a difference\n";
    let fixed = task("S3", "bugfix: yes\n", says);
    commit(
        root,
        "S3: the total adds",
        &[(moved, &right), (&closed("S3"), &fixed)],
    );
    let four = task("S4", "", "12. **Before any fix.** <what is wrong>\n");
    let wish = right.replace("pub fn total", "pub fn whole");
    commit(
        root,
        "S4: another name",
        &[(moved, &wish), (&closed("S4"), &four)],
    );
    promote(root, "2026-12-25T10:00:00Z");
    let five = task("S5", "bugfix: yes\n", "");
    let more = format!("{wish}pub fn more() {{}}\n");
    commit(root, "S5: more", &[(moved, &more), (&closed("S5"), &five)]);
    let six = task("S6", "bugfix: yes\n", "");
    commit(root, "S6: a record", &[(&closed("S6"), &six)]);
    let eight = task("S8", "", "");
    let half = ("rust/a/src/eight.rs", "pub fn eight() {}\n");
    commit(
        root,
        "S8: a half",
        &[half, ("specs/open/standalone-tasks/S8.md", &eight)],
    );
    commit(root, "chore: tiers", &[(".settings/a.json", "{}\n")]);
    let hand = more.replace("a + b", "a.saturating_add(b)");
    let by_hand = commit(root, "a total no longer overflows", &[(moved, &hand)]);
    promote(root, "2026-12-26T10:00:00Z");
    World {
        dir,
        wrote,
        by_hand,
    }
}

// The reader that knows this world: it names the commit that wrote the line, by its letter in the prompt.
fn knowing(prompt: &str) -> Option<String> {
    let bug = !prompt.contains("THE TASK: the title of S4");
    let writers = [". S1: a total", ". S3: the total adds"];
    let letter = |l: &str| {
        writers
            .iter()
            .find_map(|w| l.strip_suffix(w))
            .map(str::to_owned)
    };
    let brought = prompt.lines().find_map(letter);
    let brought = brought.map_or_else(String::new, |l| format!("\"{l}\""));
    Some(format!(
        "Here: {{\"bug\": {bug}, \"brought\": [{brought}], \"sure\": \"sure\", \"why\": \"it\\twrote it\"}}"
    ))
}

// Catches a mover or an ejection named in place of the commit that wrote the bug, a day taken from the commit's date, a mend with no task
// or no tag passed over, parts that do not add up, and a second run that reads again.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn each_mend_since_the_day_names_the_commit_that_wrote_the_bug_and_is_read_once() {
    let w = world("bug-origins");
    let first = ask(&w.dir, &["--since", "2026-12-25"], &knowing);
    assert_eq!(first.code, 0, "{first:?}");
    for part in [
        "tasks and lone commits: 5 = 1 with no change outside specs/ + 0 read before + 1 no bug's mend + 0 failed + 3 mends\n",
        "passed over: 1 commits of the lane's own or of a setting, 1 of a task still open\n",
        "3 = 2 with the commit that brought it + 1 cannot tell (66% named)",
    ] {
        assert!(first.stdout.contains(part), "{part}: {first:?}");
    }
    let three = json_of(&w.dir, "2026-12-25/S3.json");
    let origin = &three["brought_by"][0];
    assert_eq!(origin["commit"], w.wrote.as_str(), "{three}");
    assert_eq!(
        (&origin["task"], &origin["code_lines"]),
        (&"S1".into(), &4.into())
    );
    assert_eq!(origin["lines_mended"], 1);
    assert_eq!(origin["plan_review"], "skipped: small change");
    assert_eq!(
        (&three["known_as_a_bug"], &three["sure"]),
        (&"filed".into(), &"sure".into())
    );
    let five = json_of(&w.dir, "2026-12-26/S5.json");
    assert_eq!(five["sure"], "cannot tell");
    assert_eq!(five["brought_by"], serde_json::json!([]));
    let hand = json_of(&w.dir, &format!("2026-12-26/{}.json", &w.by_hand[..10]));
    assert_eq!(hand["known_as_a_bug"], "read");
    assert_eq!(hand["brought_by"][0]["task"], "S3", "{hand}");
    let home = w.dir.join(".git").join(DIR);
    let kept = std::fs::read_to_string(home.join("2026-12-25/no-bug.tsv")).unwrap();
    assert_eq!(kept, "S4\tit wrote it\n");
    let caught_up = ask(&w.dir, &[], &|_| None);
    let none_new = "nothing reached develop since 2026-12-26T10:00:00Z";
    assert!(caught_up.stdout.contains(none_new), "{caught_up:?}");
    // a reader that answers nothing would fail each that is read again
    let again = ask(&w.dir, &["--since", "2026-12-25"], &|_| None);
    let unread = "+ 4 read before + 0 no bug's mend + 0 failed";
    assert!(again.stdout.contains(unread), "{again:?}");
}

// Catches a failed read taken for an answer, the marker moved past it, or the marker moved over a gap.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn a_failed_read_is_asked_again_and_a_gap_does_not_move_the_marker() {
    let w = world("bug-origins-failed");
    let asked = Mutex::new(0);
    let dead = |_: &str| -> Option<String> {
        *asked.lock().unwrap() += 1;
        None
    };
    let failed = ask(&w.dir, &["--since", "2026-12-25"], &dead);
    assert_eq!((failed.code, *asked.lock().unwrap()), (1, 6), "{failed:?}");
    assert!(failed
        .stdout
        .contains("not read, asked again by the next run: "));
    let home = w.dir.join(".git").join(DIR);
    assert_eq!(last_of(&home), None);
    let start = git(&w.dir, &["rev-parse", "HEAD~7"]);
    let start = serde_json::json!({"utc": "2026-12-24T10:00:00Z", "develop": start.trim()});
    put_json(&home.join(LAST), &start).unwrap();
    let late = ask(&w.dir, &["--since", "2026-12-26"], &knowing);
    let stood = last_of(&home).unwrap().utc;
    assert_eq!(stood, "2026-12-24T10:00:00Z");
    assert_eq!(late.code, 0, "{late:?}");
    let rest = ask(&w.dir, &[], &knowing);
    let moved = last_of(&home).unwrap().utc;
    assert_eq!(moved, "2026-12-26T10:00:00Z");
    assert_eq!(rest.code, 0, "{rest:?}");
}

// Catches a run with no start that reads everything, and a file that cannot be written passed over in silence.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn a_run_with_no_start_or_no_place_to_write_says_so() {
    let w = world("bug-origins-start");
    let refused = |args: &[&str]| ask(&w.dir, args, &knowing).stderr;
    assert!(refused(&[]).contains("say from which day: make bug-origins SINCE="));
    assert!(refused(&["--since", "2026-12-01"]).contains("its first is 2026-12-24T10:00:00Z"));
    assert!(refused(&["--what"]).contains("--what"));
    let home = w.dir.join(".git").join(DIR);
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("2026-12-25"), "a file").unwrap();
    assert!(refused(&["--since", "2026-12-25"]).contains("2026-12-25"));
}

// Catches a filing or a reason taken for the task's own work, and a feature's number lost.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn a_subject_names_the_tasks_it_was_made_for() {
    for (subject, names) in [
        ("S16: a tree", vec!["S16"]),
        ("529 T01 repair r729: a rule", vec!["529 T01"]),
        ("F503 T52, T53 (f418): a cache", vec!["503 T52", "503 T53"]),
        ("standalone S1944: a hand-in", vec!["S1944"]),
        ("449-rust-codebase T150: a writer", vec!["449 T150"]),
        ("S1758 and S1073: found", vec!["S1758", "S1073"]),
        ("S16 filed from a tree: x", vec![]),
        ("T5: no feature", vec![]),
        ("a plain subject", vec![]),
    ] {
        assert_eq!(tasks_of(subject), names, "{subject}");
    }
    let files = (file_of("S16"), file_of("529 T14"));
    assert_eq!(files, ("S16.md".to_owned(), "F529.T14.md".to_owned()));
}

// Catches a reply out of form taken for an answer, and an origin kept that the reader would not vouch for.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn a_reply_is_read_only_in_its_form() {
    let of = |reply: &str| said(reply, 2);
    let told = of(r#"{"bug": true, "brought": ["B", "Z"], "sure": "likely", "why": "x"}"#).unwrap();
    assert_eq!((told.brought, told.sure.as_str()), (vec![1], "likely"));
    let cannot = of(r#"{"bug": true, "brought": ["A"], "sure": "cannot tell"}"#).unwrap();
    assert_eq!(
        (cannot.brought.len(), cannot.sure.as_str()),
        (0, "cannot tell")
    );
    let none = of(r#"{"bug": true, "brought": [], "sure": "sure"}"#).unwrap();
    assert_eq!((none.sure.as_str(), none.why.as_str()), ("cannot tell", ""));
    for bad in [
        "no object",
        "} {",
        "{x}",
        r#"{"bug": true, "brought": [], "sure": "perhaps"}"#,
        r#"{"brought": [], "sure": "sure"}"#,
    ] {
        assert_eq!(of(bad), None, "{bad}");
    }
}

// Catches a long list or a long change given whole, or cut in silence.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn a_prompt_is_cut_and_says_so() {
    let dir = repo("bug-origins-prompt");
    let commit = Commit {
        sha: "HEAD".to_owned(),
        parents: 1,
        at: 0,
        subject: "S1: x".to_owned(),
    };
    let line = |at| Line {
        path: "a.rs".to_owned(),
        at,
        text: format!("line {at}"),
    };
    let lines: Vec<Line> = (1..=14).map(line).collect();
    let task = Task {
        name: "S2".to_owned(),
        title: "t".to_owned(),
        tagged: true,
        wrong: "w".to_owned(),
        day: String::new(),
        commits: vec![],
    };
    let shown = prompt(&dir, &task, &"x".repeat(20_000), &[(&commit, &lines)]);
    for part in [
        "filed as the mend of a bug",
        "WAS WRONG: w",
        "(cut here)",
        "\nA. S1: x\n",
        "... 2 more",
        "nothing stood there",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert!(prompt(&dir, &task, "y", &[]).contains("none: the change took no line away"));
}

// Catches a line of the log that is no promotion read as one, and a share of no mends that divides by zero.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn only_a_promotion_is_read_and_no_mend_is_no_share() {
    let log = "{\"event\":\"held\",\"why\":\"promoted\"}\nnot json \"promoted\"\n{\"event\":\"promoted\",\"utc\":\"u\"}\n{\"event\":\"promoted\",\"utc\":\"u\",\"develop\":\"d\"}\n";
    assert_eq!(promotions(log).len(), 1);
    let ends = [("a".to_owned(), End::NoBug)].into();
    assert!(counted(&ends, (0, 0)).contains("(0% named)"));
}

// Catches lines far apart joined, or neighbors left apart.
// Asserts NEW_TASKS_COUNTED_BY_KIND.origins_backfilled.
#[test]
fn neighboring_lines_are_one_range() {
    let wanted = [1, 2, 6, 11].into();
    assert_eq!(ranges(&wanted), [(1, 6), (11, 11)]);
}

// Catches a bug reader's model that does not follow its setting.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn the_bug_reader_s_model_is_its_setting() {
    let tree = karo_os::tempdir::TempDir::new("s2655-bugs");
    let root = tree.path();
    assert_eq!(super::read::model(root), "haiku");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    let row = serde_json::json!({"takes": ["sonnet"], "default": "sonnet", "sets": "x"});
    let rows = serde_json::json!({"bug-reader-model": row});
    std::fs::write(root.join(".settings/knobs.json"), rows.to_string()).unwrap();
    assert_eq!(super::read::model(root), "sonnet");
}

// Catches a read of a fix whose tokens no hour of the usage log would hold.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn a_read_of_a_fix_keeps_its_tokens() {
    let tree = karo_os::tempdir::TempDir::new("s2735-bugs");
    std::fs::create_dir_all(tree.join(".git")).unwrap();
    karo_os::testkit::program("claude", |_, _| {
        karo_os::testkit::says(0, r#"{"result": "r", "modelUsage": {"m": {}}}"#)
    });
    let said = super::read::small(tree.path(), "haiku", "p");
    assert_eq!(said.as_deref(), Some("r"));
    let kept = karo_lane_facts::short_reads::kept(&tree.join(".git"));
    assert!(kept.len() == 1 && kept[0].1.contains_key("m"));
}
