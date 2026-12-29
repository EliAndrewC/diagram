// THE STEPS OF A BUILDER THAT THEIR READER REFUSED AND THAT STILL RUN, from the rows of the steps' list: how many, their minutes a day as the rows
// state them, and since when. Nobody was told of 26 such steps on 2026-12-28 until the GM asked. A row leaves the count when it is taken out of the
// list, its `state` is `out`, or a reader adopts it.
//
// The figure held to a limit is those that ran on for a day after their verdict. A verdict has a date and no hour, so the day is counted from
// the end of that date.
// PROCESS: BUILDER_STEP_WEIGHED.refused_taken_out_next

use std::fmt::Write as _;

use karo_os::iso::parse;
use serde_json::{json, Value};

pub const NAME: &str = "steps-refused-a-day-on";
// PROCESS: NONE (the seconds of a day)
const DAY_S: f64 = 86_400.0;

fn text<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field].as_str().unwrap_or_default()
}

// The refused steps of the list `rows` at `now`, the dearest first; null where there is no list.
#[must_use]
pub fn read(rows: Option<&[Value]>, now: f64) -> Value {
    let Some(rows) = rows else {
        return Value::Null;
    };
    let stands = |r: &&Value| r["judged"]["verdict"] == "refuse" && r["state"] != "out";
    let min = |r: &Value| r["min"].as_f64().unwrap_or_default();
    let of = |r: &Value| {
        let on = text(&r["judged"], "on");
        let day = parse(&format!("{on}T00:00:00Z"));
        let old = day.is_none_or(|d| now >= d + 2.0 * DAY_S);
        json!({"step": r["step"], "min": r["minutes_day"], "on": on, "task": r["task"], "old": old})
    };
    let mut each: Vec<Value> = rows.iter().filter(stands).map(of).collect();
    each.sort_by(|a, b| min(b).total_cmp(&min(a)));
    json!({
        "steps": each.len(),
        "min": each.iter().map(min).fold(0.0, |a, b| a + b),
        "since": each.iter().map(|r| text(r, "on")).min(),
        "old": each.iter().filter(|r| r["old"] == true).count(),
        "each": each,
    })
}

// The refused steps on the line of the look `row`; none where no list was read.
#[must_use]
pub fn line(row: &Value) -> Option<String> {
    let of = &row["refused"];
    let steps = of["steps"].as_u64()?;
    let since = of["since"].as_str();
    let since = since.map_or_else(String::new, |d| format!(", the first since {d}"));
    let min = of["min"].as_f64().unwrap_or_default();
    Some(format!("steps-refused {steps} ({min:.0} min a day{since})"))
}

// The page's part on them, `closed` telling whether a task is.
pub fn page(of: &Value, closed: impl Fn(&str) -> bool) -> String {
    let mut out = String::from(
        "\nRefused and still run, the dearest first by the minutes a day their rows state:\n\n",
    );
    for r in of["each"].as_array().into_iter().flatten() {
        let task = match text(r, "task") {
            "" => "no task named".to_owned(),
            t if closed(t) => format!("{t}, which is closed"),
            t => t.to_owned(),
        };
        let late = if r["old"] == true {
            " - OVER A DAY"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "- {}: {:.1} min, refused {}; {task}{late}",
            text(r, "step"),
            r["min"].as_f64().unwrap_or_default(),
            text(r, "on")
        );
    }
    out
}
