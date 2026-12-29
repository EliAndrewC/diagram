// The lines after a hand-in and the lines filled in, on fixture transcripts.

use super::super::tests::{
    brief_at, homes, logged, login, put, reading, result, said, tasks, turn_at, NOW,
};
use super::super::{finished, FILE};
use super::*;
use karo_os::iso::utc;
use karo_os::tempdir::TempDir;

const ONE: (u64, u64, u64, u64) = (1, 0, 0, 1);

// `rows` at `path`, last written `at`.
fn wrote(path: &Path, rows: &[String], at: u64) {
    put(path, &rows.join("\n"));
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(at);
    file.set_modified(at).unwrap();
}

// A builder of `task` that handed in at `at` and wrote its report after.
fn handed(task: &str, at: u64) -> Vec<String> {
    let id = |n: &str| format!("{task}-{n}");
    let done = json!({"command": format!("make builder-done T={task} F=494 MSG=x")});
    let report = json!({"file_path": format!("/d/.git/karo-reports/494-{task}.md")});
    vec![
        brief_at(at - 600, "494", task),
        turn_at((at - 500, &id("1")), ONE, &[("c1", "Bash", done)]),
        result(
            at,
            "c1",
            "builder-done: /t/b2 committed as 1a2b (\"x\")",
            false,
        ),
        turn_at((at + 20, &id("2")), ONE, &[("c2", "Write", report)]),
    ]
}

struct World {
    dir: TempDir,
    common: PathBuf,
    homes: Homes,
}

impl World {
    fn new(name: &str) -> Self {
        let dir = karo_gate_core::ci::fixtures::no_repo(name);
        let homes = homes(&dir);
        login(&dir, "x", "eli-refresh");
        reading(&dir, 58, NOW + 400_000);
        let common = dir.join("git");
        Self { dir, common, homes }
    }

    fn transcript(&self, name: &str) -> PathBuf {
        self.dir.join(".claude/projects/-karo").join(name)
    }

    fn sweep(&self, now: u64) -> Vec<Value> {
        let before = logged(&self.common).len();
        sweep(&self.common, &self.homes, now);
        logged(&self.common).split_off(before)
    }
}

// Asserts TASK_USAGE_LOGGED.later_work_its_own_line.
#[test]
fn the_work_after_a_hand_in_is_a_line_of_its_own_once_it_stands_still() {
    let w = World::new("usage-after");
    // no line yet, and no home: nothing to add to
    assert_eq!(w.sweep(NOW), Vec::<Value>::new());
    sweep(&w.common, &Homes::default(), NOW);
    let path = w.transcript("s1.jsonl");
    let rows = handed("T86", NOW);
    wrote(&path, &rows[..2], NOW - 500);
    finished(&w.common, ("494", &tasks(&["T86"])), &w.homes, NOW);
    // its line whole ten minutes on, nothing done since
    assert_eq!(w.sweep(NOW + 599), Vec::<Value>::new());
    let got = w.sweep(NOW + 600);
    assert_eq!((got.len(), &got[0]["turns"]), (1, &json!(1)));
    assert_eq!(
        (&got[0]["utc"], &got[0]["percent"]),
        (&json!(utc(NOW)), &json!(58))
    );
    wrote(&path, &rows, NOW + 20);
    assert_eq!(w.sweep(NOW + 610), Vec::<Value>::new());
    let got = w.sweep(NOW + 700);
    assert_eq!(got.len(), 1);
    let line = &got[0];
    assert_eq!(
        (&line["after"], &line["utc"]),
        (&json!(utc(NOW)), &json!(utc(NOW + 700)))
    );
    assert_eq!((&line["turns"], &line["percent"]), (&json!(1), &json!(58)));
    assert_eq!(
        (&line["feature"], &line["tasks"]),
        (&json!("494"), &json!(["T86"]))
    );
    assert_eq!(line["activity"]["filing"]["turns"], 1);
    assert!(line.get("filled").is_none());
    assert_eq!(w.sweep(NOW + 1400), Vec::<Value>::new());
    // its close-out, and the fix round that sent: the step is the task's, the builder a task of its own
    let flow = |n: &str| w.transcript(&format!("co/subagents/workflows/w1/agent-{n}.jsonl"));
    let step = [
        said(NOW + 1990, "CLOSE-OUT 494 T86 IDENT checks"),
        turn_at((NOW + 2000, "k"), ONE, &[]),
    ];
    wrote(&flow("k"), &step, NOW + 2000);
    wrote(&flow("b"), &handed("T90", NOW + 2000), NOW + 2000);
    let got = w.sweep(NOW + 2700);
    assert_eq!(
        (got.len(), &got[0]["parts"][0]["agent"]),
        (1, &json!("close-out"))
    );
    finished(&w.common, ("494", &tasks(&["T90"])), &w.homes, NOW + 2700);
    let round = w.sweep(NOW + 3300).pop().unwrap();
    assert_eq!(round["for"], json!(["494:T86"]));
    assert_eq!(round["parts"][0]["agent"], "fix round");
    // a row that is no model's turn moves the file and adds no line
    let mut more = rows.clone();
    more.push(said(NOW + 2800, "a notice"));
    wrote(&path, &more, NOW + 2800);
    assert_eq!(w.sweep(NOW + 4000), Vec::<Value>::new());
    // two days on, and while another pass runs, nothing is looked for
    more.push(turn_at((NOW + 4100, "late"), ONE, &[]));
    wrote(&path, &more, NOW + 4100);
    assert_eq!(w.sweep(NOW + 3 * 86_400), Vec::<Value>::new());
    let held = karo_os::tool::flock_within(&w.common.join(LOCK), LOCK_S).unwrap();
    assert!(held.is_some());
    let before = logged(&w.common);
    sweep_within(&w.common, &w.homes, NOW + 5000, 0.0);
    assert_eq!(logged(&w.common), before);
    let busy = fill_within(&w.common, &w.homes, NOW, 0.0).unwrap_err();
    assert!(busy.contains("run it again"), "{busy}");
    drop(held);
    assert_eq!(w.sweep(NOW + 5000).len(), 1);
}

// Catches two readings of one task's transcripts where one gives both its lines, work after the hand-in counted in the task's own, and an
// agent done before the hand-in left out.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
#[test]
fn one_sweep_writes_the_whole_line_and_the_work_after_it() {
    let w = World::new("usage-whole");
    let brief = json!({"utc": utc(NOW - 600), "event": "brief", "detail": "494 T86"});
    put(
        &w.common.join(karo_text::names::POOL_LOG),
        &brief.to_string(),
    );
    wrote(&w.transcript("s1.jsonl"), &handed("T86", NOW), NOW + 20);
    let review = [turn_at((NOW - 300, "r"), ONE, &[])];
    wrote(
        &w.transcript("s1/subagents/agent-r.jsonl"),
        &review,
        NOW - 300,
    );
    finished(&w.common, ("494", &tasks(&["T86"])), &w.homes, NOW);
    let got = w.sweep(NOW + 620);
    let said: Vec<_> = got
        .iter()
        .map(|l| (&l["utc"], &l["turns"], l.get("after"), l.get("whole")))
        .collect();
    let (at, late) = (json!(utc(NOW)), json!(utc(NOW + 620)));
    assert_eq!(
        said,
        [
            (&at, &json!(2), None, Some(&late)),
            (&late, &json!(1), Some(&at), None)
        ]
    );
    assert_eq!(w.sweep(NOW + 1300), Vec::<Value>::new());
}

// Catches a task's first hand-in left without its whole line once a repair hands the task in again minutes later (S2535, S137,
// S131, S2833), and the repair's work told a second time as work after the first.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
#[test]
fn each_hand_in_of_a_task_handed_in_twice_has_its_whole_line() {
    let turn = |at: u64, id: &str| turn_at((at, id), ONE, &[]);
    let world = |name: &str| {
        let w = World::new(name);
        let first = [brief_at(NOW - 600, "494", "T86"), turn(NOW - 500, "a")];
        wrote(&w.transcript("s1.jsonl"), &first, NOW - 500);
        let again = [
            brief_at(NOW + 200, "494", "T86"),
            turn(NOW + 300, "b"),
            turn(NOW + 500, "c"),
        ];
        wrote(&w.transcript("s2.jsonl"), &again, NOW + 500);
        for at in [NOW, NOW + 480] {
            finished(&w.common, ("494", &tasks(&["T86"])), &w.homes, at);
        }
        w
    };
    let said = |lines: Vec<Value>| -> Vec<(Value, Value, bool)> {
        let one = |l: Value| (l["utc"].clone(), l["turns"].clone(), l["after"].is_null());
        lines.into_iter().map(one).collect()
    };
    let first = (json!(utc(NOW)), json!(1), true);
    let second = (json!(utc(NOW + 480)), json!(2), true);
    // each at its own time
    let w = world("usage-twice");
    assert_eq!(said(w.sweep(NOW + 700)), [first.clone()]);
    let later = |at: u64| (json!(utc(at)), json!(1), false);
    let want = [second.clone(), later(NOW + 1100)];
    assert_eq!(said(w.sweep(NOW + 1100)), want);
    assert_eq!(w.sweep(NOW + 1800), Vec::<Value>::new());
    // and both by one sweep, where the sampler was down between
    let w = world("usage-twice-late");
    let want = [first, second, later(NOW + 5000)];
    assert_eq!(said(w.sweep(NOW + 5000)), want);
}

// Asserts TASK_USAGE_LOGGED.later_work_its_own_line.
#[test]
fn a_repair_names_the_tasks_its_lane_entry_names() {
    let w = World::new("usage-after-repair");
    let entry = |id: &str, tasks: Value| {
        json!({"repair": id, "feature": "494-lane", "tasks": tasks}).to_string()
    };
    let filed = [
        entry("r5", json!(["T86", "495:T2"])),
        entry("r6", json!(["T1"])),
        entry("r7", json!([])),
    ];
    put(&w.common.join("karo-lane/repairs.jsonl"), &filed.join("\n"));
    for id in ["r5", "r7"] {
        let rows = [
            brief_at(NOW - 60, "main", id),
            turn_at((NOW - 50, id), ONE, &[]),
        ];
        wrote(&w.transcript(&format!("{id}.jsonl")), &rows, NOW - 50);
        finished(&w.common, ("main", &tasks(&[id])), &w.homes, NOW);
    }
    let lines = w.sweep(NOW + 700);
    assert_eq!(lines[0]["for"], json!(["494:T86", "495:T2"]));
    assert_eq!(lines[0]["parts"][0]["agent"], "repair");
    assert!(lines[1].get("for").is_none());
}

// Asserts TASK_USAGE_LOGGED.filled_and_marked.
#[test]
fn the_tasks_with_no_line_or_none_of_what_they_went_on_are_filled_in_once() {
    let w = World::new("usage-fill");
    // the old form of a line, whose `fresh` held the cache's writes; a line of no task, and one that names none
    let old = json!({"utc": utc(NOW), "feature": "494", "tasks": ["T86"], "percent": 41, "account": {"name": "Eli C", "id": "10d9fc9e"},
        "turns": 1, "tokens": {"fresh": 2, "total": 2}});
    let gone = json!({"utc": utc(NOW), "feature": "494", "tasks": ["T7"], "percent": 41});
    // a line written twice without them is filled in once
    let rows = [
        old.clone(),
        old,
        gone,
        json!({"utc": utc(NOW), "percent": 41}),
    ]
    .map(|r| r.to_string());
    put(&w.common.join(FILE), &format!("{}\n", rows.join("\n")));
    wrote(&w.transcript("s1.jsonl"), &handed("T86", NOW), NOW + 20);
    wrote(
        &w.transcript("s2.jsonl"),
        &handed("T50", NOW - 3000),
        NOW - 2980,
    );
    let open = [brief_at(NOW, "494", "T51"), turn_at((NOW, "o"), ONE, &[])];
    wrote(&w.transcript("s3.jsonl"), &open, NOW);
    let (n, named) = fill(&w.common, &w.homes, NOW + 900).unwrap();
    assert_eq!((n, named), (4, vec!["494 T51".to_owned()]));
    let lines = logged(&w.common).split_off(4);
    let said: Vec<_> = lines
        .iter()
        .map(|l| {
            (
                l["tasks"][0].as_str().unwrap(),
                l["utc"].clone(),
                l["percent"].clone(),
                l.get("after").cloned(),
            )
        })
        .collect();
    let late = |t: u64| json!(utc(t));
    assert_eq!(
        said,
        [
            ("T86", late(NOW), json!(41), None),
            ("T50", late(NOW - 3000), json!("unknown"), None),
            (
                "T50",
                late(NOW - 2980),
                json!("unknown"),
                Some(late(NOW - 3000))
            ),
            ("T86", late(NOW + 20), json!("unknown"), Some(late(NOW))),
        ]
    );
    for l in &lines {
        assert_eq!(
            (&l["filled"], &l["turns"], &l["tokens"]["total"]),
            (&json!(true), &json!(1), &json!(2))
        );
    }
    assert_eq!(lines[0]["account"]["name"], "Eli C");
    assert_eq!(fill(&w.common, &w.homes, NOW + 900).unwrap().0, 0);
    assert_eq!(
        fill(&w.common, &Homes::default(), NOW).unwrap_err(),
        "no HOME, so no transcripts"
    );
    // a lock that cannot be opened is said, the log left as it stands
    let file = w.common.join(FILE);
    let why = fill(&file, &w.homes, NOW).unwrap_err();
    assert!(!why.is_empty() && !why.contains("run it again"), "{why}");
    assert_eq!(logged(&w.common).len(), 8);
}

// Asserts TASK_USAGE_LOGGED.filled_and_marked.
#[test]
fn the_command_says_what_it_filled_in_and_refuses_what_it_cannot() {
    let w = World::new("usage-fill-cli");
    let home = w.dir.to_string_lossy().into_owned();
    let var = |n: &str| {
        if n == "HOME" {
            home.clone()
        } else {
            String::new()
        }
    };
    let root = w.dir.join("root");
    let ask = |args: &[&str]| cli(&tasks(args), &var, NOW + 900);
    assert_eq!(ask(&[]).code, 2);
    std::fs::create_dir_all(&root).unwrap();
    let at = root.display().to_string();
    let none = ask(&["--root", &at]);
    assert_eq!(none.code, 1);
    assert!(
        none.stderr.contains("names no repository"),
        "{}",
        none.stderr
    );
    karo_gate_core::ci::fixtures::held(&root, &[]);
    let said = ask(&["--root", &at]).stdout;
    assert!(said.starts_with("0 line(s)"), "{said}");
    assert!(said.ends_with("so no line: none\n"), "{said}");
    let open = [brief_at(NOW, "494", "T51"), turn_at((NOW, "o"), ONE, &[])];
    wrote(&w.transcript("s3.jsonl"), &open, NOW);
    let said = ask(&["--root", &at]);
    assert_eq!(said.code, 0);
    assert!(
        said.stdout.ends_with("so no line: 494 T51\n"),
        "{}",
        said.stdout
    );
}

// A hand-in the session ran for a builder: its output cut, its commit on `staging` the proof.
// Asserts TASK_USAGE_LOGGED.filled_and_marked.
#[test]
fn a_task_a_session_handed_in_is_filled_in_at_its_commit() {
    let w = World::new("usage-fill-elsewhere");
    std::fs::create_dir_all(&w.common).unwrap();
    let git = |at: u64, args: &[&str]| {
        let out = karo_os::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&w.common)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
                .args(args)
                .env("GIT_COMMITTER_DATE", format!("@{at} +0000")),
        )
        .unwrap();
        assert!(out.status.success(), "{args:?}");
    };
    karo_gate_core::ci::fixtures::held(&w.common, &["-b", "staging"]);
    let commits = [
        (NOW, "494 T60: the work"),
        (NOW, "494 T61,T62: two"),
        (NOW + 9000, "494 T63: late"),
        (NOW, "495 T64: another's"),
    ];
    for (at, subject) in commits {
        git(at, &["commit", "-q", "--allow-empty", "-m", subject]);
    }
    let ask = |t: &str| json!({"command": format!("make builder-done T={t} F='494-lane' MSG=x | tail -3")});
    let uses: Vec<(&str, &str, Value)> = ["T60", "T61,T62", "T63", "T64"]
        .map(|t| (t, "Bash", ask(t)))
        .into();
    let mut session = vec![turn_at((NOW - 20, "s"), ONE, &uses)];
    // a call that names no task, and a row with no time
    session.push(turn_at(
        (NOW, "n"),
        ONE,
        &[("n", "Bash", json!({"command": "make builder-done"}))],
    ));
    session.push("{\"type\":\"tool_use\",\"x\":\"make builder-done\"}".to_owned());
    wrote(&w.transcript("co.jsonl"), &session, NOW);
    for task in ["T60", "T61,T62", "T63", "T64", "T65"] {
        let rows = [
            brief_at(NOW - 600, "494", task),
            turn_at((NOW - 500, task), ONE, &[]),
        ];
        wrote(&w.transcript(&format!("{task}.jsonl")), &rows, NOW - 500);
    }
    let (n, open) = fill(&w.common, &w.homes, NOW + 9900).unwrap();
    // the two tasks, and the two hours finished since the oldest transcript
    assert_eq!((n, open), (4, tasks(&["494 T63", "494 T64", "494 T65"])));
    let lines = logged(&w.common);
    assert!(lines
        .iter()
        .all(|l| l["utc"] == utc(NOW) && l["turns"] == 1));
    assert_eq!(lines[1]["tasks"], json!(["T61", "T62"]));
}
