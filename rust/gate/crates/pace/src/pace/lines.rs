// THE BUILD LINES of the event logs (`karo-events/*.jsonl`), read once a look: what each build compiled and why, each wait for a place at the
// compiler, each tool built and each test run.

use std::fs::File;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

// How far before the last look a line is still read: a task finished since may have begun before it, and whether a crate had been compiled
// elsewhere is asked of the day before.
// PROCESS: GUESS
pub const BACK_S: f64 = 86_400.0;

// One line of the Rust builds: the log it stands in, whose name opens with the feature's, its start and end, and the fields a figure is read
// from. The rest of a line is passed over unkept: of 30 MB of these lines, 22 were a test run's `only` (measured 2026-12-26).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Line {
    #[serde(skip)]
    pub log: String,
    #[serde(skip)]
    pub from: f64,
    #[serde(skip)]
    pub to: f64,
    t0: String,
    t1: String,
    src: String,
    step: String,
    clone: String,
    make: Option<String>,
    // the process that ran it
    pub run: Option<u64>,
    pub task: Option<String>,
    // the session that ran it
    pub sid: Option<String>,
    pub code: Option<i64>,
    // the real `git` its tests started, on the `test` line of a run that counted them
    pub git_starts: Option<u64>,
    pub rebuilt: Vec<String>,
    // why it was built: a tool's line holds one reason in words, a build's a list of them
    wide: Value,
    // why no kept build of the tool ran
    kept_why: Option<String>,
    units: Vec<Unit>,
    // the directories of the crates it was asked for
    crates: Vec<String>,
}

// A crate that a build compiled.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Unit {
    #[serde(rename = "crate")]
    pub name: String,
    kind: String,
    pub profile: String,
    features: Vec<String>,
    content: Option<String>,
    secs: Option<f64>,
    // the shared compiler cache had it, so nothing was compiled
    served: bool,
    pub why: Option<String>,
}

// A crate as it was compiled: the crate, its kind, its profile, its features and its text.
pub type Built<'a> = (&'a str, &'a str, &'a str, &'a [String], Option<&'a str>);

// What a crate was made from: the crate, its kind and its text.
pub type Text<'a> = (&'a str, &'a str, Option<&'a str>);

impl Unit {
    #[must_use]
    pub fn text(&self) -> Text<'_> {
        (&self.name, &self.kind, self.content())
    }

    // Whether it is the crate's tests, which stand on more than the crate does.
    #[must_use]
    pub fn tests(&self) -> bool {
        self.kind.starts_with("test")
    }

    // Whether it is a crate's library.
    #[must_use]
    pub fn library(&self) -> bool {
        self.kind.starts_with("lib")
    }

    #[must_use]
    pub fn built(&self) -> Built<'_> {
        let (name, kind) = (&self.name, &self.kind);
        (name, kind, &self.profile, &self.features, self.content())
    }

    // The crate, its kind and its profile: what its builds are compared by.
    #[must_use]
    pub fn sort(&self) -> (&str, &str, &str) {
        (&self.name, &self.kind, &self.profile)
    }

    // Its text's hash.
    #[must_use]
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }

    fn secs(&self) -> Option<f64> {
        self.secs.filter(|s| *s > 0.0)
    }
}

impl Line {
    #[must_use]
    pub fn is(&self, step: &str) -> bool {
        self.step == step
    }

    // Whether it compiled, tested or waited for its turn to.
    #[must_use]
    pub fn built(&self) -> bool {
        self.src == "rust" && STEPS.contains(&self.step.as_str())
    }

    // Whether `make builder-checks` ran it.
    #[must_use]
    pub fn in_checks(&self) -> bool {
        self.make.as_deref() == Some(CHECKS)
    }

    // Whether it is a hand-in's last line, whose code says whether it was taken.
    #[must_use]
    pub fn hands_in(&self) -> bool {
        self.src == HAND_IN && self.is("end")
    }

    #[must_use]
    pub fn took(&self) -> f64 {
        (self.to - self.from).max(0.0)
    }

    // Whether it was run in a tree of the pool: `b<n>`, or `light<n>`.
    #[must_use]
    pub fn in_pool(&self) -> bool {
        let tree = self
            .clone
            .rsplit_once("/.worktrees/")
            .map_or("", |(_, t)| t);
        let number = tree
            .strip_prefix("light")
            .or_else(|| tree.strip_prefix('b'));
        number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    }

    // The file whose newer text had a tool built again, where that was the reason.
    #[must_use]
    pub fn newer(&self) -> Option<&str> {
        self.wide.as_str()?.strip_prefix("newer: ")
    }

    // Whether the launcher found that the task had not changed the tool, and was given no reason to build it: a changed library that the tool only
    // stands on is no such change. The words are those of `tools_unchanged_why` in `scripts/hooks/lib/tool-source.sh`.
    #[must_use]
    pub fn unchanged(&self) -> bool {
        let why = self.kept_why.as_deref();
        why.is_some_and(|w| w.ends_with(" (tool unchanged)"))
    }

    // Whether promotion's own test of `staging` ran it.
    #[must_use]
    pub fn in_promotion(&self) -> bool {
        self.make.as_deref() == Some("check-tier")
    }

    // Whether it was asked for the crate of the directory `krate` alone.
    #[must_use]
    pub fn of_one(&self, krate: &str) -> bool {
        self.crates == [krate]
    }

    // The directories of the crates it was asked for, each with its slash.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        self.crates.iter().map(|c| format!("{c}/")).collect()
    }

    // The tree it ran in.
    #[must_use]
    pub fn tree(&self) -> &str {
        &self.clone
    }

    // Each crate it made whose text it tells, and that text's hash.
    pub fn texts(&self) -> impl Iterator<Item = (&str, &str)> {
        let units = self.units.iter();
        units.filter_map(|u| Some((u.name.as_str(), u.content()?)))
    }

    // The crates it compiled, each with its seconds: none that the shared cache served.
    pub fn compiled(&self) -> impl Iterator<Item = (&Unit, f64)> {
        self.units().filter(|(u, _)| !u.served)
    }

    // The crates it made, compiled or served, each with its seconds.
    pub fn units(&self) -> impl Iterator<Item = (&Unit, f64)> {
        let timed = |u| Some((u, Unit::secs(u)?));
        self.units.iter().filter_map(timed)
    }
}

// Whether a log stands there to be read.
#[must_use]
pub fn readable(common: &Path) -> bool {
    let dir = std::fs::read_dir(common.join("karo-events"));
    let mut files = dir.into_iter().flatten().flatten().map(|f| f.path());
    files.any(|f| f.extension().is_some_and(|e| e == "jsonl") && std::fs::File::open(f).is_ok())
}

// The steps a figure is read from.
const STEPS: [&str; 5] = ["build", "check", "test", "slot-wait", "tool-build"];
// The target of a builder's checks, and the source that a hand-in's lines name.
const CHECKS: &str = "builder-checks";
const HAND_IN: &str = "hand-in";

// Whether `line` may be one that a figure is read from, begun at `day` or later, told by its text: one of [`STEPS`], any other step of
// `make builder-checks` but the word on a slot, which is said beside the wait itself, or a hand-in's end.
fn wanted(line: &[u8], day: &str) -> bool {
    // the fields stand first, and a line's tail may be long
    let head = String::from_utf8_lossy(&line[..line.len().min(400)]);
    let after = |key: &str| head.split_once(key).map(|(_, rest)| rest);
    let word = |key: &str| after(key).and_then(|r| r.split('"').next());
    let (step, src) = (word("\"step\":\""), word("\"src\":\""));
    let built = src == Some("rust") && step.is_some_and(|s| STEPS.contains(&s));
    let checks = word("\"make\":\"") == Some(CHECKS) && step.is_some_and(|s| s != "slot-tell");
    let hand_in = (src, step) == (Some(HAND_IN), Some("end"));
    (built || checks || hand_in)
        && after("\"t0\":\"").is_some_and(|r| r >= day.trim_end_matches('Z'))
}

// How far back from a log's end the start of a reading is sought at a time: some sixty logs are read a look, and up to this much of each is read past need.
// PROCESS: GUESS
const STEP: u64 = 512 << 10;
// How much is read there to tell its age.
// PROCESS: GUESS
const PROBE: u64 = 64 << 10;

// Where in `log` to begin, so that no line written at `day` or later is missed: a log is written in order of time, so what stands before a
// stretch of older lines is older still. The whole stretch is asked, since one old line may be put in late.
pub(super) fn start(log: &mut File, day: &str) -> std::io::Result<u64> {
    let mut at = log.metadata()?.len();
    while at > 0 {
        at = at.saturating_sub(STEP);
        log.seek(SeekFrom::Start(at))?;
        let mut bytes = Vec::new();
        log.by_ref().take(PROBE).read_to_end(&mut bytes)?;
        let text = String::from_utf8_lossy(&bytes);
        // the first line is cut
        let whole = text.lines().skip(1);
        let mut times = whole.filter_map(|l| Some(l.split_once("\"t\":\"")?.1));
        if times.next().is_some_and(|t| t < day) && times.all(|t| t < day) {
            return Ok(at);
        }
    }
    Ok(0)
}

// The lines of `at` that began from `since` to `until`, added to `out`.
fn one(at: &Path, (since, until): (f64, f64), out: &mut Vec<Line>) -> std::io::Result<()> {
    let day = super::utc(since);
    let mut file = File::open(at)?;
    let from = start(&mut file, &day)?;
    file.seek(SeekFrom::Start(from))?;
    let log = at.file_name().unwrap_or_default().to_string_lossy();
    let mut lines = BufReader::with_capacity(1 << 20, file);
    let mut line = Vec::new();
    while lines.read_until(b'\n', &mut line)? > 0 {
        let read = wanted(&line, &day).then(|| serde_json::from_slice::<Line>(&line));
        line.clear();
        let Some(Ok(mut l)) = read else {
            continue;
        };
        if let (Some(from), Some(to)) = (karo_os::iso::parse(&l.t0), karo_os::iso::parse(&l.t1)) {
            if since <= from && from < until {
                (l.log, l.from, l.to) = (log.clone().into_owned(), from, to);
                out.push(l);
            }
        }
    }
    Ok(())
}

// The logs of `common` written to since `since`.
#[must_use]
pub fn logs(common: &Path, since: f64) -> Vec<PathBuf> {
    let dir = std::fs::read_dir(common.join("karo-events"));
    let mut out = Vec::new();
    for file in dir.into_iter().flatten().flatten() {
        let at = file.path();
        let moved = file.metadata().and_then(|m| m.modified()).ok();
        let old = moved.is_none_or(|t| {
            t.duration_since(std::time::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64()
                < since
        });
        if !old && at.extension().is_some_and(|e| e == "jsonl") {
            out.push(at);
        }
    }
    out
}

// The lines of `common` that began from `since` to `until`, the oldest first. A log untouched since then is not opened, one touched is read
// from [`start`] on, and a line of anything else is passed over by its text, unread: the logs hold over a gigabyte.
#[must_use]
pub fn read(common: &Path, (since, until): (f64, f64)) -> Vec<Line> {
    let mut out = Vec::new();
    for at in logs(common, since) {
        // a log that cannot be opened, or read on, gives what was read of it
        let _ = one(&at, (since, until), &mut out);
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}
