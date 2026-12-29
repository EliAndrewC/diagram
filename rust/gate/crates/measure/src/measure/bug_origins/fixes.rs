// What reached `develop` in a window and may have mended a bug, each with its commits and the day it reached `develop`: the tasks finished
// there, and the commits that belong to none ([`lone`]), as a mend made by hand does.
//
// A task is finished by the commit that ticks its box, or moves its file to `closed/`, which is read as its line's
// (`karo_records::features::task_diff`). A finished line only moved, as when a feature closes, is no tick, and nor is a withdrawal.
//
// The day is that of the lane's `promoted` line whose `develop` first holds the tick. A commit's own date can be hours before.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use karo_gate_core::checks::git_text;
use karo_lane::class_tags::bugfix;
use karo_records::features::task_diff::{as_lines, list_of, STANDALONE_FILES};
use karo_text::py_text::{is_feature_task, is_standalone, is_task};
use serde_json::Value;

// The marker of a commit's line in the log read here.
const MARK: &str = "@@commit ";

// The task files of every feature, in both layouts of `specs/`. The spec root is cut from each, as in `process_checks`' `landed.rs`.
const PATHS: [&str; 4] = [
    concat!(":(glob)specs", "/**/tasks.md"),
    concat!(":(glob)specs", "/**/tasks/**"),
    concat!(":(glob)specs", "/**/tasks-done.md"),
    concat!(":(glob)specs", "/**/archive/tasks-done/**"),
];

// The subject of a commit that takes an ejected task out again.
const EJECT: &str = "eject: revert";

// How the subject of the lane's own commits opens, and that of a change of a setting: no mend of anyone's.
const OWN: [&str; 6] = [
    "eject:",
    "file-staged:",
    "develop:",
    "arbiter:",
    "chore:",
    "Revert \"eject:",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub sha: String,
    // a merge has two, whose change is no one's own
    pub parents: usize,
    pub at: u64,
    pub subject: String,
}

// Every commit `develop` holds, by its sha.
#[derive(Default)]
pub struct History {
    pub commits: HashMap<String, Commit>,
    // a task's commits by its name, in no order
    named: HashMap<String, Vec<String>>,
}

impl History {
    pub fn read(root: &Path, tip: &str) -> Self {
        let log = git_text(root, &["log", tip, "--format=%H%x09%P%x09%ct%x09%s"]);
        let mut out = Self::default();
        for line in log.lines() {
            let mut parts = line.splitn(4, '\t');
            let mut next = || parts.next().unwrap_or_default();
            let (sha, parents, at, subject) = (next(), next(), next(), next());
            for name in tasks_of(subject) {
                out.named.entry(name).or_default().push(sha.to_owned());
            }
            let commit = Commit {
                sha: sha.to_owned(),
                parents: parents.split_whitespace().count(),
                at: at.parse().unwrap_or(0),
                subject: subject.to_owned(),
            };
            out.commits.insert(sha.to_owned(), commit);
        }
        out
    }

    // The commits blame passes over: each that takes an ejected task out again, and the commit it takes out, which its subject names in
    // brackets. With one of the two alone, a line written back would be laid to the other.
    pub fn undone(&self) -> Vec<String> {
        let ejects = self
            .commits
            .values()
            .filter(|c| c.subject.starts_with(EJECT));
        let named: Vec<&str> = ejects
            .clone()
            .filter_map(|c| c.subject.split_once('(')?.1.split(')').next())
            .collect();
        let mut out: Vec<String> = ejects.map(|c| c.sha.clone()).collect();
        let by_name = |sha: &&String| named.iter().any(|n| n.len() > 6 && sha.starts_with(n));
        out.extend(self.commits.keys().filter(by_name).cloned());
        out.sort();
        out
    }
}

// The tasks a commit was made for, by what its subject opens with: `S16: ...`, `529 T14: ...`, `529 T01 repair r729: ...`, `S1758 and
// S1073: ...`. Each is named as [`named`] writes it. None where any other word stands before the colon, as in a filing's subject.
pub fn tasks_of(subject: &str) -> Vec<String> {
    let Some((head, _)) = subject.split_once(':') else {
        return Vec::new();
    };
    let (mut feature, mut out) = (String::new(), Vec::new());
    for word in head.split_whitespace().map(|w| w.trim_matches(',')) {
        // `529`, `F529`, or the feature's whole name, as older subjects have it
        let number = word.strip_prefix('F').unwrap_or(word);
        let number = number.split('-').next().unwrap_or_default();
        if word.starts_with('(') {
            break;
        } else if number.len() > 2 && number.bytes().all(|b| b.is_ascii_digit()) {
            number.clone_into(&mut feature);
        } else if is_standalone(word) || (is_feature_task(word) && !feature.is_empty()) {
            out.push(named(&feature, word));
        } else if !(["and", "+", "&", "standalone", "repair"].contains(&word) || is_repair(word)) {
            return Vec::new();
        }
    }
    out
}

fn is_repair(word: &str) -> bool {
    word.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// A task's name: `S16`, or its feature's number and its id, `529 T14`.
fn named(feature: &str, id: &str) -> String {
    if is_standalone(id) {
        return id.to_owned();
    }
    let number = feature.split('-').next().unwrap_or_default();
    format!("{number} {id}")
}

// A finished task, or a commit that belongs to none, which is named by its sha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub title: String,
    // filed as a bug's fix
    pub tagged: bool,
    // what its own file says was wrong before it, "" where it says nothing
    pub wrong: String,
    pub day: String,
    pub commits: Vec<String>,
}

// A commit's finished lines: those it added and those it took away, by name; of an added one, its title.
#[derive(Default)]
struct Boxes {
    added: BTreeMap<String, String>,
    gone: BTreeSet<String>,
}

// The boxes each commit of `log` ticked, in the log's order.
fn ticked(log: &str) -> Vec<(String, BTreeMap<String, String>)> {
    let mut out: Vec<(String, Boxes)> = Vec::new();
    let mut feature = String::new();
    for line in as_lines(log).lines() {
        if let Some(sha) = line.strip_prefix(MARK) {
            out.push((sha.to_owned(), Boxes::default()));
        } else if let Some(paths) = line.strip_prefix("diff --git ") {
            let path = paths.rsplit_once(" b/").map_or("", |(_, p)| p);
            feature = list_of(path).map_or_else(String::new, |(f, _)| f);
        } else if let Some((added, rest)) = finished(line) {
            let (id, title) = rest.split_once(' ').unwrap_or((rest, ""));
            let Some((_, boxes)) = out.last_mut().filter(|_| is_task(id)) else {
                continue;
            };
            if added {
                boxes.added.insert(named(&feature, id), title.to_owned());
            } else {
                boxes.gone.insert(named(&feature, id));
            }
        }
    }
    let ticks = out.into_iter().map(|(sha, mut boxes)| {
        boxes
            .added
            .retain(|name, title| !boxes.gone.contains(name) && !title.contains("Withdrawn"));
        (sha, boxes.added)
    });
    ticks.collect()
}

// A diff's line that adds a finished box, or takes one away, and what follows the box.
fn finished(line: &str) -> Option<(bool, &str)> {
    let added = line.starts_with('+');
    let rest = line.strip_prefix(['+', '-'])?.strip_prefix("- [x] ")?;
    Some((added, rest))
}

// `title` without the tags it opens with.
fn untagged(title: &str) -> &str {
    let mut rest = title;
    while let Some((_, after)) = rest.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        rest = after;
    }
    rest
}

// Where each commit of `log` put a finished task's own file, by the commit and the file's name.
fn files(log: &str) -> HashMap<(String, String), String> {
    let (mut out, mut sha) = (HashMap::new(), String::new());
    for line in log.lines() {
        if let Some(next) = line.strip_prefix(MARK) {
            next.clone_into(&mut sha);
        } else if let Some((_, path)) = line
            .strip_prefix("diff --git ")
            .and_then(|p| p.rsplit_once(" b/"))
        {
            let name = path.rsplit('/').next().unwrap_or_default();
            if path.contains("closed/") {
                out.insert((sha.clone(), name.to_owned()), path.to_owned());
            }
        }
    }
    out
}

// The name of a task's own file.
pub fn file_of(name: &str) -> String {
    name.split_once(' ').map_or_else(
        || format!("{name}.md"),
        |(feature, id)| format!("F{feature}.{id}.md"),
    )
}

// What a task's file says was wrong before its work: item 12 of its approach, "" where that is not there or not filled in.
fn wrong(text: &str) -> String {
    let said = text.lines().find_map(|l| l.strip_prefix("12. **"));
    let said = said.and_then(|l| l.split_once("** ")).map(|(_, rest)| rest);
    let said = said.filter(|s| !s.starts_with('<')).unwrap_or_default();
    said.chars().take(1_000).collect()
}

// A promotion: when, and the `develop` it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Promoted {
    pub utc: String,
    pub develop: String,
}

// The promotions in the lane's log `text`, the oldest first.
pub fn promotions(text: &str) -> Vec<Promoted> {
    let lines = text.lines().filter(|l| l.contains("\"promoted\""));
    let read = lines.filter_map(|l| serde_json::from_str::<Value>(l).ok());
    read.filter(|v| v["event"] == "promoted")
        .filter_map(|v| {
            Some(Promoted {
                utc: v["utc"].as_str()?.to_owned(),
                develop: v["develop"].as_str()?.to_owned(),
            })
        })
        .collect()
}

// The day each commit after `base` reached `develop`, by the promotions `after` it.
fn days(root: &Path, base: &str, after: &[Promoted]) -> HashMap<String, String> {
    let (mut out, mut from) = (HashMap::new(), base);
    for p in after {
        let range = format!("{from}..{}", p.develop);
        for sha in git_text(root, &["rev-list", &range]).lines() {
            let day = p.utc.chars().take(10).collect();
            out.entry(sha.to_owned()).or_insert(day);
        }
        from = &p.develop;
    }
    out
}

// What a window holds: the tasks and the commits to read, by name, and how many commits it passed over.
#[derive(Debug, Default)]
pub struct Window {
    pub tasks: Vec<Task>,
    // the lane's own and the settings'
    pub own: usize,
    // those of a task still open
    pub waiting: usize,
}

// The window after `base` up to the last of `after`.
pub fn window(root: &Path, base: &str, after: &[Promoted], history: &History) -> Window {
    let tip = after.last().map_or(base, |p| p.develop.as_str());
    let (range, days) = (format!("{base}..{tip}"), days(root, base, after));
    let mut out = Window {
        tasks: finished_tasks(root, &range, &days, history),
        ..Window::default()
    };
    lone(root, (&range, tip), &days, history, &mut out);
    out
}

// Adds the commits of `range` that changed a file outside `specs/` and belong to no task of the window: each by itself. A commit whose
// subject names a task still open at `tip` waits for that task's end; one that names a task finished before the window is a later repair.
fn lone(
    root: &Path,
    (range, tip): (&str, &str),
    days: &HashMap<String, String>,
    history: &History,
    out: &mut Window,
) {
    let args = ["ls-tree", "-r", "--name-only", tip, "--", "specs/open"];
    let listed = git_text(root, &args);
    let open: BTreeSet<&str> = listed
        .lines()
        .filter(|p| !p.contains("/closed/"))
        .filter_map(|p| p.rsplit('/').next())
        .collect();
    let taken: BTreeSet<String> = out.tasks.iter().flat_map(|t| t.commits.clone()).collect();
    let args = "log --no-merges --full-history --format=%H";
    let mut args: Vec<&str> = args.split(' ').collect();
    args.extend([range, "--", ".", ":(exclude)specs"]);
    for sha in git_text(root, &args).lines() {
        let Some(commit) = history.commits.get(sha).filter(|_| !taken.contains(sha)) else {
            continue;
        };
        if OWN.iter().any(|o| commit.subject.starts_with(o)) {
            out.own += 1;
        } else if tasks_of(&commit.subject)
            .iter()
            .any(|t| open.contains(file_of(t).as_str()))
        {
            out.waiting += 1;
        } else {
            out.tasks.push(Task {
                name: sha.chars().take(10).collect(),
                title: commit.subject.clone(),
                tagged: false,
                wrong: String::new(),
                day: days.get(sha).cloned().unwrap_or_default(),
                commits: vec![sha.to_owned()],
            });
        }
    }
}

// The tasks finished in `range`, by name, each once, at its last tick.
fn finished_tasks(
    root: &Path,
    range: &str,
    days: &HashMap<String, String>,
    history: &History,
) -> Vec<Task> {
    let format = format!("--format={MARK}%H");
    let mut args = vec!["log", range, "-p", "-U0", "--no-color", "--no-renames"];
    args.extend([format.as_str(), "--"]);
    args.extend(PATHS);
    args.extend(STANDALONE_FILES);
    let log = git_text(root, &args);
    let files = files(&log);
    let mut out: BTreeMap<String, Task> = BTreeMap::new();
    for (sha, boxes) in ticked(&log) {
        for (name, title) in boxes {
            if out.contains_key(&name) {
                continue;
            }
            let file = files.get(&(sha.clone(), file_of(&name)));
            let text = file.map(|p| git_text(root, &["show", &format!("{sha}:{p}")]));
            let mut commits = history.named.get(&name).cloned().unwrap_or_default();
            commits.push(sha.clone());
            commits.sort_by_key(|c| (history.commits.get(c).map_or(0, |c| c.at), c.clone()));
            commits.dedup();
            commits.retain(|c| history.commits.get(c).is_some_and(|c| c.parents == 1));
            let task = Task {
                tagged: bugfix(&title),
                wrong: text.as_deref().map(wrong).unwrap_or_default(),
                day: days.get(&sha).cloned().unwrap_or_default(),
                name: name.clone(),
                title: untagged(&title).to_owned(),
                commits,
            };
            out.insert(name, task);
        }
    }
    out.into_values().collect()
}
