// WHAT A PRE-WARM CUT SHORT BUILT IS KEPT: each build that ended green is written as warm at the commit the pre-warm built for, one
// line a build - `<commit>\t<crate>\t<job>` - in `prewarm-jobs` under the tree's own git directory. The next pre-warm leaves out each
// build kept warm at a commit since which nothing its crate's build reads moved, so a run of the checks that cuts it short loses only
// what was left, and the tree's warm commit (`prewarm-built`) advances once nothing is (`prewarm.rs`'s `advance`).
//
// WHY: a pre-warm is often cut short by its builder's own first run. If the warm commit advanced only where one pre-warm built
// everything it was asked, it would never move in such a tree, the set of moved crates would never shrink, and each next pre-warm would
// be cut short in its turn. A commit git cannot diff from - one it no longer holds - is no evidence: that build is asked again.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Job, World};
use crate::rustc::kept::Kept;
use crate::rustc::shown;

// The record's name under the tree's own git directory.
const JOBS: &str = "prewarm-jobs";

// The builds kept warm, by `<crate>\t<job>`, each with the commit it was built for.
pub(super) struct Warm {
    file: Option<PathBuf>,
    at: BTreeMap<String, String>,
}

// A build's name in the record: its crate as the lines show it and its job - `test`, `cover`, or a lint pass's words.
fn key(world: &World, manifest: &Path, job: Job) -> String {
    let what = match job {
        Job::Test => "test".to_owned(),
        Job::Cover => "cover".to_owned(),
        Job::Lint(words) => words.join(" "),
        Job::Tool => "tool".to_owned(),
    };
    format!("{}\t{what}", shown(world, manifest))
}

// The files the commits `from..head` changed, none where git cannot say (a commit it does not hold).
pub(super) fn changed(root: &Path, from: &str, head: &str) -> Option<BTreeSet<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "--name-only", "-z", from, head])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

impl Warm {
    // The record of the tree whose git directory is `dir` (none named: nothing read or kept).
    pub(super) fn read(dir: Option<&Path>) -> Self {
        let file = dir.map(|d| d.join(JOBS));
        let text = file
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .unwrap_or_default();
        let at = text
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(commit, key)| (key.to_owned(), commit.to_owned()))
            .collect();
        Self { file, at }
    }

    // Takes out of `todo` each build kept warm at a commit since which nothing its crate's build reads moved to `head`: how many.
    pub(super) fn leave_out(
        &self,
        world: &World,
        kept: &Kept,
        head: &str,
        todo: &mut VecDeque<(PathBuf, Job)>,
    ) -> usize {
        let mut diffs: BTreeMap<&str, Option<BTreeSet<String>>> = BTreeMap::new();
        let before = todo.len();
        todo.retain(|(manifest, job)| {
            let Some(from) = self.at.get(&key(world, manifest, *job)) else {
                return true;
            };
            let files = diffs
                .entry(from.as_str())
                .or_insert_with(|| changed(&world.root, from, head));
            files
                .as_ref()
                .is_none_or(|f| kept.reads_any(&world.root, super::STEP, manifest, f))
        });
        before - todo.len()
    }

    // `manifest`'s `job` ended green, built for `head`.
    pub(super) fn built(&mut self, world: &World, manifest: &Path, job: Job, head: &str) {
        self.at.insert(key(world, manifest, job), head.to_owned());
    }

    // Written for the next pre-warm, less the builds a base now at `head` covers: the test builds and lint passes where the tree's warm
    // commit advanced (`tests`), the coverage builds where their own base did (`covers`). So an ordinary builder's pre-warm keeps the
    // coverage builds that a fix-up's, cut short, left warm. The file is removed once nothing is left.
    pub(super) fn keep(&self, tests: bool, covers: bool) {
        let Some(file) = &self.file else { return };
        let text: String = self
            .at
            .iter()
            .filter(|(key, _)| {
                if key.ends_with("\tcover") {
                    !covers
                } else {
                    !tests
                }
            })
            .map(|(key, commit)| format!("{commit}\t{key}\n"))
            .collect();
        if text.is_empty() {
            let _ = std::fs::remove_file(file);
            return;
        }
        let _ = std::fs::write(file, text);
    }
}
