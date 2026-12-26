// PROCESS: `REVIEWED_TREE_FROZEN`
//
// `engine-freeze-hooks`: no engine edit in the tree that a map review of this session reads, while that review is still running. A
// review's verdict is recorded against the engine it reviewed, so an edit under it makes the record NOT-REVIEWABLE and costs a
// whole extra round. There is no escape: wait, or stop the review (`TaskStop`) and acknowledge it. A roll in a clone freezes that
// clone too, because an engine edit has the engine rebuilt under the rolls still to come.
//
// A review reads a review tree of its own, a worktree at a commit, named by a line of its dispatch prompt: `Review tree: <tree>, a
// worktree at <commit>`. An edit elsewhere cannot change it, so the review holds only an edit inside that tree. A review whose
// prompt names no tree (a snapshot taken in the clone), or whose tree is no worktree now, holds every tree.
//
// A review is finished when its `meta.json` has `"finished": true`, when its transcript's last record ended its turn (`stop_reason:
// end_turn`), or when the session acknowledged it. Any other review is live, however old: a slow one looks exactly like a dead one.
// An agent with no readable `meta.json` is not known for a review and is passed over.
//
// `l7r-gate plan engine-edit` says whether the edit is an engine edit, which an edit of a comment alone is too. It is asked only
// once something is live.

use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{json, Value};

use crate::guards::agent_stall_hooks::last_record;
use crate::guards::finished_run_hooks::runs::{owner, realpath, Procs};
use crate::guards::pair_hooks::REVIEW_AGENTS;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::ask_gate;

pub const GUARD: Guard = Guard {
    name: "engine-freeze-hooks",
    events: &["PreToolUse"],
    matcher: "Edit|Write|NotebookEdit",
    decide,
};

// The rolls an engine edit may not land under, by the words `l7r-gate` is asked with, and the kind the refusal names. `make seeds`,
// which `make done` runs, and `make maps` are the Rust gate's rolls. Each command is known from its start to its end, so the time
// between two of its runs is held too: `measure work-budget` and `pool maps` ask the launcher again for each run, which builds the
// engine anew where its sources moved.
const ROLLS: [([&str; 2], &str); 7] = [
    (["hamlet", "--seeds"], "Rust gate"),
    (["pool", "maps"], "Rust gate"),
    (["hamlet", "--cohort"], "cohort"),
    (["hamlet", "--budget"], "work-budget"),
    // every counting run of an engine, the building maps' too (`HAMLET_BIN=l7r-building-maps`)
    (["rust", "hamlet"], "work-budget"),
    (["measure", "work-budget"], "work-budget"),
    (["measure", "work-budget-review"], "work-budget"),
];

// What one decision reads.
pub(crate) struct Ctx {
    pub procs: Procs,
    pub stale: u64,
    pub tree: PathBuf,
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    judge(
        event,
        session,
        &Ctx {
            procs: Procs {
                root: PathBuf::from("/proc"),
                mine: std::process::id(),
            },
            // `l7r_text::env`, where a test sets its own
            stale: l7r_text::env::opt("AGENT_STALE_S")
                .and_then(|v| v.parse().ok())
                .unwrap_or(300),
            tree: std::env::var("L7R_GUARD_TREE")
                .map_or_else(|_| PathBuf::from("/diagram"), l7r_base::kept_tree::files),
        },
    )
}

// The kind of roll a process is, from its `/proc` command line: the launcher (`bash <tree>/scripts/gates/l7r-gate.sh <words>`), the
// program it becomes (`l7r-gate`, `l7r-gate-<area>`, `l7r-rust` for its `rust` words), or the hamlet driver's own (`hamlet <flags>`).
// It is read by the program that runs, never by words found anywhere in the line, so a command that only names a roll is none.
// PROCESS: REVIEWED_TREE_FROZEN.roll_freezes_tree
fn roll_kind(cmdline: &str) -> Option<&'static str> {
    let base = |word: &str| word.rsplit('/').next().unwrap_or(word).to_owned();
    let mut argv = cmdline.split('\0').peekable();
    argv.next_if(|a| base(a) == "bash");
    let program = base(argv.next()?);
    let own = match program.as_str() {
        "hamlet" => Some("hamlet"),
        "l7r-rust" => Some("rust"),
        gate if gate.starts_with("l7r-gate") => None,
        _ => return None,
    };
    let words: Vec<&str> = own.into_iter().chain(argv).take(2).collect();
    ROLLS
        .iter()
        .find(|(asked, _)| words == asked)
        .map(|(_, kind)| *kind)
}

// The gate, cohort and work-budget rolls whose working directory is in the clone.
// PROCESS: REVIEWED_TREE_FROZEN.roll_freezes_tree
pub(crate) fn live_rolls(procs: &Procs, root: &Path) -> Vec<String> {
    let real = realpath(root);
    procs
        .pids()
        .into_iter()
        .filter_map(|p| {
            let kind = roll_kind(&procs.read(p, "cmdline"))?;
            let dir = procs.link(p, "cwd")?;
            (owner(&dir)? == real).then(|| format!("{p} {kind} rolling"))
        })
        .collect()
}

// One unfinished map review: its line, `<id> <type> live|stalled <age>s`, and the tree it reads where its prompt names one.
pub(crate) struct Review {
    pub line: String,
    pub tree: Option<PathBuf>,
}

// The tree a review reads, from the `Review tree: <tree>, a worktree at <commit>` line of its dispatch prompt, the first record of
// its transcript. None where the prompt names none, or where the tree named is no worktree: it has no `.git`, or one that names no
// git directory. A review with None holds every tree.
// PROCESS: REVIEWED_TREE_FROZEN.own_tree_alone
fn review_tree(transcript: &Path) -> Option<PathBuf> {
    let file = std::fs::File::open(transcript).ok()?;
    let first = std::io::BufRead::lines(std::io::BufReader::new(file))
        .next()?
        .ok()?;
    let record: Value = serde_json::from_str(&first).ok()?;
    let prompt = record.get("message")?.get("content")?.as_str()?;
    let tree = PathBuf::from(
        prompt
            .split_once("Review tree: ")?
            .1
            .split_once(", a worktree at ")?
            .0,
    );
    // a worktree in either layout: its own `.git`, a directory, or a file the resolver reads a git common directory from
    let worktree = tree.join(".git").exists() && l7r_text::layout::common_dir(&tree).is_some();
    (tree.is_absolute() && worktree).then_some(tree)
}

// The file beside a session's `subagents` that names, one a line, the agents whose `meta.json` gives a type no map review has. A
// meta's type never changes, so each such meta is read once; a long session has thousands, which would otherwise be read at every
// edit. A review's meta is read every time, since a finished review may be resumed.
const SETTLED: &str = "engine-freeze-settled";

// Every unfinished map-review agent of this session.
// PROCESS: REVIEWED_TREE_FROZEN.review_unfinished
pub(crate) fn live_reviews(subagents: &Path, stale: u64) -> Vec<Review> {
    let mut names: Vec<String> = std::fs::read_dir(subagents)
        .map(|d| {
            d.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let now = SystemTime::now();
    let kept = subagents.join(format!("../{SETTLED}"));
    let known: HashSet<String> = std::fs::read_to_string(&kept)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    let mut settled = String::new();
    let live = names
        .iter()
        .filter_map(|name| {
            let id = name.strip_prefix("agent-")?.strip_suffix(".jsonl")?;
            if known.contains(id) {
                return None;
            }
            let meta: Value = serde_json::from_str(
                &std::fs::read_to_string(subagents.join(format!("agent-{id}.meta.json"))).ok()?,
            )
            .ok()?;
            let kind = meta.get("agentType").and_then(Value::as_str).unwrap_or("");
            if !(kind.is_empty() || REVIEW_AGENTS.contains(&kind)) {
                settled.push_str(id);
                settled.push('\n');
                return None;
            }
            // a review's meta is read every time: a finished one may be resumed
            if kind.is_empty()
                || meta.get("finished") == Some(&Value::Bool(true))
                || subagents.join("../stall-ack").join(id).exists()
            {
                return None;
            }
            let path = subagents.join(name);
            let age = std::fs::metadata(&path)
                .ok()?
                .modified()
                .ok()
                .and_then(|at| now.duration_since(at).ok())
                .map_or(0, |d| d.as_secs());
            let last = last_record(&path).unwrap_or(Value::Null);
            let record = field(&last, "type");
            if record == "assistant"
                && last
                    .get("message")
                    .is_some_and(|m| field(m, "stop_reason") == "end_turn")
            {
                return None;
            }
            Some(Review {
                line: format!(
                    "{id} {kind} {} {age}s",
                    if age >= stale && record == "user" {
                        "stalled"
                    } else {
                        "live"
                    }
                ),
                tree: review_tree(&path),
            })
        })
        .collect();
    if !settled.is_empty() {
        // one append of whole lines: two hooks at once each add theirs, a repeat costs nothing; a failed write only reads them again
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&kept)
            .and_then(|mut f| f.write_all(settled.as_bytes()));
    }
    live
}

// PROCESS: REVIEWED_TREE_FROZEN.stalled_stopped_first
fn refusal(live: &[String], subagents: &str) -> String {
    let all = live.join("\n");
    let mut lines = vec![if all.contains("rolling") {
        "BLOCKED: an engine edit while a Rust gate, cohort or work-budget roll runs in this clone - the engine would be rebuilt under the rolls still to come.".to_owned()
    } else {
        "BLOCKED: an engine edit while a map review is still running - its verdict would come back NOT-REVIEWABLE.".to_owned()
    }];
    lines.extend(live.iter().map(|l| format!("  running: {l}")));
    lines.push("Draft the fix outside the clone (the scratchpad) and make it once every review and roll has returned.".to_owned());
    if all.contains("stalled") {
        lines.push(
            "A stalled review is still running until stopped: TaskStop it, then run exactly:"
                .to_owned(),
        );
        lines.extend(
            live.iter()
                .filter(|l| l.split(' ').nth(2) == Some("stalled"))
                .map(|l| {
                    format!(
                        "  scripts/hooks/agent-stall-hooks.sh ack {subagents} {}",
                        l.split(' ').next().unwrap_or("")
                    )
                }),
        );
    }
    lines.join("\n")
}

// PROCESS: REVIEWED_TREE_FROZEN.engine_edit_waits
pub(crate) fn judge(event: &Event, session: &Session, c: &Ctx) -> Vec<Answer> {
    let tool = event.tool();
    let empty = json!({});
    let input = event.input.get("tool_input").unwrap_or(&empty);
    let path = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    if !path.starts_with('/') || event.input.get("transcript_path").is_none() {
        return Vec::new();
    }
    let existing = Path::new(path)
        .ancestors()
        .skip(1)
        .find(|d| d.is_dir())
        .unwrap_or(Path::new("/"));
    let Some(root) = owner(existing) else {
        return Vec::new();
    };
    let transcript = field(&event.input, "transcript_path");
    let subagents = format!(
        "{}/subagents",
        transcript.strip_suffix(".jsonl").unwrap_or(transcript)
    );
    let mut live = live_rolls(&c.procs, &root);
    if Path::new(transcript)
        .extension()
        .is_some_and(|x| x == "jsonl")
    {
        // a review holds the edit only inside the tree it reads, or anywhere when it names none; settled before the engine-edit
        // question, so an edit no review holds asks nothing
        let here = realpath(Path::new(path));
        live.extend(
            live_reviews(Path::new(&subagents), c.stale)
                .into_iter()
                .filter(|r| {
                    r.tree
                        .as_ref()
                        .is_none_or(|t| here.starts_with(realpath(t)))
                })
                .map(|r| r.line),
        );
    }
    if live.is_empty() {
        return Vec::new();
    }
    let question =
        json!({"root": root.to_string_lossy(), "path": path, "tool": tool, "tool_input": input})
            .to_string();
    let answerer = c.tree.join("scripts/gates/l7r-gate.sh");
    // the shared asker spares the launcher its freshness walk where an earlier call in this hook process already proved the binary
    // fresh
    if !ask_gate(
        Path::new("/"),
        &answerer,
        &["plan", "engine-edit"],
        &question,
    )
    .ok()
    {
        return Vec::new();
    }
    let detail: String = path.chars().take(200).collect();
    log::fire(
        "engine-freeze",
        "blocked",
        &detail,
        "review-running",
        &event.input,
        session,
    );
    vec![Answer::Refuse(refusal(&live, &subagents))]
}

#[cfg(test)]
mod tests;
