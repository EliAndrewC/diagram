// THE TASKS FINISHED since the last look, by the log of finished tasks (`l7r-events/usage/usage.jsonl`, the hand-in's), which holds each one's
// turns by what they were for; and what each changed, by the subject of its commit.

use std::path::Path;

use serde_json::Value;

use super::git;

// One finished task, or several handed in as one.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub feature: String,
    pub tasks: Vec<String>,
    pub utc: String,
    pub turns: f64,
    // the turns that filed, asked a review or handed in
    pub paper: f64,
    // the turns that followed a refusal or a red
    pub red: f64,
}

// A commit: its hash, its subject and its files.
pub type Commit = (String, String, Vec<String>);

// The activities that are paperwork, as `measure_usage`'s `activity.rs` names them.
const PAPER: [&str; 3] = ["filing", "review", "hand-in"];
const AFTER_RED: &str = "after a refusal or a red";

fn log(common: &Path) -> std::path::PathBuf {
    common.join("l7r-events/usage/usage.jsonl")
}

// Whether the log can be read at all: without it a look finds no task, as in a quiet night.
#[must_use]
pub fn readable(common: &Path) -> bool {
    std::fs::File::open(log(common)).is_ok()
}

// The tasks finished from `since` to `until` by the log of `common`, only those a builder worked. A task with several rows is one, summed.
#[must_use]
pub fn between(common: &Path, (since, until): (&str, &str)) -> Vec<Done> {
    // a byte that is no text spoils its own line and no other
    let bytes = std::fs::read(log(common)).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut out: Vec<(Done, bool)> = Vec::new();
    // most of the log is older, and is told so by its text
    let day = since.get(..10).unwrap_or_default();
    let late = |l: &&str| l.split_once("\"utc\":\"").is_some_and(|(_, at)| at >= day);
    for r in text
        .lines()
        .filter(late)
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let at = r["utc"].as_str().unwrap_or_default();
        if !(since <= at && at < until) || !r["tasks"].is_array() {
            continue;
        }
        let of = |k: &str| r["activity"][k]["turns"].as_f64().unwrap_or_default();
        let ids = r["tasks"].as_array().into_iter().flatten();
        let row = Done {
            feature: r["feature"].as_str().unwrap_or_default().to_owned(),
            tasks: ids.filter_map(|t| t.as_str().map(str::to_owned)).collect(),
            utc: at.to_owned(),
            turns: r["turns"].as_f64().unwrap_or_default(),
            paper: PAPER.iter().map(|k| of(k)).sum(),
            red: of(AFTER_RED),
        };
        let mut parts = r["parts"].as_array().into_iter().flatten();
        let built = parts.any(|p| p["type"] == "builder");
        let same = |(d, _): &&mut (Done, bool)| d.feature == row.feature && d.tasks == row.tasks;
        if let Some((d, b)) = out.iter_mut().find(same) {
            d.turns += row.turns;
            d.paper += row.paper;
            d.red += row.red;
            d.utc = row.utc;
            *b |= built;
        } else {
            out.push((row, built));
        }
    }
    let built = out.into_iter().filter(|(_, b)| *b);
    built.map(|(d, _)| d).collect()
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

    // Whether a commit of the subject `subject` is its own: the words before the first colon name each of its tasks, and its feature where it is
    // one of a feature's.
    fn owns(&self, subject: &str) -> bool {
        let number = self.feature.split('-').next().unwrap_or_default();
        let head = subject.split(':').next().unwrap_or_default();
        (number == "standalone" || holds(head, number)) && self.tasks.iter().all(|t| holds(head, t))
    }

    // Its commit, the newest of several, and the files of them all.
    #[must_use]
    pub fn change(&self, commits: &[Commit]) -> (String, Vec<String>) {
        let (mut commit, mut files) = (String::new(), Vec::new());
        for c in commits.iter().filter(|c| self.owns(&c.1)) {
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
    done: &[Done],
) -> Result<Vec<Commit>, String> {
    let since = format!("--since={since}");
    let all = git(
        common,
        &["log", rev, "--no-merges", &since, "--format=%h %s"],
    )?;
    let theirs = |l: &&str| {
        let subject = l.split_once(' ').unwrap_or_default().1;
        done.iter().any(|d| d.owns(subject))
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
