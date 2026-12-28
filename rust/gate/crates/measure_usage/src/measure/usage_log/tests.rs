// The usage log on fixture files: the hook's state, a login and transcripts.

use std::fmt::Write as _;
use std::path::Path;

use l7r_os::iso;
use l7r_os::tempdir::TempDir;
use serde_json::{json, Map, Value};

use super::{after, briefed, finished, moved, Homes, FILE, TAIL};

// 2026-12-19T14:00:00Z, and the week's reset after it.
pub const NOW: u64 = 1_797_688_800;
const RESETS: u64 = 1_798_081_200;
const ELI: &str = "10d9fc9e-c80f-4835-a8a4-d792e885fba0";
const JULIE: &str = "aa8548da-3403-475f-9537-f21f6e690b08";

pub fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The homes of a home directory `dir`, both accounts' tokens known to the hook.
pub fn homes(dir: &Path) -> Homes {
    let hash = |t: &str| l7r_base::sha256::hex(t.as_bytes());
    let who = |id: &str, name: &str, email: &str| json!({"uuid": id, "name": name, "email": email});
    let known = json!({
        hash("eli-refresh"): who(ELI, "Eli C", "eli.c@example.org"),
        hash("julie-access"): who(JULIE, "Julie B", "julie.b@example.org"),
    });
    put(
        &dir.join(".claude/usage-cap/tokens.json"),
        &known.to_string(),
    );
    let home = dir.to_string_lossy().into_owned();
    Homes::of(&|n| {
        if n == "HOME" {
            home.clone()
        } else {
            String::new()
        }
    })
}

pub fn login(dir: &Path, access: &str, refresh: &str) {
    let text = json!({"claudeAiOauth": {"accessToken": access, "refreshToken": refresh}});
    put(&dir.join(".claude/.credentials.json"), &text.to_string());
}

// A reading in the file of the account [`ELI`]: `percent` of the week that resets at `resets`.
pub fn reading(dir: &Path, percent: u64, resets: u64) {
    let text = json!({"seven_day": percent, "seven_day_resets_at": resets, "at": 1_797_688_790.58, "account": {"uuid": ELI, "email": "eli.c@example.org"}});
    put(
        &dir.join(format!(".claude/usage-cap/account-{ELI}.json")),
        &text.to_string(),
    );
}

// The log's lines but the hours', which a sweep or a fill adds for the clock alone.
pub fn logged(common: &Path) -> Vec<Value> {
    let mut rows = every(common);
    rows.retain(|r| r.get("hour").is_none());
    rows
}

pub fn every(common: &Path) -> Vec<Value> {
    std::fs::read_to_string(common.join(FILE))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// `row` as a transcript holds it, stamped `t`.
pub fn row(t: u64, mut row: Value) -> String {
    row["timestamp"] = l7r_os::iso::utc(t).into();
    row.to_string()
}

pub fn said(t: u64, text: &str) -> String {
    row(t, json!({"type": "user", "message": {"content": text}}))
}

// A model's turn `id` at `t`, its usage and its tool calls (each an id, the tool and its input).
pub fn turn_at(
    (t, id): (u64, &str),
    (input, write, read, out): (u64, u64, u64, u64),
    uses: &[(&str, &str, Value)],
) -> String {
    let mut blocks = vec![json!({"type": "text", "text": "x"})];
    blocks.extend(uses.iter().map(
        |(id, name, input)| json!({"type": "tool_use", "id": id, "name": name, "input": input}),
    ));
    let usage = json!({
        "input_tokens": input, "cache_creation_input_tokens": write, "cache_read_input_tokens": read, "output_tokens": out});
    let message = json!({"id": id, "model": "m", "content": blocks, "usage": usage});
    row(t, json!({"type": "assistant", "message": message}))
}

// The result `text` of the call `id` at `t`.
pub fn result(t: u64, id: &str, text: &str, red: bool) -> String {
    let block = json!({"type": "tool_result", "tool_use_id": id, "content": text, "is_error": red});
    row(t, json!({"type": "user", "message": {"content": [block]}}))
}

fn turn(id: &str, usage: (u64, u64, u64, u64)) -> String {
    turn_at((NOW - 600, id), usage, &[])
}

pub fn brief_at(t: u64, feature: &str, tasks: &str) -> String {
    let marker = format!("BUILDER-BRIEF {feature} {tasks} KIND=fix JOBS=1 TREE=/t/b2");
    said(t, &format!("Read this.\n{marker}\nBlocks: none"))
}

fn brief(feature: &str, tasks: &str) -> String {
    brief_at(NOW - 600, feature, tasks)
}

pub fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|t| (*t).to_owned()).collect()
}

// Catches a hand-in that reads its task's transcripts while a builder waits, and a sweep that leaves its line without them.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
// Asserts TASK_USAGE_LOGGED.account_never_email.
#[test]
fn a_finished_task_logs_the_percentage_its_account_and_its_own_tokens_its_agents_counted() {
    let dir = TempDir::new("usage-log-task");
    let (homes, common) = (homes(&dir), dir.join("git"));
    login(&dir, "a-new-access-token", "eli-refresh");
    reading(&dir, 58, RESETS);
    let at = |p: &str| dir.join(".claude/projects").join(p);
    // a headless builder: its preamble, its brief, a message streamed as two records, a tool result naming "usage", a line cut short
    let own = [
        json!({"type": "agent-setting"}).to_string(),
        brief("494", "T86"),
        turn("m1", (1, 10, 100, 5)),
        turn("m1", (1, 10, 100, 7)),
        json!({"type": "user", "usage": "named"}).to_string(),
        "{\"usage\"".to_owned(),
    ];
    put(&at("-diagram--worktrees-b2/s1.jsonl"), &own.join("\n"));
    // its plan review, and a workflow's agent further down
    put(
        &at("-diagram--worktrees-b2/s1/subagents/agent-r.jsonl"),
        &turn("m2", (2, 0, 0, 1)),
    );
    put(
        &at("-diagram--worktrees-b2/s1/subagents/workflows/w/agent-w.jsonl"),
        &turn("m3", (3, 0, 0, 1)),
    );
    // a builder the coordinating session dispatched: its own agent counted, the session and its other agents not
    let under = |n: &str| at(&format!("-diagram/co/subagents/agent-{n}"));
    put(&at("-diagram/co.jsonl"), &turn("co", (9000, 0, 0, 0)));
    let handoff = [brief("494-lane", "T85,T86"), turn("m4", (4, 0, 0, 1))];
    put(&under("b.jsonl"), &handoff.join("\n"));
    put(&under("c.jsonl"), &turn("m5", (5, 0, 0, 1)));
    let parent = json!({"parentAgentId": "b"}).to_string();
    put(&under("c.meta.json"), &parent);
    put(&under("d.jsonl"), &turn("other", (9000, 0, 0, 0)));
    // another task's, another feature's, and another project's
    for (path, f, t) in [
        ("-diagram/x1.jsonl", "494", "T8"),
        ("-diagram/x2.jsonl", "495", "T86"),
        ("-medical/x3.jsonl", "494", "T86"),
    ] {
        let text = [brief(f, t), turn(path, (9000, 0, 0, 0))];
        put(&at(path), &text.join("\n"));
    }
    finished(&common, ("494", &tasks(&["T86"])), &homes, NOW);
    let mut short = json!({
        "utc": "2026-12-19T14:00:00Z", "feature": "494", "tasks": ["T86"], "percent": 58,
        "resets": "2026-12-24T03:00:00Z", "read": "2026-12-19T13:59:50Z",
        "account": {"name": "Eli C", "id": "10d9fc9e"}
    });
    assert_eq!(logged(&common), [short.clone()]);
    after::sweep(&common, &homes, NOW + 600);
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    assert!(!text.contains('@') && !text.contains("d792e885fba0"));
    let mut lines = logged(&common);
    assert_eq!(lines.len(), 2);
    let line = lines[1].as_object_mut().unwrap();
    let went = [
        "parts",
        "activity",
        "minutes",
        "builds",
        "rule_block",
        "held",
    ]
    .map(|k| line.remove(k).unwrap());
    let parts: Vec<_> = went[0].as_array().unwrap().iter().collect();
    let of = |k: &str| parts.iter().filter(|p| p["agent"] == k).count();
    assert_eq!((parts.len(), of("builder"), of("unknown")), (5, 2, 3));
    assert_eq!(went[1]["words alone"]["turns"], 5);
    assert_eq!(went[2]["wall"], 0.0);
    assert_eq!(went[3], 0);
    assert_eq!(went[4], json!({"turns": 0, "tokens": 0}));
    assert_eq!(went[5], json!({}));
    short["filled"] = true.into();
    short["whole"] = "2026-12-19T14:10:00Z".into();
    short["turns"] = 5.into();
    short["tokens"] =
        json!({"fresh": 15, "cache_write": 10, "cache_read": 100, "output": 11, "total": 136});
    assert_eq!(lines[1], short);
}

// The transcripts are read from the first brief of the task on: a row naming another task, or the words outside its detail, dates none,
// and where one of the tasks is not named every transcript is read.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
#[test]
fn a_task_s_transcripts_are_read_from_its_first_brief_on() {
    let row = |utc: &str, detail: &str| {
        json!({"utc": utc, "event": "brief", "tree": "/t/494-T86", "detail": detail}).to_string()
    };
    let log = [
        "{\"494 T86\"".to_owned(),
        row("2026-12-19T01:00:00Z", "494 T8"),
        row("2026-12-19T02:00:00Z", "480 480:T07,494:T86"),
        row("2026-12-19T03:00:00Z", "494 T86,T87"),
        json!({"utc": "2026-12-19T04:00:00Z", "event": "done", "detail": "494 T89"}).to_string(),
    ];
    let log = log.join("\n");
    let at = |t: &[&str]| briefed(&log, "494", &tasks(t));
    let hour = |h: &str| iso::parse(&format!("2026-12-19T{h}:00:00Z")).unwrap();
    for (asked, want) in [
        (&["T86"][..], hour("02")),
        (&["T87"], hour("03")),
        (&["T87", "494:T86"], hour("02")),
        (&["T86", "T88"], 0.0),
        // named by its hand-in alone
        (&["T89"], 0.0),
        (&[], 0.0),
    ] {
        assert!((at(asked) - want).abs() < 0.5, "{asked:?}");
    }
    assert!(briefed("", "494", &tasks(&["T86"])).abs() < 0.5);
}

// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn a_reading_missing_or_of_another_week_is_unknown_and_the_line_is_written_all_the_same() {
    let dir = TempDir::new("usage-log-unknown");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let line = |homes: &Homes| {
        finished(&common, ("main", &tasks(&["r5"])), homes, NOW);
        logged(&common).pop().unwrap()
    };
    let mut all = json!({
        "utc": "2026-12-19T14:00:00Z", "feature": "main", "tasks": ["r5"], "percent": "unknown", "resets": "unknown",
        "read": "unknown", "account": "unknown"
    });
    // no home, no login, and a token the hook has not met: the account before it is never guessed
    assert_eq!(line(&Homes::default()), all);
    assert_eq!(line(&homes), all);
    login(&dir, "unmet", "unmet-too");
    reading(&dir, 58, RESETS);
    assert_eq!(line(&homes), all);
    // its transcripts looked for and not found: said once, and not looked for again
    after::sweep(&common, &homes, NOW + 600);
    all["filled"] = true.into();
    all["whole"] = "2026-12-19T14:10:00Z".into();
    for key in ["turns", "tokens", "parts", "activity", "minutes", "builds"] {
        all[key] = "unknown".into();
    }
    let lines = logged(&common);
    assert_eq!((lines.len(), lines.last()), (4, Some(&all)));
    after::sweep(&common, &homes, NOW + 1200);
    assert_eq!(logged(&common), lines);
    // the account known, its week reset since the reading
    login(&dir, "x", "eli-refresh");
    reading(&dir, 58, NOW - 1);
    let old = line(&homes);
    assert_eq!(old["account"], json!({"name": "Eli C", "id": "10d9fc9e"}));
    for key in ["percent", "resets", "read"] {
        assert_eq!(old[key], "unknown", "{key}");
    }
    // the other account logged in, with no reading of its own: the first account's is not taken for it
    reading(&dir, 58, RESETS);
    login(&dir, "julie-access", "y");
    let other = line(&homes);
    assert_eq!(other["account"]["name"], "Julie B");
    assert_eq!(other["percent"], "unknown");
    // a log that cannot be written fails nothing
    put(&dir.join("file"), "");
    finished(&dir.join("file"), ("494", &[]), &homes, NOW);
}

// Asserts TASK_USAGE_LOGGED.account_never_email.
#[test]
fn a_name_the_hook_took_from_the_email_is_not_written() {
    let who = |name: &str| {
        let row = json!({"name": name, "email": "eli.c@example.org"});
        super::name(row.as_object().unwrap()).to_owned()
    };
    assert_eq!(who("Eli C"), "Eli C");
    for name in ["eli.c", "eli.c@example.org", ""] {
        assert_eq!(who(name), "unknown", "{name}");
    }
    assert_eq!(super::name(&Map::new()), "unknown");
}

// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn a_line_without_a_task_is_written_when_the_percentage_or_the_account_moves() {
    let dir = TempDir::new("usage-log-moved");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let percents = || -> Vec<Value> {
        let rows = logged(&common);
        rows.iter().map(|r| r["percent"].clone()).collect()
    };
    // unknown: no line
    moved(&common, &homes, NOW);
    assert_eq!(percents(), Vec::<Value>::new());
    login(&dir, "x", "eli-refresh");
    reading(&dir, 58, RESETS);
    moved(&common, &homes, NOW);
    moved(&common, &homes, NOW + 10);
    assert_eq!(percents(), [json!(58)]);
    assert!(logged(&common)[0].get("tasks").is_none());
    // a task's line that says it first leaves nothing to say
    reading(&dir, 59, RESETS);
    finished(&common, ("494", &tasks(&["T86"])), &homes, NOW);
    moved(&common, &homes, NOW);
    assert_eq!(percents(), [json!(58), json!(59)]);
    // a line filled in later says an old percentage, not one that moved
    let old = json!({"utc": "x", "percent": 12, "account": {"id": "10d9fc9e"}, "filled": true});
    super::append(&common.join(FILE), old.as_object().unwrap().clone());
    moved(&common, &homes, NOW);
    assert_eq!(percents().pop(), Some(json!(12)));
    put(&common.join(FILE), &{
        let rows = logged(&common);
        let kept = rows.iter().filter(|r| r.get("filled").is_none());
        kept.fold(String::new(), |mut folded, r| {
            let _ = writeln!(folded, "{r}");
            folded
        })
    });
    // a line that knew nothing is no movement
    finished(&common, ("494", &tasks(&["T9"])), &Homes::default(), NOW);
    moved(&common, &homes, NOW);
    assert_eq!(percents().len(), 3);
    // the other account at the same figure
    let hers = json!({"seven_day": 59, "at": NOW}).to_string();
    let file = dir.join(format!(".claude/usage-cap/account-{JULIE}.json"));
    put(&file, &hers);
    login(&dir, "julie-access", "y");
    moved(&common, &homes, NOW);
    assert_eq!(logged(&common)[3]["account"]["id"], "aa8548da");
    assert_eq!(logged(&common)[3]["resets"], "unknown");
    // only the log's tail is read: past it, the figure is said again
    let text = std::fs::read_to_string(common.join(FILE)).unwrap();
    let pad = " ".repeat(usize::try_from(TAIL).unwrap());
    put(&common.join(FILE), &format!("{text}{pad}\n"));
    moved(&common, &homes, NOW);
    assert_eq!(percents().len(), 5);
}

// Asserts TASK_USAGE_LOGGED.account_never_email.
#[test]
fn a_reading_of_another_account_s_week_is_logged_as_that_account_s() {
    // a session still on the other account's token files that account's 88% under this login, turn about with the login's own 77%
    let dir = TempDir::new("usage-log-owner");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let hers = RESETS - 3 * 86_400;
    // the log before: the other account's week logged as its own, the seed of the weeks
    let before = json!({"utc": "x", "percent": 80, "resets": iso::utc(hers), "account": {"name": "Julie B", "id": "aa8548da"}});
    super::append(&common.join(FILE), before.as_object().unwrap().clone());
    let line = |i: usize| logged(&common)[i].clone();
    login(&dir, "x", "eli-refresh");
    for (t, percent, resets) in [
        (0, 77, RESETS),
        (10, 88, hers),
        (20, 77, RESETS),
        (30, 88, hers),
    ] {
        reading(&dir, percent, resets);
        moved(&common, &homes, NOW + t);
    }
    // one line each, the 88 the other account's: the turn about moves neither account's figure
    assert_eq!(logged(&common).len(), 3);
    assert_eq!(
        line(1)["account"],
        json!({"name": "Eli C", "id": "10d9fc9e"})
    );
    assert_eq!(
        line(2)["account"],
        json!({"name": "Julie B", "id": "aa8548da"})
    );
    let theirs = (line(2)["percent"].clone(), line(2)["resets"].clone());
    assert_eq!(theirs, (json!(88), json!(iso::utc(hers))));
    // a task's line while the file holds the other account's week: the login's, with the 77% it last logged
    finished(&common, ("497", &tasks(&["T47"])), &homes, NOW + 40);
    let task = line(3);
    assert_eq!(task["account"]["name"], "Eli C");
    let said = (task["percent"].clone(), task["read"].clone());
    assert_eq!(said, (json!(77), line(1)["read"].clone()));
    assert_eq!(task["utc"], iso::utc(NOW + 40));
    // the login's own week since reset: unknown; a log of no weeks gives a week to the login's account
    assert_eq!(
        super::own(&common, &homes, RESETS + 1)["percent"],
        "unknown"
    );
    let bare = super::own(&dir.join("bare"), &homes, NOW);
    let got = (bare["percent"].clone(), bare["account"]["name"].clone());
    assert_eq!(got, (json!(88), json!("Eli C")));
}

#[test]
fn the_hook_s_own_variables_name_its_files() {
    let homes = Homes::of(&|n| match n {
        "USAGE_CAP_DIR" => "/cap".to_owned(),
        "USAGE_CAP_CREDENTIALS" => "/cred.json".to_owned(),
        _ => String::new(),
    });
    assert_eq!(homes.cap.as_deref(), Some(Path::new("/cap")));
    assert_eq!(homes.credentials.as_deref(), Some(Path::new("/cred.json")));
    assert_eq!(homes.projects, None);
}
