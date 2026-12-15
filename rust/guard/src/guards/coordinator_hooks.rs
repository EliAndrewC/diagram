//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! PROCESS: `WHO_MAY_WRITE_WHERE`
//!
//! `coordinator-hooks` (feature 461 T129; the GM 2026-11-28: "anytime you say you'll do something differently, it should be presumed
//! that you cannot \"simply just remember to be correct in the future\" without structural tooling-based enforcement"): THE THIN
//! COORDINATOR, HELD BY A GUARD. That day the coordinating session wrote two spec amendments through ten review rounds itself and
//! carried, merged and hand-landed five changes itself, then promised to hand such work to agents "starting now". Three rules, each
//! on the MAIN session alone:
//!
//! - `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`, `spec`: a write of `specs/<feature>/spec.md` or `specs/<feature>/plan.md` in its clone is refused, naming the ONE dispatch
//!   of the `spec-cycle` agent (`.claude/agents/spec-cycle.md`, 464 T84), which runs `spec-amend` and `spec-fidelity` to FAITHFUL;
//! - `COORDINATOR_ONLY_ORCHESTRATES.code_writes`, `code`: a write of a file under `rust/` or `scripts/` in its clone is refused ("the coordinator's own code changes go to a
//!   builder", plan D13 - stated, unenforced until here), naming `make builder-brief`;
//! - `COORDINATOR_ONLY_ORCHESTRATES.carries`, `carry`: `make carry` run in its clone needs `CARRY_HERE_OK="<reason>"` in the command, as `make land` outside the lane
//!   needs `LAND_HERE_OK` (`rust/gate/crates/land/src/land/route.rs`). WHY here and not in the gate: only a hook's payload says
//!   whether a call is the main session's.
//!
//! WHO IS THE COORDINATOR (`COORDINATOR_ONLY_ORCHESTRATES.main_session_alone`, `COORDINATOR_ONLY_ORCHESTRATES.pool_required`):
//! a payload with no `agent_id` (as `pool_idle_hooks` and `context_cap_hooks` tell a subagent), from no session
//! the lane's runner started (468 T81: its environment marker, `shared::lane_wake::agent`), in a clone
//! that resolves and HAS A BUILDER POOL (`shared::builder_pool`'s registry). In the develop branch layout (feature 463) the clone is
//! the layout resolver's coordinator tree (`<checkout>/.worktrees/coordinator`, `Session`'s answer once the registry names it), its
//! common directory the checkout's `.git` (`common_of`), and the coordinator's own registry entry is no pool. A subagent's every call, a session whose clone does
//! not resolve and a clone with no pool pass: a session with no builders has nobody to hand the work to.
//!
//! WHAT A WRITE IS (`COORDINATOR_ONLY_ORCHESTRATES.git_writes` for git's, its limit the NOT SEEN below): an Edit, Write or `NotebookEdit`'s file, and a Bash command's files as `shared::tree::written` reads them - the
//! event log's own reading of `writes` (a redirect, `sed -i`, `tee`, `cp`, `mv`, a Python program's literals; since 461 T148 a git
//! write's files - `checkout <rev> -- <paths>`, `restore`, `apply`'s patch - a directory it names held where a held file can lie
//! under it, and `stash pop|apply` a write of the clone). And under `COORDINATOR_ONLY_ORCHESTRATES.carries` since 461 T148: `git merge <rev>` and `git cherry-pick
//! <rev>` in the clone are the hand carry `make carry` is (the measurement of 2026-11-29: 37 unescaped merges in one night wrote
//! 431 held paths, `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/results/2026-11-29T17-29-52Z/`). NOT SEEN: what a program writes inside itself - `make`
//! and its recipes (`make task-add`, `make use-feature`), the other git writes (`pull`, `reset`, `revert`, `clean`, a whole-tree
//! `checkout`, a patch on stdin: none wrote a held file in the main session's 506 Bash calls after T148 landed, 461 T203's
//! count of 2026-11-30, so none is read until one does), a formatter (`cargo fmt`), a script run by name, a path only a variable or a computed Python expression names.
//!
//! - `COORDINATOR_ONLY_ORCHESTRATES.other_writes`, `other` (461 T255; the GM 2026-11-30: "I thought this was just supposed to be orchestration and talking to me"): an Edit,
//!   Write or `NotebookEdit` of ANY file of the clone but those the coordinator keeps (`l7r_shared::coordinator`) - a
//!   feature's `tasks.md` and `request.md`, the reviewer notes (`docs/process/reviewer-notes.md`, 479 T01), their coverage ledger
//!   (`docs/process/coverage.jsonl`, 479 T02), its coverage-check rulings (`docs/process/coverage-rulings.jsonl`, 479 T18) and
//!   the review ledger's month files (`docs/records/review-ledger/`, 484 T04) - or its git directory is refused,
//!   naming `make builder-brief` and the tasks that automate the session's hand fixes (that day it wrote
//!   `docs/process/audits/lane-end-carry-tries.md` itself; 3 days' main-session Edit and Write calls in the clone, replayed: 3 docs/process/audits
//!   entries, the Makefile, CLAUDE.md and `.gitignore` newly held, none of the kept files). Since 461 T260 the shell's writes take the
//!   same list (a heredoc or redirect into `docs/process/audits/`, `docs/` or the Makefile passed where the Edit tool was refused), but a
//!   git DISCARD of such a file - the committed text put back - passes (`COORDINATOR_ONLY_ORCHESTRATES.git_discards`, `held_shell`);
//! - `COORDINATOR_ONLY_ORCHESTRATES.log_scripts`, `logs` (`logs.rs`): a Bash script over `.git/l7r-events`, `.git/builder-pool.log` or `.git/l7r-lane` longer than a
//!   one-line read, naming a measurement brief or a `model: sonnet` read agent.
//!
//! - `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`, `unbriefed` (`unbriefed.rs`, 470 T13): an ad-hoc SUBAGENT's Edit, Write or `NotebookEdit` of a file `COORDINATOR_ONLY_ORCHESTRATES.other_writes` holds, where its
//!   dispatch carried no `BUILDER-BRIEF` line - a builder briefed by hand, building in the coordinator's tree.
//!
//! - `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads`, `scratch` (`scratch.rs`, 470 T102): the main session's Read of a file under a Claude scratchpad, re-attached whole after
//!   every compaction, naming its `cat` or `sed -n` through Bash; `SCRATCH_READ_OK="<reason>" true` opens a permit for the Read tool.
//!
//! - `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits`, `doc` (`doc.rs`, 477 T273; the GM 2026-12-09: "we have a LOT of markdown files and other doc files, so being able to tweak
//!   wording in them without a full task seems important"): the main session's SMALL Edit of a `.md` doc that `COORDINATOR_ONLY_ORCHESTRATES.code_writes` or `COORDINATOR_ONLY_ORCHESTRATES.other_writes` holds
//!   passes, told its filing by `make file-staged MSG= FILES=<the doc>` - not a generated file, a pool map's notes, a test fixture or
//!   a changed quotation; a doc it still refuses, and a shell write of one, is told this route first, then a builder's.
//!
//! Scratch (but for `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads`'s Read), a pool tree's files and the kept files match no rule.
//!
//! THE ESCAPES, each a reason of two words or more, each recorded as `coordinator` in the guard log (`make audit`):
//! `COORDINATOR_EDIT_OK="<reason>"` for `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`, `COORDINATOR_ONLY_ORCHESTRATES.code_writes`, `COORDINATOR_ONLY_ORCHESTRATES.other_writes` and `COORDINATOR_ONLY_ORCHESTRATES.log_scripts` - in the Bash command that writes, or, for the Edit and Write tools (which
//! carry no command), in any Bash command first (`COORDINATOR_EDIT_OK="<reason>" true`), which opens a permit of `PERMIT_SECONDS`
//! for the session's edits (`<git common dir>/l7r-coordinator-permit.json`, `COORDINATOR_ONLY_ORCHESTRATES.edit_permit`);
//! `CARRY_HERE_OK="<reason>"` for `COORDINATOR_ONLY_ORCHESTRATES.carries`. Neither covers the other's rules, and a token with no
//! reason opens nothing (`COORDINATOR_ONLY_ORCHESTRATES.escapes_separate`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;
use crate::shared::tree::realpath;

/// The guard.
pub const GUARD: Guard = Guard {
    name: "coordinator-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit|Read",
    decide,
};

const EDIT_TOKEN: &str = "COORDINATOR_EDIT_OK";
const CARRY_TOKEN: &str = "CARRY_HERE_OK";
/// How long a stated reason lets the session's Edit and Write calls through. A GUESS knob (ten minutes, `make phase-read`'s
/// window): long enough for the few edits one reason covers, short enough that the next piece of work states its own.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
const PERMIT_SECONDS: f64 = 600.0;
const PERMIT_FILE: &str = "l7r-coordinator-permit.json";
/// The hand fixes of tooling gaps that tasks automate (461 T255's line): a tasks.md or archive merge is 464 T118/T133, a sync
/// merge 464 T130, a stale done ref 461 T254. The numbers stay here, not in the message (461 T265: message-check BREVITY).
const HAND_FIXES: &str =
    "A tooling gap's hand fix is its task's: a tasks.md or archive merge, a sync merge, a stale done ref.";

/// Which rule holds a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    Spec,
    Code,
    /// `COORDINATOR_ONLY_ORCHESTRATES.other_writes` 461 T255: any other file of the clone an Edit or Write names - but those the coordinator keeps (`kept`).
    Other,
}

impl Rule {
    fn name(self) -> &'static str {
        match self {
            Self::Spec => "spec",
            Self::Code => "code",
            Self::Other => "other",
        }
    }
}

/// The rule that holds `path` in the clone, with the path as the clone names it; None for a file no rule holds or outside it. By
/// whole components: `<clone>-t271` is another tree, `plan-done.md` and `contracts/x.md` are other files.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.code_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) fn held(path: &str, clone: &Path) -> Option<(Rule, String)> {
    let real = realpath(Path::new(path));
    let inside = real.strip_prefix(realpath(clone)).ok()?;
    let parts: Vec<String> = inside
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let rule = match parts.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["specs", _, "spec.md" | "plan.md"] => Rule::Spec,
        // a rolled-over part of the plan, held as plan.md is (477 T329)
        // GUARD_EDIT_OK: 477 T329 fix-up r441 - clippy's extension lint, the same lower-case `.md` asked by the path's extension
        ["specs", _, "plan", name] if Path::new(name).extension().is_some_and(|e| e == "md") => {
            Rule::Spec
        }
        ["rust" | "scripts", _, ..] => Rule::Code,
        _ => return None,
    };
    Some((rule, parts.join("/")))
}

/// Whether the clone's file `parts` is one the coordinator keeps by hand (461 T255): a feature's `tasks.md` and `request.md`, the
/// reviewer notes, their coverage ledger and its rulings, the review ledger (the one list, `l7r_shared::coordinator`, which
/// `make file-staged` commits alone, 462 T626) - and its git directory, the records and reports its make targets write.
// GUARD_EDIT_OK: feature 462 T626 - the kept list moved to the shared library, unchanged, so file-staged reads the same four files
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn kept(parts: &[&str]) -> bool {
    matches!(parts, [".git", ..]) || crate::shared::coordinator::kept(parts)
}

/// The rule that holds `path` for the Edit, Write and `NotebookEdit` tools (461 T255) and the shell (461 T260, `held_shell`): a
/// spec's or code's rule, else any file of the clone the coordinator does not keep.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) fn held_edit(path: &str, clone: &Path) -> Option<(Rule, String)> {
    if let Some(hit) = held(path, clone) {
        return Some(hit);
    }
    let real = realpath(Path::new(path));
    let inside = real.strip_prefix(realpath(clone)).ok()?;
    let parts: Vec<String> = inside
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let named: Vec<&str> = parts.iter().map(String::as_str).collect();
    (!named.is_empty() && !kept(&named)).then(|| (Rule::Other, parts.join("/")))
}

/// The rule that holds a file the shell command `cmd` writes (461 T260: T255's list for the shell as for an edit): a spec's or code's
/// rule, a held directory's, else any file of the clone the coordinator does not keep - but a file the command only DISCARDS (the
/// committed text put back, `shared::tree::written::discards`; `COORDINATOR_ONLY_ORCHESTRATES.git_discards`) under that last rule, which brings no text the session wrote: the
/// replay of the main session's 9,090 Bash calls of 2026-11-12 to 12-01 found its git discards of `docs/records/guard-messages.tsv` and
/// `arbiter.jsonl` such housekeeping after a make target's stray rewrite. A discard of a spec or code file stays refused, as T148
/// made it.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_discards` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn held_shell(cmd: &str, standing: &str, home: &str, clone: &Path) -> Option<(Rule, String)> {
    use crate::shared::tree::written::{discards, written};
    let paths = written(cmd, standing, home);
    if let Some(hit) = paths
        .iter()
        .find_map(|p| held(p, clone).or_else(|| held_under(p, clone)))
    {
        return Some(hit);
    }
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_discards` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.git_discards`: a file only put back passes `other_writes`; the spec and code rules above hold it still
    let put_back = discards(cmd, standing, home);
    paths
        .iter()
        .filter(|p| !put_back.contains(p))
        .find_map(|p| held_edit(p, clone))
}

/// The directory rule that holds `dir` in the clone (461 T148: a git pathspec naming a directory writes the files under it): the
/// clone itself, `rust`, `scripts`, `specs`, a feature's directory or its `plan/` (477 T561: every directory a held file can lie
/// under; deeper ones are `held`'s own `rust/<x>/..` and `scripts/<x>/..`); None for a file or any other directory.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) fn held_under(dir: &str, clone: &Path) -> Option<(Rule, String)> {
    let real = realpath(Path::new(dir));
    if !real.is_dir() {
        return None;
    }
    let inside = real
        .strip_prefix(realpath(clone))
        .ok()?
        .to_string_lossy()
        .into_owned();
    let parts: Vec<&str> = inside.split('/').filter(|p| !p.is_empty()).collect();
    let rule = match parts[..] {
        [] | ["rust" | "scripts"] => Rule::Code,
        // a feature's plan/ directory holds the plan's rolled-over parts, held as plan.md is (477 T561)
        ["specs"] | ["specs", _] | ["specs", _, "plan"] => Rule::Spec,
        _ => return None,
    };
    Some((
        rule,
        if parts.is_empty() {
            ".".to_owned()
        } else {
            parts.join("/")
        },
    ))
}

/// The carry a walk target's command makes, by its name in a message: `make carry`, or (461 T148) `git merge` or `git cherry-pick`
/// of a revision - never their `--abort`, `--continue`, `--quit` or `--skip`, which name none.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.carries` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn carry_of(head: &str) -> Option<&'static str> {
    if crate::shared::make::targets(head).contains("carry") {
        return Some("make carry");
    }
    let (sub, args) = crate::shared::tree::written::git_args(head)?;
    let valued = [
        "-m",
        "-F",
        "-s",
        "-X",
        "--file",
        "--strategy",
        "--strategy-option",
        "--into-name",
        "--cleanup",
    ];
    let (ops, _) = crate::shared::tree::written::git_operands(&args, &valued);
    match sub.as_str() {
        "merge" if !ops.is_empty() => Some("git merge"),
        "cherry-pick" if !ops.is_empty() => Some("git cherry-pick"),
        _ => None,
    }
}

/// The carry the command makes in the clone, if any: each carry of the walk where it runs; one the walk cannot place runs where
/// the call stands.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.carries` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn carries_here(cmd: &str, standing: &str, clone: &Path) -> Option<&'static str> {
    if !["carry", "merge", "cherry-pick"]
        .iter()
        .any(|w| cmd.contains(w))
    {
        return None;
    }
    let home = crate::shared::env::opt("HOME").unwrap_or_default();
    let start = Some(standing).filter(|c| !c.is_empty());
    let walk = crate::shared::tree::walk_judged(cmd, start, "", &home);
    let inside = |dir: &str| realpath(Path::new(dir)).starts_with(realpath(clone));
    let carries: Vec<(&'static str, Option<&str>)> = walk
        .targets
        .iter()
        .filter(|t| !t.redirect)
        .filter_map(|t| carry_of(&t.head).map(|k| (k, t.path.as_deref())))
        .collect();
    carries
        .into_iter()
        .find(|(_, at)| at.map_or_else(|| inside(standing), inside))
        .map(|(kind, _)| kind)
}

/// The time a permit is granted and judged at: `L7R_PERMIT_NOW` (the tests' seam, as `guard_file_hooks`'), else the clock.
fn now(seam: Option<String>) -> f64 {
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    seam.and_then(|n| n.parse().ok()).unwrap_or(clock)
}

/// The git common directory of the coordinator's tree `clone`, by the layout resolver (463 T016, plan D2): `<clone>/.git` today, the
/// checkout's `.git` for the develop branch layout's `<checkout>/.worktrees/coordinator`, whose `.git` is a gitdir FILE. A tree with
/// no `.git` of its own is never resolved upward (463 T004's rule: the walk would reach the mirror's): its `<clone>/.git`, which holds
/// nothing.
// GUARD_EDIT_OK: feature 470 T60 - shared with wake-calls-hooks, unchanged
pub(crate) fn common_of(clone: &Path) -> PathBuf {
    Some(clone)
        .filter(|c| c.join(".git").exists())
        .and_then(crate::shared::layout::common_dir)
        .unwrap_or_else(|| clone.join(".git"))
}

/// The reason of the clone's live permit, or None.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn permit(clone: &Path, at: f64) -> Option<String> {
    let store = common_of(clone).join(PERMIT_FILE);
    let row: Value = serde_json::from_str(&std::fs::read_to_string(store).ok()?).ok()?;
    let age = at - row["at"].as_f64()?;
    (0.0..PERMIT_SECONDS)
        .contains(&age)
        .then(|| field(&row, "reason").to_owned())
}

/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
fn grant(clone: &Path, at: f64, why: &str) {
    let store = common_of(clone).join(PERMIT_FILE);
    let _ = std::fs::write(store, format!("{}\n", json!({"at": at, "reason": why})));
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // a suite names its clone; a session's is the one it resolves to (said eagerly, as pool-idle's)
    let root = crate::shared::env::opt("COORDINATOR_ROOT").map(std::path::PathBuf::from);
    let clone = root.as_deref().or(session.clone_dir());
    judge(
        event,
        session,
        clone,
        now(crate::shared::env::opt("L7R_PERMIT_NOW")),
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "the coordinating session's refusals asked in their fixed order"
)]
pub(crate) fn judge(
    event: &Event,
    session: &Session,
    clone: Option<&Path>,
    at: f64,
) -> Vec<Answer> {
    // a builder or any subagent is not the coordinator, nor is a session the lane's runner started (468 T81: its environment marker,
    // `shared::lane_wake::agent`); of a subagent only `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`, an unbriefed builder's edit of the coordinator's tree, is judged ([`unbriefed`])
    // GUARD_EDIT_OK: feature 468 T81 - adding an operation: a runner-started lane agent passes the thin coordinator's rules
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.main_session_alone` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.main_session_alone`: these two exits, every rule but `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits` passed
    if crate::shared::lane_wake::agent::started() {
        return Vec::new();
    }
    if !field(&event.input, "agent_id").is_empty() {
        return unbriefed::judge(event, session, clone, at);
    }
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.pool_required` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.pool_required`: a session whose tree does not resolve has no pool (the registry's exit below)
    let Some(clone) = clone else {
        return Vec::new();
    };
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let cmd = field(input, "command");
    let standing = field(&event.input, "cwd");
    let file = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    // the cheap screen, before the pool's registry is read: an Edit's file is held by where it lies (461 T255); a shell write of any
    // file may be (461 T260), so the shell's word screen went with it and a command is walked whenever the clone has a pool
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads` 470 T102: a Read is judged only where its file lies under a scratchpad
    let read = event.tool() == "Read";
    let tool = !read && event.tool() != "Bash";
    let edit_hit = Some(file)
        .filter(|f| tool && f.starts_with('/'))
        .and_then(|f| held_edit(f, clone));
    if (tool && edit_hit.is_none()) || (read && !scratch::scratch(file)) {
        return Vec::new();
    }
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.pool_required` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.pool_required`: a clone with no builder pool has no builder to hand the work to; the coordinator's own entry in the registry (463 T016, the
    // develop branch layout's switch, D3) is no builder, while the lane's and the correctness tier's trees count, as they did
    if !crate::shared::builder_pool::read_all(&common_of(clone))
        .iter()
        .any(|t| !t.coordinator())
    {
        return Vec::new();
    }
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire("coordinator", what, &detail, rule, &event.input, session);
    };
    if read {
        return scratch::read(file, input, clone, at, &record);
    }
    if let Some(answers) = scratch::escape(cmd, clone, at, &record) {
        return answers;
    }
    if let Some((rule, rel)) = edit_hit {
        // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
        // `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` 477 T451: an archive in a merge, ahead of the doc pass and the permit
        if let Some(text) = archive_merge::refusal(&rel, clone) {
            record("blocked", &rel, "archive-merge");
            return vec![Answer::Refuse(text)];
        }
        // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
        // `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` 477 T273: a small edit of a .md doc is the session's own, filed by make file-staged
        let doc = (rule != Rule::Spec)
            .then(|| doc::judge(event.tool(), input, &rel, clone))
            .flatten();
        if doc == Some(Ok(())) {
            return vec![Answer::Notice(doc::filed(&rel))];
        }
        // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
        // `COORDINATOR_ONLY_ORCHESTRATES.edit_permit`: the Edit tool's escape is the permit a Bash command opened
        if let Some(why) = permit(clone, at) {
            record("escaped", &format!("{rel}: {why}"), "coordinator-permit");
            return Vec::new();
        }
        record("blocked", &rel, rule.name());
        let text = match doc {
            Some(Err(bar)) => doc::refusal(&rel, &bar, &escape(false)),
            _ => refusal(rule, &rel, false, clone),
        };
        return vec![Answer::Refuse(text)];
    }
    let home = crate::shared::env::opt("HOME").unwrap_or_default();
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` 477 T451: an archive in a merge, ahead of every escape
    let written = crate::shared::tree::written::written(cmd, standing, &home);
    if let Some((rel, text)) = archive_merge::held(&written, clone) {
        record("blocked", &rel, "archive-merge");
        return vec![Answer::Refuse(text)];
    }
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate`: the edit token here and the carry token below, each judged alone
    match escape_or_refuse(cmd, EDIT_TOKEN) {
        Escape::Escaped(why) => {
            // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
            // `COORDINATOR_ONLY_ORCHESTRATES.edit_permit`: the reason opens the permit
            grant(clone, at, &why);
            record("escaped", &why, "coordinator-edit-ok");
        }
        Escape::Refused(text) => {
            record("blocked", cmd, "COORDINATOR_EDIT_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {
            // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
            // `COORDINATOR_ONLY_ORCHESTRATES.git_writes`: a git write's files are among the command's, judged as an Edit's
            let hit = held_shell(cmd, standing, &home, clone);
            if let Some((rule, rel)) = hit {
                record("blocked", &rel, rule.name());
                let doc = (rule != Rule::Spec)
                    .then(|| doc::shell(&rel, clone))
                    .flatten();
                return vec![Answer::Refuse(doc.map_or_else(
                    || refusal(rule, &rel, true, clone),
                    |bar| doc::refusal(&rel, &bar, &escape(true)),
                ))];
            }
            // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.log_scripts` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
            if logs::script(cmd) {
                record("blocked", cmd, "logs");
                return vec![Answer::Refuse(logs::refusal(EDIT_TOKEN))];
            }
        }
    }
    let Some(kind) = carries_here(cmd, standing, clone) else {
        return Vec::new();
    };
    // PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
    // `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate`: a COORDINATOR_EDIT_OK reason or permit passes no carry
    match escape_or_refuse(cmd, CARRY_TOKEN) {
        Escape::Escaped(why) => {
            record("escaped", &why, "carry-here-ok");
            Vec::new()
        }
        Escape::Refused(text) => {
            record("blocked", cmd, "CARRY_HERE_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            record("blocked", cmd, "carry");
            let sync = if kind == "make carry" {
                ""
            } else {
                "; a sync with main is scripts/sync-with-main.sh sync-in"
            };
            vec![Answer::Refuse(format!(
                "BLOCKED: {kind} in the coordinating session's clone ({}). A carry is a builder's hand-in \
                 (make builder-done) or the landing lane's, not the coordinator's{sync}.\n\
                 Only where neither can:  {CARRY_TOKEN}=\"<why, two words or more>\" {kind} ...  (recorded)\n",
                clone.display()
            ))]
        }
    }
}

/// The refusal of a write of `rel` under `rule` in `clone`, the escape as the call can give it: in the command (`shell`), or a
/// permit first. WHAT EACH NAMES, from the replay of 2026-11-28 (461 T129's plan section): the escape line names the REPAIR OF A
/// CARRY'S CONFLICT, since all 10 of that day's plan.md refusals and 2 of its code ones were such repairs after a carry in the
/// clone, for which the agent or a builder is the wrong route - a carry taken with `CARRY_HERE_OK` owes this second reason for
/// its repair (one reason for both was weighed and left: the repairs were shell writes, which no permit covers, so it would need
/// a second permit store); the spec refusal names a first spec and the `## Review history` line as the agent's, the 8 calls of
/// that day the session made by hand, and gives the dispatch the clone, which the agent's file says the dispatch names.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.code_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) fn refusal(rule: Rule, rel: &str, shell: bool, clone: &Path) -> String {
    let escape = escape(shell);
    match rule {
        Rule::Spec => {
            let dir = rel.split('/').nth(1).unwrap_or_default();
            let feature = dir.split('-').next().unwrap_or_default();
            format!(
                "BLOCKED: {rel} - a spec or plan is drafted by an agent, not by the coordinating session: an \
                 amendment, a new feature's first spec and each Review history line.\n\
                 Dispatch it once:  Agent(subagent_type: \"spec-cycle\", run_in_background: true, prompt: \"TREE={} \
                 FEATURE={feature} WHAT=<what to draft> HEADING=<the request.md section it comes from> [TASK=T<n>]\")  - it \
                 returns one line.\n\
                 {escape}\n",
                clone.display()
            )
        }
        Rule::Other => format!(
            "BLOCKED: {rel} - the coordinating session writes only a feature's tasks.md and request.md, the reviewer notes \
             (docs/process/reviewer-notes.md), their coverage ledger (docs/process/coverage.jsonl), its rulings \
             (docs/process/coverage-rulings.jsonl), the review ledger's month files (docs/records/review-ledger/) and a small \
             Edit of a .md doc; any other file goes to a builder.\n\
             Brief one:  make builder-brief T=<task> F=<feature> KIND=fix   (no task yet: make task-add F=<feature> TITLE=\"<title>\")\n\
             {HAND_FIXES}\n\
             {escape}\n"
        ),
        Rule::Code => format!(
            "BLOCKED: {rel} - the coordinating session's own code changes go to a builder.\n\
             Brief one:  make builder-brief T=<task> F=<feature> KIND=fix   (no task yet: make task-add F=<feature> TITLE=\"<title>\")\n\
             {escape}\n"
        ),
    }
}

/// The escape as the call can give it: in the command (`shell`), or a permit first - its case the repair of a carry's conflict
/// (`refusal`'s WHAT EACH NAMES).
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.edit_permit` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) fn escape(shell: bool) -> String {
    let own =
        "truly the coordinator's (the repair of a conflict its own CARRY_HERE_OK carry left is)";
    if shell {
        format!("A write {own}:  {EDIT_TOKEN}=\"<why, two words or more>\" before the command")
    } else {
        format!(
            "An edit {own}: run  {EDIT_TOKEN}=\"<why, two words or more>\" true  then edit within {} minutes",
            PERMIT_SECONDS / 60.0
        )
    }
}

mod archive_merge;
mod doc;
mod logs;
mod scratch;
mod unbriefed;

#[cfg(test)]
mod tests;
