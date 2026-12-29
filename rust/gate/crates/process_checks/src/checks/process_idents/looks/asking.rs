// WHAT IS ASKED OF AN AGENT ONCE CHANGES HAVE LANDED, beside the looks at their figures (`take.rs`). Four askings, each its own file on the way
// to the agent and back (`kept.rs`), and each step of them a pass of `make process-looks`:
//
// - THE HAND FIXES (`hand.rs`): the process rule of each fix made by hand, and of each small change (`landed.rs`), is judged at its first look.
// - THE SUMS (`hand.rs`): so is what the work of each such speed-up should take, by the plan's reviewer.
// - THE DAY'S QUESTION ([`day`]). Once a UTC day at most, one agent is given the changes looked at since the last time, with their rules and
//   figures (`page.rs`), and names at most one thing a change that nobody thought to measure, with the command that would show it. This runs
//   the command (`reads.rs`) and files only what it shows to be a fault. Each answer is a row of [`ANSWERS`].
//
// - THE FIGURES LEFT TO A PERSON (`by_hand.rs`): an agent that measures reads them, since no command prints them and nobody else would.
//
// Before the day's question the commits that went round `make hand-fix` are looked for (`strays.rs`).
//
// What an end asks for is done before the end is written, and under a key that stays the same, so a pass cut short is done over and files
// nothing twice.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily

use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use karo_gate_plan::plan::hand_fix;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::kept::{self, moved, ASKED, DAY, ENDED, IDLE, RUNNING};
use super::reads;
use super::take::{number, rows, utc, World, COMMAND_S};
use super::{line, stands, words, Stands};
use crate::checks::git_text;

mod by_hand;
mod hand;
mod landed;
mod page;
mod strays;

// How many days running the day's question may come to nothing before a task is filed for it.
// PROCESS: GUESS
const DAYS: u64 = 2;
// In the lane's directory: a row a change asked about.
pub const ANSWERS: &str = "looks-day.jsonl";

// Whether an agent is still to be started on `v`, or is at work.
fn open(v: &Value) -> bool {
    [ASKED, RUNNING].contains(&words(v, "state"))
}

fn count(v: &Value, key: &str) -> u64 {
    v[key].as_u64().unwrap_or(0)
}

// The UTC day of the time `t`.
fn day_of(t: f64) -> String {
    utc(t)[..10].to_owned()
}

// One pass of the askings: what was laid down or read, in words.
//
// # Errors
// What could not be asked, filed or written, the other askings done all the same; it is tried again at the next pass.
pub fn step(w: &World) -> Result<String, String> {
    let (mut said, mut wrong) = (String::new(), Vec::new());
    for done in [
        hand::pass(w),
        hand::sums(w),
        strays::list(w),
        day(w),
        by_hand::pass(w),
    ] {
        match done {
            Ok(s) => said += &s,
            Err(e) => wrong.push(e),
        }
    }
    if wrong.is_empty() {
        Ok(said)
    } else {
        Err(wrong.join("; "))
    }
}

// `f` left for promotion's runner to file.
fn keep(w: &World, f: &Filing) -> Result<(), String> {
    f.keep(w.common)
        .map_err(|e| format!("the filing of {}: {e}", f.mark))
}

// Why the agent of `v` ended, as the watchdog noted it.
fn why(v: &Value) -> &str {
    match words(v, "why") {
        "" => "it ended by itself",
        why => why,
    }
}

// The task for an asking that keeps coming to nothing.
fn failing(key: &str, mark: &str, note: &str) -> Filing {
    Filing {
        key: key.to_owned(),
        mark: mark.to_owned(),
        title: format!("{mark}: {note}"),
        note: note.to_owned(),
        asks: "Read the agent's output file and the file of the asking in karo-lane/, and mend what stops it. It is done when `make process-looks COUNT=1` shows FAILED no higher after the next asking.".to_owned(),
        ..Filing::default()
    }
}

// The day's question: the last agent's answers taken, and one asked where none was today and changes were looked at since.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily
fn day(w: &World) -> Result<String, String> {
    let mut v = kept::read(w.common, DAY);
    if open(&v) {
        return Ok(String::new());
    }
    let mut said = String::new();
    if words(&v, "state") == ENDED {
        said = answers(w, &mut v)?;
        kept::write(w.common, DAY, &v)?;
    }
    let today = day_of(w.now);
    // the day an agent began counts too, where it was laid down the day before
    let began = v["began"].as_f64().map(day_of);
    if words(&v, "day") == today || began.as_deref() == Some(today.as_str()) {
        return Ok(said);
    }
    let looked = page::since(w, words(&v, "through"));
    let Some(newest) = looked.iter().map(|r| words(r, "utc")).max() else {
        return Ok(said);
    };
    let at = karo_text::names::lane_dir(w.common).join("looks-day.md");
    std::fs::write(&at, page::text(w, &looked)).map_err(|e| format!("{}: {e}", at.display()))?;
    let about: Vec<Value> = looked
        .iter()
        .map(|r| json!({"task": r["task"], "rule": r["rule"], "look": r["look"], "start": r["start"]}))
        .collect();
    let prompt = format!("This is none of your modes: no spec, no plan and no verdict. Read {} whole. It holds one question about each of some changes that have landed, and the form of the answer. Answer it and nothing else.", at.display());
    let more = [
        ("prompt", json!(prompt)),
        ("about", json!(about)),
        ("day", json!(today)),
        ("until", json!(newest)),
        ("why", Value::Null),
    ];
    kept::write(w.common, DAY, &moved(&v, ASKED, w.now, &more))?;
    Ok(format!(
        "{said}process-looks: {} change(s) to be asked about\n",
        about.len()
    ))
}

// The answers of the day's agent, whose asking is `v`: each one's command run, what is past its line filed, and a row kept for each change.
// An agent that answered nothing leaves its changes to the next day.
fn answers(w: &World, v: &mut Value) -> Result<String, String> {
    let reply = std::fs::read_to_string(words(v, "log")).unwrap_or_default();
    let given: Vec<Value> = rows(&reply).filter(Value::is_object).collect();
    let of = |c: &Value| {
        let same = |a: &&Value| {
            words(a, "task") == words(c, "task") && words(a, "rule") == words(c, "rule")
        };
        given.iter().find(same).cloned()
    };
    let about = v["about"].as_array().cloned().unwrap_or_default();
    if about.iter().all(|c| of(c).is_none()) {
        let failed = count(v, "failed") + 1;
        if failed == DAYS {
            keep(w, &failing(
                &format!("day question unanswered {}", words(v, "day")),
                "the daily question of what nobody measured gets no answer",
                &format!("no answer {DAYS} days running, the last on {}; its agent's output is {}, {}", words(v, "day"), words(v, "log"), why(v)),
            ))?;
        }
        let ever = count(v, "failures") + 1;
        *v = moved(
            v,
            IDLE,
            w.now,
            &[("failed", json!(failed)), ("failures", json!(ever))],
        );
        return Ok("process-looks: the day's question had no answer\n".to_owned());
    }
    let mut kept_rows = String::new();
    let (mut asked, mut faults) = (0, 0);
    for c in &about {
        let row = answered(w, words(v, "day"), c, of(c).as_ref())?;
        asked += usize::from(!words(&row, "asks").is_empty());
        faults += usize::from(row["filed"] == true);
        kept_rows += &format!("{row}\n");
    }
    let at = karo_text::names::lane_dir(w.common).join(ANSWERS);
    let had = std::fs::read_to_string(&at).unwrap_or_default();
    // a pass cut short after this is done over
    if !rows(&had).any(|r| r["day"] == v["day"]) {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&at)
            .and_then(|mut f| f.write_all(kept_rows.as_bytes()))
            .map_err(|e| format!("{}: {e}", at.display()))?;
    }
    let through = v["until"].clone();
    *v = moved(
        v,
        IDLE,
        w.now,
        &[("failed", json!(0)), ("through", through)],
    );
    Ok(format!("process-looks: {asked} thing(s) named that nobody measured, {faults} past the line and left to be filed\n"))
}

// The row of the change `c` asked about on `day`, answered by `a`: its command run, and what is past its line filed.
fn answered(w: &World, day: &str, c: &Value, a: Option<&Value>) -> Result<Value, String> {
    let mut row = c.clone();
    row["day"] = json!(day);
    let Some(a) = a else {
        row["stands"] = json!("unanswered");
        return Ok(row);
    };
    if words(a, "asks").is_empty() {
        row["nothing"] = a["nothing"].clone();
        row["stands"] = json!("nothing");
        return Ok(row);
    }
    for key in ["asks", "command", "figure", "above", "below"] {
        row[key] = a[key].clone();
    }
    let command = reads::command(&a["command"], words(c, "start"), &utc(w.now));
    let ran = command.as_deref().map(|c| c.join(" ")).unwrap_or_default();
    let one_line = a["above"].is_number() != a["below"].is_number();
    let x = command
        .filter(|_| one_line)
        .and_then(|c| value(w, &c, words(a, "figure")));
    let figure = json!({"target": ran, "above": a["above"], "below": a["below"]});
    // with a command that was refused there is no number either
    let how = x.map_or(Stands::Unread, |x| stands("", &figure, 1, Some(x)));
    row["ran"] = json!(ran);
    row["value"] = json!(x);
    row["stands"] = json!(format!("{how:?}").to_lowercase());
    if how == Stands::Missed {
        let (task, rule) = (words(c, "task"), words(c, "rule"));
        let note = format!(
            "{task} ({rule}), look {}: {}; `{ran}` gives {}, {} the line",
            c["look"],
            words(a, "asks"),
            row["value"],
            line(a)
        )
        .replace('\n', " ");
        keep(w, &Filing {
            key: format!("unmeasured {day} {task} {rule}"),
            mark: format!("unmeasured {task} {rule}"),
            title: format!("what no figure of {task} could show, asked the day after a look at it: {note}"),
            note,
            asks: format!("A further attempt at `{rule}`. An agent named this and a tool ran the command: run it again and say first whether the change caused it. The change stands and nothing was undone."),
            rule: format!("changes {rule}"),
            ..Filing::default()
        })?;
        row["filed"] = json!(true);
    }
    Ok(row)
}

// The number the reading command `words` gives: what `pattern`'s first group finds, or with no pattern the lines printed.
fn value(w: &World, words: &[String], pattern: &str) -> Option<f64> {
    let out = if words[0] == "make" {
        (w.run)(&words[1..].join(" "))?
    } else {
        let mut c = Command::new("timeout");
        c.args(["-k", "10", COMMAND_S, "git", "--no-pager", "-C"])
            .arg(w.tree)
            .args(&words[1..]);
        let done = karo_gate_core::spawn::output(&mut c).ok()?;
        // `git grep` that finds nothing ends with 1
        let none = words[1] == "grep" && done.status.code() == Some(1) && done.stderr.is_empty();
        if !done.status.success() && !none {
            return None;
        }
        String::from_utf8_lossy(&done.stdout).into_owned()
    };
    if pattern.is_empty() {
        return out.lines().count().to_string().parse().ok();
    }
    number(&out, pattern)
}

// What was asked, for `make process-looks COUNT=1`: the hand fixes judged and the changes asked about; the things named that nobody had
// measured, and those that were faults; the askings that came to nothing; the hand fixes on `develop` for over a day with no verdict; and the
// changes whose figures left to a person stand unread past their time, with the figures so read ([`by_hand::counted`]).
#[must_use]
pub fn counted(root: &Path) -> String {
    let common = git_text(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let common = Path::new(common.trim());
    let text = std::fs::read_to_string(karo_text::names::lane_dir(common).join(ANSWERS));
    let all: Vec<Value> = rows(&text.unwrap_or_default()).collect();
    let judged = hand_fix::all(common)
        .iter()
        .filter(|r| !r["verdict"].is_null())
        .count();
    let named = all.iter().filter(|r| !words(r, "asks").is_empty()).count();
    let faults = all.iter().filter(|r| r["filed"] == true).count();
    let failed: u64 = kept::ALL
        .iter()
        .map(|k| count(&kept::read(common, k), "failures"))
        .sum();
    let now = karo_os::iso::now();
    let w = World {
        tree: root,
        common,
        now,
        before: None,
        run: &|_| None,
        file: &|_| Ok(()),
    };
    let late = |s: &Option<(f64, String)>| s.as_ref().is_some_and(|(t, _)| now - t > hand::DAY_S);
    let missed = hand::unjudged(&w, hand::any_waits)
        .iter()
        .filter(|(_, s)| late(s))
        .count();
    format!(
        "ASKED {} NAMED {named} FAULTS {faults} FAILED {failed} UNJUDGED {missed} {}",
        judged + all.len(),
        by_hand::counted(&w)
    )
}

#[cfg(test)]
mod tests;
