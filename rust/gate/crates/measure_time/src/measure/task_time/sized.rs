// A landed task's SIZE, COUNTS, TURNS and TOKENS beside its minutes, so that a reader can judge by eye whether the time it took is
// reasonable. The figures are printed raw - no ratio of lines to minutes, no ranking - and are never a target: a figure that is aimed at
// stops measuring anything.
//
// SIZE is read from git at report time: the commits of the clone's HEAD from the read-back's start, and a `--numstat` of the landed tasks'
// own ([`sizes`]). It takes every commit whose subject names its tasks the way a builder's done commit is named (`451 T510: ...`,
// `451 T470 T363: ...`, `451 T363's coverage repair ...`) and the session's coverage repair (`451: T492's and T495's coverage repair
// ...`). A cherry-picked carry keeps its subject, and a carry finished by hand is that same commit, so it is read once.
//
// A BUNDLE's commit is not split: its whole diff is under each task it names, marked shared, since no record says which of its lines are
// whose. A landing's tick commit (`<feature>: T507 T508 ticked (make land)`) only moves task and plan text to the done files, which is
// not the task's work, and is left out.
//
// A file's lines are TEST under a `tests/` directory, in a `tests.rs` or a `*_tests.rs` sibling module; PROSE under `specs/` or in any
// `.md`; else NON-TEST. A `#[cfg(test)] mod x { ... }` block inside a source file is not split out: few files hold one, its lines are
// counted non-test, and the files of a task's diff that hold one are counted, so the reader knows.
//
// A HAND-IN'S DONE COMMIT whose subject names no task this way (`T36: ...`, with no feature number) is read under the feature and tasks
// of the pool log's `done` row naming that commit; without this such a task would read as no lines at all. A fix-up's `done` row (its
// `repair_of`) is left out: it repairs a whole batch, and no record says which of its lines are whose task's.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use karo_text::names::{is_key, own, STANDALONE};
use karo_text::py_text::{is_standalone, is_task};

use super::super::events::git;
use super::book::Key;

// Lines added and deleted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Lines {
    // Added.
    pub add: u64,
    // Deleted.
    pub del: u64,
}

// Which of the three a file's lines are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    // Tests.
    Test,
    // Everything that is neither tests nor prose.
    Code,
    // Specs, plans and other Markdown.
    Prose,
}

// A task's size from its commits.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Size {
    // Test lines.
    pub test: Lines,
    // Non-test lines.
    pub code: Lines,
    // Spec, plan and other Markdown lines.
    pub prose: Lines,
    // Its commits.
    pub commits: usize,
    // The other tasks its commits name (a bundle's), each once.
    pub shared: Vec<String>,
    // Its non-test `.rs` files that hold an inline `#[cfg(test)]` block, their lines counted non-test.
    pub inline: usize,
}

// One commit: its subject, its hash and each file's (path, added, deleted).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Commit {
    // Its subject.
    pub subject: String,
    // Its full hash, empty where the log gave none.
    pub sha: String,
    // (path, added, deleted) - a binary file's 0 and 0.
    pub files: Vec<(String, u64, u64)>,
}

// A numstat path's new side: `a/{x => y}/b` is `a/y/b`, `x => y` is `y`.
#[must_use]
pub fn renamed_to(path: &str) -> String {
    if let (Some(open), Some(close)) = (path.find('{'), path.find('}')) {
        let inner = &path[open + 1..close];
        let new = inner.split(" => ").last().unwrap_or(inner);
        return format!("{}{new}{}", &path[..open], &path[close + 1..]).replace("//", "/");
    }
    path.split(" => ").last().unwrap_or(path).to_owned()
}

// A path's extension, lower-cased, "" for none.
fn ext(path: &str) -> String {
    Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

// The class of a file's lines (the module's doc).
#[must_use]
pub fn class_of(path: &str) -> Class {
    let p = renamed_to(path);
    let name = p.rsplit('/').next().unwrap_or(&p);
    if p.starts_with("specs/") || ext(name) == "md" {
        Class::Prose
    } else if p.starts_with("tests/")
        || p.contains("/tests/")
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
    {
        Class::Test
    } else {
        Class::Code
    }
}

// A task id, a feature's `T7` or a standalone task's `S7`.
fn tid(w: &str) -> Option<String> {
    is_task(w).then(|| w.to_owned())
}

// A feature's key: its number, or the standalone tasks' word.
fn number(w: &str) -> Option<String> {
    is_key(w).then(|| w.to_owned())
}

// The feature number and tasks a commit's subject names (the module's doc), none for any other subject.
#[must_use]
pub fn named(subject: &str) -> Option<(String, Vec<String>)> {
    let mut words: Vec<&str> = subject.split(' ').collect();
    // a standalone task's id names it alone: `S12: ...`
    if is_standalone(words[0].trim_end_matches(':')) {
        words.insert(0, STANDALONE);
    }
    let first = words.first().copied().unwrap_or_default();
    let mut tasks = Vec::new();
    if let Some(num) = first.strip_suffix(':') {
        // the session's repair: `451: T492's and T495's coverage repair`
        let num = number(num)?;
        let mut i = 1;
        loop {
            tasks.push(tid(words.get(i)?.strip_suffix("'s")?)?);
            i += 1;
            if words.get(i) != Some(&"and") {
                break;
            }
            i += 1;
        }
        return (words.get(i..i + 2) == Some(&["coverage", "repair"][..])).then_some((num, tasks));
    }
    let num = number(first)?;
    // the leading task words, `and` between them: `451 T143 and T342's close`, `451 T313 (with ...)`, `451 T397 part (c):`
    for w in words.iter().skip(1) {
        if *w == "and" && !tasks.is_empty() {
            continue;
        }
        let end = w.strip_suffix(':').or_else(|| w.strip_suffix("'s"));
        let Some(id) = tid(end.unwrap_or(w).trim_end_matches(',')) else {
            break;
        };
        tasks.push(id);
        if end.is_some() {
            break;
        }
    }
    (!tasks.is_empty()).then_some((num, tasks))
}

// Each hand-in's done commit (its full hash) -> the (feature number, task) pairs its `done` row in the pool logs `texts` names
// (the module's doc): `464 T18,T23` is 464's T18 and T23, `464 461:T189` is 461's T189; a fix-up's row (`repair_of`) is left out.
#[must_use]
pub fn handed_in(texts: &[String]) -> HashMap<String, Vec<(String, String)>> {
    let mut out = HashMap::new();
    for v in texts
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        let field = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
        if field("event") != "done" || field("commit").is_empty() || v.get("repair_of").is_some() {
            continue;
        }
        let (feature, tasks) = super::held::holder(field("detail"));
        let pairs: Vec<(String, String)> = tasks
            .iter()
            .filter_map(|t| {
                let (n, id) = own(&feature, t);
                Some((number(n)?, tid(id)?))
            })
            .collect();
        if !pairs.is_empty() {
            out.insert(field("commit").to_owned(), pairs);
        }
    }
    out
}

// `git log --numstat --format=%x1e%s%n%H`'s output read: each commit's subject, hash and files.
#[must_use]
pub fn parse(text: &str) -> Vec<Commit> {
    text.split('\u{1e}')
        .filter(|c| !c.trim().is_empty())
        .map(|c| {
            let mut lines = c.lines().peekable();
            let subject = lines.next().unwrap_or_default().to_owned();
            let sha = lines
                .next_if(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_hexdigit()))
                .unwrap_or_default()
                .to_owned();
            let files = lines
                .filter_map(|l| {
                    let mut f = l.splitn(3, '\t');
                    let (a, d, p) = (f.next()?, f.next()?, f.next()?);
                    Some((p.to_owned(), a.parse().unwrap_or(0), d.parse().unwrap_or(0)))
                })
                .collect();
            Commit {
                subject,
                sha,
                files,
            }
        })
        .collect()
}

// Whether a source file's text holds an inline test block: a `#[cfg(test)]` line before a `mod <name> {` line.
#[must_use]
pub fn inline_tests(text: &str) -> bool {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines.windows(2).any(|w| {
        w[0] == "#[cfg(test)]"
            && w[1].ends_with('{')
            && (w[1].starts_with("mod ")
                || w[1].starts_with("pub mod ")
                || w[1].starts_with("pub(crate) mod "))
    })
}

// The (feature number, task) pairs a commit is read under: its subject's ([`named`]), else its hand-in's ([`handed_in`]).
fn tasks_of(c: &Commit, done: &HashMap<String, Vec<(String, String)>>) -> Vec<(String, String)> {
    named(&c.subject).map_or_else(
        || done.get(&c.sha).cloned().unwrap_or_default(),
        |(num, tasks)| tasks.into_iter().map(|t| (num.clone(), t)).collect(),
    )
}

// The key of `landed` that is the task `t` of the feature numbered `number`.
fn key_in<'a>(landed: &'a [Key], (number, t): &(String, String)) -> Option<&'a Key> {
    landed
        .iter()
        .find(|k| k.1 == *t && k.0.split('-').next() == Some(number.as_str()))
}

// Each landed task's size from `commits` (newest first, as git lists them), `root` the tree whose files are read for inline tests,
// `done` the hand-ins' done commits ([`handed_in`]) that read a subject naming no task.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
pub fn of_commits(
    commits: &[Commit],
    landed: &[Key],
    root: &Path,
    done: &HashMap<String, Vec<(String, String)>>,
) -> HashMap<Key, Size> {
    let mut out: HashMap<Key, Size> = HashMap::new();
    let mut inline_seen: HashMap<Key, Vec<String>> = HashMap::new();
    for c in commits {
        let tasks = tasks_of(c, done);
        for (num, t) in &tasks {
            let Some(key) = key_in(landed, &(num.clone(), t.clone())) else {
                continue;
            };
            let s = out.entry(key.clone()).or_default();
            s.commits += 1;
            for (_, o) in tasks.iter().filter(|(_, o)| o != t) {
                if !s.shared.contains(o) {
                    s.shared.push(o.clone());
                }
            }
            for (path, a, d) in &c.files {
                let into = match class_of(path) {
                    Class::Test => &mut s.test,
                    Class::Code => &mut s.code,
                    Class::Prose => &mut s.prose,
                };
                into.add += a;
                into.del += d;
                let p = renamed_to(path);
                let seen = inline_seen.entry(key.clone()).or_default();
                if class_of(path) == Class::Code && ext(&p) == "rs" && !seen.contains(&p) {
                    let text = std::fs::read_to_string(root.join(&p)).unwrap_or_default();
                    if inline_tests(&text) {
                        s.inline += 1;
                    }
                    seen.push(p);
                }
            }
        }
    }
    out
}

// Each landed task's size from the commits of `root`'s HEAD since `since` (an ISO time), `pools` the pool logs' text read for the
// hand-ins' done commits: none where git cannot be read. The commits are listed first and only a landed task's are diffed, since a diff
// is all but a hundredth of the work and most commits (a filing, a staged file, a ledger's row) are no task's.
#[must_use]
pub fn sizes(root: &Path, since: &str, landed: &[Key], pools: &[String]) -> HashMap<Key, Size> {
    let done = handed_in(pools);
    let since = format!("--since={since}");
    let listed = git(root, &["log", FORMAT, &since, "HEAD"]).unwrap_or_default();
    let mut commits = parse(&listed);
    commits.retain(|c| {
        tasks_of(c, &done)
            .iter()
            .any(|t| key_in(landed, t).is_some())
    });
    let mut files = diffs(root, &commits);
    for c in &mut commits {
        c.files = files.remove(&c.sha).unwrap_or_default();
    }
    of_commits(&commits, landed, root, &done)
}

// What [`parse`] reads of a commit before its files.
const FORMAT: &str = "--format=%x1e%s%n%H";

// Each of `commits`' files by its hash, from one git, the hashes on its stdin.
fn diffs(root: &Path, commits: &[Commit]) -> HashMap<String, Vec<(String, u64, u64)>> {
    if commits.is_empty() {
        return HashMap::new();
    }
    let hashes = commits.iter().map(|c| format!("{}\n", c.sha)).collect();
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root);
    cmd.args(["log", "--no-walk=unsorted", "--stdin", "--numstat", FORMAT]);
    let out = karo_os::spawn::fed(&mut cmd, hashes).map_or_else(|_| Vec::new(), |o| o.stdout);
    parse(&String::from_utf8_lossy(&out))
        .into_iter()
        .map(|c| (c.sha, c.files))
        .collect()
}
