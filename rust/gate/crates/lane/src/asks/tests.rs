// What a test says `git` and `date` answer, with neither started. [`repo`] is a directory with an empty `.git`; the commits and refs
// that a test puts there ([`commit`], [`point`]) are kept in one file under it, and [`Told`] reads them back as [`super::Programs`]
// reads a real repository. `e2e` holds `Programs` to the same answers on a real one.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{held, put, scratch};
use karo_os::spawn::answering;
use karo_os::tempdir::TempDir;
use karo_records::features::tasks::TextsAt;
use serde_json::{json, Value};

use super::{Asks, Logs, Programs};

mod e2e;

const MAIN: &str = "refs/heads/main";
const PROC: &str = ".git/proc";

// A clone with one commit, which `main` and `origin/main` name. To `git` it is no repository, and the crates that ask `git` of it
// themselves are told so from memory, with none started: without it the line's tests started 330 a run (2026-12-28).
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
pub(crate) fn repo(tag: &str) -> TempDir {
    let dir = scratch(tag);
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    held(&dir.path().join(".git/held"), &[]);
    save(
        dir.path(),
        &json!({"head": MAIN, "commits": [], "refs": {}}),
    );
    commit(dir.path(), "c");
    point(dir.path(), "refs/remotes/origin/main", "HEAD");
    dir
}

fn file(root: &Path) -> PathBuf {
    root.join(".git/told.json")
}

fn load(root: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file(root)).unwrap()).unwrap()
}

// The refs are written out too where the clone is an [`openable`] one.
fn save(root: &Path, told: &Value) {
    std::fs::write(file(root), told.to_string()).unwrap();
    if root.join(".git/HEAD").is_file() {
        for (name, sha) in told["refs"].as_object().unwrap() {
            put(
                &root.join(".git"),
                name,
                &format!("{}\n", sha.as_str().unwrap()),
            );
        }
    }
}

// The clone `root` made one that `git` opens, for the test of a verb that asks another crate, whose own question to `git` no [`Told`]
// answers. Where a ref stands is answered from the values here, as they are when it is asked, and its files say the same; which tree a
// directory is in, by the git in memory. It holds no object.
pub(crate) fn openable(root: &Path) {
    held(root, &["-b", "main"]);
    std::fs::write(root.join(".git/HEAD"), format!("ref: {MAIN}\n")).unwrap();
    save(root, &load(root));
    let top = root.to_path_buf();
    let answers = move |cmd: &Command, _: &str| {
        let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
        let (dir, rest) = match &words[..] {
            [c, dir, rest @ ..] if c == "-C" => (PathBuf::from(&**dir), rest),
            _ => return None,
        };
        let name = match rest {
            [ask, .., name] if ask == "rev-parse" && !name.starts_with('-') => name,
            _ => return None,
        };
        let at = dir.starts_with(&top).then(|| named(&load(&top), name))?;
        Some(Output {
            status: ExitStatus::from_raw(i32::from(at.is_none()) << 8),
            stdout: at.map_or(String::new(), |sha| sha + "\n").into_bytes(),
            stderr: Vec::new(),
        })
    };
    answering(Some(Rc::new(answers)));
}

// A commit of `subject` on the branch that `HEAD` names, its sha answered.
pub(crate) fn commit(root: &Path, subject: &str) -> String {
    child(root, subject, &["HEAD"])
}

// `branch` merged into the branch that `HEAD` names, as `git merge --no-ff` does it.
pub(crate) fn merge(root: &Path, branch: &str, subject: &str) -> String {
    child(root, subject, &["HEAD", branch])
}

fn child(root: &Path, subject: &str, parents: &[&str]) -> String {
    let mut told = load(root);
    let parents: Vec<String> = parents.iter().filter_map(|p| named(&told, p)).collect();
    let commits = told["commits"].as_array_mut().unwrap();
    // each sha differs from its first letters on, since the line and `make lane` cut it short
    let n = commits.len() as u64 + 1;
    let sha = format!("{:016x}{n:024x}", n.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    commits.push(json!({"sha": sha, "subject": subject, "parents": parents}));
    let head = told["head"].as_str().unwrap().to_owned();
    told["refs"][head] = json!(sha);
    save(root, &told);
    sha
}

// The ref `name` put at `rev`, as `git update-ref` does it.
pub(crate) fn point(root: &Path, name: &str, rev: &str) {
    let mut told = load(root);
    told["refs"][name] = json!(named(&told, rev).unwrap());
    save(root, &told);
}

// `HEAD` moved to `branch`, made where it stands if there is none of that name.
pub(crate) fn checkout(root: &Path, branch: &str) {
    let mut told = load(root);
    let name = format!("refs/heads/{branch}");
    if told["refs"][&name].is_null() {
        told["refs"][&name] = json!(named(&told, "HEAD"));
    }
    told["head"] = json!(name);
    save(root, &told);
}

// The live process `pid` put among those that [`Told`] says the machine runs.
pub(crate) fn shown(root: &Path, pid: u32) {
    let proc = root.join(PROC);
    std::fs::create_dir_all(&proc).unwrap();
    std::os::unix::fs::symlink(format!("/proc/{pid}"), proc.join(pid.to_string())).unwrap();
}

// The commit `rev` names: `HEAD`, a branch, a remote's branch, a whole ref or a sha.
pub(crate) fn tip(root: &Path, rev: &str) -> String {
    named(&load(root), rev).unwrap()
}

fn named(told: &Value, rev: &str) -> Option<String> {
    let rev = if rev == "HEAD" {
        told["head"].as_str().unwrap()
    } else {
        rev
    };
    let refs = &told["refs"];
    [
        rev.to_owned(),
        format!("refs/heads/{rev}"),
        format!("refs/remotes/{rev}"),
    ]
    .iter()
    .find_map(|name| refs[name].as_str())
    .or_else(|| found(told, rev)["sha"].as_str())
    .map(str::to_owned)
}

// The commit whose sha is, or begins with, `sha`; null where there is none.
fn found<'a>(told: &'a Value, sha: &str) -> &'a Value {
    told["commits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["sha"].as_str().unwrap().starts_with(sha))
        .unwrap_or(&Value::Null)
}

// `rev`'s history, itself among it; nothing where it names no commit.
fn history(told: &Value, rev: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut next: Vec<String> = named(told, rev).into_iter().collect();
    while let Some(sha) = next.pop() {
        next.extend(parents(told, &sha));
        seen.insert(sha);
    }
    seen
}

fn parents(told: &Value, sha: &str) -> Vec<String> {
    let of = found(told, sha)["parents"].as_array();
    of.into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

// The answers for the directory `.0`, whose clone is the nearest one above it that [`repo`] made. A bounded wait for a runner to
// start or end is no wait: a test that starts one waits for it itself.
pub(crate) struct Told<'a>(pub(crate) &'a Path);

impl Told<'_> {
    fn root(&self) -> Option<&Path> {
        self.0.ancestors().find(|a| file(a).is_file())
    }

    fn told(&self) -> Value {
        self.root().map(load).unwrap()
    }
}

impl Asks for Told<'_> {
    fn clone_dir(&self) -> Result<Option<PathBuf>, String> {
        Ok(self.root().map(|r| r.join(".git")))
    }

    fn refs(&self, patterns: &[&str]) -> Vec<(String, String)> {
        let told = self.told();
        let asked = |name: &str| {
            patterns
                .iter()
                .any(|p| name == *p || (p.ends_with('/') && name.starts_with(p)))
        };
        told["refs"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(name, _)| asked(name))
            .map(|(name, sha)| (name.clone(), sha.as_str().unwrap().to_owned()))
            .collect()
    }

    // A commit is held where one of its subject is, so that a hand-in carried under another sha is found, as the real one finds it.
    fn held(&self, rev: &str, commits: &[String]) -> (BTreeSet<String>, BTreeMap<String, String>) {
        let told = self.told();
        let subject = |sha: &str| found(&told, sha)["subject"].as_str().map(str::to_owned);
        let there: BTreeSet<String> = history(&told, rev)
            .iter()
            .filter_map(|sha| subject(sha))
            .collect();
        let held = commits
            .iter()
            .filter(|c| subject(c).is_some_and(|s| there.contains(&s)))
            .cloned()
            .collect();
        let whole = |sha: &str| found(&told, sha)["sha"].as_str().map(str::to_owned);
        let subjects = commits
            .iter()
            .filter_map(|c| Some((whole(c)?, subject(c)?)))
            .collect();
        (held, subjects)
    }

    // No tasks: a path that no program can be started in, so that each reading ends before `git` starts.
    fn tasks(&self) -> TextsAt {
        TextsAt::new(Path::new("\0"), "origin/main")
    }

    fn holds(&self, branch: &str, commit: &str) -> bool {
        history(&self.told(), branch)
            .iter()
            .any(|sha| sha.starts_with(commit))
    }

    fn staged_after(&self, from: &str) -> usize {
        let told = self.told();
        let before = history(&told, from);
        let mut next = named(&told, "staging").filter(|_| !before.is_empty());
        let mut n = 0;
        while let Some(sha) = next.filter(|sha| !before.contains(sha)) {
            n += 1;
            next = parents(&told, &sha).into_iter().next();
        }
        n
    }

    fn date(&self, utc: &str, format: &str) -> Option<String> {
        dated(utc, format)
    }

    // Read for real where the clone has task files, which is what the count is made from.
    fn queued(&self, common: &Path, logs: &Logs) -> usize {
        let root = common.parent().unwrap();
        if root.join("specs").is_dir() {
            Programs(root).queued(common, logs)
        } else {
            0
        }
    }

    // Read for real where the tier has lines; with none, the real one asks `git` whether the clone has the tier's branches.
    fn check(&self, common: &Path, tip: &dyn Fn(&str) -> Option<String>) -> String {
        if crate::tier::lines(common).is_empty() {
            String::new()
        } else {
            Programs(self.0).check(common, tip)
        }
    }

    fn main_report(&self, _common: &Path, _now: f64) -> Option<String> {
        None
    }

    // The processes the test showed ([`shown`]) and no other: a reading of all the machine's takes longer the more of them run.
    fn proc(&self) -> PathBuf {
        self.root().map(|r| r.join(PROC)).unwrap_or_default()
    }

    fn wait_s(&self, _bound: f64) -> f64 {
        0.0
    }
}

// `utc`, an ISO time or `@<seconds>`, as `date` prints it on a machine whose zone is UTC, in one of the two formats the line asks.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a test's times are after 1970, and a day of the week is less than seven"
)]
pub(crate) fn dated(utc: &str, format: &str) -> Option<String> {
    let secs: u64 = match utc.strip_prefix('@') {
        Some(s) => s.parse().ok()?,
        None => karo_os::iso::parse(utc)? as u64,
    };
    let (hour, minute) = (secs / 3600 % 24, secs / 60 % 60);
    let clock = format!("{}:{minute:02}", (hour + 11) % 12 + 1);
    if format == "+%-I:%M" {
        return Some(clock);
    }
    if format == "+%F" {
        return Some(karo_os::iso::utc(secs)[..10].to_owned());
    }
    assert_eq!(format, "+%a %-I:%M %p");
    let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(secs / 86_400 % 7) as usize];
    let half = if hour < 12 { "AM" } else { "PM" };
    Some(format!("{day} {clock} {half}"))
}
