// A complaint's number: a `make` target run over a stretch of time, which prints `NUMBER <n> WORK <n>` as its last line. It is tried before
// any fix is chosen, by steps that can be checked: the GM, 2026-12-26, asked how the wrong one, words and not turns, would have been avoided.
//
// The tool itself runs it over the hours before each moment the GM complained, and refuses one that calls any of them good. The rest a
// fresh reader answers: the cheapest change that would pass it and leave them as annoyed, and a stretch they did not mind, which it must pass.

use std::path::Path;

use karo_base::state::field;
use karo_lane::owed_due::stamp;
use karo_os::tool;
use serde_json::{json, Value};

use super::{change, is, list, push, say, turn, wrong, Given};

// What a number read over a stretch.
#[derive(Clone, Copy)]
pub(super) struct Read {
    pub value: f64,
    // whether that is past the bar
    pub bad: bool,
    // whether the stretch held the work that a good figure needs
    pub enough: bool,
}

fn figure(n: &Value, key: &str) -> f64 {
    n[key].as_f64().unwrap_or(0.0)
}

// The bar in words: `at most 4`.
fn bar(n: &Value) -> String {
    let side = if n["most"].is_number() {
        "most"
    } else {
        "least"
    };
    format!("at {side} {}", figure(n, side))
}

pub(super) fn line(n: &Value) -> String {
    let now = n["value"]
        .as_f64()
        .map_or(String::new(), |v| format!(", {v} as they complained"));
    let last = n["last"]
        .as_f64()
        .map_or(String::new(), |v| format!(", {v} since the fixes"));
    format!(
        "`{}` over {} hours, {}{now}{last}",
        field(n, "run"),
        figure(n, "hours"),
        bar(n)
    )
}

// Every number of `row`, as it is told.
pub(super) fn told(row: &Value) -> String {
    let all: Vec<String> = list(row, "numbers").iter().map(line).collect();
    all.join(", and ")
}

// Runs the number `n` from `since` to `until`.
pub(super) fn run(clone: &Path, n: &Value, since: &str, until: &str) -> Result<Read, String> {
    let words = field(n, "run").split_whitespace().skip(1);
    let ends = [format!("SINCE={since}"), format!("UNTIL={until}")];
    let args: Vec<&str> = words.chain(ends.iter().map(String::as_str)).collect();
    let said = tool::ask(clone, "make", &args, "");
    let last = said.out.lines().rev().find(|l| l.starts_with("NUMBER "));
    let parts: Vec<&str> = last.unwrap_or_default().split_whitespace().collect();
    let read = match parts[..] {
        [_, value, "WORK", work] if said.ok() => value.parse().ok().zip(work.parse().ok()),
        _ => None,
    };
    let Some((value, work)) = read else {
        let why: String = said.err.trim().chars().take(300).collect();
        return Err(format!(
            "`{}` gave no line `NUMBER <n> WORK <n>` from {since} to {until}: {why}",
            field(n, "run")
        ));
    };
    let (value, work): (f64, f64) = (value, work);
    let bad = if n["most"].is_number() {
        value > figure(n, "most")
    } else {
        value < figure(n, "least")
    };
    Ok(Read {
        value,
        bad,
        enough: work >= figure(n, "work"),
    })
}

// The stretch of number `n` that ends at `until`: when it starts.
fn before(n: &Value, until: &str) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = (karo_os::iso::parse(until).unwrap_or(0.0) - figure(n, "hours") * 3600.0) as u64;
    stamp(at)
}

// Whether the numbers call the hours before `moment` bad: any one does. None where none does and one had too little work to go by.
pub(super) fn calls_bad(
    clone: &Path,
    numbers: &[Value],
    moment: &str,
) -> Result<Option<bool>, String> {
    let mut enough = true;
    for n in numbers {
        let read = run(clone, n, &before(n, moment), moment)?;
        if read.bad {
            return Ok(Some(true));
        }
        enough &= read.enough;
    }
    Ok(enough.then_some(false))
}

fn positive(given: &Given, key: &str) -> Result<f64, String> {
    let n = given.get(key).parse::<f64>().ok();
    n.filter(|n| n.is_finite() && *n > 0.0)
        .ok_or_else(|| format!("{key}= is wanted, a number above 0"))
}

// The number that `given` describes.
fn read_given(given: &Given) -> Result<Value, String> {
    let run = given.get("RUN");
    let plain = |c: char| c.is_ascii_alphanumeric() || " -_=./".contains(c);
    if !run.starts_with("make ") || !run.chars().all(plain) {
        return Err(format!("RUN=\"{run}\" is no `make <target>`: a number is a program that takes SINCE= and UNTIL= and prints `NUMBER <n> WORK <n>`. None counts this yet: file the task that builds one, and answer when it is in"));
    }
    let side = |key: &str| given.get(key).parse::<f64>().ok().filter(|n| n.is_finite());
    let (key, bar) = match (side("MOST"), side("LEAST")) {
        (Some(n), None) => ("most", n),
        (None, Some(n)) => ("least", n),
        _ => {
            return Err(
                "one of MOST= and LEAST= is wanted: the bar the number must keep to".to_owned(),
            )
        }
    };
    let mut n = json!({"run": run, "hours": positive(given, "HOURS")?, "work": positive(given, "WORK")?,
        "counts": given.words("COUNTS")?});
    n[key] = json!(bar);
    if !given.get("STANDIN").is_empty() {
        n["standin"] = json!(given.words("STANDIN")?);
    }
    Ok(n)
}

// `make complaint-number`: the number chosen, or one more beside it, run at each moment the GM complained.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn chosen(clone: &Path, given: &Given) -> Result<String, String> {
    let (id, row) = given.row(clone, &["open"])?;
    let mut n = read_given(given)?;
    let mut numbers = if given.get("BESIDE").is_empty() {
        Vec::new()
    } else {
        list(&row, "numbers").to_vec()
    };
    let same = |w: &Value| {
        ["run", "most", "least", "hours"]
            .iter()
            .all(|k| w[*k] == n[*k])
    };
    if list(&row, "wrong").iter().any(same) {
        return Err("this number was tried and was wrong (make complaints): choose another, or put one beside it (BESIDE=1)".to_owned());
    }
    let moments: Vec<&str> = list(&row, "moments")
        .iter()
        .map(|m| field(m, "utc"))
        .collect();
    let last = moments.last().copied().unwrap_or_default();
    n["value"] = json!(run(clone, &n, &before(&n, last), last)?.value);
    numbers.push(n);
    let mut seen = 0;
    for moment in &moments {
        match calls_bad(clone, &numbers, moment)? {
            Some(true) => seen += 1,
            Some(false) => return Err(format!("the GM complained at {moment}, and the number calls the hours before it good: it does not count what they see")),
            None => {}
        }
    }
    if seen == 0 {
        return Err("the number read too little work before every moment the GM complained, so it is not shown to see any of it: lower WORK=, or take more HOURS=".to_owned());
    }
    let told = numbers.last().map(line).unwrap_or_default();
    change(clone, id, |row| {
        row["numbers"] = json!(numbers);
        let checked: Vec<Value> = list(row, "moments")
            .iter()
            .map(|m| {
                let mut m = m.clone();
                m["checked"] = json!(moments.contains(&field(&m, "utc")));
                m
            })
            .collect();
        row["moments"] = json!(checked);
        turn(
            row,
            "numbered",
            "its number is chosen, and is to be tried by a reader who did not choose it",
        );
    })?;
    Ok(format!(
        "#{id}: {told}; it calls {seen} of the {} moments bad, and too little work was read at the others",
        moments.len()
    ))
}

// The stretch of GOOD=, `<utc>/<utc>`.
fn stretch(given: &str) -> Result<(&str, &str), String> {
    let time = karo_os::iso::parse;
    given
        .split_once('/')
        .filter(|(a, b)| matches!((time(a), time(b)), (Some(a), Some(b)) if a < b))
        .ok_or_else(|| {
            format!("GOOD=\"{given}\" is no stretch, as 2026-12-14T13:00:00Z/2026-12-14T19:00:00Z")
        })
}

// `make complaint-tried`: the fresh reader's answers, the number's own on the stretch the GM did not mind among them.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn tried(clone: &Path, given: &Given) -> Result<String, String> {
    let (id, row) = given.row(clone, &["numbered"])?;
    let cheat = given.words("CHEAT")?;
    let passes = match given.get("PASSES") {
        "yes" => true,
        "no" => false,
        _ => return Err("PASSES=yes or PASSES=no is wanted: whether CHEAT= would pass the number and leave the GM as annoyed".to_owned()),
    };
    let back = |why: String| {
        change(clone, id, |row| wrong(row, &why))?;
        Ok(format!("#{id} goes back for another number: {why}"))
    };
    if passes {
        return back(format!(
            "it can be passed with the GM as annoyed as before: {cheat}"
        ));
    }
    let trial = given.get("GOOD").is_empty();
    if trial {
        given.words("NOGOOD").map_err(|_| "GOOD=<utc>/<utc> is wanted, a stretch the GM did not mind, or NOGOOD=\"<why none is on record>\"".to_owned())?;
    } else {
        let (since, until) = stretch(given.get("GOOD"))?;
        for n in list(&row, "numbers") {
            let read = run(clone, n, since, until)?;
            if read.bad {
                return back(format!(
                    "it calls {since} to {until} bad, {}, which the GM did not mind",
                    read.value
                ));
            }
            if !read.enough {
                return Err(format!("{since} to {until} held too little work to be called good: name another stretch, or NOGOOD="));
            }
        }
    }
    let how = if trial { ", on trial" } else { "" };
    change(clone, id, |row| {
        row["cheat"] = json!(cheat);
        row["trial"] = json!(trial);
        let why = format!("its number stands{how}, and its sources are to be counted");
        turn(row, "tried", &why);
    })?;
    let words = field(&row, "words");
    say(clone, &format!("The GM's complaint #{id}, \"{words}\", is judged by {}{how}. Tell them so in one line, in plain words, as theirs to correct; nothing waits on it.", told(&row)));
    Ok(format!("#{id}: the number stands{how}"))
}

// Runs the numbers of `row` at each moment not checked yet: whether one was called good. Where none is, the moments checked.
pub(super) fn missed(clone: &Path, row: &Value) -> Result<(Option<String>, usize), String> {
    let numbers = list(row, "numbers");
    let mut read = 0;
    if numbers.is_empty() || is(row, "open") {
        return Ok((None, read));
    }
    for m in list(row, "moments")
        .iter()
        .filter(|m| m["checked"] == false)
    {
        let utc = field(m, "utc");
        read += 1;
        if calls_bad(clone, numbers, utc)? == Some(false) {
            return Ok((Some(utc.to_owned()), read));
        }
    }
    Ok((None, read))
}

// Keeps what each number read last, beside the bar.
pub(super) fn keep(row: &mut Value, reads: &[Read]) {
    let old = list(row, "numbers").to_vec();
    row["numbers"] = json!([]);
    for (mut n, read) in old.into_iter().zip(reads) {
        n["last"] = json!(read.value);
        push(row, "numbers", n);
    }
}
