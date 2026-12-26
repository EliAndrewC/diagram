// A TURN ENDED ON FILINGS NOT FILED: the coordinating session's Stop is held while its tree holds commits `staging` lacks, or
// uncommitted edits and new files among those it keeps (`l7r_paths::coordinator`), and no filing runs. A filing waits on nothing, yet a session tends to put it
// off, so the block names the `make file-staged` to run; `make stop-pass RULE=unfiled WHY=` (`owed::stop_pass`) passes the hold over
// the lines it named, recorded, and asks again for others. No owed item passes it: a filing waits on nothing, so `make owe` refuses one.
//
// WHAT IS UNFILED: a commit of `HEAD` whose change `staging` lacks (git's patch id, or by content, [`held`], so one replayed onto
// `staging` beside other boxes is filed), merges aside; and a changed or new file `make file-staged` would commit as the
// coordinator's, a new one by its `FILES=` ([`new_files`]). Another file's edit is an agent's draft, which the filing leaves where it stands. A TREE LEFT BEHIND: with none of
// those, a tree whose own commits `staging` holds but whose HEAD lacks `staging`'s tip - a filing that could not move it - is held
// too where uncommitted files stop its checkout (`l7r_paths::behind`), naming them and the `make file-staged FILES=` that files them.
// WHAT PASSES:
// - a commit a filing HELD BACK, whose directory owes its FAITHFUL or its closing: the filing keeps the tree's place in [`KEPT`]
//   (`rust/gate/crates/land_filing/src/file_staged/kept_ref.rs`), so what that ref holds has been through a filing;
// - a FILING RUNNING: a background shell of one of [`FILERS`], or of a script that makes one; a detached make of one standing in the
//   tree; or another process holding the tree's commit lock ([`LOCK`]);
// - what a running AGENT THAT COMMITS THERE ([`AGENTS`]) writes, its own to file at its end ([`Agent::owns`]): its feature's
//   directory, the records and saved measurements, or a verdict-apply's decision directories - never the coordinator's own work beside it.
// The coordinator's tree is the layout's, judged wherever in the repository the session stands as its turn ends (a `cd` switches
// nothing off), in the develop branch layout and while filings go to `staging`.

use std::path::Path;

use l7r_text::regex::Lazy;
use serde_json::Value;

use super::{carried, holds, re, short, Hit, Turn};
use l7r_base::listed;
use l7r_base::make;
use l7r_base::state::field;
use l7r_check_rounds::checks::git_stdout;
use l7r_hooks::protocol::Event;
use l7r_lane_facts::builder_brief::live::prompt;
use l7r_lane_facts::knobs;
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool;
use l7r_paths::behind;
use l7r_paths::coordinator;
use l7r_records::features::spec_dir;
use l7r_text::builder_pool::Base;
use l7r_text::layout::{Layout, Shape};

// The make targets that file the tree onto `staging`.
const FILERS: [&str; 4] = ["file-staged", "task-add", "task-withdraw", "tick"];
// The agents that edit and commit in the coordinator's tree, each filing at its end.
const AGENTS: [&str; 4] = ["spec-cycle", "spec-amend", "tier-cycle", "verdict-apply"];
// The tree's place beside a filing that held a directory back (`land_filing`'s `kept_ref::REF`), and the tree's commit lock
// (`reviews`' `clone_lock::NAME`): written out here because the guard reaches neither crate.
const KEPT: &str = "refs/worktree/l7r-file-staged-kept";
const LOCK: &str = "l7r-clone-commit.lock";

// Whether a listed background task is a shell that files the tree.
fn files(task: &Value) -> bool {
    let command = field(task, "command");
    let run = make::targets(command);
    FILERS.iter().any(|t| run.contains(*t)) || carried::scripted(command, &FILERS)
}

// A running agent that commits in the tree: its kind, and its feature's directory name up to the number's dash (`494-`).
struct Agent {
    kind: &'static str,
    feature: Option<String>,
}

// The feature an agent works: the number its description opens with, else the first its prompt names (`FEATURE=496`, `specs/496-`).
static FEATURE: Lazy = Lazy::new(
    |t| t.contains(char::is_numeric),
    || {
        let (from, to) = (r"(?i)(?:^\s*|\b", r"|\bfeature[ =:]+)(\d{3})\b");
        re(&[from, spec_dir::PATTERN, to].concat())
    },
);

impl Agent {
    // The listed background task `task` as one of [`AGENTS`], none where it is no such agent: its kind, description and prompt
    // read in its entry and beside the session's `transcript`.
    fn of(task: &Value, transcript: &str) -> Option<Self> {
        let at = Path::new(transcript).with_extension("").join("subagents");
        let file = |end: &str| at.join(format!("agent-{}{end}", field(task, "id")));
        let meta = std::fs::read_to_string(file(".meta.json")).unwrap_or_default();
        let meta: Value = serde_json::from_str(&meta).unwrap_or_default();
        let is = |a: &str| field(task, "agent_type") == a || field(&meta, "agentType") == a;
        let kind = AGENTS.into_iter().find(|a| is(a))?;
        let prompt = prompt(&file(".jsonl"));
        let brief = format!("{}\n{prompt}", field(&meta, "description"));
        let found = FEATURE.captures(&brief);
        let number = found.and_then(|c| c.get(1).map(|m| m.as_str().to_owned()));
        let feature = number.map(|n| format!("{n}-"));
        Some(Self { kind, feature })
    }

    // Whether `path` is this agent's own to write and file.
    fn owns(&self, path: &str) -> bool {
        let decision = path.starts_with("docs/process/") && !coordinator::kept_path(path);
        let within = spec_dir::feature_of(path);
        let own = |f: &String| within.is_some_and(|(name, _)| name.starts_with(f));
        self.feature.as_ref().is_some_and(own)
            || l7r_text::logs_dir::holds(path)
            || l7r_text::measurements::unit(path).is_some()
            || (self.kind == "verdict-apply" && decision)
    }
}

// Whether another process holds `tree`'s commit lock; one that cannot be asked is held by none.
fn locked(tree: &Path) -> bool {
    let own = git_stdout(tree, &["rev-parse", "--absolute-git-dir"]);
    let taken = tool::flock_within(&Path::new(&own).join(LOCK), 0.0);
    if let Ok(Some(asked)) = &taken {
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor
        let _ = tool::flock(asked, "-u");
    }
    matches!(taken, Ok(None))
}

// The commits of `tree`'s HEAD whose change `staging` lacks, newest first, those [`KEPT`] holds left out, and those whose every
// path one of `agents` owns.
fn commits(tree: &Path, agents: &[Agent]) -> Vec<String> {
    let kept = git_stdout(tree, &["rev-parse", "--verify", "-q", KEPT]);
    let but = format!("^{kept}");
    let mut args = vec![
        "log",
        "--no-merges",
        "--cherry-pick",
        "--right-only",
        "--name-only",
        "--format=%x00%h %s",
        "refs/heads/staging...HEAD",
    ];
    if !kept.is_empty() {
        args.push(&but);
    }
    let out = git_stdout(tree, &args);
    out.split('\0')
        .filter_map(|one| one.split_once('\n'))
        .filter(|(subject, paths)| {
            let mut each = paths.lines().filter(|p| !p.is_empty());
            let sha = subject.split_whitespace().next().unwrap_or_default();
            !each.all(|p| owned(agents, p)) && !held::held(tree, sha)
        })
        .map(|(subject, _)| format!("  {}", short(subject)))
        .collect()
}

// Whether `path` is one of `agents`' own to write and file.
fn owned(agents: &[Agent], path: &str) -> bool {
    agents.iter().any(|a| a.owns(path))
}

// The tracked files of `tree` changed since its HEAD that the coordinator keeps, but those one of `agents` owns. Git is asked of the
// paths they can stand at alone: over the whole tree it looks at every file, 42,847 on 2026-12-26, 1.4 s where the machine had dropped
// them from its memory, against some 2,700 files here.
fn edits(tree: &Path, agents: &[Agent]) -> Vec<String> {
    let mut args = vec!["diff", "--no-renames", "--name-only", "HEAD", "--"];
    args.extend(coordinator::PATHSPECS);
    let out = git_stdout(tree, &args);
    out.lines()
        .filter(|p| coordinator::kept_path(p) && !owned(agents, p))
        .map(|p| format!("  {p}"))
        .collect()
}

// The files of `tree` git does not track yet that the coordinator keeps, a new task's above all, but those one of `agents` owns: a diff
// names tracked files alone, so [`edits`] never lists one. A file of a feature HEAD does not hold is left out, since it may be the
// draft of a feature still being written, which a filing leaves for the same reason (`land_filing`'s `new_kept`).
fn new_files(tree: &Path, agents: &[Agent]) -> Vec<String> {
    let mut found = l7r_base::untracked::under(tree, &[]);
    found.retain(|p| coordinator::kept_path(p) && !owned(agents, p));
    if found.iter().any(|p| spec_dir::feature_of(p).is_some()) {
        let held = spec_dir::all_at(tree, "HEAD");
        let of_held = |p: &String| held.iter().any(|f| Path::new(p).starts_with(f));
        found.retain(|p| spec_dir::feature_of(p).is_none() || of_held(p));
    }
    found
}

// A tree left behind `staging` (the module's doc): where `staging`'s tip is not under HEAD, HEAD has commits `staging` lacks by
// ancestry, and no filing held a directory back ([`KEPT`]), the line naming the uncommitted files that stop its checkout and the
// command that files them; none where no file stops it (the next filing moves it) or every one is a running agent's own.
fn left_behind(tree: &Path, agents: &[Agent]) -> Option<(String, String)> {
    let staging = "refs/heads/staging";
    let ask = |args: &[&str]| git_stdout(tree, args);
    if !ask(&["rev-parse", "--verify", "-q", KEPT]).is_empty()
        || ask(&["rev-parse", "--verify", "-q", staging]).is_empty()
        || ask(&["rev-list", "--count", &format!("{staging}..HEAD")]) == "0"
        || ask(&["rev-list", "--count", &format!("HEAD..{staging}")]) == "0"
    {
        return None;
    }
    let stopping = behind::stopping(tree, staging);
    if stopping.iter().all(|p| owned(agents, p)) {
        return None;
    }
    let line = format!(
        "  the tree is behind staging and these uncommitted files stop its move onto staging's tip: {}",
        stopping.join(", ")
    );
    Some((line, behind::command(&stopping)))
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed and landing rules).
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let layout = Layout::of(clone)?;
    if layout.shape() != Shape::Layout || knobs::hand_in_base(layout.common()) != Ok(Base::Staged) {
        return None;
    }
    let tree = layout.coordinator();
    let input = &event.input;
    let listed = input.get("background_tasks").and_then(Value::as_array);
    let tasks: Vec<&Value> = listed.into_iter().flatten().collect();
    if tasks.iter().any(|t| files(t)) {
        return None;
    }
    // a filing the session sends runs as a quiet job, which shows no make while it waits its turn or between two of them; asked
    // before any git run, since it is a look at the processes alone
    let proc = carried::proc();
    if l7r_lane::quiet_job::running(layout.common(), &proc) || carried::makes(&proc, &tree, &FILERS)
    {
        return None;
    }
    let transcript = field(input, "transcript_path");
    let each = tasks.iter().filter_map(|t| Agent::of(t, transcript));
    let agents: Vec<Agent> = each.collect();
    let mut open = commits(&tree, &agents);
    let (edits, new) = (edits(&tree, &agents), new_files(&tree, &agents));
    let mut command = if edits.is_empty() && new.is_empty() {
        "make file-staged COMMITTED=1".to_owned()
    } else {
        // a filing takes a new file under `specs/` only where it is named
        let make = if new.is_empty() {
            "make file-staged MSG=\"<subject>\"".to_owned()
        } else {
            behind::command(&new)
        };
        format!("{make} (it commits the files listed, then files every commit)")
    };
    open.extend(edits);
    open.extend(new.iter().map(|p| format!("  {p}")));
    if open.is_empty() {
        if let Some((line, moves)) = left_behind(&tree, &agents) {
            open.push(line);
            command = moves;
        }
    }
    if open.is_empty() || locked(&tree) {
        return None;
    }
    let shown = listed::capped_kept(&open, "  ", layout.common());
    let hit = Hit {
        rule: "unfiled",
        phrase: String::new(),
        line: open.join(";"),
        said: shown.clone(),
    };
    if !holds("unfiled", &[&hit], event, session, clone) {
        return None;
    }
    log::fire("unfiled", "blocked", &hit.line, "unfiled", input, session);
    Some(format!("FILINGS NOT FILED: no filing runs, and the coordinator's tree holds work of yours to file:\n{shown}\nRun it now, without waiting for any check or gate: {command}\nMust it stay? make stop-pass RULE=unfiled WHY=\"<2+ words, under 100 characters>\", nothing of it in the message."))
}

mod held;

#[cfg(test)]
mod tests;
