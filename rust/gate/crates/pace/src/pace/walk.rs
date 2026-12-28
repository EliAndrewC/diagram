// THE WALK OF ONE FINISHED TASK'S EVERY STEP: of the tasks a look counts, the median one by the minutes at work, each step of its builders beside
// what the step should take, so that what stands far above need is found in minutes and not only the figure somebody chose. The first walks were
// done by hand on the session's memory, and took one step at a time while another stood three times a task for days.
//
// What a step should take is its row's `should` in `rust/gate/crates/checks/builder-steps.json`, the processor seconds of one run. A line that
// holds its processor seconds (`cpu`) is held to that by them; one that does not is by the clock, which a busy machine makes longer, and is said
// so. The time no step names is a step of its own.
//
// ASKED OF THE LOOK'S READER, each under its name: a step [`TIMES`] times above or more, one whose row does not say its `should`, one of the two
// commands with no row, and what is over [`SHARE`] of the task and unnamed, or a call that no list names; but none whose row, or whose last answer,
// names a task that is still open.
// PROCESS: TARGET_TIME_RATCHETED.steps_walked

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom};
use std::path::Path;

use l7r_os::iso::parse;
use serde_json::{json, Value};

use super::answers::is_id;
use super::finished::Done;
use super::lines::{logs, start, Line};
use super::settings::Settings;
use super::{minutes, page};

// How many times above what it should take a step is asked of.
// PROCESS: TARGET_TIME_RATCHETED.steps_walked
const TIMES: f64 = 10.0;
// The share of the task over which time that no step names is asked of, and so is a command that no list of steps names.
// PROCESS: TARGET_TIME_RATCHETED.steps_walked
const SHARE: f64 = 0.05;
// The time that no step names.
pub const UNNAMED: &str = "unnamed time";
// The builder's calls that ran no `make`: its reading, its edits, git.
const OTHER: &str = "calls that run no make";
// The steps' list, under a tree.
const LIST: &str = "rust/gate/crates/checks/builder-steps.json";
// That list as a look names it where it cannot be read.
pub const LISTED: &str = "the list of builders' steps (rust/gate/crates/checks/builder-steps.json)";
// The commands whose steps have lines of their own; any other is a step as a whole.
const MAKES: [&str; 2] = ["builder-checks", "builder-done"];
// The `src` of the lines that tell how a carry-over went (`rust/gate/crates/land_carry/src/carry/overlap.rs`): records of an apply, no step of
// a builder, though they stand under its command and with a step's name.
// PROCESS: BUILDER_STEP_WEIGHED.should_stated
const RECORDS: &str = "overlap";
// How long the compiler cache's server lived, no step: it runs beside the others, and would hide the time none names.
const SERVER: &str = "builder-checks:shared-build";
// The checks a hand-in runs, each inside the step that asked for it (its part `lists`), whose seconds hold it already.
const INSIDE: &str = "builder-done:check:";

// The lines of a run's own first and last step, which `scripts/gates/last-run.sh` writes for every command it holds but a hand-in.
const START: &str = "run-start";
const KEEP: &str = "run-keep";

// A finished task that may be walked: its minutes at work, its sessions, and when its first line began.
pub struct Walked<'a> {
    done: &'a Done,
    min: f64,
    model: f64,
    sids: BTreeSet<&'a str>,
    from: f64,
}

impl<'a> Walked<'a> {
    // The task `done` by its lines `mine`; none where it has no line, or its minutes are not known.
    #[must_use]
    pub fn of(done: &'a Done, mine: &[&'a Line]) -> Option<Self> {
        let clock = done.clock.as_ref()?;
        let part = |p: &str| clock.parts.get(p).copied().unwrap_or_default();
        let sids: BTreeSet<&str> = mine.iter().filter_map(|l| l.sid.as_deref()).collect();
        (!sids.is_empty()).then(|| Self {
            done,
            min: clock.work,
            model: part(minutes::MODEL),
            sids,
            from: mine.iter().map(|l| l.from).fold(f64::MAX, f64::min),
        })
    }
}

// The median of `all` by the minutes at work.
fn median(mut all: Vec<Walked<'_>>) -> Option<Walked<'_>> {
    all.sort_by(|a, b| a.min.total_cmp(&b.min));
    let middle = all.len().checked_sub(1)? / 2;
    Some(all.swap_remove(middle))
}

// What a step took: its spans, the runs they were of, and its processor seconds, where every line tells them.
#[derive(Default)]
struct Took {
    spans: Vec<(f64, f64)>,
    runs: BTreeSet<String>,
    cpu: Option<f64>,
}

impl Took {
    fn add(&mut self, span: (f64, f64), run: String, cpu: Option<f64>) {
        let had = self.cpu.or(self.spans.is_empty().then_some(0.0));
        self.cpu = had.zip(cpu).map(|(a, b)| a + b);
        self.spans.push(span);
        self.runs.insert(run);
    }

    // `more` of the same row, whose lines are other parts of the same runs.
    fn join(&mut self, more: Self) {
        let first = self.spans.is_empty();
        self.cpu = match (first, self.cpu, more.cpu) {
            (true, _, cpu) => cpu,
            (false, a, b) => a.zip(b).map(|(a, b)| a + b),
        };
        self.spans.extend(more.spans);
        self.runs.extend(more.runs);
    }
}

fn text<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field].as_str().unwrap_or_default()
}

// The lines of the builders' sessions of `of` in the log `at`: their steps, their calls, and the ends of those moved to the background.
fn lines(at: &Path, of: &Walked<'_>) -> std::io::Result<Vec<Value>> {
    let mut file = File::open(at)?;
    let from = start(&mut file, &super::utc(of.from))?;
    file.seek(SeekFrom::Start(from))?;
    let mut out = Vec::new();
    for line in BufReader::with_capacity(1 << 20, file).split(b'\n') {
        let line = line?;
        // what a line is of stands first in it, and its tail may be long
        let head = String::from_utf8_lossy(&line[..line.len().min(400)]);
        let read = ["\"Phase\"", "\"PostToolUse", "\"BgEnd\""];
        if !read.iter().any(|e| head.contains(e)) {
            continue;
        }
        let said = String::from_utf8_lossy(&line);
        if of.sids.iter().any(|s| said.contains(s)) {
            out.extend(serde_json::from_str(&said).ok());
        }
    }
    Ok(out)
}

// A line's span, from its start to its end; none where it tells no time.
fn span(v: &Value) -> Option<(f64, f64)> {
    parse(text(v, "t0")).zip(parse(text(v, "t1")))
}

// The time a command ran, by the lines it wrote itself: what a call of it is given time by.
struct Ran<'a> {
    make: &'a str,
    sid: &'a str,
    span: (f64, f64),
    run: String,
}

// The names of the runs whose lines hold no `run` (`run-start` and `run-keep` of `scripts/gates/last-run.sh`), told apart by when each began:
// a line is of the last run of its command, in its session and tree, that had begun by then.
struct Begun<'a>(BTreeMap<[&'a str; 3], Vec<f64>>);

impl<'a> Begun<'a> {
    fn of(phases: &[(&'a Value, (f64, f64))]) -> Self {
        let mut all: BTreeMap<_, Vec<f64>> = BTreeMap::new();
        for (v, (from, _)) in phases.iter().filter(|(v, _)| v["step"] == START) {
            all.entry(whose(v)).or_default().push(*from);
        }
        Self(all)
    }

    // When the run of the line `v`, which began at `from`, did; none where no line says.
    fn at(&self, v: &'a Value, from: f64) -> Option<f64> {
        let starts = self.0.get(&whose(v))?.iter().copied();
        starts.filter(|s| *s <= from).max_by(f64::total_cmp)
    }

    fn run(&self, v: &'a Value, from: f64) -> String {
        if v["run"].is_null() {
            format!("began {}", self.at(v, from).unwrap_or(from))
        } else {
            v["run"].to_string()
        }
    }
}

fn whose(v: &Value) -> [&str; 3] {
    [text(v, "make"), text(v, "sid"), text(v, "clone")]
}

// The runs that the lines `phases` tell of: from a `run-start` to its `run-keep`, and each step of a hand-in, which writes neither.
fn runs<'a>(phases: &[(&'a Value, (f64, f64))], begun: &Begun<'a>) -> Vec<Ran<'a>> {
    let each = phases.iter().filter_map(|(v, (from, to))| {
        let first = match text(v, "step") {
            KEEP => begun.at(v, *from)?,
            _ if v["make"] == MAKES[1] => *from,
            _ => return None,
        };
        let [make, sid, _] = whose(v);
        let run = begun.run(v, *from);
        let span = (first, *to);
        Some(Ran {
            make,
            sid,
            span,
            run,
        })
    });
    each.collect()
}

// What is left of `span` without the times `out`.
fn less(span: (f64, f64), mut out: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut left = Vec::new();
    let mut from = span.0;
    for (a, b) in out {
        if a > from {
            left.push((from, a));
        }
        from = from.max(b);
    }
    if span.1 > from {
        left.push((from, span.1));
    }
    left
}

// The time of the call `v`, which stood over `whole`, by the commands it ran: to each that wrote when it ran, that time alone, however many calls
// one run was followed over; and what is left to the first that wrote nothing. Where all did, what is left is no command's and stays unnamed.
fn shared(v: &Value, whole: (f64, f64), ran: &[Ran<'_>]) -> Vec<(String, (f64, f64), String)> {
    let named = v["makes"].as_array().into_iter().flatten();
    let mut makes: Vec<&str> = named.filter_map(Value::as_str).collect();
    if makes.is_empty() {
        makes.push(text(v, "make"));
    }
    let mut out = Vec::new();
    let mut held = Vec::new();
    let mut silent = None;
    for make in makes {
        let its = ran
            .iter()
            .filter(|r| (r.make, r.sid) == (make, text(v, "sid")));
        let cut = its.map(|r| ((r.span.0.max(whole.0), r.span.1.min(whole.1)), &r.run));
        let cut: Vec<_> = cut.filter(|((a, b), _)| a < b).collect();
        if cut.is_empty() {
            silent = silent.or(Some(make));
        }
        for (part, run) in cut {
            held.push(part);
            out.push((make.to_owned(), part, run.clone()));
        }
    }
    let id = text(v, "id");
    let rest = silent.map(|make| {
        less(whole, held)
            .into_iter()
            .map(move |part| (make.to_owned(), part, id.to_owned()))
    });
    out.extend(rest.into_iter().flatten());
    out
}

// When the call `v` stood: to its own end where it was moved to the background, by the lines `ends`.
fn stood(v: &Value, ends: &BTreeMap<&str, &Value>) -> (f64, f64) {
    let to = parse(text(v, "t")).unwrap_or_default();
    let from = to - v["ms"].as_f64().unwrap_or_default() / 1000.0;
    let end = ends.get(text(v, "id"));
    let moved = end.and_then(|e| parse(text(e, "t0")).zip(parse(text(e, "t"))));
    moved.unwrap_or((from, to))
}

// What each step of `of` took, by the log's name of it: `<make>:<step>` for a step of the two commands, `make <target>` for a call of another
// and [`OTHER`] for the rest, by a builder, who is known by having called one of the two.
fn took(read: &[Value], of: &Walked<'_>) -> BTreeMap<String, Took> {
    let until = parse(&of.done.utc).unwrap_or(f64::MAX);
    let its = |v: &&Value| match v["task"].as_str() {
        Some(t) => of.done.tasks.iter().any(|d| d == t),
        None => true,
    };
    // the call that ran the first step began before it
    let within = |(a, b): (f64, f64)| of.from <= b && a <= b && a <= until;
    let phases = read.iter().filter(|v| v["ev"] == "Phase").filter(its);
    // left out of the time held too: one that ran in no other step after all would show as time none names
    let none = |v: &Value| {
        let step = format!("{}:{}", text(v, "make"), text(v, "step"));
        v["src"] == RECORDS || step == SERVER || step.starts_with(INSIDE)
    };
    let phases = phases.filter(|v| !none(v));
    let phases = phases.filter_map(|v| Some((v, span(v).filter(|s| within(*s))?)));
    let phases: Vec<_> = phases.collect();
    let begun = Begun::of(&phases);
    let ran = runs(&phases, &begun);
    let mut out: BTreeMap<String, Took> = BTreeMap::new();
    for (v, at) in &phases {
        if MAKES.contains(&text(v, "make")) {
            let step = format!("{}:{}", text(v, "make"), text(v, "step"));
            let run = begun.run(v, at.0);
            out.entry(step)
                .or_default()
                .add(*at, run, v["cpu"].as_f64());
        }
    }
    let who = |v: &Value| (text(v, "sid").to_owned(), text(v, "by").to_owned());
    let calls = || {
        read.iter()
            .filter(|v| text(v, "ev").starts_with("PostToolUse"))
    };
    let builders: BTreeSet<_> = calls()
        .filter(|v| MAKES.contains(&text(v, "make")))
        .map(who)
        .collect();
    let ends = read.iter().filter(|v| v["ev"] == "BgEnd");
    let ends: BTreeMap<&str, &Value> = ends.map(|v| (text(v, "id"), v)).collect();
    for v in calls().filter(its).filter(|v| builders.contains(&who(v))) {
        let whole = stood(v, &ends);
        let parts = if within(whole) {
            shared(v, whole, &ran)
        } else {
            Vec::new()
        };
        for (make, part, run) in parts {
            let step = match make.as_str() {
                "" => OTHER.to_owned(),
                m if MAKES.contains(&m) => continue,
                m => format!("make {m}"),
            };
            out.entry(step).or_default().add(part, run, None);
        }
    }
    out
}

// The rows of the steps' list that the log has names for.
pub(super) fn listed(from: Settings<'_>) -> Result<Vec<Value>, String> {
    let said = from.text(LIST)?;
    let whole: Value = serde_json::from_str(&said).map_err(|e| format!("{LIST}: {e}"))?;
    let rows = whole["steps"].as_array().cloned();
    rows.ok_or_else(|| format!("{LIST}: no steps"))
}

// The task that goes on with the step `name`: the one its row names, or the one the last answer to it did, where that is still open.
fn holder(name: &str, row: Option<&Value>, before: &[Value], closed: &str) -> Option<String> {
    let answers = before.iter().rev();
    let said = answers.filter_map(|r| r["answers"][name].as_str()).next();
    let words = said.into_iter().flat_map(|s| s.split([' ', ',', ':']));
    let answered = words.map(|w| w.trim_end_matches('.')).find(|w| is_id(w));
    let own = row.map(|r| text(r, "task")).filter(|t| is_id(t));
    let open = |id: &&str| !page::is_closed(closed, id);
    own.into_iter()
        .chain(answered)
        .find(open)
        .map(str::to_owned)
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn round(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

// The steps of the task `of`, those that took longest first, with what each should take and who goes on with it.
fn steps(
    of: &Walked<'_>,
    mut took: BTreeMap<String, Took>,
    rows: &[Value],
    (before, closed): (&[Value], &str),
) -> Vec<Value> {
    let held = minutes::held(
        took.values()
            .flat_map(|t| t.spans.iter().copied())
            .collect(),
    );
    let mut each: Vec<(String, Option<&Value>, Took)> = Vec::new();
    for r in rows {
        let mut all = Took::default();
        for l in r["logged"].as_array().into_iter().flatten() {
            if let Some(t) = l.as_str().and_then(|l| took.remove(l)) {
                all.join(t);
            }
        }
        if !all.spans.is_empty() {
            each.push((text(r, "step").to_owned(), Some(r), all));
        }
    }
    each.extend(took.into_iter().map(|(k, t)| (k, None, t)));
    let whole = of.min * 60.0;
    let mut out: Vec<Value> = each
        .into_iter()
        .map(|(name, row, t)| {
            let clock = minutes::held(t.spans);
            let is = t.cpu.unwrap_or(clock);
            let should = row.and_then(|r| r["should"].as_f64()).filter(|s| *s > 0.0);
            let should = should.map(|s| s * count(t.runs.len()));
            let times = should.map(|s| is / s);
            // a command that no list names is the task's own work, until it is much of it
            let own = (name == OTHER || name.starts_with("make ")) && clock <= whole * SHARE;
            let asks = times.map_or(row.is_some() || !own, |x| x >= TIMES);
            let task = holder(&name, row, before, closed);
            json!({"step": name, "row": row.is_some(), "runs": t.runs.len(), "clock": round(clock), "cpu": t.cpu.map(round),
                "should": should.map(round), "times": times.map(round), "asks": asks && task.is_none(), "far": asks, "task": task})
        })
        .collect();
    let left = (whole - held - of.model * 60.0).max(0.0);
    let task = holder(UNNAMED, None, before, closed);
    let far = left > whole * SHARE;
    out.push(json!({"step": UNNAMED, "row": false, "runs": 1, "clock": round(left), "cpu": null, "should": null, "times": null,
        "asks": far && task.is_none(), "far": far, "task": task}));
    let clock = |s: &Value| s["clock"].as_f64().unwrap_or_default();
    out.sort_by(|a, b| clock(b).total_cmp(&clock(a)));
    out
}

// The walk of the median of `all` by the steps' list of `from`, `before` the looks before; null where no task can be walked.
//
// # Errors
// A steps' list that is not there or is no list.
pub fn read(
    common: &Path,
    from: Settings<'_>,
    all: Vec<Walked<'_>>,
    before: &[Value],
) -> Result<Value, String> {
    let Some(of) = median(all) else {
        return Ok(Value::Null);
    };
    let rows = listed(from)?;
    let mut read = Vec::new();
    // a call that names no task stands in another log than its session's steps
    for at in logs(common, of.from) {
        // a log that cannot be read on leaves its time unnamed, which is asked of
        read.extend(lines(&at, &of).unwrap_or_default());
    }
    let steps = steps(
        &of,
        took(&read, &of),
        &rows,
        (before, &page::closed_files(common)),
    );
    Ok(
        json!({"task": of.done.name(), "min": round(of.min), "model": round(of.model), "steps": steps}),
    )
}

// The steps of the look `row`.
fn walked(row: &Value) -> &[Value] {
    row["walk"]["steps"].as_array().map_or(&[], Vec::as_slice)
}

// The steps of the look `row` that its reader is asked of.
pub fn asked(row: &Value) -> impl Iterator<Item = &str> {
    let asks = walked(row).iter().filter(|s| s["asks"] == true);
    asks.map(|s| text(s, "step"))
}

// How the step `name` of the look `row` stands, where it is one that was walked.
#[must_use]
pub fn said(row: &Value, name: &str) -> Option<String> {
    let s = walked(row).iter().find(|s| s["step"] == name)?;
    let secs = |f: &str| s[f].as_f64().unwrap_or_default();
    let by = if s["cpu"].is_null() {
        format!("{:.1} s by the clock", secs("clock"))
    } else {
        format!("{:.1} processor seconds", secs("cpu"))
    };
    let stands = if !s["should"].is_null() {
        let (should, times) = (secs("should"), secs("times"));
        format!("where {should:.2} processor seconds would do, {times:.0} times above")
    } else if name == UNNAMED {
        "in which no step ran that the logs name".to_owned()
    } else if name == OTHER {
        "the builder's reading, edits and git".to_owned()
    } else if s["row"] == true {
        "and its row says no `should`".to_owned()
    } else {
        "and it has no row".to_owned()
    };
    Some(format!("{by} in {} runs, {stands}", s["runs"]))
}

// The walk of the look `row` on its line: the steps walked, those that want an answer, those of them that no open task holds, and those
// whose row does not say what they should take.
#[must_use]
pub fn line(row: &Value) -> Option<String> {
    let steps = walked(row);
    let far = steps.iter().filter(|s| s["far"] == true).count();
    let bare = |s: &&Value| s["row"] == true && s["should"].is_null();
    let bare = steps.iter().filter(bare).count();
    (!steps.is_empty()).then(|| {
        format!(
            "steps-walked {} of {}  steps-asked {far}  steps-asked-no-task {}  steps-no-should {bare}",
            steps.len(),
            text(&row["walk"], "task"),
            asked(row).count()
        )
    })
}

// The page's part on the walk; "" where nothing was walked.
#[must_use]
pub fn part(row: &Value) -> String {
    let steps = walked(row);
    if steps.is_empty() {
        return String::new();
    }
    let walk = &row["walk"];
    let mut out = format!(
        "\n## The steps of one task\n\n{}, the median task of these hours by its {:.1} minutes at work; {:.1} of them were the model's own turns. \
         Its every step, the longest first. By the clock a busy machine makes a step longer, and {TIMES} times above may be less by the processor.\n\nAnswer by its name each marked ASKED:\n\n",
        text(walk, "task"),
        walk["min"].as_f64().unwrap_or_default(),
        walk["model"].as_f64().unwrap_or_default()
    );
    for s in steps {
        let name = text(s, "step");
        let end = match (s["asks"] == true, s["task"].as_str()) {
            (true, _) => " - ASKED".to_owned(),
            (false, Some(task)) => format!(" - {task} goes on with it"),
            (false, None) => String::new(),
        };
        let _ = writeln!(
            out,
            "- {name}: {}{end}",
            said(row, name).unwrap_or_default()
        );
    }
    out
}
