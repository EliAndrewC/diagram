// HOW LONG PROMOTION STOOD, and what its snapshots were red in, over the day before a look: the look's own four hours would cut a long stop
// in two. `make pace-report SINCE=` asks the same of the time since a change landed, read there and then ([`since`]). The alarm while `develop` stands is the watchdog's (`lane_watch`); this is the record of it. On 2026-12-28 `develop` stood twice for over two hours.
//
// - A stretch is the time over [`STRETCH_S`] in which a change waited on `staging` and `develop` took none: from the later of the last move that
//   carried a change and the landing of the oldest change waiting, to the next such move, or to the look. `make develop-fix` puts a change onto
//   `develop` and so ends one. A change is `promotion.rs`'s: a filing under `specs/` is none, and neither is one taken out again.
// - A snapshot's kind of red is read from its whole run's output, and the first that fits is its own ([`kind`]). A run of a search in a red
//   snapshot is none.
// - A rule's finding that holds nobody is filed as a task (`lane_tier`'s `ruled.rs`, `git_tests.rs`), known by the words its header opens with. Told
//   beside them are the reds that no later snapshot could end, said with their command, and the builders' steps' tasks open for a day.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at, RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::finished::{branch, parsed, Commit};
use super::promotion::{end, landings, log, Log};
use super::{git, utc};

// PROCESS: NONE (the seconds of a day)
const DAY_S: f64 = 86_400.0;
// How long `develop` stands before it is counted: as long as the watchdog waits before it speaks of it (`lane_watch`'s `UNMOVED_S`).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
const STRETCH_S: f64 = 3_600.0;
// How far before the time asked of the moves are read, so that a stretch begun before it has its start.
// PROCESS: GUESS
const BACK_S: f64 = DAY_S;

const TEST: &str = "a failed test";
const BUILD: &str = "a crate not built";
const HOLD: &str = "a hold of the runner's own";
const RULE: &str = "a rule's red, no test failed";
const UNREAD: &str = "its output is gone";
// What the runner itself asks of a snapshot before any check (`lane_tier`'s `questions.rs`).
const HOLDS: [&str; 3] = ["taken-ids", "reverts-develop", "closing-owed"];
// What opens the header of a task filed for a builder's step, and for a crate's tests on the real git.
const STEPS: &str = "builders-step";
const GIT_TESTS: &str = "git-tests";
// Where the runner files its tasks.
const FILED: [&str; 2] = [
    "specs/open/standalone-tasks",
    "specs/closed/standalone-tasks",
];

fn min(stretch: &Value) -> f64 {
    stretch["min"].as_f64().unwrap_or_default()
}

// When each commit of `line`, the oldest first, reached `develop` by the moves of `log`; none for one that has not. With them the moves whose commit is not
// on the line, as a part of a snapshot with a change taken out of it is not.
fn arrivals(line: &[(f64, String, bool)], log: &Log) -> (Vec<Option<f64>>, Vec<f64>) {
    let place: HashMap<&str, usize> = line
        .iter()
        .enumerate()
        .map(|(n, c)| (c.1.as_str(), n))
        .collect();
    let (mut at, mut unplaced) = (Vec::new(), Vec::new());
    let oldest = line.first().map_or(f64::MAX, |c| c.0);
    for (t, v) in &log.moves {
        match place.get(end(v)) {
            Some(n) if *n >= at.len() => at.resize(n + 1, Some(*t)),
            Some(_) => {}
            None if *t >= oldest => unplaced.push(*t),
            None => {}
        }
    }
    at.resize(line.len(), None);
    (at, unplaced)
}

// The stretches that end from `since` to `now`, the oldest first; none where git shows no move of these days.
fn stretches(common: &Path, log: &Log, (since, now): (f64, f64)) -> Option<Vec<Value>> {
    let from = since - BACK_S;
    let recent = log.moves.iter().filter(|(t, _)| *t >= from);
    let starts = recent.filter_map(|(_, v)| v["from"].as_str());
    // with no move in those days, all that landed since the last one waits
    let starts = starts.chain(log.moves.last().map(|(_, v)| end(v)));
    let tip = branch(common);
    let newest_first = starts
        .into_iter()
        .find_map(|s| landings(common, &format!("{s}..{tip}")).ok())?;
    let line: Vec<(f64, String, bool)> = newest_first
        .into_iter()
        .rev()
        .map(|c| {
            let real = c.real(&log.out);
            (c.at, c.commit.0, real)
        })
        .collect();
    let (arrived, unplaced) = arrivals(&line, log);
    let real: Vec<(f64, f64)> = line
        .iter()
        .zip(arrived)
        .filter(|(c, _)| c.2 && c.0 < now)
        .map(|(c, at)| (c.0, at.unwrap_or(f64::MAX)))
        .collect();
    let mut took: Vec<f64> = real.iter().map(|c| c.1).filter(|t| *t < now).collect();
    took.extend(unplaced.iter().chain(&log.fixes).filter(|t| **t >= from));
    // a stretch that began before the moves read has the last move before them
    let earlier = log.moves.iter().rfind(|(t, _)| *t < from);
    took.extend([earlier.map_or(from, |(t, _)| *t), now]);
    took.sort_by(f64::total_cmp);
    took.dedup();
    let one = |w: &[f64]| {
        let (last, next) = (w[0], w[1]);
        let waiting = real.iter().filter(|c| c.0 < next && c.1 >= next);
        let landed: Vec<f64> = waiting.map(|c| c.0).collect();
        let start = landed.iter().copied().reduce(f64::min)?.max(last);
        (next > since && next - start > STRETCH_S).then(|| {
            json!({"from": utc(start), "to": utc(next), "min": (next - start) / 60.0, "waiting": landed.len()})
        })
    };
    Some(took.windows(2).filter_map(one).collect())
}

// What the red run `v` was red in, told by its output: a test that failed before a crate that did not build, and either before what no code
// is at fault in.
fn kind(v: &Value) -> &'static str {
    let red: Vec<&str> = v["red"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let Ok(output) = std::fs::read(v["attempt"].as_str().unwrap_or_default()) else {
        return UNREAD;
    };
    let output = String::from_utf8_lossy(&output);
    if output.contains("test result: FAILED") || red.contains(&"hooks-changed") {
        TEST
    } else if output.contains("could not compile") {
        BUILD
    } else if red.iter().any(|r| HOLDS.contains(r)) {
        HOLD
    } else {
        RULE
    }
}

// How many whole snapshots ran from `since` on, how many were red, and those by kind.
fn snapshots(log: &Log, since: f64) -> Value {
    let mut last: BTreeMap<&str, &Value> = BTreeMap::new();
    let ran = log.runs.iter().filter(|(t, _)| *t >= since);
    for (_, v) in ran.filter(|(_, v)| v["prefix"].is_null()) {
        // one run again after a stop is told by its last run
        last.insert(v["id"].as_str().unwrap_or_default(), v);
    }
    let red = |v: &&&Value| v["code"].as_i64().is_some_and(|c| c != 0);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for v in last.values().filter(red) {
        *kinds.entry(kind(v)).or_default() += 1;
    }
    json!({"ran": last.len(), "red": kinds.values().sum::<usize>(), "kinds": kinds})
}

// All the tasks on `staging` ever filed for a rule's finding, by what it was of, and how many of the builders' steps' are open a day after their
// filing.
fn filed(common: &Path, now: f64) -> Result<Value, String> {
    let rev = branch(common);
    let of = |mark: &str| {
        let header = format!("^watch: {mark} ");
        let mut words = vec!["grep", "-l", "-E", &header, &rev, "--"];
        words.extend(FILED);
        // git grep that finds nothing says so by its exit alone
        let said = git(common, &words).unwrap_or_default();
        let paths = said.lines().filter_map(|l| l.split_once(':'));
        paths.map(|(_, p)| p.to_owned()).collect::<Vec<String>>()
    };
    let steps = of(STEPS);
    let open: Vec<&String> = steps
        .iter()
        .filter(|p| p.starts_with("specs/open/"))
        .collect();
    // git is asked when they were filed only where one is open, since that reads the whole history of their paths
    let mut young = BTreeSet::new();
    if !open.is_empty() {
        let mut words = vec!["log", &rev, "--diff-filter=A", "--name-only"];
        words.extend(["--format=%x01%H %ct", "--"]);
        words.extend(open.iter().map(|p| p.as_str()));
        let all = parsed(&git(common, &words)?);
        let late = |c: &Commit| c.1.parse::<f64>().is_ok_and(|t| t > now - DAY_S);
        young.extend(all.into_iter().filter(late).flat_map(|c| c.2));
    }
    let old = open.iter().filter(|p| !young.contains(**p)).count();
    Ok(json!({"steps": steps.len(), "git_tests": of(GIT_TESTS).len(), "steps_old": old}))
}

// How promotion stood in the day before `now`, by the lane's `log`.
pub(super) fn read(common: &Path, log: &Log, now: f64) -> Value {
    over(common, log, (now - DAY_S, now))
}

// How promotion stood from `since` to `now`; a part is null where git does not say it.
fn over(common: &Path, log: &Log, (since, now): (f64, f64)) -> Value {
    json!({
        "stretches": stretches(common, log, (since, now)),
        "snapshots": snapshots(log, since),
        "filed": filed(common, now).ok(),
        "told": log.told,
    })
}

// The kinds of red of `snapshots`, the most first, in words.
fn kinds(snapshots: &Value) -> String {
    let all = snapshots["kinds"].as_object().into_iter().flatten();
    let mut all: Vec<(&String, u64)> = all.map(|(k, n)| (k, n.as_u64().unwrap_or(0))).collect();
    all.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let all: Vec<String> = all.iter().map(|(k, n)| format!("{k} {n}")).collect();
    if all.is_empty() {
        String::new()
    } else {
        format!(" ({})", all.join(", "))
    }
}

// The words on it in the line of the look `row`; none for a look that did not read it. The looks of a process change read their figures by the
// names here.
#[must_use]
pub fn line(row: &Value) -> Option<String> {
    let said = words(&row["promotion"]["stood"]);
    (!said.is_empty()).then(|| format!("in the day before: {said}"))
}

// `make pace-report SINCE=<since>`: how promotion stood from then to `now`, read from the log as it is and not from a kept look. The looks at a
// change that is to end the stops ask it from the change's landing, so that no stop before it is counted.
//
// # Errors
// The lane's log cannot be read.
pub fn since(common: &Path, since: f64, now: f64) -> Result<String, String> {
    let log = log(common, now).ok_or("karo-lane/lane.jsonl cannot be read")?;
    let said = words(&over(common, &log, (since, now)));
    Ok(format!("since {}: {said}\n", utc(since)))
}

// What was read of it, `of`, in words.
fn words(of: &Value) -> String {
    let mut out = Vec::new();
    if let Some(all) = of["stretches"].as_array() {
        let each: Vec<String> = all.iter().map(|s| format!("{:.0} min", min(s))).collect();
        let each = if each.is_empty() {
            String::new()
        } else {
            format!(" ({})", each.join(", "))
        };
        out.push(format!("promotion-stood-over-an-hour {}{each}", all.len()));
    }
    let ran = &of["snapshots"];
    if let (Some(n), Some(red)) = (ran["ran"].as_u64(), ran["red"].as_u64()) {
        out.push(format!("snapshots-red {red} of {n}{}", kinds(ran)));
    }
    let filed = &of["filed"];
    if let Some(steps) = filed["steps"].as_u64() {
        let told = of["told"].as_u64().unwrap_or_default();
        out.push(format!(
            "of all time: steps-filed-or-reds-told {} ({steps} tasks for builders' steps, {told} reds told with their command; beside them {} tasks for tests on the real git)  steps-filed-open-a-day {}",
            steps + told,
            filed["git_tests"],
            filed["steps_old"]
        ));
    }
    out.join("  ")
}

// The page's part on it, for the reader of the look `row`; empty where promotion stood nowhere and no snapshot was red.
#[must_use]
pub fn part(row: &Value) -> String {
    let of = &row["promotion"]["stood"];
    let stretches = of["stretches"].as_array().map_or(&[][..], Vec::as_slice);
    let ran = &of["snapshots"];
    let red = ran["red"].as_u64().unwrap_or_default();
    if stretches.is_empty() && red == 0 {
        return String::new();
    }
    let mut out = String::from("\n## Promotion in the day before, held to no limit here\n\n");
    for s in stretches {
        let word = |k: &str| s[k].as_str().unwrap_or_default();
        let _ = writeln!(
            out,
            "- `develop` took no code from {} to {}, {:.0} min, with {} changes waiting at the end",
            word("from"),
            word("to"),
            min(s),
            s["waiting"]
        );
    }
    let _ = writeln!(
        out,
        "- {red} of {} whole snapshots red{}",
        ran["ran"],
        kinds(ran)
    );
    out
}
