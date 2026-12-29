// WHERE A BUILDER'S MINUTES GO beside its compiles (S2209): the minutes a task was at work, held against the size of its change; those of
// its `make builder-checks` that neither compiled, tested nor waited; its runs of it; its hand-ins that were refused; the minutes its builders
// waited on a plan review; and the time it lay between two builders. The first scripts that counted these, over 236 tasks of 2026-12-26 and 27, are
// taken over here, so that each look takes them again.
// What each figure is and where its limit comes from is in `.settings/pace.json`.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::lines::Line;
use super::small;

// The minutes at work, a figure for each size of change: its name and the most lines it holds, as [`Lines::size`] counts them.
// PROCESS: GUESS
pub const AT_WORK: [(&str, usize); 4] = [
    ("work-min-to-10", 10),
    ("work-min-to-40", 40),
    ("work-min-to-150", 150),
    ("work-min-over-150", usize::MAX),
];
pub const CHECKS_REST: &str = "checks-other-min";
pub const CHECK_RUNS: &str = "check-runs";
pub const REFUSED: &str = "hand-ins-refused";
pub const REVIEW: &str = "plan-review-min";
pub const BETWEEN: &str = "between-builders-min";
// What [`BETWEEN`] leaves out: the minutes in which the task was held off (`held_off.rs`). Told in every look and held to no limit.
pub const HELD_OFF: &str = "held-off-min";

// The category of the usage log that holds [`BETWEEN`], as `measure_usage`'s `parts.rs` names it.
const BETWEEN_CAT: &str = "idle: between two builders";

// WHAT THE MINUTES AT WORK WENT TO, each told in every look and held to no limit, since a change needs some of each: how the categories of
// the usage log open, and the part they are told under. One that opens like none of them is told as [`UNNAMED`], so that a part that no
// figure names is seen to grow.
const PARTS: [(&str, &str); 13] = [
    ("compile", "compile-min"),
    ("tests", "tests-min"),
    ("checks: no step", NO_STEP),
    ("checks", "checks-min"),
    ("waiting on a build slot", "slot-min"),
    ("plan review", REVIEW),
    ("builders:", MODEL),
    ("shell reads", FILES),
    ("wait loops", WAITS),
    ("own scripts", OWN_SCRIPTS),
    ("git", FILES),
    ("python3", FILES),
    ("Makefile", "make-other-min"),
];
// What of a run of checks no step of it names: `measure_usage`'s `parts.rs` tells it from the run's own lines.
pub const NO_STEP: &str = "no-step-min";
const FILES: &str = "files-min";
// Beside the files, so that waits on one's own runs and the trials themselves are not read as reading.
const WAITS: &str = "waits-min";
const OWN_SCRIPTS: &str = "own-scripts-min";
pub const MODEL: &str = "model-min";
pub const UNNAMED: &str = "unnamed-min";
// The parts told without a limit; that of plan reviews has one.
pub const TOLD: [&str; 11] = [
    "compile-min",
    "tests-min",
    "checks-min",
    NO_STEP,
    "slot-min",
    MODEL,
    FILES,
    WAITS,
    OWN_SCRIPTS,
    "make-other-min",
    UNNAMED,
];

// The files whose lines are code: the kinds that the figures' words in `.settings/pace.json` name. Python is none: what is left of it are
// saved measurements' scripts.
const CODE: [&str; 5] = ["rs", "sh", "mk", "js", "toml"];
// The directory of saved measurements, wherever it stands: a script there took a figure and is no change of code.
const MEASURED: &str = "measurements";

// A finished task's clock, by its rows of the usage log.
#[derive(Debug, Clone, PartialEq)]
pub struct Clock {
    pub work: f64,
    pub between: f64,
    // the minutes held off, no longer in `between`
    pub held_off: f64,
    // by part, every one of them
    pub parts: BTreeMap<&'static str, f64>,
}

impl Clock {
    // That of the row `r`; none where it holds no minutes.
    #[must_use]
    pub fn of(r: &Value) -> Option<Self> {
        let m = &r["minutes"];
        let by = m["by"].as_object()?;
        let mut between = 0.0;
        let mut parts: BTreeMap<_, _> = TOLD.iter().chain([&REVIEW]).map(|p| (*p, 0.0)).collect();
        for (cat, min) in by {
            let min = min.as_f64().unwrap_or_default();
            let part = PARTS.iter().find(|(opens, _)| cat.starts_with(opens));
            if cat == BETWEEN_CAT {
                between = min;
            } else {
                *parts.entry(part.map_or(UNNAMED, |p| p.1)).or_default() += min;
            }
        }
        let idle = m["unattributed"].as_f64().unwrap_or_default() + between;
        Some(Self {
            work: m["wall"].as_f64()? - idle,
            between,
            held_off: 0.0,
            parts,
        })
    }

    #[must_use]
    pub fn plus(mut self, more: &Self) -> Self {
        self.work += more.work;
        self.between += more.between;
        for (part, min) in &more.parts {
            *self.parts.entry(part).or_default() += min;
        }
        self
    }

    // `min` of the minutes between its builders told as held off, as far as there are so many.
    pub fn put_aside(&mut self, min: f64) {
        self.held_off = min.min(self.between);
        self.between -= self.held_off;
    }

    // Its figures, for a change of the size `lines` ([`Lines::size`]). A change of no code and no test has no size, and its minutes at work are held to nothing.
    #[must_use]
    pub fn figures(&self, lines: usize) -> BTreeMap<&'static str, f64> {
        let mut of = self.parts.clone();
        of.extend([(BETWEEN, self.between), (HELD_OFF, self.held_off)]);
        let size = AT_WORK.iter().find(|(_, most)| lines <= *most);
        of.extend(
            size.filter(|_| lines > 0)
                .map(|(name, _)| (*name, self.work)),
        );
        of
    }
}

// Whether `figure` is one that a task may lack, so that its mean is over the tasks that have it.
#[must_use]
pub fn sized(figure: &str) -> bool {
    AT_WORK.iter().any(|(name, _)| *name == figure) || small::PARTS.contains(&figure)
}

// Whether a change of the size `lines` is of the smallest size of [`AT_WORK`].
#[must_use]
pub fn small(lines: usize) -> bool {
    (1..=AT_WORK[0].1).contains(&lines)
}

// What the minutes of the tasks `of` one size went to, the mean of each part, the largest first.
#[must_use]
pub fn went_to(of: &[&Value]) -> String {
    let parts: Vec<&str> = TOLD.into_iter().chain([REVIEW]).collect();
    let mut out = format!(
        "\nWhere their minutes went, a task of that size: {}\n",
        means(of, &parts)
    );
    let built = |t: &&&Value| t["figures"][small::TESTS].is_number();
    let built: Vec<&Value> = of.iter().filter(built).copied().collect();
    if !built.is_empty() {
        out += &format!(
            "\nWhat their builds compiled, seconds a task of the {} that built: {}\n",
            built.len(),
            means(&built, &small::PARTS)
        );
    }
    out
}

// The mean of each of `parts` over the tasks `of`, the largest first.
fn means(of: &[&Value], parts: &[&str]) -> String {
    let mean = |part: &str| {
        let each = of.iter().filter_map(|t| t["figures"][part].as_f64());
        each.sum::<f64>() / f64::from(u32::try_from(of.len()).unwrap_or(u32::MAX))
    };
    let mut parts: Vec<(&str, f64)> = parts.iter().map(|p| (*p, mean(p))).collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    let words: Vec<String> = parts.iter().map(|(p, m)| format!("{p} {m:.1}")).collect();
    words.join(", ")
}

// How large a change is: its lines of code, added and taken out both, and those of its tests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lines {
    pub code: usize,
    pub tests_added: usize,
    pub tests_taken: usize,
}

impl Lines {
    #[must_use]
    pub fn plus(self, more: Self) -> Self {
        Self {
            code: self.code + more.code,
            tests_added: self.tests_added + more.tests_added,
            tests_taken: self.tests_taken + more.tests_taken,
        }
    }

    #[must_use]
    pub fn tests(self) -> usize {
        self.tests_added + self.tests_taken
    }

    // Whether the work was in the tests: more of their lines were taken out than code changed, or no code changed at all. Tests added say
    // nothing of it, since nearly every change adds more of them than it has code.
    #[must_use]
    pub fn in_tests(self) -> bool {
        self.tests() > 0 && (self.code == 0 || self.tests_taken > self.code)
    }

    // The lines that the change is sized by: its code, and its tests too where the work was in them.
    #[must_use]
    pub fn size(self) -> usize {
        self.code + if self.in_tests() { self.tests() } else { 0 }
    }
}

// The lines added and taken out by each of the commits `hashes`.
//
// # Errors
// Git's own words.
pub fn code_lines(common: &Path, hashes: &[&str]) -> Result<BTreeMap<String, Lines>, String> {
    if hashes.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut words = vec!["log", "--no-walk=unsorted", "--format=%x01%h", "--numstat"];
    words.extend(hashes);
    let said = super::git(common, &words)?;
    let one = |(hash, _, rows): super::finished::Commit| {
        let rows = rows.iter().filter_map(|r| code_row(r));
        (hash, rows.fold(Lines::default(), Lines::plus))
    };
    Ok(super::finished::parsed(&said)
        .into_iter()
        .map(one)
        .collect())
}

// The lines of a row of git's `--numstat`, `<added>\t<taken>\t<path>`, where the file is code; a file of bytes has dashes for numbers.
fn code_row(row: &str) -> Option<Lines> {
    let mut cells = row.splitn(3, '\t');
    let (added, taken, path) = (cells.next()?, cells.next()?, cells.next()?);
    let path = new_place(path);
    let kind = path.rsplit('.').next()?;
    if !CODE.contains(&kind) || path.split('/').any(|dir| dir == MEASURED) {
        return None;
    }
    let (added, taken) = (added.parse().ok()?, taken.parse().ok()?);
    Some(if path.contains("test") {
        Lines {
            code: 0,
            tests_added: added,
            tests_taken: taken,
        }
    } else {
        Lines {
            code: added + taken,
            ..Lines::default()
        }
    })
}

// Where the file of a `--numstat` row stands now: one that moved is told as `src/{a.rs => b.rs}`, or `a.rs => b.rs` where nothing is shared.
fn new_place(path: &str) -> String {
    let Some((old, new)) = path.split_once(" => ") else {
        return path.to_string();
    };
    let shared = old.split_once('{').map_or("", |(shared, _)| shared);
    format!("{shared}{}", new.replacen('}', "", 1))
}

// The figures of a task's checks and hand-ins: `built` its lines that compiled, tested or waited, `rest` its others. None where it ran neither.
#[must_use]
pub fn of_lines(built: &[&Line], rest: &[&Line]) -> BTreeMap<&'static str, f64> {
    let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    let mut of = BTreeMap::new();
    let ends: Vec<_> = rest.iter().filter(|l| l.hands_in()).collect();
    if !ends.is_empty() {
        let refused = ends.iter().filter(|l| l.code != Some(0));
        of.insert(REFUSED, count(refused.count()));
    }
    let checks = |l: &&&Line| l.in_checks();
    let all = built.iter().chain(rest).filter(checks);
    let runs: BTreeSet<u64> = all.filter_map(|l| l.run).collect();
    if !runs.is_empty() {
        let spent = |run: &u64| {
            let mine = |l: &&&Line| l.in_checks() && l.run == Some(*run);
            let spans = |l: &&Line| (l.from, l.to);
            let busy = held(built.iter().filter(mine).map(spans).collect());
            let all = built.iter().chain(rest).filter(mine).map(spans);
            // the gaps between its steps are its time too
            let whole = all.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
            whole.map_or(0.0, |(from, to)| to - from) - busy
        };
        of.insert(CHECK_RUNS, count(runs.len()));
        of.insert(CHECKS_REST, runs.iter().map(spent).sum::<f64>() / 60.0);
    }
    of
}

// The seconds in which one of `spans` or more ran.
#[must_use]
pub fn held(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = f64::MIN;
    let mut sum = 0.0;
    for (from, to) in spans {
        sum += (to - from.max(end)).max(0.0);
        end = end.max(to);
    }
    sum
}
