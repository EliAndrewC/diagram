// THE HAND FIXES JUDGED. A fix made by hand had no reviewer, so the process rule it answered for is judged at its first look, about an hour
// after it came to `develop`: every fix due and unjudged goes to one `rule-check`, each on the bundle `make hand-fix DO=bundle` makes of it.
// The sums of the speed-ups among them go to one `spec-fidelity`, on `DO=bundle-sum` ([`sums`]), and neither waits for the other. What
// would have blocked a plan is filed as a task, and nothing is undone.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look

use karo_gate_plan::plan::hand_fix;
use karo_gate_plan::plan::questions::should;
use karo_gate_plan::plan::rule::split;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::super::kept::{self, moved, ASKED, ENDED, HAND, IDLE, SUMS};
use super::super::take::{Standing, World};
use super::super::words;
use super::landed::note;
use super::{count, day_of, failing, keep, open, why};

// How often in a UTC day an asking about the hand fixes may leave some unjudged before a task is filed for it.
// PROCESS: GUESS
const TRIES: u64 = 3;
// How long a hand fix may stand on `develop` unjudged before it is counted as missed.
// PROCESS: NONE - a day
pub const DAY_S: f64 = 86_400.0;

// The time the fix `row` reached `develop`; none while it has not.
fn landed(w: &World, promoted: &[(f64, String)], row: &Value) -> Option<(f64, String)> {
    w.start(promoted, "", &json!({"landed": words(row, "commit")}))
}

// Whether anything of the kept `row` is still to be judged.
pub fn any_waits(row: &Value) -> bool {
    hand_fix::rule_waits(row) || hand_fix::sum_waits(row)
}

// The kept fixes of which `waits` holds, each with the start of its looks where it is on `develop`.
pub fn unjudged(w: &World, waits: fn(&Value) -> bool) -> Vec<(Value, Option<(f64, String)>)> {
    let mut all = hand_fix::all(w.common);
    all.retain(waits);
    if all.is_empty() {
        return Vec::new();
    }
    let promoted = super::super::take::promoted(w.common);
    let with = |r: Value| {
        let start = landed(w, &promoted, &r);
        (r, start)
    };
    all.into_iter().map(with).collect()
}

// Whether the first look of a fix that reached `develop` at `start` is due.
fn first_due(w: &World, start: Option<(f64, String)>) -> bool {
    let one = Standing {
        ident: String::new(),
        trigger: Value::Null,
        records: String::new(),
        last: 0,
        start,
    };
    w.due(&one).is_some()
}

// What one agent judges of the landed fixes: the asking's file, which fixes wait for it, what makes a fix's bundle, and its name in words.
struct Part {
    name: &'static str,
    waits: fn(&Value) -> bool,
    make: &'static str,
    what: &'static str,
}

const RULES: Part = Part {
    name: HAND,
    waits: hand_fix::rule_waits,
    make: "bundle",
    what: "the process rule of fixes made by hand",
};
const SUMMED: Part = Part {
    name: SUMS,
    waits: hand_fix::sum_waits,
    make: "bundle-sum",
    what: "the sum of landed speed-ups",
};

// The hand fixes: what the last agents ruled is filed, and one is asked about the rule of all that are due.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look
pub fn pass(w: &World) -> Result<String, String> {
    let mut v = kept::read(w.common, HAND);
    if open(&v) {
        return Ok(String::new());
    }
    file_blocked(w, &mut v)?;
    note(w)?;
    ask(w, v, &RULES)
}

// The landed speed-ups: one agent is asked about the sums of all that are due. [`pass`] files what it refuses.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look
pub fn sums(w: &World) -> Result<String, String> {
    let v = kept::read(w.common, SUMS);
    if open(&v) {
        return Ok(String::new());
    }
    ask(w, v, &SUMMED)
}

// The end of the last agent of `part`, whose asking is `v`, taken, and one asked about all that are due.
fn ask(w: &World, mut v: Value, part: &Part) -> Result<String, String> {
    let (name, what) = (part.name, part.what);
    let today = day_of(w.now);
    let waits = unjudged(w, part.waits);
    if words(&v, "state") == ENDED {
        let asked: Vec<&str> = v["about"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let left: Vec<&str> = waits
            .iter()
            .map(|(r, _)| words(r, "commit"))
            .filter(|c| asked.contains(c))
            .collect();
        let failed = if left.is_empty() {
            0
        } else {
            count(&v, "failed") + 1
        };
        if failed == TRIES {
            keep(w, &failing(
                &format!("{what} unjudged {today}"),
                &format!("the judging of {what} gives no verdict"),
                &format!("{TRIES} agents asked on {today} to judge {what} left these unjudged: {}; the last ended at {}, {}", left.join(", "), words(&v, "log"), why(&v)),
            ))?;
        }
        let ever = count(&v, "failures") + u64::from(failed > 0);
        v = moved(
            &v,
            IDLE,
            w.now,
            &[("failed", json!(failed)), ("failures", json!(ever))],
        );
        kept::write(w.common, name, &v)?;
    }
    let failed = if words(&v, "day") == today {
        count(&v, "failed")
    } else {
        0
    };
    if failed >= TRIES {
        return Ok(String::new());
    }
    let due = waits
        .into_iter()
        .filter(|(_, start)| first_due(w, start.clone()));
    let (mut about, mut prompt, mut unmade) = (Vec::new(), String::new(), Vec::new());
    for (row, _) in due {
        let commit = words(&row, "commit").to_owned();
        match (w.run)(&format!("hand-fix COMMIT={commit} DO={}", part.make)) {
            Some(dispatch) => {
                prompt += &format!("\n\n{}", dispatch.trim());
                about.push(commit);
            }
            None => unmade.push(commit),
        }
    }
    let n = about.len();
    if n > 0 {
        let prompt = format!("Fixes made by hand, small changes, or changes of documents alone have landed with no reviewer: {n}. Judge each by itself, as its own MANIFEST says, and record its verdict before you open the next. Nobody answers you, and there is no second round.{prompt}");
        let more = [
            ("prompt", json!(prompt)),
            ("about", json!(about)),
            ("day", json!(today)),
            ("failed", json!(failed)),
            ("why", Value::Null),
        ];
        kept::write(w.common, name, &moved(&v, ASKED, w.now, &more))?;
    }
    if !unmade.is_empty() {
        return Err(format!(
            "make hand-fix DO={} made no bundle of {}",
            part.make,
            unmade.join(", ")
        ));
    }
    Ok(if n > 0 {
        format!("process-looks: {n} hand fix(es) to be judged, {what}\n")
    } else {
        String::new()
    })
}

// What the decisions `all` of a verdict say, in one line.
fn against(all: &[&Value]) -> String {
    let said = all
        .iter()
        .map(|d| format!("{}: {}", words(d, "summary"), words(d, "why")));
    said.collect::<Vec<_>>().join("; ").replace('\n', " ")
}

// The task that goes on with the landed speed-up of the kept `row`, whose sum was refused for `why`.
fn goes_on(row: &Value, id: &Value, why: &str) -> Filing {
    let sum = words(row, hand_fix::SUM).replace('\n', " ");
    let task = sum.split(": ").next().unwrap_or_default();
    let commit: String = words(row, "commit").chars().take(12).collect();
    let note =
        format!("{task} ({commit}) landed with a sum its judge refused: {why}. Its sum: {sum}");
    Filing {
        key: format!("speed-up's sum {id}"),
        mark: format!("speed-up {commit} whose sum did not hold"),
        title: format!("{task}'s speed-up goes on, from what its work should take: {note}"),
        note,
        asks: "The speed-up has landed and stands. Work out what its work should take, by question 12 of docs/process/question-lists/speed-ups.md: each thing it must read, start, compute or write, with its size or count and its rate. Then say how many times above that it stands today, and close the gap where it is ten or more.".to_owned(),
        rule: should::SERVES.to_owned(),
        ..Filing::default()
    }
}

// A task for each fix ruled BLOCKED for more than a name that has none, and one for all the small changes so ruled, noted in `v`.
fn file_blocked(w: &World, v: &mut Value) -> Result<(), String> {
    let mut had: Vec<Value> = v["filed"].as_array().cloned().unwrap_or_default();
    let before = had.len();
    let rows = hand_fix::all(w.common);
    let both = [("verdict", ""), (hand_fix::SUM_VERDICT, " sum")];
    for (row, (key, part)) in rows.iter().flat_map(|r| both.map(|b| (r, b))) {
        let verdict = &row[key];
        // answers kept anew are a new asking of the same commit
        let id = json!(format!(
            "{} {}{part}",
            words(row, "commit"),
            words(row, "kept")
        ));
        if verdict["verdict"] != "BLOCKED" || had.contains(&id) {
            continue;
        }
        let ruled = verdict["decisions"].as_array().into_iter().flatten();
        let blocked = ruled.filter(|d| d["ruling"] == "NOT LEGITIMATE");
        let (sums, rest): (Vec<&Value>, Vec<&Value>) =
            blocked.partition(|d| hand_fix::rules_on_sum(d));
        if !sums.is_empty() {
            keep(w, &goes_on(row, &id, &against(&sums)))?;
        }
        // a name left out asks nothing of work that has landed (S2117)
        let mut of_rule = verdict.clone();
        of_rule["decisions"] = json!(rest);
        if rest.is_empty() || hand_fix::names_alone(&of_rule) {
            if !sums.is_empty() {
                had.push(id);
            }
            continue;
        }
        let against = against(&rest);
        let found = words(&verdict["process_rule"][0], "rule");
        let commit: String = words(row, "commit").chars().take(12).collect();
        let note = format!("{commit} ({}), unreviewed, answered `{}` for its rule; the reviewer found `{found}`: {}", words(row, "subject"), words(row, "rule"), against).replace('\n', " ");
        // the small changes share one open task, so that one builder mends what several left
        let mark = if row["small"] == true {
            "small changes whose process rule did not hold".to_owned()
        } else {
            format!("hand fix {commit}")
        };
        keep(w, &Filing {
            key: format!("hand fix {id}"),
            mark,
            title: format!("a landed change would have been stopped by a plan review: {note}"),
            note,
            asks: "The fix has landed and stands. Read the verdict in karo-hand-fixes/ of the git common directory, then what it found: an earlier attempt that fell short, or a rule that does not fit. Mend what follows from it.".to_owned(),
            rule: split(found).map(|_| format!("changes {found}")).unwrap_or_default(),
            ..Filing::default()
        })?;
        had.push(id);
    }
    if had.len() > before {
        v["filed"] = json!(had);
        kept::write(w.common, HAND, v)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
