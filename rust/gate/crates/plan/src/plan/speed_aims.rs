// WHETHER THE SUMS OF THE SPEED-UPS HOLD, for `make speed-aims`. `COUNT=1` prints four figures of the finished speed-ups filed since the rule
// ([`SINCE`]): `UNJUDGED`, the percent whose sum nobody but its author judged; `UNSOUND`, how many of the passed ones read again a second
// reader refused; `STOPPED`, the percent refused for the line more than once; and `JUDGED`, how many were judged. `DO=second` prints what
// that second reader is asked, over the last ten that passed, and `SOUND=` with `UNSOUND=` keeps the answer. The agent that reads the figures of
// the second and third look is such a reader, and keeps its count in the look's own record.
//
// WHAT IS KEPT of its own is one file of rows in the git common directory ([`KEPT`]): each refusal over the line, with the line as it stood,
// so that the same command run again is one refusal; and each second reading. A verdict is read where it was recorded: the plan review's
// record, or the kept row of a landed change. A small speed-up that changes no process rule is owed no judge and is counted apart.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;

use karo_gate_core::plan::git_line;
use karo_gate_core::scatter;
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_file::listed;
use karo_text::layout::common_dir;
use serde_json::{json, Value};

use super::checklist::judged_landed;
use super::hand_fix::{self, rules_on_sum, SUM};
use super::questions::{is_speed_up, should};
use super::rule::{alters, FIELD};

const KEPT: &str = "karo-speed-aims.jsonl";
// The day after the rule was written: a speed-up filed before it was asked for no such line.
const SINCE: &str = "2026-12-29T00:00:00Z";
// How many passed sums a second reader is given.
// PROCESS: GUESS
const AGAIN: usize = 10;
const STANDALONE: &str = "specs/open/standalone-tasks";

// What is known of one finished speed-up.
struct Aim {
    task: String,
    sum: String,
    // whether its sum passed, None where nobody has judged it
    passed: Option<bool>,
    // whether it landed unreviewed and its judge has not come yet
    waits: bool,
    // whether it is owed no judge: a small change that changes no process rule
    let_off: bool,
}

fn rows(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(common.join(KEPT)).unwrap_or_default();
    let read = text.lines().filter_map(|l| serde_json::from_str(l).ok());
    read.collect()
}

fn add(common: &Path, row: &Value) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    let mut file = options.create(true).append(true).open(common.join(KEPT))?;
    file.write_all(format!("{row}\n").as_bytes())
}

// The whole id of `task` of the feature at `dir`, `F477.T07`: its short one says no feature.
fn whole_id(dir: &Path, task: &str) -> String {
    let home = dir.file_name().unwrap_or_default().to_string_lossy();
    let number = home.split('-').next().unwrap_or_default();
    if task.starts_with('T') && number.parse::<u32>().is_ok() {
        return format!("F{number}.{task}");
    }
    task.to_owned()
}

// Keep that `why`, a refusal of `task` (built in the section of `host`), held it for its line, where it did.
pub fn note_stop(root: &Path, dir: &Path, task: &str, host: Option<&str>, why: &str) {
    let Some(common) = common_dir(root).filter(|_| why.contains(should::MARK)) else {
        return;
    };
    let line = should::line_now(dir, task, host);
    let row = json!({"stopped": whole_id(dir, task), "line": line});
    if !rows(&common).contains(&row) {
        // a count missed is no reason to say more than the refusal does
        let _ = add(&common, &row);
    }
}

// What the verdict `v` ruled on a sum, None where it holds no such ruling.
fn ruling(v: &Value) -> Option<bool> {
    let all = v["decisions"].as_array()?;
    let mut on = all.iter().filter(|d| rules_on_sum(d)).peekable();
    on.peek()?;
    Some(on.all(|d| d["ruling"] != "NOT LEGITIMATE"))
}

// The finished speed-ups of the tree `root` whose files are among `filed`.
fn aims(root: &Path, common: &Path, filed: &BTreeSet<String>) -> Vec<Aim> {
    let at = At::Tree(root);
    let homes = features(at, Which::All).unwrap_or_default();
    let landed = hand_fix::all(common);
    let mut out = Vec::new();
    for home in std::iter::once(None).chain(homes.iter().map(Some)) {
        let dir = home.map_or(STANDALONE, |f| f.path.as_str());
        let files = listed(at, home).unwrap_or_default();
        for task in files.into_iter().filter_map(|f| f.task.ok()) {
            let speed = is_speed_up(task.work_type.as_deref().unwrap_or_default());
            if !speed || !task.finished() || !filed.contains(&task.id) {
                continue;
            }
            let own = format!("{}: ", task.id);
            let kept = landed.iter().rfind(|r| {
                let sums = r[SUM].as_str().unwrap_or_default();
                sums.split("\n\n").any(|s| s.starts_with(&own))
            });
            let review = super::once::record(&root.join(dir));
            // a feature's record names its task by the short id
            let short = task.id.rsplit('.').next().unwrap_or_default();
            let passed = ruling(&review["tasks"][short]);
            let passed = passed.or_else(|| kept.and_then(hand_fix::sum_ruled).and_then(ruling));
            let small = kept.is_none() && judged_landed(&task.text);
            out.push(Aim {
                let_off: passed.is_none() && small && !task.other(FIELD).is_some_and(alters),
                sum: should::sum_of(&task.text).to_owned(),
                waits: passed.is_none() && kept.is_some_and(hand_fix::sum_waits),
                passed,
                task: task.id,
            });
        }
    }
    out
}

// The ids of the tasks filed since `since`: one ask of git's for them all, no file holding its own day.
fn filed_since(root: &Path, since: &str) -> BTreeSet<String> {
    let since = format!("--since={since}");
    let args = "--diff-filter=A --name-only --format= -- specs/open";
    let words: Vec<&str> = ["log", &since].into_iter().chain(args.split(' ')).collect();
    let names = git_line(root, &words);
    let ids = names.lines().filter_map(|p| p.rsplit('/').next());
    ids.filter_map(|name| name.strip_suffix(".md"))
        .map(str::to_owned)
        .collect()
}

fn percent(part: usize, whole: usize) -> usize {
    (part * 100).checked_div(whole).unwrap_or(0)
}

fn count(common: &Path, all: &[Aim]) -> String {
    let kept = rows(common);
    let mut stops: BTreeMap<&str, usize> = BTreeMap::new();
    // the last word of a second reader on each
    let mut again: BTreeMap<&str, bool> = BTreeMap::new();
    for row in &kept {
        if let Some(task) = row["stopped"].as_str() {
            *stops.entry(task).or_default() += 1;
        }
        if let Some((task, sound)) = row["read"].as_str().zip(row["sound"].as_bool()) {
            again.insert(task, sound);
        }
    }
    let of = |asked: fn(&Aim) -> bool| all.iter().filter(|a| asked(a)).count();
    let (waits, judged) = (of(|a| a.waits), of(|a| a.passed.is_some()));
    let let_off = of(|a| a.let_off);
    let due = all.len() - waits - let_off;
    let twice = |a: &&Aim| stops.get(a.task.as_str()).is_some_and(|n| *n > 1);
    let stopped = all.iter().filter(twice).count();
    let unsound = again.values().filter(|s| !**s).count();
    let second = if again.is_empty() {
        "UNSOUND not read yet: make speed-aims DO=second".to_owned()
    } else {
        format!(
            "UNSOUND {unsound} of {} passed sums read again",
            again.len()
        )
    };
    format!(
        "speed-aims: {} finished speed-up(s) filed since {SINCE}\nUNJUDGED {}% ({} of {due}; {waits} more landed and wait for their judge, {let_off} small ones owe none)\n{second}\nSTOPPED {}%{} ({stopped} of {}) refused for the line more than once\nJUDGED {judged}\n",
        all.len(), percent(due - judged, due), due - judged, percent(stopped, all.len()), scatter::behind(scatter::share(stopped, all.len())), all.len()
    )
}

// What a second reader is asked: the last [`AGAIN`] sums that passed, with no verdict on them.
fn second(all: &[Aim]) -> String {
    let mut passed: Vec<&Aim> = all.iter().filter(|a| a.passed == Some(true)).collect();
    if passed.is_empty() {
        return "speed-aims: no sum has passed yet\n".to_owned();
    }
    passed.sort_by_key(|a| {
        let digits: String = a.task.chars().filter(char::is_ascii_digit).collect();
        digits.parse::<u64>().unwrap_or_default()
    });
    let last = &passed[passed.len().saturating_sub(AGAIN)..];
    let sums = last
        .iter()
        .map(|a| format!("## {}\n\n{}\n\n", a.task, a.sum));
    let sums: String = sums.collect();
    format!("{}Rule on each sum below by itself, from its words alone, and open nothing else. Then record it: make speed-aims SOUND=\"<ids>\" UNSOUND=\"<ids>\"\n\n{sums}", should::JUDGED)
}

// Keep a second reader's answer: the ids in `sound` and those in `unsound`.
fn keep(common: &Path, sound: &str, unsound: &str) -> Result<String, String> {
    let mut n = 0;
    for (ids, ok) in [(sound, true), (unsound, false)] {
        for id in ids.split_whitespace() {
            add(common, &json!({"read": id, "sound": ok})).map_err(|e| format!("{KEPT}: {e}"))?;
            n += 1;
        }
    }
    Ok(format!("speed-aims: {n} second reading(s) kept\n"))
}

// `plan speed-aims count`, `plan speed-aims second` or `plan speed-aims keep <sound ids> <unsound ids>`; None for other words.
pub(super) fn cli(words: &[String], root: &Path) -> Option<crate::Reply> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let common = common_dir(root).unwrap_or_else(|| root.to_path_buf());
    let found = || aims(root, &common, &filed_since(root, SINCE));
    let done = match words[..] {
        ["speed-aims", "count"] => Ok(count(&common, &found())),
        ["speed-aims", "second"] => Ok(second(&found())),
        ["speed-aims", "keep", sound, unsound] => keep(&common, sound, unsound),
        _ => return None,
    };
    Some(done.map_or_else(|why| super::fail(why + "\n", 2), super::said))
}

#[cfg(test)]
mod tests;
