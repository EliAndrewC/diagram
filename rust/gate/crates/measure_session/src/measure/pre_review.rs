// `karo-gate measure pre-review` (`make pre-review-figures`): the five figures by which the builder pre-review trial is judged
// (`docs/process/BUILDER_PRE_REVIEW/`): (1) follow-up tasks filed a landed change, (2) tier-review findings a landed change, (3) changes
// reaching main an hour, (4) builder wall minutes a task and (5) builder tokens a task. They are read over the `--hours` before `--until`
// and over the last `--last` changes landed before it.
//
// THE METHOD AND THE UNITS are the baseline's, so that a check-in's figures can be set beside it: `record.md` and `results.txt` in
// `docs/process/BUILDER_PRE_REVIEW/measurements/2026-12-09/477-t289-builder-pre-review-baseline/`.
// - A CHANGE is a commit of a lane `landed` event's `landed` list (`<common>/karo-lane/lane.jsonl`) before `--until`; its feature and
//   tasks are its subject's opening `<feature> T<n>[,T<m>]`, else the last `(<feature> T<n>...` in it.
// - (1) counts, for each change, the boxes its builder filed (the `+- [ ] T<n>` lines its `specs/open/features/*/tasks.md` diff adds) and its carried
//   findings (a `finding` of `karo-lane/findings.jsonl` naming the change with a `deferred` line). It is also given by kind (`kinds.rs`):
//   each change under the kind tag its tasks carry, beside the kind's expected rate.
// - (2) counts the `finding` lines that name the change.
// - (3) is the changes over the window's hours, and over the last changes' span from the first landing to the last (N-1 over it), each
//   cut to 2 places as the baseline's `bc` cut it.
// - (4) and (5): a BUILDER is a transcript under a `-karo*` project of `--projects` whose first user prompt carries a `BUILDER-BRIEF
//   <feature> T<n> KIND=<kind>` line, last written at or after the window's start and starting in it. Its wall minutes are its last
//   timestamp less its first, to the second, cut to a tenth; its tokens are `measure spent`'s fold. A TASK's figure sums its builders by
//   the brief's `<feature> <tasks>`; a `fixup` builder is a batch's and is left out of the task rows.
//
// `--start` keeps work begun before the trial out of its figures. The window opens at it where it is later than `--until` less `--hours`,
// and a change, a builder and a task row count only where every task they name was first briefed at or after it: the earliest start of
// any builder transcript naming the task, however long ago last written. A task with no builder, or a change naming none, is outside the
// sample. The review lines count only the sample's changes (a reviewed change that did not land is read from git for its tasks), their
// findings and those findings' carries; the batch line counts a batch that landed none of the sample's changes with those that landed
// nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_check_rounds::checks::arbiter::epoch_iso;
use karo_gate_core::record::args::{parse, Spec};
use karo_gate_core::scatter;
use karo_records::features::task_diff;
use karo_text::names::STANDALONE;
use serde_json::Value;

use super::events::re;
use super::reply;
use super::shared::iso_of;
use crate::Reply;

mod builders;
mod kinds;
pub use builders::Builder;

// The window's hours where `--hours` is not given: the length of the baseline's window, a week.
// PROCESS: BUILDER_PRE_REVIEW.five_figures
pub const HOURS: f64 = 168.0;

// The last changes read where `--last` is not given: as many as the baseline read.
// PROCESS: BUILDER_PRE_REVIEW.five_figures
pub const LAST: usize = 60;

// The builder kinds, in the baseline's order.
const KINDS: [&str; 5] = ["fix", "measurement", "build-half", "closing-half", "fixup"];

// The tasks a subject opens with, `477 T1,T2` or `standalone S2`; a standalone task's id alone, `S2: `, names it too.
static OPENS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:[0-9]{3} T|standalone S)[0-9]+[a-z]?(?:[,-][ST]?[0-9]+[a-z]?)*|^S[0-9]+[a-z]?(?=:)")
});
static CLOSES: LazyLock<Regex> =
    LazyLock::new(|| re(r"\(((?:[0-9]{3} T|standalone S)[0-9]+[a-z]?(?:[,-][ST]?[0-9]+[a-z]?)*)"));
static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"^\+- \[ \] [ST][0-9]+"));

const USAGE: &str = "usage: karo-gate measure pre-review --common <git common dir> [--until <ISO UTC>|now] [--hours 168] [--last 60] [--start <ISO UTC>] [--out <dir>]\n";

// A landed change, read.
#[derive(Clone)]
struct Change {
    utc: String,
    at: f64,
    batch: String,
    sha: String,
    // `<feature> <tasks>` of its subject, where it names one.
    named: Option<String>,
    filed: usize,
    findings: usize,
    carried: usize,
    // The kind tag its tasks carry, written `<kind>/<domain>`, or `untagged`.
    kind: String,
}

// What is asked, its times read.
struct Ask {
    until: f64,
    // The window's start: `--until` less `--hours`, or `--start` where later.
    from: f64,
    last: usize,
    start: Option<f64>,
}

// `karo-gate measure pre-review ...`: `root` the tree git reads each change in, `projects` the transcripts' directory.
#[must_use]
pub fn cli(rest: &[String], root: &Path, projects: &Path, now: f64) -> Reply {
    let specs = [
        "--common", "--until", "--hours", "--last", "--start", "--out",
    ]
    .map(Spec::value);
    let Ok(p) = parse(rest, &specs) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let until = match p.text("--until", "now") {
        "now" => now,
        t => epoch_iso(t),
    };
    let hours = p
        .text("--hours", "")
        .parse::<f64>()
        .ok()
        .filter(|h| *h > 0.0);
    let last = p
        .text("--last", "")
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0);
    let start = p.has("--start").then(|| epoch_iso(p.text("--start", "")));
    let bad = |x: Option<f64>| x.is_some_and(|t| t <= 0.0);
    if !p.has("--common")
        || until <= 0.0
        || bad(start)
        || (p.has("--hours") && hours.is_none())
        || (p.has("--last") && last.is_none())
    {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    let common = PathBuf::from(p.text("--common", ""));
    let Ok(lane) = std::fs::read_to_string(common.join("karo-lane/lane.jsonl")) else {
        return reply(
            String::new(),
            format!(
                "measure pre-review: no lane log at {}\n",
                common.join("karo-lane/lane.jsonl").display()
            ),
            1,
        );
    };
    let hours = hours.unwrap_or(HOURS);
    let ask = Ask {
        until,
        from: (until - hours * 3600.0).max(start.unwrap_or(0.0)),
        last: last.unwrap_or(LAST),
        start,
    };
    let findings = jsonl(
        &std::fs::read_to_string(common.join("karo-lane/findings.jsonl")).unwrap_or_default(),
    );
    let builders = builders::read(projects, ask.from.min(start.unwrap_or(f64::MAX)), ask.until);
    let out = p.has("--out").then(|| PathBuf::from(p.text("--out", "")));
    // a task's first brief is read from every transcript, however old, where a sample is asked: from the window's alone, a task begun
    // long before would look new
    let first = if start.is_some() {
        builders::first_briefs(projects)
    } else {
        BTreeMap::new()
    };
    let text = report(
        &ask,
        &jsonl(&lane),
        &findings,
        &builders,
        first,
        root,
        out.as_deref(),
    );
    reply(text, String::new(), 0)
}

// Each line of a JSON-lines log that parses.
fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn at(v: &Value) -> f64 {
    epoch_iso(v["utc"].as_str().unwrap_or_default())
}

fn is(v: &Value, event: &str) -> bool {
    v["event"] == event
}

// `<feature> T<n>` of each task `named` (`477 T1,T2` or `477 T1,2`) names, `standalone S<n>` of a standalone one.
fn task_keys(named: &str) -> Vec<String> {
    let (feature, tasks) = named.split_once(' ').unwrap_or((named, ""));
    let letter = if feature == STANDALONE { 'S' } else { 'T' };
    tasks
        .split(',')
        .map(|t| format!("{feature} {letter}{}", t.trim_start_matches(letter)))
        .collect()
}

// Whether every task `named` names was first briefed at or after the sample's start (always, with no start).
// PROCESS: BUILDER_PRE_REVIEW.five_figures
fn in_sample(named: Option<&str>, first: &BTreeMap<String, f64>, start: Option<f64>) -> bool {
    let Some(start) = start else {
        return true;
    };
    named.is_some_and(|n| {
        task_keys(n)
            .iter()
            .all(|k| first.get(k).is_some_and(|t| *t >= start))
    })
}

// The change `sha`'s subject's feature and tasks, and the boxes its `tasks.md` diff adds.
fn subject_and_boxes(root: &Path, sha: &str) -> (Option<String>, usize) {
    let shown = karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            // the whole diff: with a pathspec, git shows nothing at all of a commit that does not touch it, its subject included
            .args(["show", "-U0", "--no-renames", "--format=%s", sha]),
    )
    .map(|o| task_diff::as_lines(&String::from_utf8_lossy(&o.stdout)))
    .unwrap_or_default();
    let subject = shown.lines().next().unwrap_or_default();
    let named = OPENS
        .find(subject)
        .ok()
        .flatten()
        .map(|m| match m.as_str() {
            id if id.starts_with('S') => format!("{STANDALONE} {id}"),
            named => named.to_owned(),
        })
        .or_else(|| {
            CLOSES
                .captures_iter(subject)
                .map_while(Result::ok)
                .last()
                .map(|c| c[1].to_owned())
        });
    // a file's section opens at its `diff --git` line; the file is a `tasks.md` of any feature, in either layout of `specs/`, or the
    // list that a task's own file is read as
    let mut in_tasks = false;
    let mut boxes = 0;
    for l in shown.lines().skip(1) {
        if let Some(file) = l.strip_prefix("diff --git a/") {
            let file = file.split(" b/").next().unwrap_or_default();
            in_tasks = task_diff::list_of(file).is_some_and(|(_, list)| list == "tasks.md");
        } else if in_tasks && BOX.is_match(l).unwrap_or(false) {
            boxes += 1;
        }
    }
    (named, boxes)
}

// The landed changes before `--until`, in landing order, each read.
fn changes(lane: &[Value], findings: &[Value], root: &Path, until: f64) -> Vec<Change> {
    let deferred: BTreeSet<&str> = findings
        .iter()
        .filter(|f| is(f, "deferred"))
        .filter_map(|f| f["id"].as_str())
        .collect();
    let mut lines = kinds::Lines::default();
    let mut out = Vec::new();
    for e in lane.iter().filter(|e| is(e, "landed") && at(e) < until) {
        for sha in e["landed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let of = |f: &&Value| is(f, "finding") && f["commit"] == sha;
            let (named, filed) = subject_and_boxes(root, sha);
            let kind = lines
                .kind(root, named.as_deref())
                .map_or_else(|| kinds::UNTAGGED.to_owned(), |t| t.written());
            out.push(Change {
                utc: e["utc"].as_str().unwrap_or_default().to_owned(),
                at: at(e),
                batch: e["batch"].as_str().unwrap_or_default().to_owned(),
                sha: sha.to_owned(),
                named,
                filed,
                findings: findings.iter().filter(of).count(),
                carried: findings
                    .iter()
                    .filter(of)
                    .filter(|f| f["id"].as_str().is_some_and(|i| deferred.contains(i)))
                    .count(),
                kind,
            });
        }
    }
    out
}

// `n=.. sum=.. mean=.. median=.. p90=..` of `values`, as the baseline's `stats` printed them.
fn stats(values: &[f64]) -> String {
    if values.is_empty() {
        return "n=0".to_owned();
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let sum: f64 = v.iter().sum();
    let median = if n % 2 == 1 {
        v[n / 2]
    } else {
        f64::midpoint(v[n / 2 - 1], v[n / 2])
    };
    // the baseline script's awk formula, `v[int(0.9*NR+0.999)]`, 1-based
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "counts far below 2^52"
    )]
    let p90 = v[((0.9 * n as f64 + 0.999) as usize).clamp(1, n) - 1];
    #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
    let mean = sum / n as f64;
    format!(
        "n={n} sum={sum:.0} mean={mean:.2}{} median={median:.1} p90={p90:.1}",
        scatter::behind(scatter::mean(&v))
    )
}

// `x` cut (not rounded) to `places`, as `bc`'s `scale` cuts.
fn cut(x: f64, places: i32) -> String {
    let scale = 10f64.powi(places);
    #[expect(clippy::cast_sign_loss, reason = "places is 1 to 3")]
    let width = places as usize;
    format!("{:.width$}", (x * scale + 1e-9).trunc() / scale)
}

#[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
fn col(rows: &[Change], f: impl Fn(&Change) -> usize) -> Vec<f64> {
    rows.iter().map(|c| f(c) as f64).collect()
}

// The figures (1) and (2) of one set of changes.
fn follow_ups(out: &mut String, label: &str, rows: &[Change]) {
    let small: Vec<&Change> = rows.iter().filter(|c| c.filed <= 10).collect();
    let over = rows
        .iter()
        .filter(|c| c.filed > 10)
        .fold(String::new(), |mut s, c| {
            let _ = write!(
                s,
                "{} {}={}; ",
                &c.sha[..c.sha.len().min(10)],
                c.named.as_deref().unwrap_or("none"),
                c.filed
            );
            s
        });
    #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
    let small: Vec<f64> = small.iter().map(|c| c.filed as f64).collect();
    let _ = writeln!(out, "\n== {label}: {} changes landed", rows.len());
    let _ = writeln!(out, "(1) follow-ups filed per landed change:");
    let _ = writeln!(
        out,
        "    builder-filed boxes, all changes:        {}",
        stats(&col(rows, |c| c.filed))
    );
    let _ = writeln!(
        out,
        "    builder-filed boxes, changes adding <=10: {}  (over 10: {over})",
        stats(&small)
    );
    let _ = writeln!(
        out,
        "    carried findings (deferred to a task):   {}",
        stats(&col(rows, |c| c.carried))
    );
    let _ = writeln!(
        out,
        "    both, per change:                        {}",
        stats(&col(rows, |c| c.filed + c.carried))
    );
    kinds::by_kind(out, rows);
    let _ = writeln!(
        out,
        "(2) tier-review findings per landed change: {}",
        stats(&col(rows, |c| c.findings))
    );
}

// The window's reviews, findings by class and the falsifier's two counts.
fn reviews(out: &mut String, ask: &Ask, findings: &[Value], keep: &dyn Fn(&str) -> bool) {
    let within = |v: &&Value| (ask.from..ask.until).contains(&at(v));
    let reviewed: Vec<&Value> = findings
        .iter()
        .filter(|v| is(v, "reviewed"))
        .filter(within)
        .collect();
    let changes: BTreeSet<&str> = reviewed
        .iter()
        .flat_map(|r| r["changes"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .filter(|c| keep(c))
        .collect();
    let found: Vec<&Value> = findings
        .iter()
        .filter(|v| is(v, "finding"))
        .filter(within)
        .filter(|f| keep(f["commit"].as_str().unwrap_or_default()))
        .collect();
    // a carry counts where its finding does (a finding of a change outside the sample is outside it)
    let ids: BTreeSet<&str> = findings
        .iter()
        .filter(|f| is(f, "finding") && keep(f["commit"].as_str().unwrap_or_default()))
        .filter_map(|f| f["id"].as_str())
        .collect();
    let carried = findings
        .iter()
        .filter(|v| is(v, "deferred"))
        .filter(within)
        .filter(|v| v["id"].as_str().is_some_and(|i| ids.contains(i)))
        .count();
    let mut classes: BTreeMap<&str, usize> = BTreeMap::new();
    for f in &found {
        *classes
            .entry(f["class"].as_str().unwrap_or("?"))
            .or_default() += 1;
    }
    let by = classes.iter().fold(String::new(), |mut s, (k, n)| {
        let _ = write!(s, "{k} {n}; ");
        s
    });
    let true_of = |k: &str| found.iter().filter(|f| f[k] == true).count();
    #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
    let rate = found.len() as f64 / changes.len().max(1) as f64;
    let _ = writeln!(
        out,
        "\n== window reviews: {} batch reviews over {} distinct changes; {} findings ({} a reviewed change), {carried} carried as tasks",
        reviewed.len(),
        changes.len(),
        found.len(),
        cut(rate, 3)
    );
    let _ = writeln!(out, "   by class: {by}");
    let _ = writeln!(
        out,
        "   a dependent had to change / the wrong case had occurred (review-tier's falsifier, docs/process/audits/review-tier.md): dependent {} of {n}, occurred {} of {n}",
        true_of("dependent"),
        true_of("occurred"),
        n = found.len()
    );
}

// A task row: `<feature> <tasks>`, its builders' minutes and tokens summed, and how many.
type TaskRow = (String, f64, i64, usize);

fn task_rows<'a>(builders: impl Iterator<Item = &'a Builder>) -> Vec<TaskRow> {
    let mut rows: BTreeMap<String, (f64, i64, usize)> = BTreeMap::new();
    for b in builders.filter(|b| b.kind != "fixup") {
        let r = rows
            .entry(format!("{} {}", b.feature, b.tasks))
            .or_default();
        r.0 += b.minutes;
        r.1 += b.total;
        r.2 += 1;
    }
    rows.into_iter()
        .map(|(k, (m, t, n))| (k, m, t, n))
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "token counts far below 2^52")]
fn task_stats(out: &mut String, rows: &[TaskRow]) {
    let _ = writeln!(
        out,
        "      wall min: {}",
        stats(&rows.iter().map(|r| r.1).collect::<Vec<_>>())
    );
    let _ = writeln!(
        out,
        "      tokens:   {}",
        stats(&rows.iter().map(|r| r.2 as f64).collect::<Vec<_>>())
    );
}

// The whole report, and its tables written under `out` where asked.
#[expect(
    clippy::too_many_lines,
    reason = "the five figures written in their report's order"
)]
fn report(
    ask: &Ask,
    lane: &[Value],
    findings: &[Value],
    builders: &[Builder],
    mut first: BTreeMap<String, f64>,
    root: &Path,
    out: Option<&Path>,
) -> String {
    for b in builders {
        for k in task_keys(&format!("{} {}", b.feature, b.tasks)) {
            let t = first.entry(k).or_insert(b.at);
            *t = t.min(b.at);
        }
    }
    let sampled = |named: Option<&str>| in_sample(named, &first, ask.start);
    let all: Vec<Change> = changes(lane, findings, root, ask.until)
        .into_iter()
        .filter(|c| sampled(c.named.as_deref()))
        .collect();
    let window: Vec<Change> = all.iter().filter(|c| c.at >= ask.from).cloned().collect();
    let lasts = &all[all.len().saturating_sub(ask.last)..];
    let mut text = format!(
        "window: {} .. {} ({} h){}; last {}: the last {} changes landed before {}{}\n",
        iso_of(ask.from),
        iso_of(ask.until),
        cut((ask.until - ask.from) / 3600.0, 2),
        ask.start.map_or(String::new(), |s| format!(
            ", its sample the tasks first briefed at or after {}",
            iso_of(s)
        )),
        ask.last,
        ask.last,
        iso_of(ask.until),
        out.map_or(String::new(), |o| format!("; tables in {}", o.display()))
    );
    follow_ups(&mut text, "window", &window);
    follow_ups(&mut text, &format!("last {}", ask.last), lasts);
    // a reviewed change that did not land is read from git for its tasks; with no start every change is kept
    let landed: BTreeMap<&str, bool> = all.iter().map(|c| (c.sha.as_str(), true)).collect();
    let keep = |sha: &str| {
        ask.start.is_none()
            || landed.contains_key(sha)
            || sampled(subject_and_boxes(root, sha).0.as_deref())
    };
    reviews(&mut text, ask, findings, &keep);
    // (3)
    let hours = (ask.until - ask.from) / 3600.0;
    #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
    let rate = window.len() as f64 / hours;
    let _ = writeln!(
        text,
        "\n(3) throughput: window {} changes / {} h = {} an hour",
        window.len(),
        cut(hours, 2),
        cut(rate, 2)
    );
    let batches: Vec<&Value> = lane
        .iter()
        .filter(|e| is(e, "landed") && (ask.from..ask.until).contains(&at(e)))
        .collect();
    // with a start, a batch that landed no change of the sample is counted with those that landed nothing
    let empty = batches
        .iter()
        .filter(|e| {
            !e["landed"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|s| landed.contains_key(s))
        })
        .count();
    let nothing = if ask.start.is_some() {
        "landed no change of the sample"
    } else {
        "landed nothing"
    };
    let _ = writeln!(
        text,
        "    window lane batches: {} batches, {empty} {nothing}",
        batches.len()
    );
    if let (Some(a), Some(z)) = (lasts.first(), lasts.last()) {
        let span = cut((z.at - a.at) / 3600.0, 2).parse::<f64>().unwrap_or(0.0);
        #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
        let per = if span > 0.0 {
            cut((lasts.len() - 1) as f64 / span, 2)
        } else {
            "-".to_owned()
        };
        let _ = writeln!(
            text,
            "    last {}: {} changes landed {} .. {}, {span:.2} h = {per} an hour (N-1 over the span from the first to the last landing)",
            ask.last,
            lasts.len(),
            a.utc,
            z.utc
        );
    }
    // (4), (5)
    let counted: Vec<&Builder> = builders
        .iter()
        .filter(|b| {
            (ask.from..ask.until).contains(&b.at)
                && sampled(Some(&format!("{} {}", b.feature, b.tasks)))
        })
        .collect();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for b in &counted {
        *kinds.entry(b.kind.as_str()).or_default() += 1;
    }
    let by = kinds.iter().fold(String::new(), |mut s, (k, n)| {
        let _ = write!(s, "{k} {n}; ");
        s
    });
    let _ = writeln!(
        text,
        "\n(4)(5) builders started in the window: {} transcripts; by kind: {by}",
        counted.len()
    );
    for k in KINDS {
        let of: Vec<&&Builder> = counted.iter().filter(|b| b.kind == k).collect();
        if of.is_empty() {
            continue;
        }
        #[expect(clippy::cast_precision_loss, reason = "token counts far below 2^52")]
        let tokens: Vec<f64> = of.iter().map(|b| b.total as f64).collect();
        let _ = writeln!(
            text,
            "    {k} wall min: {}",
            stats(&of.iter().map(|b| b.minutes).collect::<Vec<_>>())
        );
        let _ = writeln!(text, "    {k} tokens:   {}", stats(&tokens));
    }
    let tasks = task_rows(counted.iter().copied());
    let _ = writeln!(
        text,
        "    per task (non-fixup builders summed, {} tasks):",
        tasks.len()
    );
    task_stats(&mut text, &tasks);
    let named: BTreeSet<String> = lasts
        .iter()
        .filter_map(|c| c.named.as_deref())
        .flat_map(task_keys)
        .collect();
    let last_tasks: Vec<TaskRow> = tasks
        .iter()
        .filter(|r| task_keys(&r.0).iter().any(|k| named.contains(k)))
        .cloned()
        .collect();
    let _ = writeln!(
        text,
        "    last {}: {} tasks named by the {} changes, {} with a builder started in the window",
        ask.last,
        named.len(),
        lasts.len(),
        last_tasks.len()
    );
    task_stats(&mut text, &last_tasks);
    if let Some(dir) = out {
        if let Err(e) = tables(dir, &window, lasts, &counted, &tasks, &last_tasks) {
            let _ = writeln!(text, "\ntables not written to {}: {e}", dir.display());
        }
    }
    text
}

impl Change {
    fn row(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            self.utc,
            self.batch,
            &self.sha[..self.sha.len().min(10)],
            self.named.as_deref().unwrap_or("none"),
            self.filed,
            self.findings,
            self.carried
        )
    }
}

// The baseline's tables: a row a change, a builder and a task.
fn tables(
    dir: &Path,
    window: &[Change],
    lasts: &[Change],
    builders: &[&Builder],
    tasks: &[TaskRow],
    last_tasks: &[TaskRow],
) -> std::io::Result<()> {
    let task_lines = |rows: &[TaskRow]| -> String {
        rows.iter().fold(String::new(), |mut s, (k, m, t, n)| {
            let _ = writeln!(s, "{k}\t{m:.1}\t{t}\t{n}");
            s
        })
    };
    std::fs::create_dir_all(dir)?;
    std::fs::write(
        dir.join("changes-window.tsv"),
        window.iter().map(Change::row).collect::<String>(),
    )?;
    std::fs::write(
        dir.join("changes-last.tsv"),
        lasts.iter().map(Change::row).collect::<String>(),
    )?;
    std::fs::write(
        dir.join("builders-window.tsv"),
        builders.iter().map(|b| b.row()).collect::<String>(),
    )?;
    std::fs::write(dir.join("tasks-window.tsv"), task_lines(tasks))?;
    std::fs::write(dir.join("tasks-last.tsv"), task_lines(last_tasks))
}

#[cfg(test)]
mod tests;
