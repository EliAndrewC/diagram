// A task whose change is wording alone owes no plan review, because it decides nothing new; so the tick checks that its change was wording
// alone.
//
// A task declares it by a Decisions block that holds `**Wording only.** <what is reworded>` and no `**D<n> - ` line (the plan gate's
// `wording_only`). `make tick` refuses it when a commit of the task's changed anything but the specs, a glossary entry or a saved
// measurement. The task's commits are those of its own hand-ins, the pool log's `done` lines naming
// it; where it has none, every commit since its `make task-start`, and only then is a start owed.
//
// A task with a filing checklist is asked the same way: the checklist stands in place of the plan review for work that lands no code (the
// plan gate's `checklist_answered`), so a change to code (`code_among`) refuses its hand-in and its tick.
//
// A task whose section says `**Small change.**` owes none either, and its hand-in and its tick count its code lines ([`small`]).
//
// Any of these that changes our process has its process rule judged alone, and is refused until it is ([`rule::or_rule`]).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::splitlines;
use serde_json::Value;

use crate::re;
use crate::tick::Raise;
use crate::{common_text, git, read_strict};

mod rule;
mod small;

const WORDING: &str = "**Wording only.**";

// What a wording-only task may change, beside a saved measurement ([`wording_free`]): the specs, and a glossary entry (a word's definition,
// which the page check reads).
static FREE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(specs/|map-data/interactive/assets/glossary/(\d+/)?[^/]+\.json$)"));

// The UTC of the task's last `make task-start`, from `task-starts.jsonl`; "" when it has none.
pub fn started(root: &Path, feature: &str, task: &str) -> Raise<Value> {
    let common = common_text(root)?;
    let mut last = Value::from("");
    if common.is_empty() {
        return Ok(last);
    }
    let log = PathBuf::from(common).join("task-starts.jsonl");
    if !log.is_file() {
        return Ok(last);
    }
    // a start and its `make task-unstart` read as no start
    for line in splitlines(&karo_records::features::marks::live_starts(&read_strict(
        &log,
    )?)) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Value::Object(map) = &row else {
            return Err("AttributeError: the row has no attribute 'get'".to_owned());
        };
        if map.get("feature") == Some(&Value::from(feature))
            && map.get("task") == Some(&Value::from(task))
        {
            last = map.get("utc").cloned().unwrap_or_else(|| Value::from(""));
        }
    }
    Ok(last)
}

// The time the task was briefed, which stands as the start of one never started by hand, since no brief names `make task-start`: the UTC of
// the last `brief` line of the pool's log naming `task` of the feature directory `feature`, "" where none names it. A line's `detail` is
// `<feature number> <task>[,<task>...]`.
//
// It is read here, and not written by the handout as a start, because the start log's other readers would take it for a start somebody made
// (`event_log_hooks/filed.rs`'s `pool_task`).
fn briefed(root: &Path, feature: &str, task: &str) -> Raise<Value> {
    let common = PathBuf::from(common_text(root)?);
    let number = feature.split('-').next().unwrap_or_default();
    let names = |line: &Value| {
        let detail = line["detail"].as_str().and_then(|d| d.split_once(' '));
        detail.is_some_and(|(f, ts)| f == number && ts.split(',').any(|t| t == task))
    };
    let last = karo_lane::lane_log::kept::pool_lines(&common, &["\"brief\""])
        .into_iter()
        .rfind(|l| l["event"] == "brief" && names(l));
    Ok(last.map_or_else(|| Value::from(""), |l| l["utc"].clone()))
}

// Whether a start's time is none. It comes from a JSON row, so it may be of any kind, and an empty one of any kind is none.
fn falsy(since: &Value) -> bool {
    match since {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}

// git's output as text.
fn text_of(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

// A measurement saved with a process decision is a record as much as one saved under `specs/`.
fn wording_free(path: &str) -> bool {
    FREE.is_match(path).unwrap_or(false) || karo_text::measurements::unit(path).is_some()
}

// The commits since `since`, the newest first. Merges are skipped, since main's work is not the task's.
fn since_start(root: &Path, since: &str) -> Vec<String> {
    let (_, revs) = git(
        root,
        &[
            "rev-list",
            "--no-merges",
            &format!("--since={since}"),
            "HEAD",
        ],
    );
    karo_text::py_text::split(&text_of(&revs))
        .iter()
        .map(|c| (*c).to_owned())
        .collect()
}

// The commit of each of the task's own hand-ins, in the log's order; none where no line names it. They are the `done` lines of the pool's
// log (`builder-pool.log` of `common`) naming `task` of the feature keyed `key`: its own or its repair's, a line of several tasks, or
// another feature's line naming it `<key>:<task>`.
//
// The commits since the task's start would not do in its place: in a lane batch they hold other tasks' hand-ins too, and the task would be
// refused for those.
fn own_hand_ins(common: &Path, key: &str, task: &str) -> Vec<String> {
    let pool = karo_lane::lane_log::kept::pool_lines(common, &["\"done\""]);
    let me = (key.to_owned(), task.to_owned());
    karo_lane::lane_log::hand_ins(&pool)
        .into_iter()
        .filter(|h| h.owned().contains(&me))
        .map(|h| h.commit)
        .collect()
}

// The files that commit `c` changed. Names are asked unquoted: git quotes one that is not ASCII, such as a glossary entry's, and the quoted
// name starts with no free folder.
fn changed_by(root: &Path, c: &str) -> Vec<String> {
    let (_, names) = git(
        root,
        &[
            "-c",
            "core.quotePath=false",
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            "--root",
            c,
        ],
    );
    let names = text_of(&names);
    let named = splitlines(&names).into_iter().filter(|f| !f.is_empty());
    named.map(str::to_owned).collect()
}

// Why a task that owes no plan review may not tick: one of its commits changed a file it said it would not, or it has no start to read its
// commits from. "" otherwise.
//
// # Errors
// An unreadable start log, or a row of it that is not an object.
pub fn refusal(root: &Path, spec_dir: &Path, task: &str, section: Option<&str>) -> Raise<String> {
    let said = asked(root, spec_dir, task, section, "then tick")?;
    Ok(rule::or_rule(
        said,
        spec_dir,
        task,
        section,
        &[],
        "then tick",
    ))
}

// The tick's check asked at the hand-in, so that the task is refused while its builder still has the tree and not later at its tick:
// [`refusal`] with `changed`, the tree's changed paths, read in place of its commits. They are the whole of the work, so no
// `make task-start` is owed: a task handed in under another's hold (`make builder-done ALSO=`) has neither a start nor a brief.
#[must_use]
pub fn hand_in_refusal(
    root: &Path,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: &[String],
) -> String {
    let then = "then run make builder-done again";
    let said = section
        .and_then(|s| Some((s, Says::of(s)?)))
        .and_then(|(section, says)| {
            if says == Says::Small {
                return small::blocked(spec_dir, task, section, then)
                    .or_else(|| small::tree_over(root, task, then));
            }
            let off = says.beyond(root, "HEAD", None, changed)?;
            Some(says.off(task, off, then))
        });
    rule::or_rule(
        said.unwrap_or_default(),
        spec_dir,
        task,
        section,
        changed,
        then,
    )
}

// What a section that owes no plan review says of its work.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Says {
    Small,
    Wording,
    Checklist,
}

impl Says {
    // What `section` says, or None where it owes a review.
    fn of(section: &str) -> Option<Self> {
        if karo_gate_plan::plan::says_small_change(section) {
            return Some(Self::Small);
        }
        if karo_gate_plan::plan::section_wording_only(section) {
            return Some(Self::Wording);
        }
        karo_gate_plan::plan::checklist_answered(section).then_some(Self::Checklist)
    }

    // The first of `paths` it does not let its work change, the change being that from commit `from` to commit `to` or to the work tree.
    fn beyond<'a>(
        self,
        root: &Path,
        from: &str,
        to: Option<&str>,
        paths: &'a [String],
    ) -> Option<&'a String> {
        if self == Self::Wording {
            paths.iter().find(|p| !wording_free(p))
        } else {
            karo_gate_plan::plan::code_among(root, from, to, paths)
        }
    }

    // It in a refusal's words.
    fn shown(self) -> &'static str {
        match self {
            Self::Small => "section says small change",
            Self::Wording => "section says wording only",
            Self::Checklist => "filing checklist says no code",
        }
    }

    // The refusal of `task` for the changed path `f`, ending on the step `then`.
    fn off(self, task: &str, f: &str, then: &str) -> String {
        if self != Self::Wording {
            return format!("{}, {then}", karo_gate_plan::plan::beside_code(task, f));
        }
        format!("{task}'s section says wording only, but {f} changed in what runs - write its decision (`**D<n> - `) in place of the `{WORDING}` line and `make decide`, {then}")
    }
}

// [`refusal`] before the process rule: what the files the task's commits changed refuse, `then` the step the refusal ends on.
fn asked(
    root: &Path,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    then: &str,
) -> Raise<String> {
    let Some((section, says)) = section.and_then(|s| Some((s, Says::of(s)?))) else {
        return Ok(String::new());
    };
    if says == Says::Small {
        if let Some(held) = small::blocked(spec_dir, task, section, then) {
            return Ok(held);
        }
    }
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    // its own hand-ins' commits where the pool's log names any, else the commits since its start: a task the session built in its own tree
    // has no `done` line
    let key = karo_text::names::key_of(&name);
    let mut revs = own_hand_ins(Path::new(&common_text(root)?), &key, task);
    if revs.is_empty() {
        // the task's own start, else its brief's time
        let mut since = started(root, &name, task)?;
        if falsy(&since) {
            since = briefed(root, &name, task)?;
        }
        if falsy(&since) {
            return Ok(format!("{task}'s {}, but it has no `make task-start` to read its commits from - start it (make task-start F={name} T={task}), {then}", says.shown()));
        }
        revs = since_start(root, &karo_text::pyjson::py_str(&since));
    }
    if says == Says::Small {
        return Ok(small::commits_over(root, task, &revs, then).unwrap_or_default());
    }
    // each commit read against its own parent
    let off = revs.iter().find_map(|c| {
        let files = changed_by(root, c);
        let off = says.beyond(root, &format!("{c}^"), Some(c), &files)?;
        Some(says.off(task, off, then))
    });
    Ok(off.unwrap_or_default())
}

#[cfg(test)]
mod tests;
