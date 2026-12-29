// `karo-gate measure bug-origins [--since DAY]`, `make bug-origins`: which commit brought each bug that was mended. It is run when somebody
// wants the data, and never as a step of a filing or a mend, so a run catches up from where the last one stopped.
//
// The bugs: every task finished on `develop` since then, and every commit that belongs to no task, that changed a file outside `specs/`
// (`fixes.rs`). One filed as a bug's fix mended one; of any other a small model is asked. The commits: `git blame` names who wrote the
// lines each took away (`blame.rs`), and the same short read says which of those brought the bug and which only touched the lines
// (`read.rs`). It is a cheap reading that is wrong now and then, and `cannot tell` is an answer: always so for a mend that only adds.
//
// WHERE IT IS KEPT: [`DIR`] of the shared git directory, outside source control, a folder for each UTC day a fix reached `develop` and a
// small JSON file for each fix. A task read and found to mend no bug is a line of the day's [`NO_BUG`]. What is there is never read again.
// [`LAST`] holds the `develop` read to; it moves only once every read of a run was answered, so the next run asks a failed one again.
// PROCESS: NEW_TASKS_COUNTED_BY_KIND.origins_backfilled

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use karo_gate_core::record::args::{parse, Spec};
use karo_gate_plan::plan::commit_lines;
use serde_json::{json, Value};

use super::reply;
use crate::Reply;

mod blame;
mod fixes;
pub mod read;
mod reviews;

use blame::{shown, written, Line, Written};
use fixes::{promotions, tasks_of, window, Commit, History, Promoted, Task};
use read::{prompt, said, Reader, Said};
use reviews::Reviews;

const DIR: &str = "karo-bug-origins";
const LAST: &str = "last.json";
const NO_BUG: &str = "no-bug.tsv";
const CANNOT: &str = "cannot tell";

// How many of the commits blame names are shown to the reader, those with the most lines first.
// PROCESS: GUESS
const SHOWN: usize = 6;
// How many are read at once.
// PROCESS: GUESS
const AT_ONCE: usize = 6;

// What became of one task or commit.
#[derive(Debug, Clone, PartialEq, Eq)]
enum End {
    // it changed nothing outside `specs/`
    Nothing,
    // an earlier run read it
    There,
    NoBug,
    Named,
    CannotTell,
    Failed,
}

// What a run reads with.
struct Run<'a> {
    root: &'a Path,
    home: PathBuf,
    history: History,
    undone: Vec<String>,
    reviews: Reviews,
    reader: Reader<'a>,
}

#[must_use]
pub fn cli(args: &[String], root: &Path, reader: Reader) -> Reply {
    let done = parse(args, &[Spec::value("--since")])
        .and_then(|asked| run(root, asked.text("--since", ""), reader));
    match done {
        Ok((out, code)) => reply(out, String::new(), code),
        Err(why) => reply(String::new(), format!("bug-origins: {why}\n"), 2),
    }
}

// Where a run starts: the promotion before `since`, or the last run's.
fn base(all: &[Promoted], last: Option<&Promoted>, since: &str) -> Result<Promoted, String> {
    if since.is_empty() {
        return last.cloned().ok_or_else(|| {
            "nothing was read yet, so say from which day: make bug-origins SINCE=<YYYY-MM-DD>"
                .to_owned()
        });
    }
    let before = all.iter().rev().find(|p| p.utc.as_str() < since);
    before.cloned().ok_or_else(|| {
        let first = all.first().map_or("none", |p| p.utc.as_str());
        format!("the lane's log holds no promotion before {since}; its first is {first}: give a later SINCE=<YYYY-MM-DD>")
    })
}

fn last_of(home: &Path) -> Option<Promoted> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(home.join(LAST)).ok()?).ok()?;
    Some(Promoted {
        utc: v["utc"].as_str()?.to_owned(),
        develop: v["develop"].as_str()?.to_owned(),
    })
}

fn run(root: &Path, since: &str, reader: Reader) -> Result<(String, i32), String> {
    let common = karo_text::layout::common_dir(root).ok_or("this is no git repository")?;
    let home = common.join(DIR);
    let log = std::fs::read_to_string(common.join("karo-lane/lane.jsonl")).unwrap_or_default();
    let (all, last) = (promotions(&log), last_of(&home));
    let base = base(&all, last.as_ref(), since)?;
    let after: Vec<Promoted> = all.into_iter().filter(|p| p.utc > base.utc).collect();
    let Some(tip) = after.last().cloned() else {
        return Ok((
            format!("bug-origins: nothing reached develop since {}\n", base.utc),
            0,
        ));
    };
    let history = History::read(root, &tip.develop);
    let held = window(root, &base.develop, &after, &history);
    let run = Run {
        root,
        home,
        undone: history.undone(),
        history,
        reviews: Reviews::read(root, &common, &tip.develop),
        reader,
    };
    let ends = run.all(&held.tasks)?;
    let failed: Vec<&str> = ends
        .iter()
        .filter(|(_, e)| **e == End::Failed)
        .map(|(name, _)| name.as_str())
        .collect();
    // a start later than the last run's leaves a gap before it, which the next run still has to read
    let joined = last.is_none_or(|l| base.utc <= l.utc);
    if failed.is_empty() && joined {
        put(
            &run.home.join(LAST),
            &json!({"utc": tip.utc, "develop": tip.develop}),
        )?;
    }
    let mut out = format!(
        "bug-origins: develop from {} to {}, kept in {}\n",
        base.utc,
        tip.utc,
        run.home.display()
    );
    out += &counted(&ends, (held.own, held.waiting));
    if !failed.is_empty() {
        let _ = writeln!(
            out,
            "not read, asked again by the next run: {}",
            failed.join(", ")
        );
    }
    Ok((out, i32::from(!failed.is_empty())))
}

// The run's figures, their parts adding up to the whole.
fn counted(ends: &BTreeMap<String, End>, (own, waiting): (usize, usize)) -> String {
    let n = |end: End| ends.values().filter(|e| **e == end).count();
    let (named, cannot) = (n(End::Named), n(End::CannotTell));
    let fixes = named + cannot;
    format!(
        "tasks and lone commits: {} = {} with no change outside specs/ + {} read before + {} no bug's mend + {} failed + {fixes} mends\n\
         passed over: {own} commits of the lane's own or of a setting, {waiting} of a task still open\n\
         mends of a bug read now: {fixes} = {named} with the commit that brought it + {cannot} cannot tell ({}% named)\n",
        ends.len(),
        n(End::Nothing),
        n(End::There),
        n(End::NoBug),
        n(End::Failed),
        (named * 100).checked_div(fixes).unwrap_or(0),
    )
}

// Writes `value` whole or not at all, since a file that is there is never read again.
fn put(path: &Path, value: &Value) -> Result<(), String> {
    let part = path.with_extension("part");
    let text = format!("{value:#}\n");
    let made = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    made.and_then(|()| std::fs::write(&part, text))
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

impl Run<'_> {
    // Every one of `tasks` read, [`AT_ONCE`] at a time.
    fn all(&self, tasks: &[Task]) -> Result<BTreeMap<String, End>, String> {
        let (next, ends) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        std::thread::scope(|scope| {
            for _ in 0..AT_ONCE.min(tasks.len()) {
                scope.spawn(|| {
                    while let Some(task) = tasks.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let end = self.kept(task).map(|end| (task.name.clone(), end));
                        ends.lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .push(end);
                    }
                });
            }
        });
        let ends = ends
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ends.into_iter().collect()
    }

    // What became of `task`, one that mended no bug written down at once, so that a run cut short keeps what it read.
    fn kept(&self, task: &Task) -> Result<End, String> {
        let (end, why) = self.one(task)?;
        if end == End::NoBug {
            let path = self.home.join(&task.day).join(NO_BUG);
            let line = format!("{}\t{}\n", task.name, why.replace(['\t', '\n'], " "));
            let made = path.parent().map_or(Ok(()), std::fs::create_dir_all);
            let mut options = std::fs::OpenOptions::new();
            made.and_then(|()| options.create(true).append(true).open(&path))
                .and_then(|mut f| f.write_all(line.as_bytes()))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(end)
    }

    // Whether an earlier run read `task`.
    fn there(&self, task: &Task) -> bool {
        let day = self.home.join(&task.day);
        let no_bug = std::fs::read_to_string(day.join(NO_BUG)).unwrap_or_default();
        self.file(task).exists()
            || no_bug
                .lines()
                .any(|l| l.split('\t').next() == Some(task.name.as_str()))
    }

    fn file(&self, task: &Task) -> PathBuf {
        let name = task.name.replace(' ', "-");
        self.home.join(&task.day).join(format!("{name}.json"))
    }

    // What became of `task`, and why where it mended no bug.
    fn one(&self, task: &Task) -> Result<(End, String), String> {
        if self.there(task) {
            return Ok((End::There, String::new()));
        }
        let has_code = |c: &String| commit_lines(self.root, c).is_some_and(|n| n > 0);
        let code = task.commits.iter().any(has_code);
        let changes: Vec<String> = task
            .commits
            .iter()
            .map(|c| shown(self.root, c, code))
            .collect();
        let change = changes.concat();
        if change.is_empty() {
            return Ok((End::Nothing, String::new()));
        }
        let by = self.writers(task, code);
        let shown: Vec<(&Commit, &[Line])> = by
            .iter()
            .take(SHOWN)
            .map(|(c, l)| (*c, l.as_slice()))
            .collect();
        let said = if task.tagged && shown.is_empty() {
            only_adds()
        } else {
            let asked = prompt(self.root, task, &change, &shown);
            // a reply not in the form asked for is asked for once more
            let read = || said(&(self.reader)(&asked)?, shown.len());
            let Some(said) = read().or_else(read) else {
                return Ok((End::Failed, String::new()));
            };
            said
        };
        if !(task.tagged || said.bug) {
            return Ok((End::NoBug, said.why));
        }
        put(&self.file(task), &self.record(task, &by, &said))?;
        let end = if said.brought.is_empty() {
            End::CannotTell
        } else {
            End::Named
        };
        Ok((end, String::new()))
    }

    // The commits that wrote the lines `task` took away, its own left out, the one with the most lines first.
    fn writers(&self, task: &Task, code: bool) -> Vec<(&Commit, Vec<Line>)> {
        let mut by = Written::new();
        for sha in &task.commits {
            for (writer, lines) in written(self.root, sha, code, &self.undone) {
                by.entry(writer).or_default().extend(lines);
            }
        }
        let known = by
            .into_iter()
            .filter(|(sha, _)| !task.commits.contains(sha));
        let mut out: Vec<(&Commit, Vec<Line>)> = known
            .filter_map(|(sha, lines)| Some((self.history.commits.get(&sha)?, lines)))
            .collect();
        out.sort_by_key(|(c, lines)| (std::cmp::Reverse(lines.len()), c.at));
        out
    }

    // The file of a mend.
    fn record(&self, task: &Task, by: &[(&Commit, Vec<Line>)], said: &Said) -> Value {
        let brought: Vec<Value> = said
            .brought
            .iter()
            .map(|place| self.origin(by[*place].0, by[*place].1.len()))
            .collect();
        let turned_down: Vec<&str> = by
            .iter()
            .enumerate()
            .filter(|(place, _)| *place < SHOWN && !said.brought.contains(place))
            .map(|(_, (c, _))| c.sha.as_str())
            .collect();
        json!({
            "task": task.name,
            "title": task.title,
            "day": task.day,
            "commits": task.commits,
            "known_as_a_bug": if task.tagged { "filed" } else { "read" },
            "brought_by": brought,
            "sure": said.sure,
            "why": said.why,
            "turned_down": turned_down,
            "not_shown": by.len().saturating_sub(SHOWN),
        })
    }

    // A commit that brought a bug, `lines` of its lines taken away by the mend.
    fn origin(&self, commit: &Commit, lines: usize) -> Value {
        let task = tasks_of(&commit.subject).into_iter().next();
        json!({
            "commit": commit.sha,
            "day": day(commit.at),
            "subject": commit.subject,
            "task": task,
            "code_lines": commit_lines(self.root, &commit.sha),
            "plan_review": self.reviews.of(task.as_deref()),
            "lines_mended": lines,
        })
    }
}

fn only_adds() -> Said {
    Said {
        bug: true,
        brought: Vec::new(),
        sure: CANNOT.to_owned(),
        why: "the mend only adds lines, so blame names no commit".to_owned(),
    }
}

// The UTC day of `at`, seconds since the epoch.
fn day(at: u64) -> String {
    let (y, m, d, ..) = karo_os::log::civil(at);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests;
