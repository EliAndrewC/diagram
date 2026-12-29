// THE LOOK AT FINISHED TASKS: every four hours, what the tasks finished since the last look took, held against what each one's own change
// needed, so that what slows the builders or makes the session chatty is found within hours and not when the GM asks. In the night of
// 2026-12-26 compiling went from 2.3 to 8.4 minutes a small change, and a report asked for the evening before was all that showed it.
//
// It builds nothing and starts no builder (the GM, 2026-12-26, of a standard change timed over and over: "That sounds really heavy ... we
// might overfit to that same 4-line change"). It reads what is written down already: the log of finished tasks ([`finished`]), their commits
// and the crates' manifests ([`crates`]), the build lines ([`lines`]) and the session's turns ([`turns`]). Each task's figures ([`figures`])
// are held to the limits of `.settings/pace.json` ([`limits`]), and so are the turns, promotion's two ([`promotion`])
// the crates whose tests grew slow ([`slower`]) and the refused steps that still run ([`refused`]), which are of no task but of the whole look ([`whole`]).
// The factory's ties to the project it works on that came onto `develop` since are filed as they are found ([`new_ties`]).
//
// A look that the lane's runner started (`make pace KEEP=1`) is a row of `karo-lane/pace.jsonl`, held to the settings of `develop`; any other call
// prints its figures and keeps nothing ([`settings`]): a builder's own once cut a look short and set it against its tree's old list of steps.
// Where a figure is past its limit the row names it, and a page for one reader is written ([`page`]);
// the lane's runner (`lane_dispatch`'s `dispatch/run/pace.rs`) starts that reader, `.claude/agents/pace-look.md`, and hands its last message to
// `make pace-answered` ([`answers`]). A closed speed task whose figure has not fallen is named beside them ([`mends`]). A look with nothing to name
// starts nobody. One task of each look, the median, has its every step held to what the step should take ([`walk`]).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::scatter;
use karo_gate_core::Reply;
use karo_lane_facts::machine_load;
use karo_lane_facts::watch_filing::Filing;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

pub mod answers;
pub mod before;
pub mod changed;
pub mod crates;
pub mod figures;
pub mod finished;
pub mod held_off;
pub mod limits;
pub mod lines;
pub mod mends;
pub mod minutes;
pub mod new_ties;
pub mod page;
pub mod promotion;
pub mod refused;
pub mod settings;
pub mod slower;
pub mod small;
pub mod starts;
pub mod stood;
pub mod turns;
pub mod usual;
pub mod walk;

use limits::Limit;
use settings::Settings;

// The rows, in the lane's directory.
pub const ROWS: &str = "pace.jsonl";
// The hours of a look with none before it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
const FIRST_S: f64 = 14_400.0;
// The looks in a row without one of its inputs after which a task is filed: twelve hours, as the runner's own for looks that never come.
// PROCESS: GUESS
const LACKING: usize = 3;
// The looks `make pace-report` prints: two days of them.
// PROCESS: NONE - how much a report prints
const SHOWN: usize = 12;

// What a look reads: the clone, the tree whose settings a look that is only printed holds to and where `make` is asked, and by what `make`.
pub struct Place {
    pub common: PathBuf,
    pub tree: PathBuf,
    pub make: PathBuf,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn utc(t: f64) -> String {
    karo_os::iso::utc(t.max(0.0) as u64)
}

// `git` in `dir`, its output.
//
// # Errors
// Git's own words.
pub fn git(dir: &Path, words: &[&str]) -> Result<String, String> {
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(dir).args(words));
    let out = out.map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    Err(format!("git {}: {why}", words.join(" ")))
}

// The rows of `common`, the oldest first: looks, and the answers to them.
#[must_use]
pub fn rows(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(lane_dir(common).join(ROWS)).unwrap_or_default();
    let read = text.lines().filter_map(|l| serde_json::from_str(l).ok());
    read.collect()
}

fn keep(common: &Path, row: &Value) -> Result<(), String> {
    let at = lane_dir(common).join(ROWS);
    let file = std::fs::File::options().create(true).append(true).open(&at);
    file.and_then(|mut f| writeln!(f, "{row}"))
        .map_err(|e| format!("{}: {e}", at.display()))
}

// The page written for the reader of the look at `utc`.
#[must_use]
pub fn page_of(common: &Path, utc: &str) -> PathBuf {
    lane_dir(common).join(format!("pace-{}.md", utc.replace(':', "")))
}

// The figures of the whole look, which no task has.
const WHOLE: [&str; 5] = [
    turns::NAME,
    promotion::COMPILE,
    promotion::WAIT,
    slower::NAME,
    refused::NAME,
];

// The figure `name` of the whole look `row`, where it is one and the look has it.
#[must_use]
pub fn whole(row: &Value, name: &str) -> Option<f64> {
    if name == turns::NAME {
        row["turns"]["rate"].as_f64()
    } else if name == slower::NAME {
        row["tests"]["slower"].as_f64()
    } else if name == refused::NAME {
        row["refused"]["old"].as_f64()
    } else {
        row["promotion"][name].as_f64()
    }
}

// The figures past their limits in the look `row`, each with the tasks it was past in: none for one of the whole look.
fn past_in(row: &Value, limits: &[Limit]) -> BTreeMap<String, usize> {
    let mut past = BTreeMap::new();
    let tasks = row["tasks"].as_array().map_or(&[][..], Vec::as_slice);
    for l in limits {
        let is = |t: &&Value| {
            let of = t["past"].as_array();
            of.is_some_and(|p| p.contains(&json!(l.name)))
        };
        let n = tasks.iter().filter(is).count();
        if n > 0 || whole(row, &l.name).is_some_and(|v| v > l.at(0)) {
            past.insert(l.name.clone(), n);
        }
    }
    past
}

// The sum of each figure over `tasks`, those that have it: the figures with a limit, and those told without.
fn totals(tasks: &[Value], limits: &[Limit]) -> Value {
    let mut out = serde_json::Map::new();
    let limited = limits.iter().map(|l| l.name.as_str());
    let told = [figures::NEW_TEXT, figures::COMPILED, minutes::HELD_OFF]
        .into_iter()
        .chain(minutes::TOLD)
        .chain(small::PARTS);
    for name in limited.chain(told) {
        let of: Vec<f64> = tasks
            .iter()
            .filter_map(|t| t["figures"][name].as_f64())
            .collect();
        if !of.is_empty() {
            out.insert(name.to_owned(), json!(of.iter().sum::<f64>()));
        }
    }
    Value::Object(out)
}

// The look at `now` over the tasks finished since `since`: its row, and where the time went, by figure.
fn look(
    place: &Place,
    (settings, limits, looks): (Settings<'_>, &[Limit], &[Value]),
    (since, now): (f64, f64),
) -> Result<(Value, figures::Spent), String> {
    let from = (utc(since), utc(now));
    let mut done = finished::between(&place.common, (&from.0, &from.1));
    held_off::leave_out(&place.common, &mut done, now);
    let rev = finished::branch(&place.common);
    let on = (rev.as_str(), &*utc(since - lines::BACK_S));
    let closings = finished::closings(&place.common, on)?;
    let commits = finished::commits(&place.common, on, (&done, &closings))?;
    let hashes: Vec<&str> = commits.iter().map(|c| c.0.as_str()).collect();
    let sizes = minutes::code_lines(&place.common, &hashes)?;
    let tree = crates::Crates::at(&place.common, &rev)?;
    let read = lines::read(&place.common, (since - lines::BACK_S, now));
    let (read, beside): (Vec<_>, Vec<_>) = read.into_iter().partition(lines::Line::built);
    let before = before::Before::of(&read, &tree);
    let usual = usual::Usual::of(&read);
    let mut spent = figures::Spent::default();
    let mut tasks = Vec::new();
    let mut walked = Vec::new();
    for d in &done {
        let (commit, files) = d.change(&commits, &closings);
        let own = tree.changed(&files);
        let lines = d.lines(&commits, &closings, &sizes);
        let work = figures::Work {
            done: d,
            own: &own,
            tree: &tree,
            before: &before,
            usual: &usual,
            size: lines.size(),
            beside: &beside,
        };
        let of = work.figures(&read, &mut spent);
        let mine: Vec<_> = read.iter().chain(&beside).filter(|l| work.has(l)).collect();
        walked.extend(walk::Walked::of(d, &mine));
        let code = files.iter().filter(|f| !f.starts_with("specs/")).count();
        let past: Vec<&str> = limits
            .iter()
            .filter(|l| of.get(l.name.as_str()).is_some_and(|v| *v > l.at(code)))
            .map(|l| l.name.as_str())
            .collect();
        tasks.push(json!({"task": d.name(), "commit": commit, "files": code, "crates": own.len(), "lines": lines.code, "test_lines": lines.tests(), "size": lines.size(), "figures": of, "past": past}));
    }
    let talk = turns::read(&place.make, &place.tree, (&from.0, &from.1));
    let (promoted, gone) =
        promotion::read(&place.common, (&read, &closings), (since, now), &mut spent);
    let tests = slower::read(&place.common, (since, now));
    let totals = totals(&tasks, limits);
    let worked = read.iter().any(|l| l.from >= since && l.in_pool());
    let walk = walk::read(&place.common, settings, walked, looks);
    let unlisted = walk.is_err().then_some(walk::LISTED);
    let walk = walk.unwrap_or_default();
    // each input is there, or quiet - read, with nothing in it for these hours -, or gone
    let lacks = [
        ("the session's turns (make screen-turns)", talk.is_null()),
        // a quiet night finishes nothing and builds nothing
        (
            "the finished tasks (karo-events/usage/usage.jsonl)",
            !finished::readable(&place.common) || done.is_empty() && worked,
        ),
        (
            "the build lines (karo-events/*.jsonl)",
            !lines::readable(&place.common) || read.is_empty() && !done.is_empty(),
        ),
        (
            "the tasks' commits (on staging, by the task files they closed or their subjects)",
            !tasks.is_empty() && tasks.iter().all(|t| t["commit"] == ""),
        ),
        (
            "promotion's test times (karo-lane/attempts/check-*.log)",
            tests.is_null() && promoted["code"].as_u64() > Some(0),
        ),
    ];
    let lacks = lacks.iter().filter(|(_, l)| *l).map(|(n, _)| *n);
    let ties = new_ties::read(&place.common, looks, &from.0);
    let untied = ties.is_err().then_some(new_ties::INPUT);
    let lacks = lacks.chain(gone).chain(unlisted).chain(untied);
    let lacks: Vec<&str> = lacks.collect();
    let mut row = json!({"utc": from.1, "since": from.0, "tasks": tasks, "totals": totals, "turns": talk, "promotion": promoted, "tests": tests, "lacks": lacks, "ties": ties.unwrap_or_default()});
    // the day whose builds tell what is usual of a crate (`usual.rs`)
    let day = (since - lines::BACK_S, since);
    row["load"] = json!(machine_load::beside(&place.common, day, (since, now)));
    row["refused"] = refused::read(walk::listed(settings).ok().as_deref(), now);
    row["past"] = json!(past_in(&row, limits));
    row["walk"] = walk;
    let asked: Vec<String> = walk::asked(&row).map(str::to_owned).collect();
    for step in asked {
        row["past"][step] = json!(0);
    }
    Ok((row, spent))
}

// Files each input that the look `row` lacks, as did the looks before it, [`LACKING`] in a row and at each as many again: a look without it finds
// nothing past a limit, so nothing else would say that it is gone.
fn lacking(common: &Path, row: &Value, before: &[Value]) -> Result<(), String> {
    for input in row["lacks"].as_array().into_iter().flatten() {
        let has = |r: &&Value| r["lacks"].as_array().is_some_and(|l| l.contains(input));
        let looks = before.iter().rev().filter(|r| r["utc"].is_string());
        let run = 1 + looks.take_while(has).count();
        if run % LACKING != 0 {
            continue;
        }
        let (input, utc) = (
            input.as_str().unwrap_or_default(),
            row["utc"].as_str().unwrap_or_default(),
        );
        let filing = Filing {
            key: format!("pace-lacks-{input}-{utc}"),
            mark: format!("the look at finished tasks lacks {input}"),
            title: format!("{run} looks at finished tasks in a row, to {utc}, were without {input}, so what it would show goes unseen: find why and mend it (make pace-report)"),
            note: format!("{run} looks in a row without {input}, to {utc}"),
            asks: "It is done when the next row of karo-lane/pace.jsonl does not name it under `lacks`.".to_owned(),
            ..Filing::default()
        };
        let kept = filing.keep(common);
        kept.map_err(|e| format!("a filing could not be written: {e}"))?;
    }
    Ok(())
}

// The processor seconds that this program and the ones it waited for have used, none where the system does not say. `/proc` counts them in
// hundredths of a second.
fn used() -> Option<f64> {
    let said = std::fs::read_to_string("/proc/self/stat").ok()?;
    // the name in brackets may hold a space; the four times are the twelfth to the fifteenth word after it
    let words = said.rsplit_once(')')?.1.split_whitespace();
    let ticks = words.skip(11).take(4).filter_map(|w| w.parse::<f64>().ok());
    Some(ticks.sum::<f64>() / 100.0)
}

// The hours of the look at `now`: since the last of the looks `before`, or [`FIRST_S`].
fn hours(before: &[Value], now: f64) -> (f64, f64) {
    let last = before.iter().rev().find_map(|r| r["utc"].as_str());
    let since = last.and_then(karo_os::iso::parse);
    (since.unwrap_or(now - FIRST_S).min(now), now)
}

// `make pace KEEP=1`, the lane's runner's: one look at `now` by the settings of `develop`, its row kept and its page written where something is
// past its limit.
fn run(place: &Place, now: f64) -> Result<String, String> {
    let settings = Settings::Develop(&place.common);
    let limits = limits::read(settings)?;
    let before = rows(&place.common);
    let hours = hours(&before, now);
    let (mut row, spent) = look(place, (settings, &limits, &before), hours)?;
    mends::judge(&place.common, &mut row, &limits, &before)?;
    let at = row["utc"].as_str().unwrap_or_default().to_owned();
    if row["past"].as_object().is_some_and(|p| !p.is_empty()) {
        let text = page::text(&place.common, (&row, &spent), &limits, &before);
        let file = page_of(&place.common, &at);
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    lacking(&place.common, &row, &before)?;
    new_ties::file(&place.common, &row)?;
    row["cpu"] = json!(used());
    // last, since the runner reads the page as soon as the row says that there is one
    keep(&place.common, &row)?;
    Ok(format!("{}\n", line(&row)))
}

// The page of a look over `hours` by the settings of the caller's tree, no row or page kept and nobody started.
fn shown(place: &Place, before: &[Value], hours: (f64, f64)) -> Result<String, String> {
    let settings = Settings::Tree(&place.tree);
    let limits = limits::read(settings)?;
    let (row, spent) = look(place, (settings, &limits, before), hours)?;
    let page = page::text(&place.common, (&row, &spent), &limits, before);
    Ok(format!("{}\n\n{page}", line(&row)))
}

// `make pace SINCE= UNTIL=`: a look over hours gone by, printed.
fn past(place: &Place, from: &str, to: &str) -> Result<String, String> {
    let time = |t: &str| {
        karo_os::iso::parse(t).ok_or_else(|| format!("{t:?} is no time, as 2026-12-26T05:00:00Z"))
    };
    shown(place, &[], (time(from)?, time(to)?))
}

// A look on one line, each figure as its mean a task with the standard error behind it.
fn line(row: &Value) -> String {
    let word = |k: &str| row[k].as_str().unwrap_or_default();
    let n = row["tasks"].as_array().map_or(0, Vec::len);
    let mut out = format!("{} to {}: {n} tasks", word("since"), word("utc"));
    let totals = row["totals"].as_object().into_iter().flatten();
    for (i, (k, _)) in totals.enumerate() {
        let lead = if i == 0 { "; a task, " } else { "  " };
        let up = if row["past"][k].is_null() {
            String::new()
        } else {
            format!(" (past its limit in {})", row["past"][k])
        };
        let mean = mends::of(row, k).map_or(0.0, |(sum, n)| sum / n);
        let _ = write!(
            out,
            "{lead}{k} {mean:.1}{}{up}",
            scatter::behind(mends::error(row, k))
        );
    }
    for name in WHOLE {
        if let Some(v) = whole(row, name) {
            let up = if row["past"][name].is_null() {
                ""
            } else {
                " (past its limit)"
            };
            let _ = write!(out, "  {name} {v:.1}{up}");
        }
    }
    // a look before S2329 kept no size
    let by_tests = |t: &&Value| t["size"].is_number() && t["size"] != t["lines"];
    let tasks = row["tasks"].as_array().into_iter().flatten();
    let by_tests = tasks.filter(by_tests).count();
    // left out at none, so that a report shows the last look that had one
    if by_tests > 0 {
        let _ = write!(out, "  sized-by-tests-too {by_tests}");
    }
    if let Some(said) = promotion::said(row) {
        let _ = write!(out, "  {said}");
    }
    if let Some(said) = stood::line(row) {
        let _ = write!(out, "  {said}");
    }
    if let Some(said) = refused::line(row) {
        let _ = write!(out, "  {said}");
    }
    if let Some(said) = new_ties::line(row) {
        let _ = write!(out, "  {said}");
    }
    if let Some(said) = walk::line(row) {
        let _ = write!(out, "  {said}");
    }
    if let Some(cpu) = row["cpu"].as_f64() {
        let _ = write!(out, "  look-processor-s {cpu:.1}");
    }
    for task in row["mends"].as_object().into_iter().flatten() {
        let _ = write!(out, "  {}", mends::said(row, task.0));
    }
    for l in row["lacks"].as_array().into_iter().flatten() {
        let _ = write!(out, "  without {}", l.as_str().unwrap_or_default());
    }
    out
}

// `make pace-report`: the last looks, each figure a task, what was answered to them, and each figure's limit.
fn report(place: &Place) -> Result<String, String> {
    let all = rows(&place.common);
    let mut out = String::new();
    let looks = all.iter().filter(|r| r["utc"].is_string()).count();
    let mut left = looks.saturating_sub(SHOWN);
    for r in &all {
        if r["utc"].is_string() {
            if left > 0 {
                left -= 1;
                continue;
            }
            let _ = writeln!(out, "{}", line(r));
        } else if left == 0 {
            for (figure, said) in r["answers"].as_object().into_iter().flatten() {
                let _ = writeln!(out, "    {figure}: {}", said.as_str().unwrap_or_default());
            }
        }
    }
    for l in limits::read(Settings::Tree(&place.tree))? {
        let _ = writeln!(out, "{}: {}; {}", l.name, l.says, l.words());
    }
    Ok(out)
}

// `karo-gate measure pace look [<since> <until>]|keep|report [<since>]|starts|crate-users <crate>...|answered <look> <log>`, in `place`.
#[must_use]
pub fn cli(args: &[String], place: &Place) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["keep"] | ["keep", "", ""] => run(place, karo_os::iso::now()),
        ["look"] | ["look", "", ""] => {
            let before = rows(&place.common);
            shown(place, &before, hours(&before, karo_os::iso::now()))
        }
        ["look", from, to] => past(place, from, to),
        ["report"] | ["report", ""] => report(place),
        ["report", from] => match karo_os::iso::parse(from) {
            Some(since) => stood::since(&place.common, since, karo_os::iso::now()),
            None => Err(format!("{from:?} is no time, as 2026-12-26T05:00:00Z")),
        },
        ["starts"] => Ok(starts::report(&place.common, karo_os::iso::now())),
        ["crate-users", ref asked @ ..] => crates::report(&place.tree, asked),
        ["answered", look, log] => answers::take(&place.common, look, Path::new(log)),
        _ => {
            let usage = "usage: karo-gate measure pace look [<since> <until>]|keep|report [<since>]|starts|crate-users <crate>...|answered <look's utc> <its reader's log> (make pace, pace-report, test-starts, crate-users, pace-answered)\n";
            return reply(String::new(), usage.to_owned(), 2);
        }
    };
    match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("pace: {why}\n"), 1),
    }
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
