// The live answers of `History` and `Trees`: git run on the common directory, and each builder tree's reflog
// (`<common>/worktrees/<tree>/logs/HEAD`); each answer kept for the run.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::classify::History;
use super::leftover::Trees;

// A reflog's moves: each line's time (epoch seconds) and the commit it moved HEAD to, in the log's order.
#[must_use]
pub fn reflog(text: &str) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let head = line.split('\t').next().unwrap_or_default();
        let words: Vec<&str> = head.split_whitespace().collect();
        let (Some(new), Some(t)) = (
            words.get(1),
            words.len().checked_sub(2).and_then(|i| words.get(i)),
        ) else {
            continue;
        };
        if let Ok(t) = t.parse::<f64>() {
            out.push((t, (*new).to_owned()));
        }
    }
    out
}

// The commit HEAD stood on at `t`: the last move at or before it.
#[must_use]
pub fn at(moves: &[(f64, String)], t: f64) -> Option<String> {
    moves
        .iter()
        .rev()
        .find(|(m, _)| *m <= t)
        .map(|(_, sha)| sha.clone())
}

// Does `subject` open with `<feature> <task>`, the task's number whole?
#[must_use]
pub fn of_task(subject: &str, feature: &str, task: &str) -> bool {
    subject
        .strip_prefix(feature)
        .and_then(|r| r.strip_prefix(' '))
        .and_then(|r| r.strip_prefix(task))
        .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric()))
}

type TaskFiles = (usize, BTreeSet<String>);

// A log's entry, none where it holds none, by its commit and paths.
type Entries = HashMap<(String, Vec<String>), Option<String>>;

// git over the common directory `dir`, the commits since `since` (epoch seconds) read for the tasks.
pub struct Git {
    dir: PathBuf,
    since: u64,
    log: OnceCell<Vec<(String, String)>>,
    reflogs: RefCell<HashMap<String, Vec<(f64, String)>>>,
    develop: RefCell<HashMap<String, bool>>,
    tasks: RefCell<HashMap<(String, String), TaskFiles>>,
    entries: RefCell<Entries>,
}

impl Git {
    #[must_use]
    pub fn new(dir: &Path, since: f64) -> Self {
        Self {
            dir: dir.to_path_buf(),
            // a time before 1970 is 1970 itself
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "whole seconds past the epoch"
            )]
            since: since.max(0.0) as u64,
            log: OnceCell::new(),
            reflogs: RefCell::default(),
            develop: RefCell::default(),
            tasks: RefCell::default(),
            entries: RefCell::default(),
        }
    }

    // `git <args>` on the directory: whether it succeeded, and its output.
    fn git(&self, args: &[&str]) -> (bool, String) {
        let done = Command::new("git")
            .arg("--git-dir")
            .arg(&self.dir)
            .args(args)
            .output();
        done.map_or((false, String::new()), |o| {
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).into_owned(),
            )
        })
    }

    // Every branch's commits since `since`: each one's id and subject. `--max-age` takes the seconds exactly, where `--since=@<n>`
    // is read as now for any n under nine digits (git's approxidate; 499 T92: `@0` made the scratch tests race the clock).
    fn commits(&self) -> &[(String, String)] {
        self.log.get_or_init(|| {
            let since = format!("--max-age={}", self.since);
            let (_, out) = self.git(&["log", "--all", &since, "--format=%H\t%s"]);
            out.lines()
                .filter_map(|l| l.split_once('\t'))
                .map(|(h, s)| (h.to_owned(), s.to_owned()))
                .collect()
        })
    }
}

impl History for Git {
    fn head_at(&self, tree: &str, t: f64) -> Option<String> {
        let mut logs = self.reflogs.borrow_mut();
        let moves = logs.entry(tree.to_owned()).or_insert_with(|| {
            reflog(
                &std::fs::read_to_string(self.dir.join("worktrees").join(tree).join("logs/HEAD"))
                    .unwrap_or_default(),
            )
        });
        at(moves, t)
    }

    fn on_develop(&self, sha: &str) -> bool {
        let known = self.develop.borrow().get(sha).copied();
        known.unwrap_or_else(|| {
            let yes = self
                .git(&["merge-base", "--is-ancestor", sha, "refs/heads/develop"])
                .0;
            self.develop.borrow_mut().insert(sha.to_owned(), yes);
            yes
        })
    }

    fn task_files(&self, feature: &str, task: &str) -> TaskFiles {
        let key = (feature.to_owned(), task.to_owned());
        if let Some(known) = self.tasks.borrow().get(&key) {
            return known.clone();
        }
        let hs: Vec<&str> = self
            .commits()
            .iter()
            .filter(|(_, s)| of_task(s, feature, task))
            .map(|(h, _)| h.as_str())
            .collect();
        let mut files = BTreeSet::new();
        for h in &hs {
            let (_, out) = self.git(&["show", "--format=", "--name-only", "--first-parent", h]);
            files.extend(out.split_whitespace().map(str::to_owned));
        }
        let found = (hs.len(), files);
        self.tasks.borrow_mut().insert(key, found.clone());
        found
    }
}

impl Trees for Git {
    fn entries(&self, sha: &str, paths: &[String]) -> Option<String> {
        let key = (sha.to_owned(), paths.to_vec());
        if let Some(known) = self.entries.borrow().get(&key) {
            return known.clone();
        }
        let mut args = vec!["ls-tree", sha, "--"];
        args.extend(paths.iter().map(String::as_str));
        let (ok, out) = self.git(&args);
        let found = ok.then_some(out);
        self.entries.borrow_mut().insert(key, found.clone());
        found
    }
}
