// `make measure-compare A=<window> B=<window>`: two windows of the task time breakdown side by side - the tasks landed per pool
// tree-hour, each side's minutes and blocking, the cross-blocking figure with its two sources, and the blocking by category of
// each side. The categories are percentages of their side's working blocking, so windows of unlike length compare.
//
// Each window is read exactly as `make task-time SINCE=<from> UNTIL=<to> [F=]` reads it ([`super::figures`]: the same
// gathering, booking and sides), so a figure here is the one that report prints. A comparison made by hand would work the same
// figures out again, and could differ.
//
// A window is `<from>[..<to>]`, each end as task-time's `SINCE=` takes it: `<N>h` hours before now, or an ISO UTC time. With
// `<to>` left out the window runs to its last line, as task-time's does with no `UNTIL=`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{given_root, parse_with, Spec};
use karo_lane_facts::machine_load::{self, Load};
use serde_json::Value;

use super::super::events::fixed;
use super::super::reply;
use super::book::Cell;
use super::cross::{self, Cross};
use super::{iso_of, m, pct, since_of, Sides};
use crate::Reply;

// One window's figures, as [`super::figures`] reads them.
#[derive(Debug, Clone, Default)]
pub struct Figures {
    // The window in UTC seconds.
    pub window: (f64, f64),
    // The tasks landed in it.
    pub landed: usize,
    // The wholes of its two sides; the cross-blocking is in the tasks' side's blocking.
    pub sides: Sides,
    // The blocking seconds spent waiting on the GM or the soft cap.
    pub gm_block: f64,
    // The tasks' side's categories (the GM's left out), largest first.
    pub tasks: Vec<(String, Cell)>,
    // The landings' side's categories, largest first.
    pub landings: Vec<(String, Cell)>,
    // A task's wait on a landing, with the pool trees held (tree-seconds).
    pub cross: Cross,
    // How busy the machine was, where the sampler has it.
    pub load: Option<Load>,
    // The tokens of a task that the usage log holds as finished in the window, of every feature; none where it holds none.
    pub tokens: Option<f64>,
}

// The tokens a task, of the tasks whose last line in the usage log falls in `window`. A line holds its task's tokens up to then, so the last
// one holds the ones before it; what came after a hand-in is lines of its own (`after`), added where its task is counted.
#[must_use]
pub fn tokens(common: &Path, window: (f64, f64)) -> Option<f64> {
    let text = std::fs::read_to_string(common.join("karo-events/usage/usage.jsonl")).ok()?;
    let mut tasks: BTreeMap<String, f64> = BTreeMap::new();
    let lines = text.lines().filter(|l| l.contains("\"tasks\""));
    for v in lines.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let at = v["utc"].as_str().and_then(karo_os::iso::parse);
        let in_window = at.is_some_and(|t| window.0 <= t && t < window.1);
        let Some(total) = v["tokens"]["total"].as_f64().filter(|_| in_window) else {
            continue;
        };
        let task = format!("{} {}", v["feature"], v["tasks"]);
        if v["after"].is_null() {
            tasks.insert(task, total);
        } else if let Some(had) = tasks.get_mut(&task) {
            *had += total;
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of tasks, far under 2^52"
    )]
    let n = tasks.len() as f64;
    (n > 0.0).then(|| tasks.values().sum::<f64>() / n)
}

impl Figures {
    #[must_use]
    pub fn hours(&self) -> f64 {
        (self.window.1 - self.window.0).max(0.0) / 3600.0
    }

    // The pool trees held over the window, time-weighted.
    #[must_use]
    pub fn trees(&self) -> f64 {
        super::models::trees(&self.cross, self.window)
    }

    // The tasks landed per pool tree-hour, `None` where no tree was held.
    #[must_use]
    pub fn per_tree_hour(&self) -> Option<f64> {
        let tree_hours = self.cross.held / 3600.0;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of tasks, far under 2^52"
        )]
        let landed = self.landed as f64;
        (tree_hours > 0.0).then(|| landed / tree_hours)
    }
}

// `<from>[..<to>]` as the two ends task-time reads, each `<N>h` counted back from `now`; `<to>` empty where left out.
//
// # Errors
//
// An empty window, or an end that is `<N>h` with no number.
pub fn window_of(text: &str, now: f64) -> Result<(String, String), String> {
    let (from, to) = text.split_once("..").unwrap_or((text, ""));
    if from.trim().is_empty() {
        return Err(format!("measure-compare: the window '{text}' names no start: <N>h or an ISO UTC time, then ..<end> if it ends"));
    }
    let to = match to.trim() {
        "" => String::new(),
        t => since_of(t, now)?,
    };
    Ok((since_of(from.trim(), now)?, to))
}

// A number to `n` places, `-` where there is none.
fn opt(x: Option<f64>, n: usize) -> String {
    x.map_or_else(|| "-".to_owned(), |v| fixed(v, n))
}

// `b - a`, signed, to `n` places; `-` where either is missing.
fn delta(a: Option<f64>, b: Option<f64>, n: usize) -> String {
    match (a, b) {
        (Some(a), Some(b)) => {
            let said = fixed(b - a, n);
            // a change that rounds to nothing is said unsigned: "+0.0" and "-0.0" read as a change
            if said
                .trim_start_matches('-')
                .chars()
                .all(|c| c == '0' || c == '.')
            {
                fixed(0.0, n)
            } else if b > a {
                format!("+{said}")
            } else {
                said
            }
        }
        _ => "-".to_owned(),
    }
}

// One row of the top table: a figure of each window and their difference.
fn row(out: &mut String, name: &str, (a, b): (Option<f64>, Option<f64>), n: usize) {
    let _ = writeln!(
        out,
        "| {name} | {} | {} | {} |",
        opt(a, n),
        opt(b, n),
        delta(a, b, n)
    );
}

// A side's blocking by category: each category of either window, its blocking minutes and share of its side's working blocking in
// each, and the change in that share (percentage points) - largest first by the larger share.
fn by_category(
    out: &mut String,
    heading: &str,
    (a, a_of): (&[(String, Cell)], f64),
    (b, b_of): (&[(String, Cell)], f64),
) {
    let _ = write!(
        out,
        "\n## Blocking by category, {heading}\n\n| category | A min | A % | B min | B % | B - A (points) |\n|---|---|---|---|---|---|\n"
    );
    let names: BTreeSet<&str> = a.iter().chain(b).map(|(c, _)| c.as_str()).collect();
    let block = |rows: &[(String, Cell)], c: &str| {
        rows.iter()
            .find(|(x, _)| x == c)
            .map_or(0.0, |(_, cell)| cell.block)
    };
    let share = |x: f64, of: f64| (of > 0.0).then(|| 100.0 * x / of);
    let mut rows: Vec<(&str, f64, f64)> = names
        .into_iter()
        .map(|c| (c, block(a, c), block(b, c)))
        .filter(|(_, x, y)| *x > 0.0 || *y > 0.0)
        .collect();
    rows.sort_by(|x, y| {
        let big = |r: &(&str, f64, f64)| {
            share(r.1, a_of)
                .unwrap_or(0.0)
                .max(share(r.2, b_of).unwrap_or(0.0))
        };
        big(y).total_cmp(&big(x)).then(x.0.cmp(y.0))
    });
    if rows.is_empty() {
        out.push_str("| (no blocking booked in either window) | | | | | |\n");
    }
    for (c, x, y) in rows {
        let _ = writeln!(
            out,
            "| {c} | {} | {} | {} | {} | {} |",
            m(x),
            pct(x, a_of),
            m(y),
            pct(y, b_of),
            delta(share(x, a_of), share(y, b_of), 1)
        );
    }
}

// The two windows' figures side by side.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "the compare's report, one block a table in the order it prints"
)]
pub fn render(a: &Figures, b: &Figures) -> String {
    let span = |f: &Figures| format!("{} to {}", iso_of(f.window.0), iso_of(f.window.1));
    let mut out = format!(
        "# Two windows side by side (make measure-compare, 461 T210)\n\nA: {} UTC; B: {} UTC - each read as `make task-time SINCE= UNTIL=` \
         reads it. A share is of its own side's working blocking (the GM's wait left out), so windows of unlike length compare.\n\n\
         | figure | A | B | B - A |\n|---|---|---|---|\n",
        span(a),
        span(b)
    );
    let both = |f: &dyn Fn(&Figures) -> f64| (Some(f(a)), Some(f(b)));
    let min = |x: f64| x / 60.0;
    row(&mut out, "hours", both(&Figures::hours), 1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of tasks, far under 2^52"
    )]
    row(&mut out, "tasks landed", both(&|f| f.landed as f64), 0);
    row(
        &mut out,
        "pool trees held (time-weighted)",
        both(&Figures::trees),
        2,
    );
    row(
        &mut out,
        "pool tree-hours",
        both(&|f| f.cross.held / 3600.0),
        1,
    );
    row(
        &mut out,
        "tasks landed per pool tree-hour",
        (a.per_tree_hour(), b.per_tree_hour()),
        2,
    );
    row(
        &mut out,
        "the tasks' side: minutes",
        both(&|f| min(f.sides.tasks.min)),
        1,
    );
    row(
        &mut out,
        "the tasks' side: blocking minutes",
        both(&|f| min(f.sides.tasks.block)),
        1,
    );
    row(
        &mut out,
        "a task waited on a landing (cross-blocking) minutes",
        both(&|f| min(f.cross.both)),
        1,
    );
    row(
        &mut out,
        "- of it a free tree during a landing",
        both(&|f| min(f.cross.idle)),
        1,
    );
    row(
        &mut out,
        "- of it a handout refused uncarried",
        both(&|f| min(f.cross.refused)),
        1,
    );
    row(
        &mut out,
        "the landings' side: minutes",
        both(&|f| min(f.sides.landings.min)),
        1,
    );
    row(
        &mut out,
        "the landings' side: blocking minutes",
        both(&|f| min(f.sides.landings.block)),
        1,
    );
    row(
        &mut out,
        "waiting on the GM or the soft cap: blocking minutes",
        both(&|f| min(f.gm_block)),
        1,
    );
    let million = |f: &Figures| f.tokens.map(|t| t / 1e6);
    row(
        &mut out,
        "tokens a task finished in the window (usage log, every feature), millions",
        (million(a), million(b)),
        2,
    );
    let load = |f: &Figures, of: fn(&Load) -> f64| f.load.as_ref().map(of);
    let stalls: [(&str, fn(&Load) -> f64); 3] = [
        ("processor", |l| l.cpu),
        ("disk", |l| l.disk),
        ("memory", |l| l.memory),
    ];
    for (of, read) in stalls {
        let name = format!("the machine: % of the time work waited for the {of}");
        row(&mut out, &name, (load(a, read), load(b, read)), 1);
    }
    let compared = machine_load::compared(a.load.as_ref(), b.load.as_ref());
    let _ = writeln!(out, "\n{compared} (A is \"before\", B \"now\".)");
    let _ = writeln!(
        out,
        "\nBuilder places: A {}; B {}.",
        cross::ran_said(&a.cross.ran),
        cross::ran_said(&b.cross.ran)
    );
    // the cross-blocking is in the tasks' side's blocking, so its share is read against the same whole
    let mut a_tasks = a.tasks.clone();
    let mut b_tasks = b.tasks.clone();
    for (f, rows) in [(a, &mut a_tasks), (b, &mut b_tasks)] {
        if f.cross.both > 0.0 {
            rows.push((
                "a task waited on a landing (cross-blocking)".to_owned(),
                Cell {
                    block: f.cross.both,
                    ..Cell::default()
                },
            ));
        }
    }
    by_category(
        &mut out,
        "the tasks' side",
        (&a_tasks, a.sides.tasks.block),
        (&b_tasks, b.sides.tasks.block),
    );
    by_category(
        &mut out,
        "the landings' side (the second tier)",
        (&a.landings, a.sides.landings.block),
        (&b.landings, b.sides.landings.block),
    );
    out
}

const USAGE: &str = "usage: karo-gate measure compare --a <from>[..<to>] --b <from>[..<to>] [--feature F] [--root R] [--back 48h]   (each end <N>h or an ISO UTC time)";

// `karo-gate measure compare --a W --b W [--feature F] [--root R] [--back 48h]` (`make measure-compare A= B=`), from the root's
// event logs and the transcripts under `projects`; `now` is the time that `<N>h` counts back from.
#[must_use]
pub fn cli(args: &[String], projects: &Path, now: f64) -> Reply {
    let specs = [
        Spec::value("--a"),
        Spec::value("--b"),
        Spec::value("--feature"),
        Spec::value("--root"),
        Spec::value("--back"),
    ];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{USAGE}\n{why}\n"), 2),
    };
    let (a, b) = (p.text("--a", ""), p.text("--b", ""));
    if a.is_empty() || b.is_empty() {
        return reply(
            String::new(),
            format!("{USAGE}\nmeasure-compare: both A= and B= are needed, e.g. A=48h..24h B=24h\n"),
            2,
        );
    }
    // the same knob and default as `make task-time`'s `BACK=`, so a window's figures are the ones it prints
    let back = p.text("--back", "48h");
    let Some(back_h) = back.strip_suffix('h').and_then(|n| n.parse::<f64>().ok()) else {
        return reply(
            String::new(),
            format!("measure-compare: BACK={back}: <N>h\n"),
            1,
        );
    };
    let root = match given_root(p.text("--root", ".")) {
        Ok(root) => root,
        Err(said) => return said,
    };
    let read = |w: &str| {
        let (since, until) = window_of(w, now)?;
        super::figures(
            &root,
            (&since, &until, back_h),
            p.text("--feature", ""),
            projects,
        )
    };
    match read(a).and_then(|fa| Ok((fa, read(b)?))) {
        Ok((fa, fb)) => reply(render(&fa, &fb), String::new(), 0),
        Err(why) => reply(String::new(), format!("{why}\n"), 1),
    }
}
