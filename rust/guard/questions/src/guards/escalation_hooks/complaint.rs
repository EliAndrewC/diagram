// A complaint of the GM's is closed by a test of what they see, never by its fixes landing. In the ten fixes of the session's chattiness
// (2026-12-24 and 25) each was called done and none was: nobody had looked at the screen, and the figure they were judged by, words, fell
// while the turns that drew a line did not.
//
// The record is `karo-complaints.jsonl` in the clone's common git directory, one row a complaint, its id its place from 1. A row's `state` says
// whose turn it is, and only a figure or a fresh reader moves it on:
//
// - `open`: its number is to be chosen (`make complaint-number`), by the agent `complaint-count`;
// - `numbered`: a fresh reader, `complaint-read`, tries the number (`make complaint-tried`);
// - `tried`: its sources are to be counted, each with the task that mends it (`make complaint-sources`), by `complaint-count`;
// - `fixing`: the tasks land, and then the number is taken again by itself (`tick.rs`, `make complaint-tick`);
// - `proving`: the number passed, and `complaint-read` is told to prove the thing NOT done (`make complaint-verdict`);
// - `closed`, or `dropped` by the GM's own word.
//
// The lane's runner starts the agents and the tick (`complaints.rs` of the gate's dispatch), so none of it waits on the session. What the
// GM says is read in `heard.rs`, with the Stop's rule on calling an open one done; a number is run and judged in `number.rs`.
//
// A row's other fields: `utc`, `words` (the GM's), `called` (the words it goes by), `gone` (what they would see were it gone), `since` (when
// its state began), `why` (what last moved it), `moments` (each message of
// theirs that said it, by its own time, `checked` once its numbers were run at it), `numbers`,
// `wrong` (the numbers that failed), `trial` (no stretch they did not mind is on record), `sources`, `live` (from when the fixes count) and `told`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_base::escape::enough;
use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::owed_due::stamp;
use serde_json::{json, Value};

use super::miss;
use super::owed::{dir, no, now, ok, record, rows, write_rows};

pub(super) mod heard;
pub(super) mod moment;
mod number;
mod tick;

const RULE: &str = "complaint-open";
const UNWRITTEN: &str = "the record of the GM's complaints could not be written";

fn file(clone: &Path) -> PathBuf {
    dir(clone).join("karo-complaints.jsonl")
}

fn is(row: &Value, state: &str) -> bool {
    field(row, "state") == state
}

fn shut(row: &Value) -> bool {
    is(row, "closed") || is(row, "dropped")
}

fn list<'a>(row: &'a Value, key: &str) -> &'a [Value] {
    row[key].as_array().map_or(&[], Vec::as_slice)
}

fn push(row: &mut Value, key: &str, item: Value) {
    let mut all = list(row, key).to_vec();
    all.push(item);
    row[key] = Value::Array(all);
}

// Moves `row` to `state` for `why`.
fn turn(row: &mut Value, state: &str, why: &str) {
    row["state"] = json!(state);
    row["why"] = json!(why);
    row["since"] = json!(stamp(now()));
    row["told"] = json!(false);
}

// Sends `row` back to its start, its numbers kept as wrong.
fn wrong(row: &mut Value, why: &str) {
    for n in list(row, "numbers").to_vec() {
        push(row, "wrong", n);
    }
    turn(row, "open", why);
}

// Changes row `id` as it stands on the disk now: a number takes seconds to run, and another may have written meanwhile.
fn change(clone: &Path, id: usize, by: impl FnOnce(&mut Value)) -> Result<(), String> {
    let mut all = rows(&file(clone));
    if let Some(row) = all.get_mut(id - 1) {
        by(row);
    }
    if write_rows(&file(clone), &all) {
        return Ok(());
    }
    Err(UNWRITTEN.to_owned())
}

fn unsaid(common: &Path) -> PathBuf {
    common.join("karo-complaints-unsaid")
}

// Keeps `line` for the session until the GM next writes.
fn say(clone: &Path, line: &str) {
    let at = unsaid(&dir(clone));
    let kept = std::fs::read_to_string(&at).unwrap_or_default();
    let _ = std::fs::write(at, format!("{kept}{line}\n"));
}

// What the session is to know or to tell of the complaints as the GM writes, once.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn said(common: &Path) -> Option<String> {
    let kept = std::fs::read_to_string(unsaid(common)).ok()?;
    let _ = std::fs::remove_file(unsaid(common));
    Some(kept.trim().to_owned())
}

// What a command was given, each `KEY=<value>`.
struct Given(BTreeMap<String, String>);

impl Given {
    fn of(args: &[String]) -> Self {
        let pairs = args.iter().filter_map(|a| a.split_once('='));
        Self(
            pairs
                .map(|(k, v)| (k.to_owned(), v.trim().to_owned()))
                .collect(),
        )
    }

    fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }

    // The value of `key`, which must be a reason or a description, two words or more.
    fn words(&self, key: &str) -> Result<&str, String> {
        Some(self.get(key))
            .filter(|v| enough(v))
            .ok_or_else(|| format!("{key}= is wanted, in two words or more"))
    }

    // The row ID= names, where it stands in one of `states`.
    fn row(&self, clone: &Path, states: &[&str]) -> Result<(usize, Value), String> {
        let id = self.get("ID").trim_start_matches('#');
        let at = id.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
        let all = rows(&file(clone));
        let Some((id, row)) = at.and_then(|i| Some((i + 1, all.get(i)?))) else {
            return Err(format!(
                "ID=\"{id}\" is no complaint; make complaints lists them"
            ));
        };
        if states.contains(&field(row, "state")) {
            return Ok((id, row.clone()));
        }
        Err(format!(
            "#{id} is {}, and this is for one that is {}",
            field(row, "state"),
            states.join(" or ")
        ))
    }
}

// Whether `row` has the message of `moment` already, whose words are then put in place of those it had: one message is one moment. A time
// that ends on the minute was given by hand, and is the message's of that minute.
fn corrected(row: &mut Value, moment: &Value) -> bool {
    let utc = field(moment, "utc");
    let same = |old: &str| {
        old == utc || (old.ends_with(":00Z") && old.get(..16).is_some_and(|m| utc.starts_with(m)))
    };
    let mut all = list(row, "moments").to_vec();
    let Some(i) = all.iter().position(|m| same(field(m, "utc"))) else {
        return false;
    };
    for key in ["utc", "words"] {
        all[i][key] = moment[key].clone();
        // the row goes by the words that opened it
        if i == 0 {
            row[key] = moment[key].clone();
        }
    }
    row["moments"] = json!(all);
    true
}

// Opens a row for `words`, or adds them to `same`, the row whose complaint they say again. That one's number had passed: it was wrong.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
fn raise(clone: &Path, same: Option<usize>, new: &Value) -> Result<usize, String> {
    let moment = json!({"utc": new["utc"], "words": new["words"], "checked": false});
    let mut all = rows(&file(clone));
    if let Some((id, row)) = same.and_then(|id| Some((id, all.get_mut(id.checked_sub(1)?)?))) {
        if corrected(row, &moment) {
            return write_rows(&file(clone), &all)
                .then_some(id)
                .ok_or_else(|| UNWRITTEN.to_owned());
        }
        push(row, "moments", moment);
        if shut(row) || is(row, "proving") {
            wrong(
                row,
                "the GM raised it again after its number passed, so the number was wrong",
            );
        }
        return write_rows(&file(clone), &all)
            .then_some(id)
            .ok_or_else(|| UNWRITTEN.to_owned());
    }
    let mut row = new.clone();
    push(&mut row, "moments", moment);
    turn(
        &mut row,
        "open",
        "the GM has raised it, and no number is chosen for it yet",
    );
    all.push(row);
    write_rows(&file(clone), &all)
        .then_some(all.len())
        .ok_or_else(|| UNWRITTEN.to_owned())
}

// `make complaint`: one opened, or said again, by hand.
fn opened(clone: &Path, given: &Given) -> Result<String, String> {
    let at = match given.get("AT") {
        "" => None,
        at if karo_os::iso::parse(at).is_some() => Some(at),
        at => return Err(format!("AT=\"{at}\" is no time, as 2026-12-26T04:22:00Z")),
    };
    let words = given.words("WORDS")?;
    let moment = || moment::of(&dir(clone), at, words);
    if !given.get("ID").is_empty() {
        let any = [
            "open", "numbered", "tried", "fixing", "proving", "closed", "dropped",
        ];
        let (id, _) = given.row(clone, &any)?;
        let utc = moment()?;
        raise(clone, Some(id), &json!({"utc": utc, "words": words}))?;
        return Ok(format!("#{id} holds what the GM wrote at {utc}"));
    }
    let (gone, called) = (given.words("GONE")?, given.get("CALLED"));
    if called.is_empty() {
        return Err(
            "CALLED= is wanted: the words it goes by, with commas, as chatty, chattiness"
                .to_owned(),
        );
    }
    let new = json!({"utc": moment()?, "words": words, "gone": gone, "called": called});
    raise(clone, None, &new).map(|id| format!("complaint #{id} is open"))
}

// One entry of SOURCES=: `<name>=<count> <task>` or `<name>=<count> left: <why>`.
fn source(clone: &Path, entry: &str) -> Result<Value, String> {
    let bad = || {
        format!("\"{entry}\" is no source: <name>=<count> <task>, or <name>=<count> left: <why>")
    };
    let (name, rest) = entry.split_once('=').ok_or_else(bad)?;
    let (count, to) = rest.trim().split_once(' ').ok_or_else(bad)?;
    let count: u64 = count.parse().map_err(|_| bad())?;
    let mut row = json!({"name": name.trim(), "count": count});
    if let Some(why) = to.trim().strip_prefix("left:") {
        if !enough(why) {
            return Err(bad());
        }
        row["left"] = json!(why.trim());
    } else {
        miss::known_task(clone, to.trim())?;
        row["task"] = json!(to.trim());
    }
    Ok(row)
}

// `make complaint-sources`: all that makes it up, counted, each with the task that mends it or why it is left.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
fn sources(clone: &Path, given: &Given) -> Result<String, String> {
    let (id, _) = given.row(clone, &["tried"])?;
    let entries = given.get("SOURCES").split(';').map(str::trim);
    let all = entries
        .filter(|e| !e.is_empty())
        .map(|e| source(clone, e))
        .collect::<Result<Vec<Value>, String>>()?;
    let sum = |of: &dyn Fn(&Value) -> bool| -> u64 {
        let of = all.iter().filter(|s| of(s));
        of.filter_map(|s| s["count"].as_u64()).sum()
    };
    let (whole, fixed) = (sum(&|_| true), sum(&|s| s["task"].is_string()));
    if fixed == 0 {
        return Err("no source has a task, so nothing would mend it: file one (make task-add), or put it to the GM that it stays".to_owned());
    }
    let said = format!("the fixes cover {fixed} of the {whole} counted");
    change(clone, id, |row| {
        row["sources"] = json!(all);
        row["live"] = Value::Null;
        turn(row, "fixing", &said);
    })?;
    Ok(format!("#{id}: {said}"))
}

// `make complaint-verdict`: what the fresh reader found, or the GM's word that they no longer want it.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
fn verdict(clone: &Path, given: &Given) -> Result<String, String> {
    let why = given.words("WHY")?;
    let (state, from) = match given.get("VERDICT") {
        "DONE" => ("closed", ["proving"].as_slice()),
        "NOT-DONE" => ("tried", ["proving"].as_slice()),
        "DROPPED" => (
            "dropped",
            ["open", "numbered", "tried", "fixing", "proving"].as_slice(),
        ),
        other => {
            return Err(format!(
                "VERDICT=\"{other}\" is none of DONE, NOT-DONE and DROPPED (the GM's own word)"
            ))
        }
    };
    let (id, row) = given.row(clone, from)?;
    change(clone, id, |row| turn(row, state, why))?;
    if state == "closed" {
        say(clone, &format!("The GM's complaint #{id}, \"{}\", is closed by its test: {}. A reader who built none of it found: {why}. Tell them so in one line.", field(&row, "words"), number::told(&row)));
    }
    Ok(format!("#{id} is {state}"))
}

// `make complaints`: each, whose turn it is and why.
fn listed(clone: &Path) -> String {
    let all = rows(&file(clone));
    if all.is_empty() {
        return "no complaint is recorded".to_owned();
    }
    let mut out = String::new();
    for (id, r) in (1..).zip(&all) {
        out += &format!(
            "#{id} {} since {}: \"{}\"\n  gone: {}\n  now: {}\n",
            field(r, "state"),
            field(r, "since"),
            field(r, "words"),
            field(r, "gone"),
            field(r, "why")
        );
        for m in list(r, "moments") {
            out += &format!("  said {}: \"{}\"\n", field(m, "utc"), field(m, "words"));
        }
        for (key, name) in [("numbers", "number"), ("wrong", "wrong number")] {
            for n in list(r, key) {
                out += &format!("  {name}: {}\n", number::line(n));
            }
        }
        for s in list(r, "sources") {
            let to = if s["task"].is_string() {
                "task"
            } else {
                "left"
            };
            out += &format!(
                "  source: {} {}, {to} {}\n",
                field(s, "name"),
                s["count"],
                field(s, to)
            );
        }
    }
    let again = all.iter().filter(|r| !list(r, "wrong").is_empty()).count();
    let done = all.iter().filter(|r| is(r, "closed")).count();
    format!(
        "{out}{done} of {} closed; {again} had a number that was wrong",
        all.len()
    )
}

// The commands, each `<name> <clone> KEY=<value>...`; None for any other word.
pub(super) fn cli(args: &[String]) -> Option<Reply> {
    let name = args.first().map(String::as_str)?;
    let act: fn(&Path, &Given) -> Result<String, String> = match name {
        "complaint" => opened,
        "complaint-number" => number::chosen,
        "complaint-tried" => number::tried,
        "complaint-sources" => sources,
        "complaint-verdict" => verdict,
        "complaint-tick" => |clone, _| tick::tick(clone),
        "complaints" => |clone, _| Ok(listed(clone)),
        _ => return None,
    };
    let at = args.get(1).map_or("", String::as_str);
    let Some(clone) = super::top_of(Path::new(at)) else {
        return Some(no(&format!("{name}: {at} is in no git tree")));
    };
    let given = Given::of(args.get(2..).unwrap_or_default());
    Some(match act(&clone, &given) {
        Ok(said) => {
            if !["complaints", "complaint-tick"].contains(&name) {
                record("escalation", "answered", &said, RULE);
            }
            ok(said)
        }
        Err(why) => no(&format!("make {name}: {why}")),
    })
}

#[cfg(test)]
mod tests;
