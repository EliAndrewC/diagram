// A correction the GM had to make is a question our lists did not ask. Where models find that his words correct the aim or the way of a
// piece of work, a row opens in a kept record. The rows gather: none wakes the session or holds its turn.
//
// The words are read from the Stop's background check, beside the session's own (`lapse.rs`). Once a day the lane's runner starts one
// helper (`.claude/agents/question-miss.md`; `misses.rs` of the gate's dispatch), which answers every open row by `make question-miss`.
// What closes the day, the rows left too long and the page the session reads, is `miss/day.rs`.
//
// The record is `karo-question-misses.jsonl` in the clone's common git directory, one row a miss: `utc`, `words` (the GM's), `work`, `state`
// (`open`, `named`, `task`, `joined` or `none`), and its answer, `list` and `q`, `why`, `task`, `to` (the row whose cause a joined one
// has) and `answered`, when. A row's id is its place, from 1. `sent` is the task a question's misses were given to: the second one since the
// last such task files it (`make task-add`), with nobody asked.
//
// He may say one thing twice, in other words. A new correction is held against the last day's rows by a read of its own, and one said
// again joins its row (`again`, his words each time), so that it neither asks twice nor counts as a second miss.
//
// The prompts, `miss/corrected.txt` and `miss/again.txt`, and their model are the measured ones, so a change is measured again the same way
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T00-50-00Z/`).

use std::path::{Path, PathBuf};

use karo_base::escape::enough;
use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::owed_due::stamp;
use karo_os::tool;
use karo_records::features::{spec_dir, task_view};
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use serde_json::{json, Value};

use super::lapse::{Reader, FAILED, LARGE};
use super::owed::{dir, no, now, ok, record, rows, write_rows};

pub(super) mod day;

const CORRECTED: &str = include_str!("miss/corrected.txt");
const AGAIN: &str = include_str!("miss/again.txt");

// How much of what the session wrote, and of what the GM wrote back, the read is given, in characters from the end.
// PROCESS: GUESS
const READ_CHARS: usize = 3_000;
// How much of the GM's words a row keeps where the read's copy of them is not exact.
// PROCESS: GUESS
const KEPT_CHARS: usize = 300;
// The misses of one question, since a task was last given its wording, that file the next task.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
const TWICE: usize = 2;

// How far back a correction may be the same one said again, in seconds.
// PROCESS: GUESS
const DAY: u64 = 86_400;

const LISTS: &str = "docs/process/question-lists";

fn file(clone: &Path) -> PathBuf {
    dir(clone).join("karo-question-misses.jsonl")
}

pub(super) fn tail(text: &str, most: usize) -> String {
    let skip = text.chars().count().saturating_sub(most);
    text.chars().skip(skip).collect()
}

// The GM's words and the work they correct, where two reads agree that they correct it; an Err where a read failed.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn corrected(
    gm: &str,
    before: &str,
    read: Reader,
) -> Result<Option<(String, String)>, &'static str> {
    let given = format!(
        "THE SESSION WROTE:\n{}\n\nTHE GM WROTE:\n{}",
        tail(before, READ_CHARS),
        tail(gm, READ_CHARS)
    );
    let ask = || read(LARGE, CORRECTED, &given).ok_or(FAILED);
    let held = |said: &Value| {
        let given = |key| !["", "none"].contains(&field(said, key).trim());
        field(said, "verdict") == "HOLD" && given("work") && given("words")
    };
    let first = ask()?;
    if !held(&first) || !held(&ask()?) {
        return Ok(None);
    }
    let copied = field(&first, "words").trim();
    let words = if gm.contains(copied) {
        copied.to_owned()
    } else {
        gm.trim().chars().take(KEPT_CHARS).collect()
    };
    Ok(Some((words, field(&first, "work").to_owned())))
}

fn told(id: usize, row: &Value) -> String {
    let words: Vec<&str> = field(row, "words").split_whitespace().collect();
    format!("#{id} {}: \"{}\"", field(row, "work"), words.join(" "))
}

// The place in `all` of the correction of the last day that `new` says again; None where it says none, or the read failed.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn again(all: &[Value], new: &Value, read: Reader) -> Option<usize> {
    let since = stamp(now().saturating_sub(DAY));
    let near = |r: &Value| field(r, "utc") >= since.as_str() && field(r, "state") != "none";
    let near: Vec<usize> = (0..all.len()).filter(|&i| near(&all[i])).collect();
    if near.is_empty() {
        return None;
    }
    let lines: Vec<String> = near.iter().map(|&i| told(i + 1, &all[i])).collect();
    let new = told(0, new);
    let new = new.trim_start_matches("#0 ");
    let given = format!(
        "THE EARLIER ONES:\n{}\n\nTHE NEW ONE:\n{new}",
        lines.join("\n")
    );
    let said = read(LARGE, AGAIN, &given)?;
    let id = field(&said, "again")
        .trim_start_matches('#')
        .parse::<usize>()
        .ok()?;
    near.into_iter().find(|i| i + 1 == id)
}

// Reads what the GM wrote back to `before`, and opens a row where it corrects how work was aimed or done. One said again joins its row, and
// opens none.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(super) fn heard(
    clone: &Path,
    gm: &str,
    before: &str,
    read: Reader,
) -> Result<(), &'static str> {
    let Some((words, work)) = corrected(gm, before, read)? else {
        return Ok(());
    };
    let path = file(clone);
    let new = json!({"utc": stamp(now()), "state": "open", "words": words, "work": work});
    let same = again(&rows(&path), &new, read);
    // read again after the models, whose seconds a command may have written in
    let mut all = rows(&path);
    if let Some(row) = same.and_then(|i| all.get_mut(i)) {
        let mut said = row["again"].as_array().cloned().unwrap_or_default();
        said.push(new["words"].clone());
        row["again"] = Value::Array(said);
    } else {
        all.push(new);
    }
    if write_rows(&path, &all) {
        return Ok(());
    }
    Err("the record of the GM's corrections could not be written")
}

// What `make question-miss` was given beside the row's id.
struct Given<'a> {
    list: &'a str,
    q: &'a str,
    why: &'a str,
    task: &'a str,
    none: &'a str,
    join: &'a str,
}

fn known_question(clone: &Path, list: &str, q: &str) -> Result<(), String> {
    let plain = !list.is_empty() && list.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let page = clone.join(LISTS).join(format!("{list}.md"));
    let text = if plain {
        std::fs::read_to_string(page).unwrap_or_default()
    } else {
        String::new()
    };
    let head = format!("## {q}. ");
    if text.lines().any(|l| l.starts_with(&head)) {
        return Ok(());
    }
    Err(format!("LIST=\"{list}\" Q=\"{q}\" is no question of {LISTS}/: LIST= is a page's name there, as hooks, and Q= the number of its question"))
}

pub(super) fn known_task(clone: &Path, task: &str) -> Result<(), String> {
    let place = if is_standalone(task) {
        Some((STANDALONE, task))
    } else {
        task.strip_prefix('F').and_then(|t| t.split_once('.'))
    };
    let there = place.is_some_and(|(feature, id)| {
        let homes = spec_dir::matching(clone, feature);
        homes.iter().any(|d| task_view::file_of(d, id).is_some())
    });
    if there {
        return Ok(());
    }
    Err(format!("TASK=\"{task}\" is no task of this tree, as S12 or F123.T04: file it first (make task-add TYPE=\"Rule text\")"))
}

// The row `to` of `all`, whose cause the row at `at` shares. One answered before that row opened had its question named by then, so the same
// fault again is a second miss of it.
fn joined(all: &[Value], at: usize, to: &str) -> Result<Value, String> {
    let row = to.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    let row = row.and_then(|i| all.get(i));
    let Some(row) = row.filter(|r| ["named", "task"].contains(&field(r, "state"))) else {
        return Err(format!(
            "JOIN=\"{to}\" is no row answered with a question or a task: answer that one first"
        ));
    };
    if field(row, "answered") < field(&all[at], "utc") {
        return Err(format!("#{to} was answered before this was said, so this is a second miss: name the question, LIST= Q= WHY="));
    }
    Ok(json!({"state": "joined", "to": to}))
}

// The answer's own fields of the row at `at`, or why it is none.
fn answer(clone: &Path, all: &[Value], at: usize, given: &Given) -> Result<Value, String> {
    if !given.join.is_empty() {
        let others = [given.list, given.q, given.why, given.task, given.none];
        if others.iter().any(|o| !o.is_empty()) {
            return Err("JOIN= takes no other answer beside it".to_owned());
        }
        return joined(all, at, given.join);
    }
    let question = !given.list.is_empty() || !given.q.is_empty();
    let named = || known_question(clone, given.list, given.q);
    match (given.none.is_empty(), given.task.is_empty(), question) {
        (false, true, false) if enough(given.none) => {
            Ok(json!({"state": "none", "why": given.none}))
        }
        (true, false, false) => {
            known_task(clone, given.task)?;
            Ok(json!({"state": "task", "task": given.task}))
        }
        (true, false, true) => {
            known_task(clone, given.task)?;
            named()?;
            Ok(json!({"state": "task", "task": given.task, "list": given.list, "q": given.q}))
        }
        (true, true, true) if enough(given.why) => {
            named()?;
            Ok(json!({"state": "named", "list": given.list, "q": given.q, "why": given.why}))
        }
        _ => Err("give one of LIST=<list> Q=<number> WHY=\"<why it did not catch it>\", TASK=<id> [LIST= Q=], JOIN=<the row of the same cause>, or NONE=\"<why the words correct nothing>\", each reason in two words or more".to_owned()),
    }
}

// Files the task that rewords question `q` of `list`; its id, or what the filing said.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn send(clone: &Path, list: &str, q: &str) -> Result<String, String> {
    let title = format!("question {q} of {LISTS}/{list}.md let through {TWICE} things the GM then had to correct: reword it so that it would have caught both, by the rows of it that make question-misses prints, his words and why it missed each");
    file_task(
        clone,
        &title,
        "the misses of the one question, all of them read",
    )
}

// Files a task on the text of the lists, from the rows that `population` says; its id, or what the filing said.
fn file_task(clone: &Path, title: &str, population: &str) -> Result<String, String> {
    let args = [
        "task-add",
        "FORM=file",
        "TYPE=Rule text",
        "SORT=changed",
        "KIND=docs/tooling",
        "PRIORITY=no",
        "RESEARCH=rendering",
        "FIGURES=none: the rows are read, not counted",
        &format!("POPULATION={population}"),
        "BEFORE=nothing waits for it",
        &format!("TITLE={title}"),
    ];
    let said = tool::ask(clone, "make", &args, "");
    let words = said.out.split(|c: char| !c.is_ascii_alphanumeric());
    match words.into_iter().find(|w| is_standalone(w)) {
        Some(id) if said.ok() => Ok(id.to_owned()),
        _ => Err(tail(&format!("{}\n{}", said.out, said.err), KEPT_CHARS)),
    }
}

// The places in `all` of the misses of `row`'s question that no task was given yet.
fn unsent(all: &[Value], row: &Value) -> Vec<usize> {
    let same = |r: &Value| ["list", "q"].iter().all(|k| field(r, k) == field(row, k));
    let waits = |r: &Value| field(r, "state") == "named" && field(r, "sent").is_empty();
    (0..all.len())
        .filter(|&i| waits(&all[i]) && same(&all[i]))
        .collect()
}

// `make question-miss`: row `id` answered. A filing that fails leaves it open, so the same command tries again.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn named(clone: &Path, id: &str, given: &Given) -> Reply {
    let refused = |why: &str| no(&format!("make question-miss: {why}"));
    let mut all = rows(&file(clone));
    let at = id.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    let open = |i: &usize| all.get(*i).is_some_and(|r| field(r, "state") == "open");
    let Some(at) = at.filter(open) else {
        return refused(&format!(
            "no open miss ID={id}; make question-misses lists them"
        ));
    };
    let fields = match answer(clone, &all, at, given) {
        Ok(fields) => fields,
        Err(why) => return refused(&why),
    };
    for (key, value) in fields.as_object().into_iter().flatten() {
        all[at][key] = value.clone();
    }
    all[at]["answered"] = json!(stamp(now()));
    let mut said = format!("miss #{id} is answered");
    let state = field(&all[at], "state").to_owned();
    let mut missed = unsent(&all, &all[at]);
    let to = if state == "task" && !given.list.is_empty() {
        missed.push(at);
        given.task.to_owned()
    } else if state == "named" && missed.len() >= TWICE {
        let (q, list, n) = (given.q, given.list, missed.len());
        match send(clone, list, q) {
            Ok(task) => {
                said = format!("{said}; question {q} of {list} has missed {n} times and is sent back to be reworded: {task}");
                task
            }
            Err(why) => return refused(&format!("question {q} of {list} has missed {n} times, and the task that rewords it could not be filed, so #{id} stays open. Mend what stopped it and run this again:\n{why}")),
        }
    } else {
        missed.clear();
        String::new()
    };
    for i in missed {
        all[i]["sent"] = json!(to);
    }
    if !write_rows(&file(clone), &all) {
        return refused(&format!(
            "the record could not be written; #{id} stays open"
        ));
    }
    let event = if state == "none" {
        "escaped"
    } else {
        "answered"
    };
    record("escalation", event, &said, "question-unnamed");
    ok(said)
}

// The answer's fields of a row as they are printed, each after a space.
fn given_of(row: &Value) -> String {
    let keys = ["list", "q", "task", "to", "sent", "why"];
    let given = keys.iter().filter(|k| !field(row, k).is_empty());
    given.map(|k| format!(" {k}={}", field(row, k))).collect()
}

// `make question-misses`: every row, what was answered, and how many were no correction.
fn listed(clone: &Path) -> Reply {
    let all = rows(&file(clone));
    if all.is_empty() {
        return ok("no miss is recorded".to_owned());
    }
    let line = |(id, r): (usize, &Value)| {
        let (day, state) = (field(r, "utc"), field(r, "state"));
        let more = r["again"].as_array().map_or(0, Vec::len);
        let more = if more > 0 {
            format!(", said again {more} times")
        } else {
            String::new()
        };
        format!("{day} {}\n  {state}{more}{}", told(id, r), given_of(r))
    };
    let wrong = all.iter().filter(|r| field(r, "state") == "none").count();
    let lines: Vec<String> = (1..).zip(&all).map(line).collect();
    ok(format!(
        "{}\n{wrong} of {} corrected nothing (NONE=)",
        lines.join("\n"),
        all.len()
    ))
}

// The three commands, each `<name> <clone> ...`; None for any other word.
pub(super) fn cli(args: &[String]) -> Option<Reply> {
    let arg = |i: usize| args.get(i).map_or("", |a| a.trim());
    if !["question-miss", "question-misses", "question-day"].contains(&arg(0)) {
        return None;
    }
    let Some(clone) = super::top_of(Path::new(arg(1))) else {
        return Some(no(&format!("{}: {} is in no git tree", arg(0), arg(1))));
    };
    if arg(0) == "question-misses" {
        return Some(listed(&clone));
    }
    if arg(0) == "question-day" {
        return Some(day::close(&clone, arg(2), arg(3)));
    }
    let given = Given {
        list: arg(3).trim_end_matches(".md"),
        q: arg(4),
        why: arg(5),
        task: arg(6),
        none: arg(7),
        join: arg(8),
    };
    Some(named(&clone, arg(2), &given))
}

#[cfg(test)]
mod tests;
