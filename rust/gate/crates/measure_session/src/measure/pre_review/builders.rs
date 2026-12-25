// The builders that `measure pre-review` counts: each transcript whose first user prompt carries a `BUILDER-BRIEF <feature> T<n>
// KIND=<kind>` line, with its first and last timestamps and its usage, folded as `measure spent` folds it. A transcript that is no
// builder's is read no further than that first prompt.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, UNIX_EPOCH};

use fancy_regex::Regex;
use l7r_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::super::events::re;
use super::super::model_trial::{fold_usage, text_of};
use super::super::reads::every_transcript;

static BRIEF: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^BUILDER-BRIEF (\S+) ([ST][0-9][^ ]*) KIND=(\S+)"));

// One builder transcript, read.
pub struct Builder {
    // Its first timestamp, as written, and in epoch seconds.
    pub start: String,
    pub at: f64,
    pub feature: String,
    // The brief's task list, `T1,T2`.
    pub tasks: String,
    pub kind: String,
    // Its last timestamp less its first, to the second, cut to a tenth of a minute.
    pub minutes: f64,
    pub total: i64,
    pub fresh: i64,
    pub cache_read: i64,
    pub output: i64,
    pub path: PathBuf,
}

impl Builder {
    // Its row in `builders-window.tsv`, in the columns of the trial's baseline.
    #[must_use]
    pub fn row(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\n",
            self.start,
            self.feature,
            self.tasks,
            self.kind,
            self.minutes,
            self.total,
            self.fresh,
            self.cache_read,
            self.output,
            self.path.display()
        )
    }
}

// Every builder under the `-diagram*` projects of `projects` last written at or after `from` and starting before `until`.
pub fn read(projects: &Path, from: f64, until: f64) -> Vec<Builder> {
    let since = UNIX_EPOCH + Duration::from_secs_f64(from.max(0.0));
    let fresh = |p: &Path| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .is_ok_and(|t| t >= since)
    };
    every_transcript(projects, fresh)
        .into_iter()
        .filter_map(|p| one(&p))
        .filter(|b| b.at < until)
        .collect()
}

// Each task's first brief, `<feature> T<n>` to the earliest start of a builder naming it, over EVERY builder transcript under the
// `-diagram*` projects of `projects`, however long ago last written: a task whose first builder ended before the window was still
// briefed before it. Each transcript is read only to its first user prompt.
pub fn first_briefs(projects: &Path) -> BTreeMap<String, f64> {
    let mut first: BTreeMap<String, f64> = BTreeMap::new();
    for p in every_transcript(projects, |_| true) {
        let Some((feature, tasks, at)) = opening(&p) else {
            continue;
        };
        for k in super::task_keys(&format!("{feature} {tasks}")) {
            let t = first.entry(k).or_insert(at);
            *t = t.min(at);
        }
    }
    first
}

// A transcript's brief's feature and tasks and its earliest timestamp up to its first user prompt, where that prompt is a brief.
fn opening(path: &Path) -> Option<(String, String, f64)> {
    let file = std::fs::File::open(path).ok()?;
    let mut earliest: Option<String> = None;
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        let Ok(d) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if let Some(t) = d["timestamp"].as_str() {
            if earliest.as_deref().is_none_or(|e| t < e) {
                earliest = Some(t.to_owned());
            }
        }
        if d["type"] == "user" {
            let prompt = text_of(&d["message"]["content"]);
            if l7r_base::harness::relayed(&prompt) {
                continue;
            }
            let task = l7r_base::harness::task_text(&prompt);
            let c = BRIEF.captures(&task).ok().flatten()?;
            return Some((c[1].to_owned(), c[2].to_owned(), epoch_iso(&earliest?)));
        }
    }
    None
}

// The builder `path` is, where it is one.
fn one(path: &Path) -> Option<Builder> {
    let file = std::fs::File::open(path).ok()?;
    let mut brief: Option<(String, String, String)> = None;
    let (mut first, mut last): (Option<String>, Option<String>) = (None, None);
    let mut records = Vec::new();
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        let Ok(d) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if brief.is_none()
            && d["type"] == "user"
            && !l7r_base::harness::relayed(&text_of(&d["message"]["content"]))
        {
            let prompt = l7r_base::harness::task_text(&text_of(&d["message"]["content"]));
            let c = BRIEF.captures(&prompt).ok().flatten()?;
            brief = Some((c[1].to_owned(), c[2].to_owned(), c[3].to_owned()));
        }
        if let Some(t) = d["timestamp"].as_str() {
            if first.as_deref().is_none_or(|f| t < f) {
                first = Some(t.to_owned());
            }
            if last.as_deref().is_none_or(|l| t > l) {
                last = Some(t.to_owned());
            }
        }
        if d["type"] == "assistant" {
            records.push(d);
        }
    }
    let ((feature, tasks, kind), start, end) = (brief?, first?, last?);
    let (a, z) = (epoch_iso(&start), epoch_iso(&end));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "seconds since the epoch fit an i64"
    )]
    let tenths = (z.floor() as i64 - a.floor() as i64) * 10 / 60;
    let folded = fold_usage(&records);
    let n = |k: &str| folded[k].as_i64().unwrap_or(0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "tenths of a minute far below 2^52"
    )]
    let minutes = tenths as f64 / 10.0;
    Some(Builder {
        at: a,
        start,
        feature,
        tasks,
        kind,
        minutes,
        total: n("fresh") + n("cached") + n("output"),
        fresh: n("fresh"),
        cache_read: n("cached"),
        output: n("output"),
        path: path.to_path_buf(),
    })
}
