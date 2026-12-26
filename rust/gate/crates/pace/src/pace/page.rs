// THE PAGE A LOOK'S READER JUDGES BY (`l7r-lane/pace-<utc>.md`): of each figure past its limit, the tasks past it, the crates its seconds went to
// with cargo's own reasons, the looks before, and what was last answered. Nothing within its limit is on it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::answers::is_id;
use super::figures::{Of, Spent};
use super::limits::Limit;
use super::{git, turns};

// The tasks, and the crates, named under a figure, the most first; how many more there are is said.
// PROCESS: GUESS
const NAMED: usize = 10;
// The looks before that a figure is set beside: two days of them.
// PROCESS: GUESS
const BEFORE: usize = 12;

// Whether the task that the answer `said` names is closed: its file stands under `specs/closed` on `develop`.
fn closed(common: &Path, said: &str) -> bool {
    let mut words = said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'));
    let Some(id) = words.find(|w| is_id(w)) else {
        return false;
    };
    let files = git(
        common,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "develop",
            "--",
            "specs/closed",
        ],
    );
    let file = format!("/{id}.md");
    files.is_ok_and(|f| f.lines().any(|l| l.ends_with(&file)))
}

// The sum of `figure` in the look `row` a task finished.
fn a_task(row: &Value, figure: &str) -> Option<f64> {
    let n = u32::try_from(row["tasks"].as_array()?.len()).ok()?;
    Some(row["totals"][figure].as_f64()? / f64::from(n))
}

fn of_crate((name, of): (&String, &Of)) -> String {
    let mut why: Vec<(&String, &usize)> = of.why.iter().collect();
    why.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    let why: Vec<String> = why
        .iter()
        .take(3)
        .map(|(w, n)| format!("{w} {n}"))
        .collect();
    let tasks = of.tasks.len();
    format!(
        "- {name}: {:.0} s in {tasks} tasks; cargo's reasons: {}",
        of.secs,
        why.join(", ")
    )
}

// The part of the page on `l`.
fn figure(common: &Path, (row, spent): (&Value, &Spent), l: &Limit, before: &[Value]) -> String {
    let name = l.name.as_str();
    let mut out = format!(
        "\n## {name}\n\n{}. {}.\nWhy that limit: {}\n",
        l.says,
        l.words(),
        l.reason
    );
    let all = row["tasks"].as_array().map_or(&[][..], Vec::as_slice);
    if name == turns::NAME {
        let t = &row["turns"];
        let _ = writeln!(
            out,
            "\n{} an hour. By the session's own word {} wakes were right and {} needless; it said nothing of {}.\n",
            t["rate"], t["right"], t["needless"], t["unsaid"]
        );
        for line in t["lines"].as_array().into_iter().flatten() {
            let _ = writeln!(out, "- {}", line.as_str().unwrap_or_default());
        }
    } else {
        let value = |t: &Value| t["figures"][name].as_f64().unwrap_or_default();
        let is_past = |t: &&Value| {
            t["past"]
                .as_array()
                .is_some_and(|p| p.iter().any(|f| f == name))
        };
        let mut past: Vec<&Value> = all.iter().filter(is_past).collect();
        past.sort_by(|a, b| value(b).total_cmp(&value(a)));
        let _ = writeln!(out, "\nPast it: {} of {} tasks.\n", past.len(), all.len());
        for t in past.iter().take(NAMED) {
            let _ = writeln!(
                out,
                "- {} ({}): {:.0}; {} files, {} crates changed",
                t["task"].as_str().unwrap_or_default(),
                t["commit"].as_str().unwrap_or_default(),
                value(t),
                t["files"],
                t["crates"]
            );
        }
        let mut crates: Vec<(&String, &Of)> = spent.0.get(name).into_iter().flatten().collect();
        crates.sort_by(|a, b| b.1.secs.total_cmp(&a.1.secs));
        if !crates.is_empty() {
            let _ = writeln!(out, "\nWhere it went, of {} crates:\n", crates.len());
        }
        for c in crates.into_iter().take(NAMED) {
            let _ = writeln!(out, "{}", of_crate(c));
        }
    }
    let then = |r: &Value| {
        let was = if name == turns::NAME {
            r["turns"]["rate"].as_f64()
        } else {
            a_task(r, name)
        };
        was.map(|v| format!("{v:.1}"))
    };
    let looks: Vec<&Value> = before.iter().filter(|r| r["utc"].is_string()).collect();
    let was: Vec<String> = looks[looks.len().saturating_sub(BEFORE)..]
        .iter()
        .filter_map(|r| then(r))
        .collect();
    let now = then(row).unwrap_or_else(|| "none".to_owned());
    let unit = if name == turns::NAME {
        "An hour"
    } else {
        "A task, over all that finished"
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
        "# The look of {}\n\n{n} tasks finished since {}. Past a limit:\n",
        word("utc"),
        word("since")
    );
    for l in limits.iter().filter(|l| !row["past"][&l.name].is_null()) {
        out += &figure(common, (row, spent), l, before);
    }
    out
}
