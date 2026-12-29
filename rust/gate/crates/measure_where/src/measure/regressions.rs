// THE REGRESSION RATE: how many of the tasks filed are for a defect that a landed change brought in, per task landed. `make task-time`
// gives it for the tasks filed and landed in its window, `make feature-report` for all of a feature's tasks.
//
// A rate like this is easily made to look good, so what it counts is strict and what it cannot place is shown:
// - A REGRESSION is a line with the tag that `make task-add REGRESSES=` writes (`karo_gate_core::regresses`), where the commit or task it
//   names landed inside the window. A tag is needed because a title alone does not tell a regression from other work. Only these lines
//   are the rate's numerator.
// - A tag can be left off, so the untagged `[bugfix]` lines that name a commit of the window are counted beside the tagged ones. One that
//   names no commit, or only commits from outside the window, is not listed.
// - A line that cannot be placed is UNCLASSIFIED and listed: its tag is unreadable, or the commit or task it names is not found. The rate
//   is also given with these and the untagged lines above counted as regressions, which is the most it can be.
// - A tag that names a change from outside the window is listed apart, as a regression of earlier work.
//
// A commit counts at its committer time, because git keeps no record of when main took it (a deliberate deviation). The commits of every
// ref are read, because a hand-in's own commit is on `staging`, and main holds only the snapshot that develop took of it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::regresses::{self, Target};
use karo_lane::class_tags::{bugfix, severity};
use karo_records::features::lookup::{dir_named, is_home};
use karo_records::features::task_diff;
use karo_text::names::key_for;

use super::events::{box_log, git, Raised};

// A task line that was filed; `feature` is its directory's name, and `title` all that follows the id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filed {
    pub feature: String,
    pub id: String,
    pub title: String,
}

// Where a change that a line names landed, seen from the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Inside,
    Outside,
    Nowhere,
}

// The lines by class, each as [`label`] writes it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rate {
    pub filed: usize,
    pub tagged: Vec<String>,
    pub outside: Vec<String>,
    pub named: Vec<String>,
    pub unclassified: Vec<String>,
    // the bugs of each severity, in the order of `severity::ALL`, and those that say none
    pub bugs: [usize; 5],
    pub unsaid: usize,
}

// The number of a feature directory: `451` of `451-x`.
fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// A line as the report lists it, its title cut at 120 characters.
fn label(f: &Filed) -> String {
    let title: String = f.title.chars().take(120).collect();
    let cut = if title.len() < f.title.len() {
        "..."
    } else {
        ""
    };
    format!("{} {}: {title}{cut}", number(&f.feature), f.id)
}

// Sorts the lines into the classes of this file's opening comment. `commit` says where a commit landed, given its sha or a prefix of it,
// and `task` where a task landed, given its feature's number and its id.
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
        if bugfix(&f.title) {
            let said = severity::of(&f.title);
            match severity::ALL.iter().position(|(s, ..)| Some(*s) == said) {
                Some(i) => r.bugs[i] += 1,
                None => r.unsaid += 1,
            }
        }
        let at = match regresses::of(&f.title) {
            Some(Ok(Target::Commit(sha))) => commit(&sha),
            Some(Ok(Target::Task(feature, id))) => {
                let key = feature.as_deref().unwrap_or(number(&f.feature));
                task(key_for(key, &id), &id)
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

// `n` per task landed, as a fraction and as one in how many.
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

// The bugs filed, a count for each severity and no sum of them, in which those that never happened would hide one that stopped everyone.
// PROCESS: TASK_IS_ITS_OWN_FILE.severity_said
fn bugs(r: &Rate) -> String {
    let each = severity::ALL.iter().zip(r.bugs);
    let each: Vec<String> = each
        .map(|((_, word, _), n)| format!("{word} {n}"))
        .collect();
    format!(
        "bugs filed by severity: {}; with none said {}",
        each.join(", "),
        r.unsaid
    )
}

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

// The section of `make task-time`'s report; `landed` is the number of tasks landed in the window.
#[must_use]
pub fn section(r: &Rate, landed: usize) -> String {
    let mut out = String::from("## The regression rate (471 T18): tasks filed whose line ties a defect to a change landed in the window, per task landed\n\n");
    let _ = writeln!(
        out,
        "{} task lines filed in the window, {landed} tasks landed.\n\n\
         - regressions, tagged `REGRESSES=` (make task-add), the change landed in the window: {}\n\
         - cross-check, untagged `[bugfix]` lines naming a commit of the window: {} - both together: {}\n\
         - unclassified (a tag or sha that resolves to nothing): {} - with them counted as regressions too, the rate is at most {}\n\
         - tagged, the change landed outside the window (not in the rate): {}\n- {}\n",
        r.filed,
        per(r.tagged.len(), landed),
        r.named.len(),
        per(r.tagged.len() + r.named.len(), landed),
        r.unclassified.len(),
        per(r.tagged.len() + r.named.len() + r.unclassified.len(), landed),
        r.outside.len(),
        bugs(r)
    );
    listed(&mut out, "Tagged", &r.tagged);
    listed(&mut out, "Sha-named, untagged", &r.named);
    listed(&mut out, "Unclassified", &r.unclassified);
    listed(&mut out, "Tagged, outside the window", &r.outside);
    out
}

// The line of `make feature-report`; `done` is the number of the feature's tasks that are ticked.
#[must_use]
pub fn signal(r: &Rate, done: usize) -> String {
    format!(
        "- regressions (471 T18, `make task-add REGRESSES=`): {} tagged of {done} tasks ticked; untagged `[bugfix]` lines naming a commit: {}; unclassified: {} (all three counted: {})\n- {}",
        per(r.tagged.len(), done),
        r.named.len(),
        r.unclassified.len(),
        per(r.tagged.len() + r.named.len() + r.unclassified.len(), done),
        bugs(r)
    )
}

// Every commit of every ref as (sha, committer time), sorted by sha so that [`commit_at`] can search it.
//
// # Errors
//
// git's output is not UTF-8.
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

// Where the commit `sha` landed, seen from the window `(lo, hi)`. A prefix that two commits share names neither.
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

// The directory of the feature numbered `n`, wherever under `specs/` it stands, or the standalone tasks' home by their word.
fn feature_dir(root: &Path, n: &str) -> Option<PathBuf> {
    if is_home(n) {
        return dir_named(root, n);
    }
    let head = format!("{n}-");
    karo_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|p| {
            p.file_name()
                .and_then(|f| f.to_str())
                .is_some_and(|f| f.starts_with(&head))
        })
}

// Whether task `id` of the feature in `d` is ticked.
fn ticked_in(d: &Path, id: &str) -> bool {
    // tasks.md's lines, the tasks that are files, and the archived ones.
    let text = karo_records::features::task_view::open_tasks(d)
        + &karo_records::features::tasks::done_text(d).unwrap_or_default();
    let head = format!("- [x] {id} ");
    text.lines().any(|l| l.trim_start().starts_with(&head))
}

// Where task `id` of feature `n` landed. One that is ticked but not among `landed` landed outside the window.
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

// The id and the title of a task line, given an open box, or a ticked one too where `done`.
fn boxed(body: &str, done: bool) -> Option<(&str, &str)> {
    let rest = body
        .strip_prefix("- [ ] ")
        .or_else(|| body.strip_prefix("- [x] ").filter(|_| done))?;
    let (id, title) = rest.split_once(' ').unwrap_or((rest, ""));
    karo_text::py_text::is_task(id).then_some((id, title))
}

// Adds to `out` the task lines that one commit's diff filed. An open box that the same commit also took out was amended or moved, not
// filed.
fn added(lines: &str, out: &mut Vec<Filed>) {
    let (mut adds, mut gone): (Vec<Filed>, Vec<(String, String)>) = (Vec::new(), Vec::new());
    let mut feature = String::new();
    for line in lines.lines() {
        if let Some(paths) = line.strip_prefix("diff --git ") {
            let path = paths.rsplit(" b/").next().unwrap_or_default();
            feature = task_diff::list_of(path)
                .filter(|(_, list)| list == "tasks.md")
                .map(|(name, _)| name)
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

// The task lines filed inside `(lo, hi)`, oldest first, each at its first filing. Only the first-parent commits of `HEAD` are read, so a
// merge counts as one commit. `only` holds the lines to one feature, given by its number or its directory's name; empty, it takes all.
//
// # Errors
//
// git's output is not UTF-8.
pub fn filed_in(root: &Path, (lo, hi): (f64, f64), only: &str) -> Result<Vec<Filed>, Raised> {
    let (since, until) = (
        format!("--since={}", super::shared::iso_of(lo)),
        format!("--until={}", super::shared::iso_of(hi)),
    );
    // a feature's list, and its tasks that are files of their own, whose diffs are read as their lines'
    let specs = ["tasks.md", task_diff::FILES[0], task_diff::FILES[1]]
        .map(karo_records::features::lookup::pathspecs);
    let log = box_log(
        root,
        &[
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
            "--",
        ]
        .into_iter()
        .chain(specs.iter().flatten().map(String::as_str))
        .chain(task_diff::STANDALONE_FILES)
        .collect::<Vec<_>>(),
    )?;
    let mut out: Vec<Filed> = Vec::new();
    for (_, lines) in log.iter().filter(|(t, _)| *t >= lo && *t <= hi) {
        added(lines, &mut out);
    }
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

// The section of `make task-time`'s report for `window`. `landed` holds the tasks landed in it, each as (feature number or directory,
// id), and `only` is the feature the command was asked for, or empty.
//
// # Errors
//
// git's output is not UTF-8.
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

// The line of `make feature-report` for the feature in `d`. It has no window, so any change that git or a ticked task knows counts as
// inside.
//
// # Errors
//
// git's output is not UTF-8, or a tasks file cannot be read.
pub fn feature(root: &Path, d: &Path, done: usize) -> Result<String, Raised> {
    let name = d
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    super::events::text_if_file(&d.join("tasks.md"))?;
    // tasks.md's lines, the tasks that are files, and the archived ones.
    let text = karo_records::features::task_view::open_tasks(d)
        + &karo_records::features::tasks::done_text(d)?;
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
