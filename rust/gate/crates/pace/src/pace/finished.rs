// THE TASKS FINISHED since the last look, by the log of finished tasks (`karo-events/usage/usage.jsonl`, the hand-in's), which holds each one's
// turns by what they were for; and what each changed, by the commit that closed its file and those whose subject names it.

use std::collections::BTreeMap;
use std::path::Path;

use karo_text::names::STANDALONE;
use serde_json::Value;

use super::git;
use super::minutes::{Clock, Lines};

// One finished task, or several handed in as one.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub feature: String,
    pub tasks: Vec<String>,
    pub utc: String,
    pub turns: f64,
    // its builders' turns that filed, asked a review or handed in, and those that followed a refusal or a red: no reviewer's, whose whole work is
    // one. None where a row does not tell whose they were, as none before S1992 did.
    pub of_builders: Option<(f64, f64)>,
    // none where a row holds no minutes
    pub clock: Option<Clock>,
}

// A commit: its hash, its subject and its files.
pub type Commit = (String, String, Vec<String>);

// By the whole hash of a commit that took files away from the open tasks, their names: a hand-in moves its tasks' files so, whatever its subject says.
pub type Closings = BTreeMap<String, Vec<String>>;

// The activities that are paperwork, as `measure_usage`'s `activity.rs` names them.
const PAPER: [&str; 3] = ["filing", "review", "hand-in"];
const AFTER_RED: &str = "after a refusal or a red";

fn log(common: &Path) -> std::path::PathBuf {
    common.join("karo-events/usage/usage.jsonl")
}

// Whether the log can be read at all: without it a look finds no task, as in a quiet night.
#[must_use]
pub fn readable(common: &Path) -> bool {
    std::fs::File::open(log(common)).is_ok()
}

// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
// The tasks finished from `since` to `until` by the log of `common`, only those a builder worked. A task with several rows is one: its last
// whole one, as a hand-in made again writes the whole again, and the `after` rows since, which hold later work alone. Such rows with no whole
// one in these hours make no task: an earlier look counted it (S2196). A line the sampler made whole is of the hours it did so in: at the look
// before, the hand-in's own said nothing of a builder yet (S2351).
#[must_use]
pub fn between(common: &Path, (since, until): (&str, &str)) -> Vec<Done> {
    // a byte that is no text spoils its own line and no other
    let bytes = std::fs::read(log(common)).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut out: Vec<(Done, bool)> = Vec::new();
    // most of the log is older, and is told so by its text
    let day = since.get(..10).unwrap_or_default();
    let late = |l: &&str| {
        let said = |key| l.split_once(key).is_some_and(|(_, at)| at >= day);
        said("\"utc\":\"") || said("\"whole\":\"")
    };
    for r in text
        .lines()
        .filter(late)
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let at = r["utc"].as_str().unwrap_or_default();
        let told = r["whole"].as_str().unwrap_or(at);
        if !(since <= told && told < until) || !r["tasks"].is_array() {
            continue;
        }
        let ids = r["tasks"].as_array().into_iter().flatten();
        let row = Done {
            feature: r["feature"].as_str().unwrap_or_default().to_owned(),
            tasks: ids.filter_map(|t| t.as_str().map(str::to_owned)).collect(),
            utc: at.to_owned(),
            turns: r["turns"].as_f64().unwrap_or_default(),
            of_builders: of_builders(&r),
            clock: Clock::of(&r),
        };
        let built = builders(&r).next().is_some();
        let same = |(d, _): &&mut (Done, bool)| d.feature == row.feature && d.tasks == row.tasks;
        if let Some((d, b)) = out.iter_mut().find(same) {
            *b |= built;
            if r["after"].is_null() {
                *d = row;
                continue;
            }
            d.turns += row.turns;
            let both = d.of_builders.zip(row.of_builders);
            d.of_builders = both.map(|((p, r), (paper, red))| (p + paper, r + red));
            d.clock = d.clock.take().zip(row.clock).map(|(a, b)| a.plus(&b));
            d.utc = row.utc;
        } else if r["after"].is_null() {
            out.push((row, built));
        }
    }
    let built = out.into_iter().filter(|(_, b)| *b);
    built.map(|(d, _)| d).collect()
}

// The parts of the row `r` that a builder worked.
fn builders(r: &Value) -> impl Iterator<Item = &Value> {
    let parts = r["parts"].as_array().into_iter().flatten();
    parts.filter(|p| p["type"] == "builder")
}

// The builders' turns of the row `r` that were paperwork, and those after a refusal or a red; none where one of its parts does not say.
fn of_builders(r: &Value) -> Option<(f64, f64)> {
    let mut sum = (0.0, 0.0);
    for p in builders(r) {
        let by = p["activity"].as_object()?;
        let of = |k: &str| by.get(k).and_then(Value::as_f64).unwrap_or_default();
        sum.0 += PAPER.iter().map(|k| of(k)).sum::<f64>();
        sum.1 += of(AFTER_RED);
    }
    Some(sum)
}

// The file of the task `id` of the feature `key`.
#[must_use]
pub fn file(key: &str, id: &str) -> String {
    if key == STANDALONE {
        format!("{id}.md")
    } else {
        format!("F{key}.{id}.md")
    }
}

// Whether `word` stands in `text` as a word of its own.
fn holds(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w == word)
}

impl Done {
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.feature, self.tasks.join(","))
    }

    // The files of its tasks.
    #[must_use]
    pub fn files(&self) -> Vec<String> {
        let number = self.feature.split('-').next().unwrap_or_default();
        self.tasks.iter().map(|t| file(number, t)).collect()
    }

    // Whether the commit `hash` of the subject `subject` is its own: it closed each of its tasks, or the words before the first colon name each,
    // and its feature where it is one of a feature's.
    pub(super) fn owns(&self, hash: &str, subject: &str, closings: &Closings) -> bool {
        let number = self.feature.split('-').next().unwrap_or_default();
        let alone = number == STANDALONE;
        let head = subject.split(':').next().unwrap_or_default();
        let named = (alone || holds(head, number)) && self.tasks.iter().all(|t| holds(head, t));
        named || self.closed_by(hash, closings)
    }

    // Whether the commit `hash` closed each of its tasks.
    pub(super) fn closed_by(&self, hash: &str, closings: &Closings) -> bool {
        // the hash may be a short one
        let closed = closings.range(hash.to_owned()..).next();
        let closed = closed.filter(|(whole, _)| whole.starts_with(hash));
        closed.is_some_and(|(_, names)| self.files().iter().all(|f| names.contains(f)))
    }

    // The lines of its commits, by `lines` of each.
    #[must_use]
    pub fn lines(
        &self,
        commits: &[Commit],
        closings: &Closings,
        lines: &BTreeMap<String, Lines>,
    ) -> Lines {
        let own = commits.iter().filter(|c| self.owns(&c.0, &c.1, closings));
        own.filter_map(|c| lines.get(&c.0))
            .fold(Lines::default(), |sum, l| sum.plus(*l))
    }

    // Its commit, the newest of several, and the files of them all.
    #[must_use]
    pub fn change(&self, commits: &[Commit], closings: &Closings) -> (String, Vec<String>) {
        let (mut commit, mut files) = (String::new(), Vec::new());
        for c in commits.iter().filter(|c| self.owns(&c.0, &c.1, closings)) {
            if commit.is_empty() {
                commit.clone_from(&c.0);
            }
            files.extend(c.2.iter().cloned());
        }
        files.sort();
        files.dedup();
        (commit, files)
    }
}

// The commits on `rev` since `since` that closed tasks.
//
// # Errors
// Git's own words.
pub fn closings(common: &Path, (rev, since): (&str, &str)) -> Result<Closings, String> {
    let since = format!("--since={since}");
    let words = [
        "log",
        rev,
        "--no-merges",
        &since,
        "--no-renames",
        "--diff-filter=D",
        "--format=%x01%H",
        "--name-only",
        "--",
        "specs/open",
    ];
    let one = |(hash, _, files): Commit| {
        // a feature that closes takes along the tasks it had closed long before
        let open = files.iter().filter(|f| !f.contains("/closed/"));
        let names = open.filter_map(|f| f.rsplit('/').next().map(str::to_owned));
        (hash, names.collect())
    };
    let said = git(common, &words)?;
    Ok(parsed(&said).into_iter().map(one).collect())
}

// The branch that hand-ins stand on: `staging`, or `develop` where the clone has none.
#[must_use]
pub fn branch(common: &Path) -> String {
    let staged = git(common, &["rev-parse", "-q", "--verify", "staging^{commit}"]);
    if staged.is_ok() { "staging" } else { "develop" }.to_owned()
}

// The commits of the tasks `done` on `rev` since `since`, the newest first, merges left out. Git is asked for the files of these alone: of the
// 2,129 commits of 33 hours most were none of theirs, and to compare the files of each took git 2.8 processor seconds (measured 2026-12-26).
//
// # Errors
// Git's own words.
pub fn commits(
    common: &Path,
    (rev, since): (&str, &str),
    (done, closings): (&[Done], &Closings),
) -> Result<Vec<Commit>, String> {
    let since = format!("--since={since}");
    let all = git(
        common,
        &["log", rev, "--no-merges", &since, "--format=%h %s"],
    )?;
    let theirs = |l: &&str| {
        let (hash, subject) = l.split_once(' ').unwrap_or_default();
        done.iter().any(|d| d.owns(hash, subject, closings))
    };
    let hashes = all
        .lines()
        .filter(theirs)
        .filter_map(|l| l.split(' ').next());
    let mut words = vec![
        "log",
        "--no-walk=unsorted",
        "--format=%x01%h %s",
        "--name-only",
    ];
    let own = words.len();
    words.extend(hashes);
    if words.len() == own {
        return Ok(Vec::new());
    }
    Ok(parsed(&git(common, &words)?))
}

// The commits of git's log `said`, each opened by the byte 1, its hash and a space.
#[must_use]
pub fn parsed(said: &str) -> Vec<Commit> {
    let one = |c: &str| {
        let (head, files) = c.split_once('\n').unwrap_or((c, ""));
        let (hash, subject) = head.split_once(' ').unwrap_or((head, ""));
        let files = files.lines().filter(|f| !f.is_empty()).map(str::to_owned);
        (hash.to_owned(), subject.to_owned(), files.collect())
    };
    said.split('\u{1}').skip(1).map(one).collect()
}
