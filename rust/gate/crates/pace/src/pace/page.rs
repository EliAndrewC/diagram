// THE PAGE A LOOK'S READER JUDGES BY (`karo-lane/pace-<utc>.md`): of each figure past its limit, the tasks past it, the crates its seconds went to
// with cargo's own reasons, the looks before, and what was last answered; and of each closed speed task whose figure has not fallen, what the figure
// was and is; and every step of one task ([`walk`]). Nothing else is on it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::answers::is_id;
use super::figures::{Of, Spent, EACH};
use super::limits::Limit;
use super::minutes;
use super::{git, mends, promotion, refused, slower, stood, turns, walk};

// The tasks, and the crates, named under a figure, the most first; how many more there are is said.
// PROCESS: GUESS
const NAMED: usize = 10;
// The looks before that a figure is set beside: two days of them.
// PROCESS: GUESS
const BEFORE: usize = 12;

// Whether the task that the answer `said` names is closed: its file stands in a `closed` folder of `specs` on `develop`, a feature's own while the
// feature is open.
fn closed(common: &Path, said: &str) -> bool {
    let mut words = said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'));
    let Some(id) = words.find(|w| is_id(w)) else {
        return false;
    };
    is_closed(&closed_files(common), id)
}

// The files of `specs` on `develop`, a line each; none where git does not say.
#[must_use]
pub fn closed_files(common: &Path) -> String {
    let words = ["ls-tree", "-r", "--name-only", "develop", "--", "specs"];
    git(common, &words).unwrap_or_default()
}

// Whether the file of the task `id` stands in a `closed` folder among `files`.
#[must_use]
pub fn is_closed(files: &str, id: &str) -> bool {
    let file = format!("/{id}.md");
    let is = |l: &str| l.contains("/closed/") && l.ends_with(&file);
    files.lines().any(is)
}

// A crate and the seconds it took, in how many of `unit`.
fn of_crate((name, of): (&String, &Of), unit: &str) -> String {
    let mut why: Vec<(&String, &usize)> = of.why.iter().collect();
    why.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    let why: Vec<String> = why
        .iter()
        .take(3)
        .map(|(w, n)| format!("{w} {n}"))
        .collect();
    let tasks = of.tasks.len();
    format!(
        "- {name}: {:.0} s in {tasks} {unit}; cargo's reasons: {}",
        of.secs,
        why.join(", ")
    )
}

// The crates that the seconds of `name` went to, the most first.
fn crates(spent: &Spent, name: &str, unit: &str) -> String {
    let mut crates: Vec<(&String, &Of)> = spent.0.get(name).into_iter().flatten().collect();
    crates.sort_by(|a, b| b.1.secs.total_cmp(&a.1.secs));
    let mut out = String::new();
    if !crates.is_empty() {
        let _ = writeln!(out, "\nWhere it went, of {} crates:\n", crates.len());
    }
    for c in crates.into_iter().take(NAMED) {
        let _ = writeln!(out, "{}", of_crate(c, unit));
    }
    out
}

// The session's turns, a line each.
fn of_turns(t: &Value) -> String {
    let mut out = format!(
        "\n{} an hour. By the session's own word {} wakes were right and {} needless; it said nothing of {}.\n\n",
        t["rate"], t["right"], t["needless"], t["unsaid"]
    );
    for line in t["lines"].as_array().into_iter().flatten() {
        let _ = writeln!(out, "- {}", line.as_str().unwrap_or_default());
    }
    out
}

// What promotion carried, and where its minutes went or which changes waited longest.
fn of_promotion((row, spent): (&Value, &Spent), name: &str, before: &[Value]) -> String {
    let p = &row["promotion"];
    let number = |r: &Value, k: &str| r["promotion"][k].as_f64();
    let rates: Vec<String> = before
        .iter()
        .filter_map(|r| number(r, "tasks_an_hour").map(|v| format!("{v:.1}")))
        .collect();
    let mut out = format!(
        "\n{}; the looks before, the oldest first: {}. {} changes wait on staging, the longest for {:.0} min.\n",
        promotion::said(row).unwrap_or_default(),
        if rates.is_empty() { "none yet".to_owned() } else { rates[rates.len().saturating_sub(BEFORE)..].join(", ") },
        p["waiting"],
        number(row, "waiting_longest").unwrap_or_default()
    );
    if name == promotion::COMPILE {
        let _ = writeln!(
            out,
            "\n{:.0} min of compiling in {} builds.",
            number(row, "compile_min").unwrap_or_default(),
            p["builds"]
        );
        return out + &crates(spent, name, "builds");
    }
    out += "\nThe longest waits:\n\n";
    for l in p["longest"].as_array().into_iter().flatten() {
        let _ = writeln!(out, "- {}", l.as_str().unwrap_or_default());
    }
    out
}

// The tasks past the figure `name`, and the crates its seconds went to.
fn of_tasks((row, spent): (&Value, &Spent), name: &str) -> String {
    let all = row["tasks"].as_array().map_or(&[][..], Vec::as_slice);
    let value = |t: &Value| t["figures"][name].as_f64().unwrap_or_default();
    let is_past = |t: &&Value| {
        t["past"]
            .as_array()
            .is_some_and(|p| p.iter().any(|f| f == name))
    };
    let mut past: Vec<&Value> = all.iter().filter(is_past).collect();
    past.sort_by(|a, b| value(b).total_cmp(&value(a)));
    let mut out = format!("\nPast it: {} of {} tasks.\n\n", past.len(), all.len());
    for t in past.iter().take(NAMED) {
        let _ = writeln!(
            out,
            "- {} ({}): {}; {} files, {} crates changed, {} code lines and {} of tests{}",
            t["task"].as_str().unwrap_or_default(),
            t["commit"].as_str().unwrap_or_default(),
            (value(t) * 10.0).round() / 10.0,
            t["files"],
            t["crates"],
            t["lines"],
            t["test_lines"],
            if t["size"] == t["lines"] {
                ""
            } else {
                ", sized by both: the work was in the tests"
            }
        );
    }
    if name == minutes::BETWEEN {
        let held = |t: &Value| t["figures"][minutes::HELD_OFF].as_f64().unwrap_or_default();
        for t in all.iter().filter(|t| held(t) > 0.0) {
            let task = t["task"].as_str().unwrap_or_default();
            let _ = writeln!(
                out,
                "- left out of it: {task} was held off for {:.1}",
                held(t)
            );
        }
    }
    if minutes::sized(name) {
        let of_size = |t: &&Value| t["figures"][name].is_number();
        out += &minutes::went_to(&all.iter().filter(of_size).collect::<Vec<_>>());
    }
    out + &crates(spent, name, "tasks")
}

// The part of the page on `l`.
fn figure(common: &Path, seen: (&Value, &Spent), l: &Limit, before: &[Value]) -> String {
    let (row, name) = (seen.0, l.name.as_str());
    let mut out = format!(
        "\n## {name}\n\n{}; {}.\nWhy that limit: {}\n",
        l.says,
        l.words(),
        l.reason
    );
    out += &match name {
        turns::NAME => of_turns(&row["turns"]),
        promotion::COMPILE | promotion::WAIT => of_promotion(seen, name, before),
        slower::NAME => slower::page(&row["tests"]),
        refused::NAME => {
            let files = closed_files(common);
            refused::page(&row["refused"], |id| is_closed(&files, id))
        }
        _ => of_tasks(seen, name),
    };
    let then = |r: &Value| mends::of(r, name).map(|(sum, n)| format!("{:.1}", sum / n));
    let looks: Vec<&Value> = before.iter().filter(|r| r["utc"].is_string()).collect();
    let was: Vec<String> = looks[looks.len().saturating_sub(BEFORE)..]
        .iter()
        .filter_map(|r| then(r))
        .collect();
    let now = then(row).unwrap_or_else(|| "none".to_owned());
    let unit = match name {
        turns::NAME => "An hour",
        promotion::COMPILE | promotion::WAIT => "A change",
        EACH => "A task, over those that have it",
        n if minutes::sized(n) => "A task, over those of that size",
        slower::NAME | refused::NAME => "A look",
        _ => "A task, over all that finished",
    };
    let was = if was.is_empty() {
        "none yet".to_owned()
    } else {
        was.join(", ")
    };
    let _ = writeln!(
        out,
        "\n{unit}: {now} now; the looks before, the oldest first: {was}"
    );
    let answered = before
        .iter()
        .rev()
        .find_map(|r| Some((r["answered"].as_str()?, r["answers"][name].as_str()?)));
    if let Some((at, said)) = answered {
        let state = if closed(common, said) {
            " (that task is closed since, and the figure is past its limit all the same)"
        } else {
            ""
        };
        let _ = writeln!(out, "Last answered, to the look of {at}: {said}{state}");
    }
    out
}

// The page of the look `row`, `before` the rows before it.
#[must_use]
pub fn text(
    common: &Path,
    (row, spent): (&Value, &Spent),
    limits: &[Limit],
    before: &[Value],
) -> String {
    let word = |k: &str| row[k].as_str().unwrap_or_default();
    let n = row["tasks"].as_array().map_or(0, Vec::len);
    let mut out = format!(
        "# The look of {}\n\n{n} tasks finished since {}. Past a limit, or not lowered by the task that was to lower it:\n",
        word("utc"),
        word("since")
    );
    if let Some(load) = row["load"].as_str() {
        let _ = writeln!(out, "\nBefore a time here is laid to a task: {load} (\"before\" is the day before these hours.)");
    }
    for l in limits.iter().filter(|l| !row["past"][&l.name].is_null()) {
        out += &figure(common, (row, spent), l, before);
    }
    out += &stood::part(row);
    out += &walk::part(row);
    for (task, _) in row["mends"].as_object().into_iter().flatten() {
        let _ = writeln!(out, "\n## {task}\n\n{}.", mends::said(row, task));
    }
    out
}
