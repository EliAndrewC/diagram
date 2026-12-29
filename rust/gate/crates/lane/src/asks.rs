// What `make lane` and the status line ask of the programs `git` and `date`, in one place: everything else they show is read from
// files under the git common directory. [`Programs`] is the one that starts them. A test hands in a value that says which commits
// each branch holds, so that a phrase of the line is asked with no repository made and no program started.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_lane::lane_wake::Reading as Logs;
use karo_records::features::tasks::TextsAt;

use crate::git::git;

pub(crate) trait Asks {
    // The git common directory of the clone the command ran in: none in no repository, an error where git never answered.
    fn clone_dir(&self) -> Result<Option<PathBuf>, String>;

    // `patterns`' refs (a `for-each-ref` pattern: a full name, or a prefix ending `/`), each full name with the object it names;
    // none where git fails.
    fn refs(&self, patterns: &[&str]) -> Vec<(String, String)>;

    // Of `commits`, those that `rev`'s history holds, and the subject of each of `commits` (`task_base`'s `held_and_subjects`).
    fn held(&self, rev: &str, commits: &[String]) -> (BTreeSet<String>, BTreeMap<String, String>);

    // A reader of the tasks as `origin/main` holds them.
    fn tasks(&self) -> TextsAt;

    // Whether `branch` holds `commit` in its ancestry.
    fn holds(&self, branch: &str, commit: &str) -> bool;

    // `staging`'s changes after `from`, as the correctness runner counts them: its first-parent chain; none where either is missing.
    fn staged_after(&self, from: &str) -> usize;

    // `utc` as `date` prints it in `format`, in the machine's local time; none where `date` does not read it. `date` is asked
    // because the standard library knows no time zones.
    fn date(&self, utc: &str, format: &str) -> Option<String>;

    // How many tasks wait for a builder, as the handout reads them in the coordinator's tree of the clone `common`.
    fn queued(&self, common: &Path, logs: &Logs) -> usize;

    // The correctness tier's lines of `make lane`, `tip` giving where a branch stands.
    fn check(&self, common: &Path, tip: &dyn Fn(&str) -> Option<String>) -> String;

    // The line that says `origin/main` has not moved while `develop` is ahead of it; none where it is not so.
    fn main_report(&self, common: &Path, now: f64) -> Option<String>;

    // The directory that the machine's processes are read under.
    fn proc(&self) -> PathBuf {
        PathBuf::from("/proc")
    }

    // How long a wait for a runner to start or end lasts where its bound is `bound` seconds: the bound itself.
    fn wait_s(&self, bound: f64) -> f64 {
        bound
    }
}

// `git` run in the tree `.0`, and `date`.
pub(crate) struct Programs<'a>(pub(crate) &'a Path);

impl Asks for Programs<'_> {
    fn clone_dir(&self) -> Result<Option<PathBuf>, String> {
        crate::git::common_dir(self.0)
    }

    fn refs(&self, patterns: &[&str]) -> Vec<(String, String)> {
        let mut args = vec!["for-each-ref", "--format=%(refname) %(objectname)"];
        args.extend(patterns);
        git(self.0, &args)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once(' '))
            .map(|(r, o)| (r.to_owned(), o.to_owned()))
            .collect()
    }

    fn held(&self, rev: &str, commits: &[String]) -> (BTreeSet<String>, BTreeMap<String, String>) {
        karo_gate_task_base::held::held_and_subjects(self.0, rev, commits)
    }

    // NAMES MAIN: says where main itself stands
    fn tasks(&self) -> TextsAt {
        TextsAt::new(self.0, "origin/main")
    }

    fn holds(&self, branch: &str, commit: &str) -> bool {
        git(self.0, &["merge-base", "--is-ancestor", commit, branch]).is_some()
    }

    fn staged_after(&self, from: &str) -> usize {
        let range = format!("{from}..staging");
        git(self.0, &["rev-list", "--first-parent", "--count", &range])
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(0)
    }

    fn date(&self, utc: &str, format: &str) -> Option<String> {
        dated(&mut Command::new("date"), utc, format)
    }

    fn queued(&self, common: &Path, logs: &Logs) -> usize {
        karo_queue::builder_queue::policy::count::queued(&crate::git::pool_tree(common), logs)
    }

    fn check(&self, common: &Path, tip: &dyn Fn(&str) -> Option<String>) -> String {
        crate::runner::check::status(common, tip)
    }

    fn main_report(&self, common: &Path, now: f64) -> Option<String> {
        karo_lane::lane_wake::heartbeat::main_report(common, now)
    }
}

// What `date`, as the command `c` starts it, prints of `utc` in `format`.
fn dated(c: &mut Command, utc: &str, format: &str) -> Option<String> {
    let done = karo_os::spawn::output(c.args(["-d", utc, format])).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    (done.status.success() && !said.is_empty()).then_some(said)
}

#[cfg(test)]
pub(crate) mod tests;
