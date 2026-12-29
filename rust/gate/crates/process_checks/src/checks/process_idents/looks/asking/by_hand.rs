// THE FIGURES LEFT TO A PERSON, READ. A trigger may say of a figure that no command prints it, and who reads it and how. A look records such a
// figure as unjudged, and nearly every change names its figures so, so an agent that measures reads them: a few changes at a time, one
// asking after the other, the longest looked at first. What it finds is written into the look's own record; a miss is filed as one a tool
// found would be, and the figures nobody can read are one task together.
//
// Only a change's newest look is read. The first look, an hour after the landing, is too early for most of these figures, so it is read only
// where a figure is marked as ongoing damage.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at

use std::fmt::Write as _;

use karo_lane_facts::machine_load;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::super::kept::{self, moved, ASKED, ENDED, IDLE, READ};
use super::super::take::{rows, utc, World, RECORDS};
use super::super::{words, FIGURES, USED};
use super::page::{since, title};
use super::{count, day_of, failing, keep, open, why};
use crate::checks::process_idents::DIR;

// How many changes one agent is given.
// PROCESS: GUESS
const BATCH: usize = 8;
// How many agents in a UTC day may end with no answer before a task is filed and no more are asked that day.
// PROCESS: GUESS
const TRIES: u64 = 3;
// How long a look's figures may stand unread before the change is counted as missed.
// PROCESS: GUESS
const LATE_S: f64 = 172_800.0;
// What a figure stands as where nothing it could have counted has happened since the change.
const NOTHING: &str = "nothing";
// How long a figure no agent could read is counted: its task stands from then on.
// PROCESS: NONE - a week
const WEEK_S: f64 = 604_800.0;

// Whether the figure `name` of the look `r` waits to be read.
fn unread(r: &Value, name: &str) -> bool {
    let f = &r["figures"][name];
    let judged_at = if name == USED {
        f["by"].as_u64().unwrap_or(3)
    } else {
        1
    };
    !words(f, "by_hand").is_empty() && f["stands"] == "unjudged" && count(r, "look") >= judged_at
}

// The newest look of each change that has figures to be read, the oldest look first.
fn waiting(w: &World) -> Vec<Value> {
    let mut all = since(w, "");
    all.retain(|r| {
        let soon = FIGURES
            .iter()
            .any(|n| r["figures"][n]["ongoing"] == true && unread(r, n));
        (count(r, "look") > 1 || soon) && FIGURES.iter().any(|n| unread(r, n))
    });
    all.sort_by_key(|r| words(r, "utc").to_owned());
    all
}

// The figures an agent read are taken, and the next few changes given to one.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
pub fn pass(w: &World) -> Result<String, String> {
    let mut v = kept::read(w.common, READ);
    if open(&v) {
        return Ok(String::new());
    }
    let today = day_of(w.now);
    let mut said = String::new();
    if words(&v, "state") == ENDED {
        said = taken(w, &mut v)?;
        kept::write(w.common, READ, &v)?;
    }
    let failed = if words(&v, "day") == today {
        count(&v, "failed")
    } else {
        0
    };
    let mut next = waiting(w);
    next.truncate(BATCH);
    if failed >= TRIES || next.is_empty() {
        return Ok(said);
    }
    let at = karo_text::names::lane_dir(w.common).join("looks-read.md");
    std::fs::write(&at, page(w, &next)).map_err(|e| format!("{}: {e}", at.display()))?;
    let about: Vec<Value> = next
        .iter()
        .map(|r| json!({"task": r["task"], "rule": r["rule"], "look": r["look"]}))
        .collect();
    let more = [
        ("prompt", json!(format!("Read {} whole. It names figures to be measured, and the form of the answer. Measure them and answer in that form alone.", at.display()))),
        ("about", json!(about)),
        ("day", json!(today)),
        ("failed", json!(failed)),
        ("why", Value::Null),
    ];
    kept::write(w.common, READ, &moved(&v, ASKED, w.now, &more))?;
    Ok(format!(
        "{said}process-looks: {} change(s) whose figures an agent is to read\n",
        next.len()
    ))
}

// The answers of the agent whose asking is `v`: each figure of a change it was given settled in its look's record, and what is past its line
// or could not be read left to be filed. An agent that answered nothing leaves its changes to the next.
fn taken(w: &World, v: &mut Value) -> Result<String, String> {
    let reply = std::fs::read_to_string(words(v, "log")).unwrap_or_default();
    let given: Vec<Value> = rows(&reply).filter(Value::is_object).collect();
    let same = |a: &Value, b: &Value| ["task", "rule"].iter().all(|k| words(a, k) == words(b, k));
    let about = v["about"].as_array().cloned().unwrap_or_default();
    // a look taken since, or one settled by a pass that was cut short, is no longer this agent's
    let mut looks = waiting(w);
    looks.retain(|r| about.iter().any(|a| same(a, r) && a["look"] == r["look"]));
    if !looks.is_empty() && !given.iter().any(|a| looks.iter().any(|r| same(a, r))) {
        let failed = count(v, "failed") + 1;
        if failed == TRIES {
            keep(
                w,
                &failing(
                    &format!("figures unread {}", words(v, "day")),
                    "the reading of figures left to a person gives no answer",
                    &format!(
                        "{TRIES} agents asked on {} read none; the last one's output is {}, {}",
                        words(v, "day"),
                        words(v, "log"),
                        why(v)
                    ),
                ),
            )?;
        }
        let more = [
            ("failed", json!(failed)),
            ("failures", json!(count(v, "failures") + 1)),
        ];
        *v = moved(v, IDLE, w.now, &more);
        return Ok("process-looks: the figures left to a person were not read\n".to_owned());
    }
    let mut read = 0;
    for r in &mut looks {
        for name in FIGURES {
            if unread(r, name) {
                let of = |a: &&Value| same(a, r) && words(a, "figure") == name;
                let answer = given.iter().find(of).unwrap_or(&Value::Null);
                r["figures"][name] = settled(w, r, name, answer)?;
                read += 1;
            }
        }
    }
    if !looks.is_empty() {
        write(w, &looks)?;
    }
    *v = moved(v, IDLE, w.now, &[("failed", json!(0))]);
    Ok(format!(
        "process-looks: {read} figure(s) left to a person settled\n"
    ))
}

// Whether the load may stand as the reason why the figure `f` was not judged: it did move, and a miss would be no damage that goes on, as for a
// figure a tool reads (`clock.rs`).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
fn excusable(f: &Value) -> bool {
    f["ongoing"] != true && machine_load::moved(f["load"]["times"].as_f64()).is_some()
}

// The figure `name` of the look `r` as the answer `a` has it, filed where it is past its line or could not be read.
fn settled(w: &World, r: &Value, name: &str, a: &Value) -> Result<Value, String> {
    let (n, how) = (count(r, "look"), words(a, "how"));
    let mut f = r["figures"][name].clone();
    let stands = match words(a, "stands") {
        _ if how.is_empty() => "unread",
        "good" => "good",
        "far" if f["ongoing"] == true => "damage",
        "missed" | "far" => "missed",
        // no later look would ask again
        "early" if n < 3 => "early",
        // a 0 says nothing where what is counted had no chance to happen: neither good nor a miss
        NOTHING if n < 3 => NOTHING,
        "cannottell" if n < 3 && excusable(&f) => "cannottell",
        _ => "unread",
    };
    f["value"] = a["value"].clone();
    f["stands"] = json!(stands);
    f["how"] = json!(how);
    f["read"] = json!(utc(w.now));
    if ["missed", "damage"].contains(&stands) {
        let look = usize::try_from(n).unwrap_or(0);
        w.missed(r, (look, name), &f, stands == "damage")?;
    }
    if stands == "unread" {
        let (task, rule) = (words(r, "task"), words(r, "rule"));
        let why = if how.is_empty() {
            "the agent gave no answer to it"
        } else {
            how
        };
        let note = format!(
            "look {n} at {task} ({rule}), its figure `{name}`: {why}; the figure: {}",
            words(&f, "by_hand")
        )
        .replace('\n', " ");
        keep(w, &Filing {
            key: format!("figure unread {task} {rule} {name} {n}"),
            // one open task for all of them, so that one builder mends what they share
            mark: "figures left to a person that could not be read".to_owned(),
            title: format!("a process change's figure could not be read, so nobody knows whether the change works: {note}"),
            note,
            asks: "Read each figure named here by hand once, file what is past its line, and give its trigger in ident.json a command that prints it, or words that can be followed. Where many fail for one cause, mend that.".to_owned(),
            rule: "serves DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at".to_owned(),
            ..Filing::default()
        })?;
    }
    Ok(f)
}

// The figures of `looks` written into their records on `staging`, every other line as it was.
fn write(w: &World, looks: &[Value]) -> Result<(), String> {
    let staging = karo_os::work_base::handed_in(w.tree);
    let mut files: Vec<(String, String)> = Vec::new();
    for r in looks {
        let (ident, rule) = words(r, "rule").split_once('.').unwrap_or_default();
        let path = format!("{DIR}/{ident}/{RECORDS}");
        let at = files
            .iter()
            .position(|(p, _)| *p == path)
            .unwrap_or_else(|| {
                files.push((path.clone(), w.at(staging, &path)));
                files.len() - 1
            });
        let line = |l: &str| {
            let mut own: Value = serde_json::from_str(l).unwrap_or(Value::Null);
            let this = own["look"] == r["look"]
                && words(&own, "task") == words(r, "task")
                && words(&own, "rule") == rule;
            if !this {
                return format!("{l}\n");
            }
            own["figures"] = r["figures"].clone();
            format!("{own}\n")
        };
        files[at].1 = files[at].1.lines().map(line).collect();
    }
    let names: Vec<String> = looks
        .iter()
        .map(|r| format!("{} look {}", words(r, "task"), r["look"]))
        .collect();
    let subject = format!(
        "process-looks: figures of {} read (make process-looks)",
        names.join(", ")
    );
    w.commit(&files, &subject)
}

// The page of the looks `all`: what is asked, the form of the answer, and each change's figures.
fn page(w: &World, all: &[Value]) -> String {
    let mut out = format!("# Read these figures

Each change below to how this project works has landed. Before it was built it named the figures it would be judged by, and these are ones
that no command prints. \"The session\" in a figure's words is you. Measure each as its words say, and judge it by the line they give. Write
and change nothing.

- The repository is `{}`; its git common directory, `<git common dir>`, is `{}`, with the lane's logs in `karo-lane/`.
- Count only what happened after the change reached `develop`, at the time given. A time in the figure's words, such as \"over the last 7 days\",
  never reaches back past it: count from the landing or from that time's start, whichever is later. What came before is only what the count is
  compared with: it may stand in `how`, never in `value`. What the words count as it stands, lines of a file say, is counted as it stands now.
- Where so little of the time in its words has passed since the landing that the count could still cross its line, answer `early`, or `nothing`
  where no occasion came; at look 3, the last, judge what has come. A count past its line already, of cases since the landing, is a miss.
- Give no estimate. Look at two or three of the cases a count finds before you call it a miss: a case that the words do not mean is not one.
- Each change names its decision's card. Read it before you count: it says what the figure's words mean, such as which files are guard files. A
  commit's subject or a file's name does not say it.
- You have about 25 minutes for all of them, and what you have not answered by then is lost. Spend no more than 2 or 3 on one figure.

## Your reply

Your last message is one line of JSON for each figure and nothing else, `task`, `rule` and `figure` as they stand below:

    {{\"task\": \"S1\", \"rule\": \"SOME_DECISION.some_rule\", \"figure\": \"works\", \"stands\": \"good\", \"value\": 0, \"how\": \"<the command, or the files and what was counted in them>\"}}

`stands` is one of:

- `good`: on the right side of its line, or its words give no line.
- `missed`: past its line. `how` then names a case or two.
- `far`: at twice its line or more, at half of it or less where it must stay above, or past a line of 0.
- `early`: the time its words name, counted from the landing, is not over yet. `how` says when it will be.
- `nothing`: no occasion for what it counts has come since the change: refusals of a check's edits, say, while no check ran. A 0 is then
  neither good nor a miss. Ask it of every 0. `how` names the log that shows the occasions, and the last one's time. Where one did come, judge the count.
- `cannottell`: a time whose load stands beside it below, where that load moved and could alone have put it on this side of its line. Not
  for one far past its line, nor one marked as ongoing damage.
- `unread`: it could not be measured. `how` says why. `value` is null.

## The figures
", w.tree.display(), w.common.display());
    for r in all {
        let (task, rule) = (words(r, "task"), words(r, "rule"));
        let ident = rule.split('.').next().unwrap_or_default();
        let is = title(w, task).unwrap_or_else(|| "no task's file is of it".to_owned());
        let _ = write!(
            out,
            "\n### {task}, `{rule}`, look {}\n\nOn `develop` since {}. Its card: `{DIR}/{ident}/CLAUDE.md`. The task: {is}\n\n",
            r["look"],
            words(r, "start")
        );
        for name in FIGURES.into_iter().filter(|n| unread(r, n)) {
            let f = &r["figures"][name];
            let mark = if f["ongoing"] == true {
                " (ongoing damage)"
            } else {
                ""
            };
            let _ = writeln!(out, "- `{name}`{mark}: {}", words(f, "by_hand"));
            let load = words(&f["load"], "said");
            if !load.is_empty() {
                let _ = writeln!(out, "  - Its load: {load}");
            }
        }
    }
    out
}

// For `make process-looks COUNT=1`: the changes whose newest look has a figure nobody has judged, be it that it stands unread past [`LATE_S`]
// or that an agent could not read it within [`WEEK_S`]; the figures an agent judged; and those that had nothing to count.
pub fn counted(w: &World) -> String {
    let within =
        |r: &Value, s: f64| karo_os::iso::parse(words(r, "utc")).is_some_and(|t| w.now - t <= s);
    let late = waiting(w).iter().filter(|r| !within(r, LATE_S)).count();
    let failed = |r: &&Value| {
        within(r, WEEK_S)
            && FIGURES.iter().any(|n| {
                let f = &r["figures"][n];
                f["read"].is_string() && f["stands"] == "unread"
            })
    };
    let failed = since(w, "").iter().filter(failed).count();
    let staging = karo_os::work_base::handed_in(w.tree);
    let files = format!("{DIR}/*/{RECORDS}");
    let all = w.git(&["grep", "-h", "-F", "\"read\":", staging, "--", &files]);
    let standing = |as_one_of: &[&str]| -> usize {
        rows(&all)
            .map(|r| {
                let own = FIGURES.iter().filter(|n| {
                    let f = &r["figures"][**n];
                    f["read"].is_string() && as_one_of.contains(&words(f, "stands"))
                });
                own.count()
            })
            .sum()
    };
    let read = standing(&["good", "missed", "damage"]);
    let nothing = standing(&[NOTHING]);
    format!("UNREAD {} READ {read} NOTHING {nothing}", late + failed)
}

#[cfg(test)]
mod tests;
