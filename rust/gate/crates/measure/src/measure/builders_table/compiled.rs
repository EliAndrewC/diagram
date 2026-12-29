// What a tree compiled while a task held it, from the event logs' `Phase` lines (`rustc`'s `phase.rs` says what each step's line holds).
//
// A COMPILER RUN is a `build` or `check` line, or a `tool-build`, but for one that cargo says compiled nothing (`compiled` 0). A REQUEST is the
// call that made it: the lines of one `run`, the process that a later call of the same check follows and does not start again. A line
// from before `run` was written (2026-12-23) belongs to the request of the same target that ended at most [`APART`] before it.
//
// A COMPILE'S MINUTES hold its wait for a compiler place, which its line may leave out: a wait that ended at most [`BEFORE`] before it is
// its own. Spans that overlap are counted once.
//
// THE CRATES EXPECTED are read from the compiles' own `units`, so they are never more than those rebuilt: cargo rebuilds whatever is
// stale. A unit is expected where its crate, or one it builds on, is among those the task's commit changed, and that unit was not built
// yet in the hold or a changed crate it reaches has other content since. WHAT IT MISSES: an edit taken back before the hand-in counts as no
// change of the task's; the crates are those of the tree the report runs in; and a crate's content holds its tests, so an edit of
// those calls for a crate built on it, had cargo rebuilt that for another reason.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::rc::Rc;

use serde_json::Value;

use super::super::events::{git, ts};
use super::super::slot_tell::contents::{closure, manifest, Deps};

// The two targets a builder asks a compile by.
const ASKS: [&str; 2] = ["builder-checks", "rust-test"];
// The seconds between two lines of one request, where no line names its run: as `requests.py` of 2026-12-23 had it. GUESS.
// PROCESS: NONE (how a measurement pairs its lines)
const APART: f64 = 20.0;
// The seconds from a wait's end to the start of its compile, as `tool_builds::count` pairs them.
// PROCESS: NONE (how a measurement pairs its lines)
const BEFORE: f64 = 5.0;

// One crate a run compiled: its name, what of it was built and its files' digest.
#[derive(Debug, Clone, PartialEq)]
struct Unit {
    name: String,
    kind: String,
    content: String,
}

// A `Phase` line of a hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    step: String,
    make: String,
    run: Option<u64>,
    span: (f64, f64),
    // Cargo's count; none for a red run and for a tool's build.
    count: Option<u64>,
    // Our own crates it built; none where the line names no crate at all.
    units: Option<Vec<Unit>>,
}

impl Line {
    fn compiles(&self) -> bool {
        ["build", "check", "tool-build"].contains(&self.step.as_str()) && self.count != Some(0)
    }
}

// What a task's compiles came to, in minutes and counts.
#[derive(Debug, Default, PartialEq)]
pub struct Did {
    pub requests: usize,
    pub runs: usize,
    pub compile: f64,
    pub longest: f64,
    pub waiting: f64,
    pub rebuilt: Option<usize>,
    pub expected: Option<usize>,
    pub tools: f64,
    pub hand_in: Option<f64>,
}

fn line(row: &Value) -> Option<Line> {
    let text = |k: &str| row[k].as_str().unwrap_or_default().to_owned();
    let step = text("step");
    let wanted = match row["src"].as_str()? {
        "rust" => ["build", "check", "tool-build", "slot-wait"].contains(&step.as_str()),
        "hand-in" => step == "end",
        _ => false,
    };
    // a scratch slot's wait is a measurement's own
    if !wanted || row["scratch"] == true {
        return None;
    }
    let unit = |u: &Value| {
        Some(Unit {
            name: u["crate"].as_str()?.to_owned(),
            kind: u["kind"].as_str()?.to_owned(),
            // an outside crate has none, nor has one that a red run left unbuilt
            content: u["content"].as_str()?.to_owned(),
        })
    };
    Some(Line {
        step,
        make: text("make"),
        run: row["run"].as_u64(),
        span: (ts(row["t0"].as_str()?).ok()?, ts(row["t1"].as_str()?).ok()?),
        count: row["compiled"].as_u64(),
        units: row["units"]
            .as_array()
            .map(|us| us.iter().filter_map(unit).collect()),
    })
}

// When `path` was last written, in epoch seconds; 0 where that cannot be read.
fn written(path: &Path) -> f64 {
    let at = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let since = at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    since.map_or(0.0, |d| d.as_secs_f64())
}

// The lines of each of `holds` (its tree, start and end), oldest first, from the logs of `events`. A line stands in the hold it began in.
pub fn read(events: &Path, holds: &[(&str, f64, f64)]) -> Vec<Vec<Line>> {
    let mut out = vec![Vec::new(); holds.len()];
    let first = holds.iter().map(|h| h.1).fold(f64::INFINITY, f64::min);
    let mut of: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, h) in holds.iter().enumerate() {
        of.entry(h.0).or_default().push(i);
    }
    let mut seen = HashSet::new();
    for path in std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        let log = path.extension().is_some_and(|x| x == "jsonl");
        if !log || written(&path) < first {
            continue;
        }
        let Ok(file) = std::fs::File::open(&path) else {
            continue;
        };
        for text in BufReader::new(file).split(b'\n').map_while(Result::ok) {
            // nearly every line is another event's
            if memchr::memmem::find(&text, b"\"Phase\"").is_none() {
                continue;
            }
            let Ok(row) = serde_json::from_slice::<Value>(&text) else {
                continue;
            };
            let Some(l) = line(&row) else { continue };
            let its = of.get(row["clone"].as_str().unwrap_or_default());
            let Some(i) = its.into_iter().flatten().find(|i| {
                let (_, from, to) = holds[**i];
                from <= l.span.0 && l.span.0 < to
            }) else {
                continue;
            };
            // a line filed again under its task's feature stands in two logs
            if seen.insert((
                *i,
                l.step.clone(),
                row["t0"].to_string(),
                row["t1"].to_string(),
                row["name"].to_string(),
            )) {
                out[*i].push(l);
            }
        }
    }
    for lines in &mut out {
        lines.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    }
    out
}

// The minutes `spans` cover, those that overlap once.
fn covered(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut sum, mut end) = (0.0, f64::NEG_INFINITY);
    for (a, b) in spans {
        sum += (b - a.max(end)).max(0.0);
        end = end.max(b);
    }
    sum / 60.0
}

// How many requests the compiles `lines` came of.
fn requests(lines: &[&Line]) -> usize {
    let mut runs = HashSet::new();
    let mut ends: HashMap<&str, f64> = HashMap::new();
    let mut unnamed = 0;
    for l in lines {
        if let Some(run) = l.run {
            runs.insert(run);
            continue;
        }
        let end = ends.entry(&l.make).or_insert(f64::NEG_INFINITY);
        unnamed += usize::from(l.span.0 - *end > APART);
        *end = end.max(l.span.1);
    }
    runs.len() + unnamed
}

// The crates of our own that the compiles `lines` of one hold rebuilt and, where the task's `changed` crates are known, those it called for.
fn crates_of(
    lines: &[&Line],
    crates: &Crates,
    changed: Option<&BTreeSet<String>>,
) -> (usize, usize) {
    let (mut rebuilt, mut expected) = (0, 0);
    let none = BTreeSet::new();
    let changed = changed.unwrap_or(&none);
    let mut content: HashMap<&str, &str> = HashMap::new();
    let mut moved: HashMap<&str, usize> = HashMap::new();
    let mut built: HashMap<(&str, &str), usize> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        let units = l.units.as_deref().unwrap_or_default();
        for u in units {
            let Some(dir) = crates.dirs.get(&u.name) else {
                continue;
            };
            if content.insert(dir, &u.content) != Some(&u.content) {
                moved.insert(dir, i);
            }
        }
        let called = |u: &&Unit| {
            let last = built.get(&(u.name.as_str(), u.kind.as_str()));
            let reached = crates.reached(&u.name, u.kind.starts_with("test"));
            reached
                .intersection(changed)
                .any(|c| last.is_none_or(|at| moved.get(c.as_str()).is_some_and(|m| m > at)))
        };
        let names = |us: Vec<&Unit>| {
            us.iter()
                .map(|u| u.name.clone())
                .collect::<BTreeSet<_>>()
                .len()
        };
        expected += names(units.iter().filter(called).collect());
        rebuilt += names(units.iter().collect());
        for u in units {
            built.insert((&u.name, &u.kind), i);
        }
    }
    (rebuilt, expected)
}

// What a task did over its `holds`, `changed` the crates its commit changed where it has one.
pub fn did(holds: &[Vec<Line>], crates: &Crates, changed: Option<&BTreeSet<String>>) -> Did {
    let mut out = Did::default();
    let (mut rebuilt, mut expected, mut named) = (0, 0, true);
    for lines in holds {
        let of = |step: &str| {
            lines
                .iter()
                .filter(|l| l.step == step)
                .map(|l| l.span)
                .collect::<Vec<_>>()
        };
        let (waits, tools) = (of("slot-wait"), of("tool-build"));
        let compiles: Vec<&Line> = lines.iter().filter(|l| l.compiles()).collect();
        let asked: Vec<&Line> = compiles
            .iter()
            .copied()
            .filter(|l| ASKS.contains(&l.make.as_str()))
            .collect();
        out.requests += requests(&asked);
        out.runs += asked.len();
        out.compile += covered(
            compiles
                .iter()
                .map(|l| l.span)
                .chain(waits.iter().copied())
                .collect(),
        );
        for l in &compiles {
            let own = waits
                .iter()
                .filter(|w| w.0 < l.span.0 && w.1 >= l.span.0 - BEFORE);
            let from = own.map(|w| w.0).fold(l.span.0, f64::min);
            out.longest = out.longest.max((l.span.1 - from) / 60.0);
        }
        out.waiting += covered(waits);
        out.tools += covered(tools);
        let ends = of("end");
        if !ends.is_empty() {
            *out.hand_in.get_or_insert(0.0) += covered(ends);
        }
        let ours: Vec<&Line> = compiles
            .into_iter()
            .filter(|l| l.step != "tool-build")
            .collect();
        // a red run may have named no crate; a green one that compiled and names none is of the days before `units`
        named &= ours.iter().all(|l| l.units.is_some() || l.count.is_none());
        let (r, e) = crates_of(&ours, crates, changed);
        rebuilt += r;
        expected += e;
    }
    out.rebuilt = named.then_some(rebuilt);
    out.expected = (named && changed.is_some()).then_some(expected);
    out
}

// The workspace's crates: each one's directory by its name, and what each builds on.
pub struct Crates {
    dirs: HashMap<String, String>,
    deps: HashMap<String, Rc<Deps>>,
}

impl Crates {
    // Those of the tree `root`, as git lists their manifests.
    pub fn of(root: &Path) -> Self {
        let listed = git(root, &["ls-files", "--", "rust"]).unwrap_or_default();
        let (mut dirs, mut deps) = (HashMap::new(), HashMap::new());
        for dir in listed.lines().filter_map(|p| p.strip_suffix("/Cargo.toml")) {
            let text =
                std::fs::read_to_string(root.join(dir).join("Cargo.toml")).unwrap_or_default();
            let package = text.split_once("[package]").map_or("", |t| t.1);
            let name = package
                .lines()
                .find_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'));
            if let Some(name) = name {
                dirs.insert(name.to_owned(), dir.to_owned());
                deps.insert(dir.to_owned(), Rc::new(manifest(&text, dir)));
            }
        }
        Self { dirs, deps }
    }

    // The directories of the crates that hold `files`, notes left out: no build reads them.
    pub fn changed(&self, files: &[String]) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for file in files.iter().filter(|f| !f.ends_with(".md")) {
            let file = super::super::task_time::sized::renamed_to(file);
            let mut above = Path::new(&file)
                .ancestors()
                .skip(1)
                .map(|p| p.to_string_lossy());
            out.extend(
                above
                    .find(|d| self.deps.contains_key(d.as_ref()))
                    .map(|d| d.into_owned()),
            );
        }
        out
    }

    // The directories of the crate `name` and of all it builds on, its tests' own dependencies among them where `test`.
    fn reached(&self, name: &str, test: bool) -> BTreeSet<String> {
        let Some(dir) = self.dirs.get(name) else {
            return BTreeSet::new();
        };
        let mut out = closure(&self.deps, dir, test);
        out.insert(dir.clone());
        out
    }
}
