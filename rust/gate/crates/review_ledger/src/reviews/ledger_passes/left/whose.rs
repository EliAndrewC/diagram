// Which task a pass other than a plan review serves. The first of these sources that names a task gives it:
// - its own words: the logged subject (its prompt's first line, cut at 100 characters), by a task id with the feature number before
//   it or by a check bundle's `-t<n>` suffix (`q-0229-quote-check-t283`), else the `description` in its meta file;
// - the pool tree it was dispatched from (`pool.rs`), whose hold also stands for the task's start, since a pool builder's task may
//   have none on record here;
// - its builder: the agent its meta file names as `parentAgentId`, read by `builder_brief`, which gives every member of a bundle;
// - its page session: its transcript's session directory looked up in the clone's `page-sessions/index.txt`. The brief's path gives
//   the feature. The task is in the brief's first line below a page-load comment, else in its file name (`t283-checks.md`). For a
//   brief named by its session step (`s1-write.md`, `c1-check.md`) the tasks are those whose line in tasks.md names that session
//   after its id (`- [ ] T01 S1+C1:`).
//
// The body of a prompt is never read, because it names other tasks besides.
//
// A source naming only a task never started in its feature gives way to the next: a page session's bundle carries the session's
// letter (`q-0123-quote-check-t330a`), which reads as a task T330a that does not exist. A task named without its feature takes the
// feature that started it.
//
// The pass is left to that task only where the task is started (`task-starts.jsonl`) or held the tree, has an open line in its
// feature's `tasks.md`, and is not one this landing lands. In every other case the pass is not left to another task.
//
// PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
// The guard's `check_bundle_hooks/own.rs` reads the same of a live dispatch, from a hook's payload. It is written again here, after
// the fact, because `own.rs` is in a guard crate, which no gate crate may depend on (`karo-gate check guard-deps`).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_event_log::agents::builder_brief;
use karo_event_log::guards::event_log_hooks::{started, starts, Start};
use karo_gate_core::spec_dir;
use karo_text::layout::common_git_dir;
use serde_json::{json, Value};

use super::super::settle::Transcripts;
use super::super::{text, Pass};
use super::pool::{first_record, Holds};
use super::{open, re, Landing, Side};

// A task id, and the feature number before it where one stands there.
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\bF?(\d{3})(?:\s+|\.))?\b(T\d+[a-z]?)\b"));
// A check bundle's directory named for its task: `/tmp/karo-check/q-0229-quote-check-t283/`.
static BUNDLE: LazyLock<Regex> = LazyLock::new(|| re(r"/karo-check/[^/\s]*-t(\d+[a-z]?)/"));
// A page-session brief's file name: `t283-checks.md`.
static BRIEF_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^t(\d+[a-z]?)-"));
// A page-session brief named by its session step, not its task: `s1-write.md`, `c1-check.md`.
static BRIEF_STEP: LazyLock<Regex> = LazyLock::new(|| re(r"^([a-z]\d+)-"));
// A task's line whose session tokens follow its id and its tags: `- [ ] T01 [touches: none] S1+C1: teapots`.
static SESSION_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^- \[[ xX]\] (T\d+[a-z]?) (?:\[[^\]]*\] )*([A-Z]\d+(?:\+[A-Z]\d+)*)\b"));

// The tasks a pass serves: the feature named (a number, a specs directory's name, or none) and its tasks.
struct Named {
    feature: Option<String>,
    tasks: Vec<String>,
    // read from the pool: the tasks held the tree the pass was dispatched from, which stands for their start
    held: bool,
}

// What a landing reads once to say whose each pass is.
pub(super) struct Clues<'a, 'b> {
    repo: &'a Path,
    transcripts: &'b mut Transcripts<'a>,
    starts: Vec<Start>,
    sessions: String,
    // the pool's log, read only when a pass's own words tie it to no task, since it is long
    pool: std::cell::OnceCell<Holds>,
}

impl<'a, 'b> Clues<'a, 'b> {
    pub(super) fn new(repo: &'a Path, transcripts: &'b mut Transcripts<'a>) -> Self {
        let sessions =
            std::fs::read_to_string(common_git_dir(repo).join("page-sessions/index.txt"))
                .unwrap_or_default();
        Self {
            repo,
            transcripts,
            starts: starts(repo),
            sessions,
            pool: std::cell::OnceCell::new(),
        }
    }

    // Whose landing or session owes this pass's row: the landing asking, where a task it names is one of the landing's; another
    // started (or tree-holding), open task's (`<feature> <task>`); else nobody's, and it is owed here.
    pub(super) fn side(&mut self, p: &Pass, landing: &Landing) -> Side {
        let Some((feature, named)) = self.named(p) else {
            return Side::Unowned;
        };
        if landing.feature == feature
            && named
                .tasks
                .iter()
                .any(|t| landing.tasks.contains(&t.as_str()))
        {
            return Side::Own;
        }
        // a task with no open line in tasks.md (ticked, withdrawn, renumbered) has no landing left to write the row
        let left_to = |t: &&String| {
            (named.held || self.starts.iter().any(|(f, s, _)| *f == feature && s == *t))
                && open(self.repo, &feature, t)
        };
        named
            .tasks
            .iter()
            .find(left_to)
            .map_or(Side::Unowned, |t| Side::Left(format!("{feature} {t}")))
    }

    // The feature a source's tasks are served in: its number's specs directory, else the feature that started its first task. None
    // for a source naming no task started there, unless its tasks held the pool tree.
    fn served(&self, n: Named) -> Option<(String, Named)> {
        let n = self.moved(n);
        let feature = match &n.feature {
            Some(f) => self.feature_dir(f)?,
            None => started(&self.starts, n.tasks.first()?, None)?,
        };
        let begun = n.held
            || n.tasks
                .iter()
                .any(|t| self.starts.iter().any(|(f, s, _)| *f == feature && s == t));
        begun.then_some((feature, n))
    }

    // The first source that names a task started there, or one that held the pool tree, with its feature: the subject, the meta
    // file's description, the pool tree, the builder, the page session's brief.
    fn named(&mut self, p: &Pass) -> Option<(String, Named)> {
        if let Some(hit) = words(text(p, "subject")).and_then(|n| self.served(n)) {
            return Some(hit);
        }
        let transcript = self.transcripts.find(text(p, "agent"))?;
        let own = transcript.to_string_lossy().into_owned();
        let facts = &mut self.transcripts.facts;
        let meta = facts.or(&format!("meta {own}"), || meta_of(&transcript));
        let field = |k: &str| {
            meta.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let dir = transcript
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        words(&field("description"))
            .and_then(|n| self.served(n))
            .or_else(|| {
                self.pooled(p, &transcript, &dir, &field("parentAgentId"))
                    .and_then(|n| self.served(n))
            })
            .or_else(|| {
                let (feature, tasks) = self.briefed(&dir, &field("parentAgentId"))?;
                self.served(Named {
                    feature: Some(feature),
                    tasks,
                    held: false,
                })
            })
            .or_else(|| self.page_session(&dir).and_then(|n| self.served(n)))
    }

    // The feature and tasks the brief of the agent `parent` names ([`builder_brief`]), kept between runs.
    fn briefed(&mut self, dir: &Path, parent: &str) -> Option<(String, Vec<String>)> {
        let key = format!("brief {}/{parent}", dir.display());
        let brief = || json!(builder_brief(dir, parent));
        serde_json::from_value(self.transcripts.facts.or(&key, brief)).ok()
    }

    // [`first_record`] of `transcript`, kept between runs.
    fn opens(&mut self, transcript: &Path) -> (Option<f64>, String) {
        let key = format!("opens {}", transcript.display());
        let first = || json!(first_record(transcript));
        serde_json::from_value(self.transcripts.facts.or(&key, first)).unwrap_or_default()
    }

    // The tasks that held, when the pass's transcript opens, the pool tree its subject names, else the one the first line of its
    // dispatching agent's brief names. None where neither names a tree held then.
    fn pooled(&mut self, p: &Pass, transcript: &Path, dir: &Path, parent: &str) -> Option<Named> {
        let at = self.opens(transcript).0?;
        let brief = self.opens(&dir.join(format!("agent-{parent}.jsonl"))).1;
        let pool = self
            .pool
            .get_or_init(|| Holds::read(&common_git_dir(self.repo)));
        let (feature, tasks) = pool
            .holder(text(p, "subject"), at)
            .or_else(|| pool.holder(&brief, at))?;
        Some(Named {
            feature: Some(feature),
            tasks,
            held: true,
        })
    }

    // A source naming its tasks by an old reference, read where they stand now: its feature the one the task map moved its first
    // task to, each task that the map moved there by its new id. A source whose first task never moved stays as it is.
    fn moved(&self, n: Named) -> Named {
        let Some(f) = n.feature.as_deref() else {
            return n;
        };
        let now = |t: &String| karo_records::features::moved::moved_to(self.repo, f, t);
        let Some((to, _)) = n.tasks.first().and_then(now) else {
            return n;
        };
        let tasks = n
            .tasks
            .iter()
            .map(|t| {
                now(t)
                    .filter(|(g, _)| *g == to)
                    .map_or(t.clone(), |(_, id)| id)
            })
            .collect();
        Named {
            feature: Some(to),
            tasks,
            held: n.held,
        }
    }

    // A feature number or directory name as this repository's specs directory.
    fn feature_dir(&self, named: &str) -> Option<String> {
        // the name as given, where it is a whole directory name
        let own = spec_dir::dir(self.repo, named);
        if own.is_dir() {
            return Some(spec_dir::name(&own));
        }
        let prefix = format!("{named}-");
        let mut hits: Vec<String> = spec_dir::all(self.repo)
            .iter()
            .map(|d| spec_dir::name(d))
            .filter(|n| n.starts_with(&prefix))
            .collect();
        (hits.len() == 1).then(|| hits.remove(0))
    }

    // The page session whose agent wrote `dir` (`<projects>/<project>/<session>/subagents`): its brief's feature and task.
    fn page_session(&self, dir: &Path) -> Option<Named> {
        let sid = dir.parent()?.file_name()?.to_string_lossy().into_owned();
        let brief = self.sessions.lines().rev().find_map(|l| {
            l.split_once(' ')
                .filter(|(id, _)| *id == sid)
                .map(|(_, path)| PathBuf::from(path.trim()))
        })?;
        // the feature its brief stands in
        let feature = spec_dir::feature_in(&brief.to_string_lossy())?.0.to_owned();
        let body = std::fs::read_to_string(&brief).unwrap_or_default();
        // its heading: the first line below a page-load comment (`<!-- page-load: kind=check -->`)
        let head = body
            .lines()
            .find(|l| !l.trim_start().starts_with("<!--"))
            .unwrap_or_default();
        let name = brief
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let tasks = match group(&NAMED, head, 2)
            .or_else(|| group(&BRIEF_FILE, &name, 1).map(|n| format!("T{n}")))
        {
            Some(task) => vec![task],
            None => self.session_tasks(&feature, &group(&BRIEF_STEP, &name, 1)?),
        };
        (!tasks.is_empty()).then_some(Named {
            feature: Some(feature),
            tasks,
            held: false,
        })
    }

    // The tasks of `feature`'s tasks.md whose session tokens follow the id (`- [ ] T01 S1+C1: teapots`), for a brief named by its
    // session step. A later mention in a line's text (`in the shape of s1-write.md`) is not one.
    fn session_tasks(&self, feature: &str, step: &str) -> Vec<String> {
        let step = step.to_uppercase();
        // tasks.md's lines and the tasks that are files
        let text =
            karo_records::features::task_view::open_tasks(&spec_dir::dir(self.repo, feature));
        text.lines()
            .filter_map(|l| SESSION_LINE.captures(l).ok().flatten())
            .filter(|c| c[2].split('+').any(|s| s == step))
            .map(|c| c[1].to_owned())
            .collect()
    }
}

// The capture `at` of `pattern`'s first match in `text`.
fn group(pattern: &Regex, text: &str, at: usize) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()?
        .get(at)
        .map(|m| m.as_str().to_owned())
}

// The first task `text` names, with the feature number before it, else its check bundle's task.
fn words(text: &str) -> Option<Named> {
    if let Some(c) = NAMED.captures(text).ok().flatten() {
        return Some(Named {
            feature: c.get(1).map(|m| m.as_str().to_owned()),
            tasks: vec![c[2].to_owned()],
            held: false,
        });
    }
    group(&BUNDLE, text, 1).map(|n| Named {
        feature: None,
        tasks: vec![format!("T{n}")],
        held: false,
    })
}

// The meta file beside a transcript, `{}` where it is missing or unreadable.
fn meta_of(transcript: &Path) -> Value {
    let path = transcript.with_extension("meta.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}
