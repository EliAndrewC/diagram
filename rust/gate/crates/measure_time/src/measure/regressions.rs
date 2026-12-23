// THE REGRESSION RATE (471 T18; the GM 2026-12-02 asked for it, saying "like all metrics it can be misleading and gamed in unhealthy
// ways if we're not careful"): the tasks filed whose line ties a defect to a change, per task landed - in `make task-time`'s window
// (the tasks filed and landed in it) and in `make feature-report` (the feature's every task line, per task ticked). Measured by hand
// over 2026-12-01 19:00Z to 12-02 05:00Z as 8 regressions of 94 filed against 175 closed (about 1 in 22).
//
// WHAT COUNTS (the session's decision, 2026-12-02, on its builder's finding that no text rule tells a regression apart in a title):
// - A REGRESSION is a line carrying `make task-add REGRESSES=`'s tag (`l7r_gate_core::regresses`) whose named change - a commit, by
//   its committer time, or a task, by its landing - is inside the window. Only these are the rate's numerator.
// - THE CROSS-CHECK against under-tagging, since a tag can be gamed by leaving it off: the untagged `[bugfix]` lines that name a
//   commit of the window, counted apart and shown beside it - tagged, and sha-named and untagged.
// - NOTHING IS DROPPED to lower the rate: a tag that cannot be read, or that names a commit or task the record cannot find, and a
//   `[bugfix]` naming a sha no commit holds, is UNCLASSIFIED, listed, and the rate is also given with them counted as regressions.
// - A tag naming a change outside the window is listed apart ("outside the window"), a regression of earlier work.
//
// A commit's time is its committer time, not when main took it (a labeled deviation, as `task_time::ticked`'s); every ref's commits
// are read (`git log --all`), since a hand-in's commit is on `staging` and main holds develop's snapshot of it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::regresses::{self, Target};
use l7r_queue::builder_queue::policy::bugfix;

use super::events::{git, Raised};

// A task line filed: its feature's directory name, its id and its title (the line after its id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filed {
    pub feature: String,
    pub id: String,
    pub title: String,
}

// Where a named change landed, against the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Inside,
    Outside,
    Nowhere,
}

// The lines classed, each as `<feature number> <id>: <title>`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rate {
    pub filed: usize,
    pub tagged: Vec<String>,
    pub outside: Vec<String>,
    pub named: Vec<String>,
    pub unclassified: Vec<String>,
}

// A feature directory's number, `451` of `451-x`.
fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// A line's label in the report, its title cut at 120 characters.
fn label(f: &Filed) -> String {
    let title: String = f.title.chars().take(120).collect();
    let cut = if title.len() < f.title.len() {
        "..."
    } else {
        ""
    };
    format!("{} {}: {title}{cut}", number(&f.feature), f.id)
}

// Each of `filed` classed (the module's doc), `commit` saying where a sha (or prefix) landed and `task` where a task of a feature
// number did.
// PROCESS: NEW_TASKS_COUNTED_BY_KIND.regression_tagged
// PROCESS: NEW_TASKS_COUNTED_BY_KIND.undertagging_shown
// PROCESS: NEW_TASKS_COUNTED_BY_KIND.nothing_dropped
pub fn classify(
    filed: &[Filed],
    commit: &dyn Fn(&str) -> Where,
    task: &dyn Fn(&str, &str) -> Where,
) -> Rate {
    let mut r = Rate {
        filed: filed.len(),
        ..Rate::default()
    };
    for f in filed {
        let at = match regresses::of(&f.title) {
            Some(Ok(Target::Commit(sha))) => commit(&sha),
            Some(Ok(Target::Task(feature, id))) => {
                task(feature.as_deref().unwrap_or(number(&f.feature)), &id)
            }
            Some(Err(_)) => Where::Nowhere,
            None if bugfix(&f.title) => {
                let at: Vec<Where> = regresses::shas(&f.title)
                    .iter()
                    .map(|s| commit(s))
                    .collect();
                if at.contains(&Where::Inside) {
                    r.named.push(label(f));
                } else if at.contains(&Where::Nowhere) {
                    r.unclassified.push(label(f));
                }
                continue;
            }
            None => continue,
        };
        match at {
            Where::Inside => r.tagged.push(label(f)),
            Where::Outside => r.outside.push(label(f)),
            Where::Nowhere => r.unclassified.push(label(f)),
        }
    }
    r
}

// `n` per `landed`, with its one-in figure.
fn per(n: usize, landed: usize) -> String {
    if landed == 0 {
        return format!("{n} (no task landed)");
    }
    #[expect(clippy::cast_precision_loss, reason = "counts of tasks")]
    let (x, y) = (n as f64, landed as f64);
    if n == 0 {
        return format!("0 of {landed} (0.000)");
    }
    format!("{n} of {landed} ({:.3}, about 1 in {:.1})", x / y, y / x)
}

// A list's lines, or nothing for an empty one.
fn listed(out: &mut String, head: &str, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let _ = writeln!(out, "{head}:");
    for l in lines {
        let _ = writeln!(out, "- {l}");
    }
    out.push('\n');
}

// The report's section over `r`, `landed` the tasks landed in its window.
#[must_use]
pub fn section(r: &Rate, landed: usize) -> String {
    let mut out = String::from("## The regression rate (471 T18): tasks filed whose line ties a defect to a change landed in the window, per task landed\n\n");
    let _ = writeln!(
        out,
        "{} task lines filed in the window, {landed} tasks landed.\n\n\
         - regressions, tagged `REGRESSES=` (make task-add), the change landed in the window: {}\n\
         - cross-check, untagged `[bugfix]` lines naming a commit of the window: {} - both together: {}\n\
         - unclassified (a tag or sha that resolves to nothing): {} - with them counted as regressions too, the rate is at most {}\n\
         - tagged, the change landed outside the window (not in the rate): {}\n",
        r.filed,
        per(r.tagged.len(), landed),
        r.named.len(),
        per(r.tagged.len() + r.named.len(), landed),
        r.unclassified.len(),
        per(r.tagged.len() + r.named.len() + r.unclassified.len(), landed),
        r.outside.len()
    );
    listed(&mut out, "Tagged", &r.tagged);
    listed(&mut out, "Sha-named, untagged", &r.named);
    listed(&mut out, "Unclassified", &r.unclassified);
    listed(&mut out, "Tagged, outside the window", &r.outside);
    out
}

// The feature report's one line over `r`, `done` its tasks ticked.
#[must_use]
pub fn signal(r: &Rate, done: usize) -> String {
    format!(
        "- regressions (471 T18, `make task-add REGRESSES=`): {} tagged of {done} tasks ticked; untagged `[bugfix]` lines naming a commit: {}; unclassified: {} (all three counted: {})",
        per(r.tagged.len(), done),
        r.named.len(),
        r.unclassified.len(),
        per(r.tagged.len() + r.named.len() + r.unclassified.len(), done)
    )
}

// Every commit of every ref, (sha, committer time), sorted by sha.
//
// # Errors
//
// git's output that is not UTF-8.
pub fn commits(root: &Path) -> Result<Vec<(String, f64)>, Raised> {
    let log = git(root, &["log", "--all", "--format=%H %ct"])?;
    let mut out: Vec<(String, f64)> = log
        .lines()
        .filter_map(|l| {
            let (h, t) = l.split_once(' ')?;
            Some((h.to_owned(), t.trim().parse().ok()?))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.0 == b.0);
    Ok(out)
}

// Where the commit `sha` (a prefix) of `all` landed against `(lo, hi)`: one commit only, else nowhere.
#[must_use]
pub fn commit_at(all: &[(String, f64)], sha: &str, (lo, hi): (f64, f64)) -> Where {
    let i = all.partition_point(|(h, _)| h.as_str() < sha);
    let mut hits = all[i..].iter().take_while(|(h, _)| h.starts_with(sha));
    match (hits.next(), hits.next()) {
        (Some((_, t)), None) if *t >= lo && *t <= hi => Where::Inside,
        (Some(_), None) => Where::Outside,
        _ => Where::Nowhere,
    }
}

// The spec directory of feature `n` under `root`, its name opening `<n>-`, in either layout (498 T04).
fn feature_dir(root: &Path, n: &str) -> Option<PathBuf> {
    let head = format!("{n}-");
    l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|p| {
            p.file_name()
                .and_then(|f| f.to_str())
                .is_some_and(|f| f.starts_with(&head))
        })
}

// Is task `id` ticked in `d` (its tasks.md or its done lines)?
fn ticked_in(d: &Path, id: &str) -> bool {
    // the open tasks read whole, a rolled-over tasks.md's parts too (477 T330)
    let text = l7r_records::features::archive::tasks_parts::full(d)
        + &l7r_records::features::tasks::done_text(d).unwrap_or_default();
    let head = format!("- [x] {id} ");
    text.lines().any(|l| l.trim_start().starts_with(&head))
}

// Where task `id` of feature `n` landed: inside where `landed` holds it, outside where it is ticked, else nowhere.
#[must_use]
pub fn task_at(root: &Path, landed: &[(String, String)], (n, id): (&str, &str)) -> Where {
    if landed.iter().any(|(f, t)| number(f) == n && t == id) {
        return Where::Inside;
    }
    match feature_dir(root, n) {
        Some(d) if ticked_in(&d, id) => Where::Outside,
        _ => Where::Nowhere,
    }
}

// The id of a box line `body` opening `- [ ] ` (or `- [x] ` where `done`), and its title.
fn boxed(body: &str, done: bool) -> Option<(&str, &str)> {
    let rest = body
        .strip_prefix("- [ ] ")
        .or_else(|| body.strip_prefix("- [x] ").filter(|_| done))?;
    let (id, title) = rest.split_once(' ').unwrap_or((rest, ""));
    (id.len() > 1 && id.starts_with('T') && id[1..].chars().all(|c| c.is_ascii_digit()))
        .then_some((id, title))
}

// One commit's `-U0` diff `lines` of `tasks.md` files (the log's pathspec holds it to those): each open box it added that it did not also take out (an amendment or a
// move), as filed.
fn added(lines: &[&str], out: &mut Vec<Filed>) {
    let (mut adds, mut gone): (Vec<Filed>, Vec<(String, String)>) = (Vec::new(), Vec::new());
    let mut feature = String::new();
    for line in lines {
        if let Some(paths) = line.strip_prefix("diff --git ") {
            let path = paths.rsplit(" b/").next().unwrap_or_default();
            // a feature's tasks.md, in either layout (498 T04)
            feature = l7r_records::features::lookup::read(path)
                .filter(|r| r.file == "tasks.md")
                .map(|r| r.unit.name().to_owned())
                .unwrap_or_default();
        } else if let Some((id, title)) = line.strip_prefix('+').and_then(|b| boxed(b, false)) {
            adds.push(Filed {
                feature: feature.clone(),
                id: id.to_owned(),
                title: title.to_owned(),
            });
        } else if let Some((id, _)) = line.strip_prefix('-').and_then(|b| boxed(b, false)) {
            gone.push((feature.clone(), id.to_owned()));
        }
    }
    out.extend(
        adds.into_iter()
            .filter(|f| !gone.iter().any(|(g, i)| *g == f.feature && *i == f.id)),
    );
}

// The task lines filed on `root`'s HEAD (its first parent) inside `(lo, hi)`, oldest first, each once (its first filing), `only`
// holding to a feature's number or directory.
//
// # Errors
//
// git's output that is not UTF-8.
pub fn filed_in(root: &Path, (lo, hi): (f64, f64), only: &str) -> Result<Vec<Filed>, Raised> {
    let (since, until) = (
        format!("--since={}", super::task_time::iso_of(lo)),
        format!("--until={}", super::task_time::iso_of(hi)),
    );
    let specs = l7r_records::features::lookup::pathspecs("tasks.md");
    let log = git(
        root,
        &[
            "log",
            "HEAD",
            "--first-parent",
            "--diff-merges=first-parent",
            "-p",
            "-U0",
            "--no-color",
            "--no-renames",
            "--reverse",
            &since,
            &until,
            "--format=@@commit %ct",
            "--",
        ]
        .into_iter()
        .chain(specs.iter().map(String::as_str))
        .collect::<Vec<_>>(),
    )?;
    let mut out: Vec<Filed> = Vec::new();
    let mut each = |at: Option<f64>, lines: &[&str]| {
        if at.is_some_and(|t| t >= lo && t <= hi) {
            added(lines, &mut out);
        }
    };
    let (mut at, mut lines): (Option<f64>, Vec<&str>) = (None, Vec::new());
    for line in log.lines() {
        if let Some(ct) = line.strip_prefix("@@commit ") {
            each(at, &lines);
            at = ct.trim().parse::<f64>().ok();
            lines.clear();
        } else {
            lines.push(line);
        }
    }
    each(at, &lines);
    let mut seen: Vec<(String, String)> = Vec::new();
    out.retain(|f| {
        let key = (f.feature.clone(), f.id.clone());
        let kept = (only.is_empty() || number(&f.feature) == only || f.feature == only)
            && !seen.contains(&key);
        seen.push(key);
        kept
    });
    Ok(out)
}

// `make task-time`'s section (the module's doc) over `root` for `window`, `landed` its tasks landed (feature directory or number,
// id), `only` its `F=`.
//
// # Errors
//
// git's output that is not UTF-8.
pub fn window(
    root: &Path,
    window: (f64, f64),
    only: &str,
    landed: &[(String, String)],
) -> Result<String, Raised> {
    let filed = filed_in(root, window, only)?;
    let all = commits(root)?;
    let r = classify(&filed, &|sha| commit_at(&all, sha, window), &|n, id| {
        task_at(root, landed, (n, id))
    });
    Ok(section(&r, landed.len()))
}

// `make feature-report`'s line for the feature in `d` under `root`: its every task line, a change inside where git or its tasks
// know it at all, `done` its tasks ticked.
//
// # Errors
//
// git's output that is not UTF-8, or a tasks file that cannot be read.
pub fn feature(root: &Path, d: &Path, done: usize) -> Result<String, Raised> {
    let name = d
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    super::events::text_if_file(&d.join("tasks.md"))?;
    // the open tasks read whole, a rolled-over tasks.md's parts too (477 T330)
    let text = l7r_records::features::archive::tasks_parts::full(d)
        + &l7r_records::features::tasks::done_text(d)?;
    let filed: Vec<Filed> = text
        .lines()
        .filter_map(|l| boxed(l, true))
        .map(|(id, title)| Filed {
            feature: name.clone(),
            id: id.to_owned(),
            title: title.to_owned(),
        })
        .collect();
    let all = commits(root)?;
    let any = (f64::MIN, f64::MAX);
    let r = classify(
        &filed,
        &|sha| commit_at(&all, sha, any),
        &|n, id| match feature_dir(root, n) {
            Some(fd) if ticked_in(&fd, id) => Where::Inside,
            _ => Where::Nowhere,
        },
    );
    Ok(signal(&r, done))
}

#[cfg(test)]
mod tests;
