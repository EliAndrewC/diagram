// The tokens of the six busiest hours, over logs written here. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::*;

const HOUR_S: u64 = 3600;
// As many lines as [`A_TASK`].
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
const LINES: usize = A_TASK as usize;

// The line of the hour that began `ago` hours before NOW, its builders' tokens `millions`.
fn hour(ago: u64, millions: u64) -> Value {
    let start = NOW - ago * HOUR_S;
    let tokens = json!({"claude-opus-5-5": {"turns": 1, "fresh": millions * 1_000_000}});
    json!({"hour": utc(start), "utc": utc(start + HOUR_S), "sources": {"builders": tokens}})
}

// A task finished in the middle of the hour that began `ago` hours before NOW.
fn task(ago: u64, feature: &str, id: &str) -> Value {
    json!({"utc": utc(NOW - ago * HOUR_S + 1800), "feature": feature, "tasks": [id]})
}

// Eight busy hours before NOW, of 10 to 80 million tokens.
fn busy() -> Vec<Value> {
    (1..=8).map(|ago| hour(ago, ago * 10)).collect()
}

// The report of the last `hours` hours before NOW, `lines` the commits of the tasks by id: none is unknown.
fn over(
    hours: u64,
    each: &[Value],
    lines: &[(&str, &[(&str, usize)])],
) -> (String, Option<String>) {
    let of = |r: &Value| r.as_object().unwrap().clone();
    let rows: Vec<Row> = each.iter().map(of).collect();
    let changed = |_: &str, tasks: &[Key]| {
        let own = |(_, ids): &Key| {
            let own = lines.iter().find(|l| l.0 == ids[0])?.1;
            Some(own.iter().map(|(c, n)| ((*c).to_owned(), *n)).collect())
        };
        Ok(tasks.iter().map(own).collect())
    };
    let span = (secs(NOW - hours * HOUR_S), secs(NOW));
    render(&rows, &changed, span, secs(NOW + 900))
}

fn number(hours: u64, each: &[Value], lines: &[(&str, &[(&str, usize)])]) -> String {
    let (out, why) = over(hours, each, lines);
    assert_eq!(why, None);
    out.lines().next_back().unwrap().to_owned()
}

// Catches a mean over the whole stretch, which idle hours lower.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn idle_hours_added_move_the_figure_nowhere() {
    assert!(number(8, &busy(), &[]).starts_with("NUMBER 55.00 WORK 0.0"));
    let mut idle = busy();
    idle.extend((9..=16).map(|ago| hour(ago, 0)));
    let (out, _) = over(16, &idle, &[]);
    assert!(out.ends_with("NUMBER 55.00 WORK 0.0\n"), "{out}");
    let row = |ago: u64, rest: &str| format!("| {} | {rest} |", utc(NOW - ago * HOUR_S));
    assert!(out.contains(&row(3, "30.00 | 0 | 0 | yes")), "{out}");
    assert!(out.contains(&row(2, "20.00 | 0 | 0 | ")), "{out}");
    // the shares are those of the six, 330 million in all
    assert!(out.contains("| builders | 330.00 | 100.0% |"), "{out}");
}

// Catches a figure over the builders' time at work: it reads no transcript, so the line of a task that took all day weighs as one of a minute.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn builders_at_work_for_longer_move_the_figure_nowhere() {
    let with = |wall: u64| {
        let mut log = busy();
        let mut task = task(2, "standalone", "S1");
        task["minutes"] = json!({"wall": wall});
        log.push(task);
        number(8, &log, &[("S1", &[("a", LINES)])])
    };
    assert_eq!(with(1), "NUMBER 55.00 WORK 0.1");
    assert_eq!(with(1), with(480));
}

// Catches WORK raised by cutting a task up, or by padding its lines, and a commit of several tasks counted for each.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn neither_tasks_cut_up_nor_lines_padded_raise_the_work_past_the_other_pace() {
    let log = |ids: &[&str]| {
        let mut log = busy();
        log.extend(ids.iter().map(|id| task(2, "standalone", id)));
        log
    };
    let whole = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"];
    let commits: Vec<[(&str, usize); 1]> = whole.iter().map(|id| [(*id, LINES)]).collect();
    let lines: Vec<(&str, &[(&str, usize)])> = whole
        .iter()
        .zip(&commits)
        .map(|(id, c)| (*id, &c[..]))
        .collect();
    assert_eq!(number(8, &log(&whole), &lines), "NUMBER 55.00 WORK 1.0");
    // the last cut into three of the same lines: 10 tasks
    let cut = [&whole[..7], &["S81", "S82", "S83"]].concat();
    let mut pieces = lines[..7].to_vec();
    pieces.extend([
        ("S81", &[("x", LINES / 2)][..]),
        ("S82", &[("y", LINES / 4)]),
        ("S83", &[("z", LINES - LINES / 2 - LINES / 4)]),
    ]);
    let (out, _) = over(8, &log(&cut), &pieces);
    assert!(out.ends_with("WORK 1.0\n"), "{out}");
    assert!(out.contains("By tasks: 1.2 an hour, 10 finished in 8 hours.\nBy lines: 1.0 an hour"));
    assert!(out.contains("a task. <- the lesser\n"), "{out}");
    // three tasks told by the one commit that holds them all
    pieces.truncate(7);
    let shared = &[("x", LINES)][..];
    pieces.extend(["S81", "S82", "S83"].map(|id| (id, shared)));
    assert!(number(8, &log(&cut), &pieces).ends_with("WORK 1.0"));
    // the same tasks, one of them ten times as long
    let mut padded = lines;
    let long = [("S1", 10 * LINES)];
    padded[0].1 = &long;
    let (out, _) = over(8, &log(&whole), &padded);
    assert!(out.ends_with("WORK 1.0\n"), "{out}");
    let held = out.contains("8 finished in 8 hours. <- the lesser\n");
    assert!(held, "{out}");
}

// Catches a task of documents left out of the tasks or taken for unknown, a repair taken for a task, and a mean that leaves it out.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn documents_alone_are_a_task_of_no_lines_and_a_repair_is_none() {
    let mut log = busy();
    log.extend([
        task(2, "standalone", "S1"),
        task(2, "standalone", "S2"),
        task(3, "standalone", "S3"),
        task(3, "main", "r7"),
        task(3, "464", "464:T1"),
    ]);
    let lines: &[(&str, &[(&str, usize)])] =
        &[("S1", &[]), ("S2", &[("a", 30)]), ("S3", &[("b", 50)])];
    log[0]["sources"]["builders"]["claude-new"] = json!({"turns": 1, "fresh": 0});
    let (out, why) = over(8, &log, lines);
    assert_eq!(why, None);
    assert!(
        out.contains("3 finished in 8 hours") && out.contains("1 of the tasks changed no line")
    );
    let held =
        out.contains("are found changed 27 lines each on average. Left out as no tasks: 2 repairs");
    assert!(held, "{out}");
    assert!(out.contains("No price is known for claude-new"), "{out}");
}

// Catches a number read from too few hours, an unknown hour, no whole hour, or a task of unknown commits taken for one of no lines.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_is_unknown_gives_no_number() {
    let none = |(out, why): (String, Option<String>), said: &str| {
        let why = why.unwrap();
        assert!(why.contains(said) && !out.contains("NUMBER"), "{why}");
    };
    none(over(0, &busy(), &[]), "no whole finished hour");
    none(over(5, &busy(), &[]), "5 whole finished hours lie");
    let at = utc(NOW - 9 * HOUR_S);
    none(over(9, &busy(), &[]), &format!("no line for {at}"));
    let mut log = busy();
    log.push(task(2, "532", "T22"));
    let told = over(8, &log, &[]);
    assert!(told.0.contains("| 20.00 | 1 | - |"), "{}", told.0);
    none(told, "no commit is found of 532 T22,");
    let fails = |_: &str, _: &[Key]| Err("git: gone".to_owned());
    let span = (secs(NOW - HOUR_S), secs(NOW));
    none(render(&[], &fails, span, secs(NOW + 900)), "git: gone");
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_reads_the_usage_log_and_asks_for_the_tasks_commits_from_a_day_before() {
    let dir = TempDir::new("busy-spend");
    let root = dir.join("repo");
    put(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    let mut log = busy();
    log.push(task(2, "standalone", "S1"));
    let log: Vec<String> = log.iter().map(Value::to_string).collect();
    put(&root.join(".git").join(FILE), &log.join("\n"));
    let root = root.display().to_string();
    let (since, until) = (utc(NOW - 8 * HOUR_S), utc(NOW));
    let args = ["--root", &root, "--since", &since, "--until", &until].map(str::to_owned);
    let changed = |common: &Path, since: &str, tasks: &[Key]| {
        assert!(common.ends_with(".git") && since == utc(NOW - 32 * HOUR_S));
        assert_eq!(tasks, [("standalone".to_owned(), vec!["S1".to_owned()])]);
        Ok(vec![Some(vec![("a".to_owned(), 8 * LINES)])])
    };
    let got = cli(&args, NOW + 900, &changed);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 55.00 WORK 0.1\n"));
}
