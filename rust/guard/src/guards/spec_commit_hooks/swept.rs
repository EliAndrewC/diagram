// `swept` (477 T33): THE MAIN SESSION'S BROAD ADD TAKES NO SPEC AGENT'S UNCOMMITTED EDIT. On 2026-12-07 a `spec-cycle` was
// amending `specs/479-process-idents/spec.md` in the coordinator's tree when the session's 477 T32 filing ran `git add specs/` and
// committed 479's amendment under a 477 subject (6337a91769), so the cycle could not judge the commit as its own. 467 T32 held the
// spec agents' own commits to their paths; nothing held the session's.
//
// HOW AN AGENT'S EDIT IS KNOWN TO STAND UNCOMMITTED: each Edit, Write or `NotebookEdit` of a `spec-cycle`, `spec-amend`,
// `tier-cycle`, `close-out-runner` (485 T56, T133) or `verdict-apply` (485 T132; its payload's `agent_type`), and each file its Bash command writes (`shared::tree::written`), is recorded at the
// call in `<git common dir>/l7r-agent-edits.json` - the file, the agent, its id, the time and the file's blob at `HEAD` then. The
// record holds while `HEAD` still has that blob (no commit has taken the file since: the agent's own commit spends it, as does any
// later commit of the file) and the file still differs from `HEAD`: a record either fails is spent, dropped from the store at the
// guard's next call in its tree (477 T38: an edit thrown away uncommitted, its file matching `HEAD` again, held the session's own
// later change of the same file). Chosen over the coordinator transcript's open Agent calls: an
// agent dispatched in the background returns its launch at once, its end arrives as a later notification, and neither names the
// files it edits, which the refusal must.
//
// WHAT IS HELD: a `git add` or `git commit` the main session (no `agent_id`) runs whose paths - the add's pathspecs (`-A` or `-u`
// with none, the whole tree) as `git status` lists their changed files, the commit's as `super::carried` reads them - take a file
// another agent's record holds. Refused, naming those files and the add (or commit) of the session's own paths alone.
// `SWEEP_OK="<reason>"` in the command escapes (recorded). A subagent's own add or commit passes here (`super::judge` holds the
// spec agents' commits).
// GUARD_EDIT_OK: 477 T33 - adding an operation, the main session's broad add takes no spec agent's uncommitted edit

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

use super::{calls, carried, quoted, Commit};
use crate::protocol::{Answer, Event};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;
use crate::shared::tool::{ask, ask_git_private};
use crate::shared::tree::realpath;

// The agents whose edits are recorded: the two spec agents, the tier review's cycle and a procedure's close-out runner (485 T133),
// each editing in the coordinator's tree, and the close-out's verdict-apply step (485 T132), which edits an ident's directory there.
const WRITERS: [&str; 5] = [
    "spec-cycle",
    "spec-amend",
    "tier-cycle",
    "close-out-runner",
    "verdict-apply",
];
const TOKEN: &str = "SWEEP_OK";
// The record, one entry a file (a later edit replaces it), so it is bounded by the few files the agents edit and kept unpruned.
const RECORD: &str = "l7r-agent-edits.json";

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// The repository `path` lies in: its top and its git common directory, both absolute; None outside any.
fn repo_of(path: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut at = path;
    while !at.is_dir() {
        at = at.parent()?;
    }
    let got = ask(
        at,
        "git",
        &[
            "rev-parse",
            "--path-format=absolute",
            "--show-toplevel",
            "--git-common-dir",
        ],
        "",
    );
    let mut lines = got.out.lines();
    match (got.ok(), lines.next(), lines.next()) {
        (true, Some(top), Some(common)) => Some((realpath(Path::new(top)), PathBuf::from(common))),
        _ => None,
    }
}

// The blob `HEAD` holds for `rel` in `top`, "" where it holds none.
fn head_blob(top: &Path, rel: &str) -> String {
    let at = top.to_string_lossy();
    let said = ask(
        top,
        "git",
        &[
            "-C",
            &at,
            "rev-parse",
            "-q",
            "--verify",
            &format!("HEAD:{rel}"),
        ],
        "",
    );
    if said.ok() {
        said.out.trim().to_owned()
    } else {
        String::new()
    }
}

fn load(common: &Path) -> Map<String, Value> {
    std::fs::read_to_string(common.join(RECORD))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn save(common: &Path, all: &Map<String, Value>) {
    let tmp = common.join(format!("{RECORD}.{}", std::process::id()));
    if std::fs::write(&tmp, Value::Object(all.clone()).to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, common.join(RECORD));
    }
}

// The files the agent's call edits, absolute.
fn edited(event: &Event, base: &str) -> Vec<PathBuf> {
    let ti = event.input.get("tool_input").cloned().unwrap_or(json!({}));
    let named = match event.tool() {
        "Edit" | "Write" => vec![field(&ti, "file_path").to_owned()],
        "NotebookEdit" => vec![field(&ti, "notebook_path").to_owned()],
        "Bash" => {
            let home = crate::shared::env::opt("HOME").unwrap_or_default();
            crate::shared::tree::written::written(field(&ti, "command"), base, &home)
        }
        _ => Vec::new(),
    };
    named
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(|p| realpath(&Path::new(base).join(p)))
        .collect()
}

// The top of the work tree `base` lies in and its git common directory, read from the files alone (no git started): every call
// of the guard asks it, and git is started only where a record of this tree stands.
fn located(base: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut at = realpath(base);
    loop {
        let dot = at.join(".git");
        if dot.is_dir() {
            return Some((at, dot));
        }
        if let Ok(text) = std::fs::read_to_string(&dot) {
            let gitdir = at.join(text.trim().strip_prefix("gitdir:")?.trim());
            let common = std::fs::read_to_string(gitdir.join("commondir"))
                .map_or_else(|_| gitdir.clone(), |c| gitdir.join(c.trim()));
            return Some((at, common));
        }
        at = at.parent()?.to_path_buf();
    }
}

// The blob of `rel`'s working file in `top`, "" where there is none.
fn work_blob(top: &Path, rel: &str) -> String {
    if !top.join(rel).is_file() {
        return String::new();
    }
    let at = top.to_string_lossy();
    ask(top, "git", &["-C", &at, "hash-object", "--", rel], "")
        .out
        .trim()
        .to_owned()
}

// 477 T48: how long a record whose write has not landed (its file still matching `HEAD`) outlives the calls of the guard that
// would spend it. A spec agent's Bash command is recorded before it runs, so every guard call while it ran found the file
// matching `HEAD` and spent the fresh record (the 477 T38 rule), and the write then landed unrecorded, for the session's broad
// add to take (477 T33's failure). 477 T54: since the call's own end settles its record ([`settle`]), this is the backstop alone,
// for a call whose end is never seen (run in, or moved to, the background: its one `PostToolUse` comes at the launch or the
// move). UNRESEARCHED knob: ten minutes, the longest timeout a foreground Bash call takes (600000 ms); a background call may run
// past it.
pub(crate) const GRACE: Duration = Duration::from_secs(600);

// 477 T38: every record of `top`'s files that is spent dropped from the store - `HEAD` no longer holds its blob (a commit took
// the file), or the working file matches `HEAD` (the edit thrown away uncommitted, or undone). Run at every call of the guard,
// so a discard is seen before the session's own next change of the same file makes it differ again. 477 T48, T54: a record
// whose call has not been seen to end (`landed` false: a Bash command's, its file matching `HEAD` when recorded) is left as it
// is inside its [`GRACE`] - its own call's end settles it ([`settle`]); past it, a match spends it and a difference lands it.
// (477 T54: until then the first call finding its file differing marked it landed, so the session's own edit of a file the
// command never wrote was held as the agent's until a commit took it.)
fn spend(top: &Path, common: &Path) {
    let mut all = load(common);
    let prefix = format!("{}/", top.to_string_lossy());
    let t = now();
    let mut spent = Vec::new();
    let mut landed = Vec::new();
    for (k, v) in &all {
        let Some(rel) = k.strip_prefix(&prefix) else {
            continue;
        };
        let head = head_blob(top, rel);
        let matches = work_blob(top, rel) == head;
        let waiting = !v["landed"].as_bool().unwrap_or(true);
        let young = t - v["t"].as_f64().unwrap_or(0.0) < GRACE.as_secs_f64();
        if head != field(v, "blob") || (matches && !(waiting && young)) {
            spent.push(k.clone());
        } else if waiting && !young && !matches {
            landed.push(k.clone());
        }
    }
    if spent.is_empty() && landed.is_empty() {
        return;
    }
    for k in spent {
        all.remove(&k);
    }
    for k in landed {
        all[&k]["landed"] = Value::Bool(true);
    }
    save(common, &all);
}

// The records of the tree `base` lies in, spent where they are (see [`spend`]); no git started where none is stored.
pub(crate) fn spend_at(base: &str) {
    if let Some((top, common)) = located(Path::new(base)) {
        if common.join(RECORD).is_file() {
            spend(&top, &common);
        }
    }
}

// A writer agent's call: each file it edits recorded with the agent and `HEAD`'s blob of it.
pub(crate) fn record(event: &Event, base: &str) {
    let agent = field(&event.input, "agent_type");
    if !WRITERS.contains(&agent) {
        return;
    }
    let id = field(&event.input, "agent_id");
    let t = now();
    for file in edited(event, base) {
        let Some((top, common)) = repo_of(&file) else {
            continue;
        };
        let rel = file
            .strip_prefix(&top)
            .map(|r| r.to_string_lossy().into_owned())
            .unwrap_or_default();
        if rel.is_empty() || rel == ".git" || rel.starts_with(".git/") {
            continue;
        }
        let mut all = load(&common);
        let blob = head_blob(&top, &rel);
        // an Edit, Write or NotebookEdit lands as its call ends; only a Bash command's write, read from it, waits on the command
        let landed = event.tool() != "Bash" || work_blob(&top, &rel) != blob;
        all.insert(
            file.to_string_lossy().into_owned(),
            json!({"agent": agent, "id": id, "call": field(&event.input, "tool_use_id"), "t": t, "blob": blob, "landed": landed}),
        );
        save(&common, &all);
    }
}

// 477 T54: a writer agent's Bash call ended (its `PostToolUse` or `PostToolUseFailure`): each record that call made and still
// waiting is settled by its own end - dropped where its file still matches `HEAD` (the command did not write it), landed
// otherwise. A call run in or moved to the background (`backgroundTaskId` in its response) has not ended: its records wait out
// [`GRACE`]. Chosen over the agent's next call: parallel calls of one agent fire their pre-hooks together (477 T48).
pub(crate) fn settle(event: &Event, base: &str) {
    let call = field(&event.input, "tool_use_id");
    let moved = event
        .input
        .pointer("/tool_response/backgroundTaskId")
        .is_some_and(|b| !b.is_null() && b != "");
    if event.tool() != "Bash"
        || !WRITERS.contains(&field(&event.input, "agent_type"))
        || call.is_empty()
        || moved
    {
        return;
    }
    for file in edited(event, base) {
        let Some((top, common)) = repo_of(&file) else {
            continue;
        };
        let key = file.to_string_lossy().into_owned();
        let mut all = load(&common);
        let Some(v) = all.get(&key) else {
            continue;
        };
        if field(v, "call") != call || v["landed"].as_bool().unwrap_or(true) {
            continue;
        }
        let rel = file
            .strip_prefix(&top)
            .map(|r| r.to_string_lossy().into_owned())
            .unwrap_or_default();
        if work_blob(&top, &rel) == head_blob(&top, &rel) {
            all.remove(&key);
        } else {
            all[&key]["landed"] = Value::Bool(true);
        }
        save(&common, &all);
    }
}

// One file another agent's record holds: its path from the top, the agent and the minutes since its edit.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Held {
    pub(crate) path: String,
    pub(crate) agent: String,
    pub(crate) minutes: u64,
}

// Of `paths` (from the top of `top`), the ones a live record holds.
pub(crate) fn held(top: &Path, common: &Path, paths: &[String]) -> Vec<Held> {
    let all = load(common);
    let t = now();
    paths
        .iter()
        .filter_map(|p| {
            let v = all.get(&*top.join(p).to_string_lossy())?;
            (head_blob(top, p) == field(v, "blob")).then(|| Held {
                path: p.clone(),
                agent: field(v, "agent").to_owned(),
                minutes: Duration::try_from_secs_f64(t - v["t"].as_f64().unwrap_or(t))
                    .map_or(0, |d| d.as_secs() / 60),
            })
        })
        .collect()
}

// The pathspecs of a `git add`, and whether, with none, it takes the whole tree (`-A`, `--all`, `-u`, `--update`).
fn add_specs(args: &[String]) -> Vec<String> {
    let mut specs = Vec::new();
    let mut after = false;
    let mut whole = false;
    for a in args {
        if after || !a.starts_with('-') {
            specs.push(a.clone());
        } else if a == "--" {
            after = true;
        } else if a == "--all"
            || a == "--update"
            || (!a.starts_with("--") && (a.contains('A') || a.contains('u')))
        {
            whole = true;
        }
    }
    if specs.is_empty() && whole {
        specs.push(":/".to_owned());
    }
    specs
}

// The changed files (from the top) a `git add` takes, as `git status` lists them under its pathspecs.
pub(crate) fn taken(c: &Commit) -> Vec<String> {
    let specs = add_specs(&c.args);
    if specs.is_empty() {
        return Vec::new();
    }
    let dir = if Path::new(&c.repo).is_dir() {
        c.repo.as_str()
    } else {
        "."
    };
    let mut query = vec!["status", "--porcelain", "--untracked-files=all", "--"];
    query.extend(specs.iter().map(String::as_str));
    ask_git_private(Path::new(dir), &c.repo, &query)
        .out
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|p| {
            p.rsplit(" -> ")
                .next()
                .unwrap_or(p)
                .trim_matches('"')
                .to_owned()
        })
        .collect()
}

// The main session's `git add` or `git commit` judged against the records.
pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    if !field(&event.input, "agent_id").is_empty() || event.tool() != "Bash" {
        return Vec::new();
    }
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if !cmd.contains("git") || !(cmd.contains("add") || cmd.contains("commit")) {
        return Vec::new();
    }
    let adds = calls(cmd, base, "add").into_iter().map(|c| (true, c));
    let commits = calls(cmd, base, "commit").into_iter().map(|c| (false, c));
    for (is_add, c) in adds.chain(commits) {
        let Some((top, common)) = repo_of(&realpath(Path::new(&c.repo))) else {
            continue;
        };
        let paths = if is_add { taken(&c) } else { carried(&c) };
        let theirs = held(&top, &common, &paths);
        if theirs.is_empty() {
            continue;
        }
        match escape_or_refuse(cmd, TOKEN) {
            Escape::Escaped(why) => {
                log::fire("spec-commit", "escaped", &why, TOKEN, &event.input, session);
                return Vec::new();
            }
            Escape::Refused(text) => return vec![Answer::Refuse(text)],
            Escape::None => {}
        }
        log::fire(
            "spec-commit",
            "blocked",
            "main",
            "another-agent-s-edit",
            &event.input,
            session,
        );
        let own: Vec<String> = paths
            .into_iter()
            .filter(|p| !theirs.iter().any(|h| &h.path == p))
            .collect();
        return vec![Answer::Refuse(refusal(&c, &top, is_add, &theirs, &own))];
    }
    Vec::new()
}

// The refusal: the other agent's files, the add or commit of the session's own paths alone, the escape.
pub(crate) fn refusal(
    c: &Commit,
    top: &Path,
    is_add: bool,
    theirs: &[Held],
    own: &[String],
) -> String {
    let verb = if is_add { "add" } else { "commit" };
    let listed = theirs
        .iter()
        .map(|h| format!("  {}  ({}, {} min ago)", h.path, h.agent, h.minutes))
        .collect::<Vec<_>>()
        .join("\n");
    let top = top.to_string_lossy();
    let alone = if own.is_empty() {
        format!("None of the changed files is yours: drop this git {verb}.\n")
    } else if is_add {
        format!(
            "Add your own paths only:\n  git -C {top} add -- {}\n",
            own.join(" ")
        )
    } else {
        let msg = c.message.clone().unwrap_or_else(|| "<subject>".to_owned());
        format!(
            "Commit your own paths only:\n  git -C {top} commit -m {} -- {}\n",
            quoted(&msg),
            own.join(" ")
        )
    };
    // 477 T53: message-check f8ada95651338c0e - an add stages the edits and the session's commit then carries them; a commit
    // carries them at once
    let what = if is_add {
        "would stage another agent's uncommitted edits, and your commit would then include them"
    } else {
        "would include another agent's uncommitted edits"
    };
    format!(
        "\n\u{1b}[1mBLOCKED: this git {verb} {what}.\u{1b}[0m\n\
{listed}\n\n{alone}\
To {verb} as it stands: {TOKEN}=\"<reason, two words or more>\" in the command.\n"
    )
}

#[cfg(test)]
mod tests;
