// The runner's own fix-up builder. Where the clone's `lane-dispatch` knob is `runner`, a red batch's owed fix-up (`owed` in
// `lane_batch/src/run/fixup.rs`) is started by the runner itself, as its tier-cycle agent is ([`super`]), so no batch waits for
// the coordinating session to read a line and brief a builder:
//
// - The lane's lint head start is made first (`fixup/head.rs`).
// - The command the `owed` line names (`make builder-brief ... KIND=fixup [CRATE=] REPAIR=r<n>`) is run in the coordinator's
//   tree. It takes a pool tree from the registry and prints the block, whose first line is the marker
//   ([`karo_lane_facts::builder_brief::parse`]).
// - A headless `claude -p` is started in that tree on the block and the task ([`prompt`]). Its environment marker
//   `KARO_LANE_AGENT` (the batch's id) lets the hooks meant for the coordinator pass it, and [`agent::lives`] reads its end by it.
// - Its `owed` line is written moved, the tree beside it ([`FIELD`]), which wakes no one.
//
// The coordinator is woken only where the builder ends with nothing handed in ([`wake`], on the runner's thread of the ends): the
// batch still awaits its fix-up, its ref stands at the `fixup` line's base and the process is gone. The line is then written
// again unmoved, naming the output file and the tree still held. A brief the command refuses (no free tree, an entry no longer
// open) or a start that fails writes the line unmoved at once, for the session to act on.
//
// Before the gate ends: the early `owed` line starts the builder, whatever gate runs, because waiting for the gate's end kept a
// fix-up idle for minutes, where a builder's whole work takes a median of 11 minutes. Its lint head start is made in a tree of
// its own (`early` in `lane_batch/src/run/fixup.rs`, `beside` in `fixup/head.rs`), the gate's later reds reach it as the next
// paragraph says, and the gate's end makes no second head start for it ([`started`]). One line is still held: a head start the
// side tree would take whole starts no builder. Its line, and each wake for reds appended before a start ([`deferred`]), is
// written moved with [`DEFERRED`] and no process; the gate's end, or the poll beside the review (`head::held`), then takes it
// whole or briefs the builder.
//
// After the start: the guards that know a subagent by `agent_id` (the context cap, its band and handoff, the claims split, the
// confinement) know the headless builder by `KARO_LANE_AGENT` and the marker in its first prompt (`karo_lane_facts::context::headless`).
// Reds appended to its repair ride its own line ([`ride`]) and wake no session, since a session cannot message it. A builder at
// work is never stopped for them: its hand-in names them (`hand_in/fixup/later.rs` in the land crate). A lint red the head start
// fixes whole starts no builder at all; the head start's commit is the fix-up.
//
// The prompt is a list of what to mend ([`prompt`]'s `mend`, made by [`mend`]): the `owed` line, then each tier review finding
// the batch has open, its text whole. The builder fixes the small ones in its one commit, a small behavior fix with its test
// among them, and says in its Decisions list why one pass cannot fix any it leaves. The fix-up check reviews both, and only what
// it leaves open is filed, by `make tier-review DO=fixed` (`docs/instructions/builder/fixup.md`).

use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_lane::lane_wake::agent::{LOG, MOVED, PID};
use karo_lane_facts::agent;
use serde_json::{json, Map, Value};

use super::alone::Unstarted;
use super::run::one_path;
use super::{Sent, DISPATCH, WOKE};
use crate::log::{self, BatchState};
use crate::moves;

// The `owed` line's field naming the pool tree the runner's builder works in.
pub const FIELD: &str = "builder";
// The `owed` line's field, true where its builder is the runner's to start at the gate's end.
pub const DEFERRED: &str = "deferred";
// The `owed` line's field naming the pool tree the runner's brief claimed where its builder then failed to start.
pub const CLAIMED: &str = "claimed";
// The environment variable naming the shell the brief's command runs under, `sh` where unset: a test's stand-in.
pub const SHELL: &str = "KARO_LANE_SHELL";

// A builder the runner started: its agent and the pool tree it works in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub sent: Sent,
    pub tree: PathBuf,
    // What it was started at ([`super::effort`]); none where the user's settings decide.
    pub effort: Option<&'static str>,
}

impl Built {
    // The fields its `owed` line carries: the agent's, moved, its tree and its effort.
    #[must_use]
    pub fn fields(&self) -> Map<String, Value> {
        let mut m = self.sent.fields();
        m.insert(FIELD.to_owned(), json!(self.tree.to_string_lossy()));
        m.extend(
            self.effort
                .map(|e| (super::effort::FIELD.to_owned(), json!(e))),
        );
        m
    }
}

// The command the runner starts a builder by: `program` (`claude`) headless on the builder's defined agent
// (`karo_lane_facts::builder_brief::AGENT`, whose file carries `omitClaudeMd: true`, so the builder loads no root CLAUDE.md), its
// permissions those every lane session runs under. [`send_as`] adds [`flags`], which keep the user CLAUDE.md out.
// The prompt is no argument but the program's input (`super::alone::start`).
// PROCESS: AGENT_OMITS_ROOT_CLAUDE_MD.user_file_left_out
#[must_use]
pub fn command(program: &str) -> Vec<String> {
    [
        program,
        "-p",
        "--agent",
        karo_lane_facts::builder_brief::AGENT,
        "--permission-mode",
        "bypassPermissions",
    ]
    .map(str::to_owned)
    .to_vec()
}

// The agents a builder may start: every one that a builder started on 2026-12-26 to 28, 876 starts by 824 builders.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.builder_listed_its_agents
pub const STARTS: [&str; 11] = [
    "builder-step-check",
    "general-purpose",
    "measure-reader",
    "message-check",
    "plan-review",
    "round-arbiter",
    "rule-check",
    "source-applicability",
    "source-reader",
    "spec-fidelity",
    "spec-fidelity-verify",
];
// Claude Code's own agents that no builder starts; its `general-purpose` is of [`STARTS`].
const BUILT_IN: [&str; 5] = ["claude", "Explore", "Plan", "statusline-setup", "web-fetch"];

// The flags of a builder's launch in `tree`: [`super::cache_flags`] without the user's CLAUDE.md, and every agent but [`STARTS`]
// denied, those that `tree` defines and Claude Code's own.
#[must_use]
pub fn flags(home: Option<&str>, tree: &Path) -> Vec<String> {
    let defined = std::fs::read_dir(tree.join(".claude/agents"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| Some(f.file_name().to_str()?.strip_suffix(".md")?.to_owned()));
    let mut unlisted: Vec<String> = defined
        .chain(BUILT_IN.map(str::to_owned))
        .filter(|a| !STARTS.contains(&a.as_str()))
        .collect();
    unlisted.sort();
    super::launch_flags(home, tree, false, &unlisted)
}

// THE BUILDER'S PROMPT: the `block` `make builder-brief` printed, then the task - batch `batch`'s fix-up, repair `repair` - and
// each item of `mend`, one a line.
#[must_use]
pub fn prompt(block: &str, (batch, repair): (&str, &str), mend: &[String]) -> String {
    let items = mend.iter().fold(String::new(), |mut acc, m| {
        let _ = writeln!(acc, "- {}", carried(m));
        acc
    });
    format!(
        "{}\nTHE TASK: batch {batch}'s one fix-up, repair {repair}, started headless by the lane's runner (468 T87): no session reads your final message - your report file is the record, and an end with nothing handed in wakes the coordinator. Mend:\n{items}",
        block.trim_end()
    )
}

// The bytes of a lane line a builder's prompt carries before it is cut ([`carried`]), a GUESS knob: a brief written by hand for a
// repair whose line was some 876 KB, too long for any builder to start on, ran to 3.5 KB whole.
// PROCESS: GUESS
pub const CARRIED: usize = 3_000;

// Line `line` as a builder's prompt carries it: whole up to [`CARRIED`] bytes, else cut at a character's edge there, with how
// many bytes more were cut and where the whole line stands - its `owed` line of the lane's log, which the lane's own writer keeps
// whole.
#[must_use]
pub fn carried(line: &str) -> String {
    if line.len() <= CARRIED {
        return line.to_owned();
    }
    let at = (0..=CARRIED)
        .rev()
        .find(|i| line.is_char_boundary(*i))
        .unwrap_or(0);
    format!(
        "{} ... ({} bytes more cut; the whole line is the `owed` line of the lane's log, `{}/{}`)",
        &line[..at],
        line.len() - at,
        log::DIR,
        log::FILE
    )
}

// What the builder mends: `line`, the `owed` line, then each tier review finding batch `batch` has open as it stands
// (`tier_review::standing`; a finding on a change the batch ejected or holds out owes nothing here), as `review <id> (<class>, on
// <change>): <text>`. The text is given because the block's RED line names a finding by its unit alone, and the headless builder
// has no session to ask. Then each trivial finding an earlier fix-up check folded (`tier_review::fold`), as `folded <id> of
// <batch> ...`; [`owe_with`] marks those as handed to this batch once its builder starts.
#[must_use]
pub fn mend(common: &Path, batch: &str, line: &str) -> Vec<String> {
    mend_folding(common, batch, line).0
}

// [`mend`]'s list and the folds it names, which a started builder is handed (`tier_review::fold::hand`).
fn mend_folding(
    common: &Path,
    batch: &str,
    line: &str,
) -> (
    Vec<String>,
    Vec<karo_gate_reviews::reviews::tier_review::fold::Folded>,
) {
    use karo_gate_reviews::reviews::tier_review::{self, fold, State};
    let mut out = vec![line.to_owned()];
    let log = tier_review::read(common);
    if let State::Red(open) = tier_review::standing(common, batch) {
        // `standing` reads its open findings from these same lines, so each has its line here.
        for (id, class) in open {
            let found = log
                .iter()
                .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id.as_str());
            if let Some(f) = found {
                let on = f["commit"].as_str().unwrap_or_default();
                let text = f["text"].as_str().unwrap_or_default();
                out.push(format!(
                    "review {id} ({}, on {}): {text}",
                    class.word(),
                    on.get(..10).unwrap_or(on)
                ));
            }
        }
    }
    let folds = fold::pending(&log, batch);
    for f in &folds {
        out.push(format!(
            "folded {} of {} ({}, a trivial finding folded here in place of a task, 468 T152): {} - mend it in this commit where it still stands, outside the batch's files too; your Decisions list says why for one you leave",
            f.id, f.batch, f.class, f.text
        ));
    }
    (out, folds)
}

// Runs the brief `brief` (the `owed` line's `make builder-brief` command) under the shell (`env`'s [`SHELL`], else `sh`) in the
// coordinator's tree of `common`, without the variables the lane's `make` never inherits and with the agent's marker `marker` set
// ([`agent::ENV`]). The marker makes `make builder-brief` read the brief as the runner's own: a repair the runner owns passes,
// and one whose tree a hand brief holds is refused. Returns its block and the pool tree the block's marker names; none where it
// refused or printed no marker.
#[must_use]
pub fn brief(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    brief: &str,
    marker: &str,
) -> Option<(String, PathBuf)> {
    brief_as(common, env, brief, Some(marker)).ok()
}

// [`brief`] under the agent's marker `marker`, or under none: the run list's brief is an ordinary one, so with no marker `make
// builder-brief` holds it to the builder count and the memory line as it holds the session's.
//
// # Errors
//
// The brief's own words where it refused or printed no marker (its first line saying `refused`, else its last line), or why it
// did not start.
pub fn brief_as(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    brief: &str,
    marker: Option<&str>,
) -> Result<(String, PathBuf), String> {
    let shell = env(SHELL).unwrap_or_else(|| "sh".to_owned());
    let mut c = Command::new(shell);
    c.arg("-c")
        .arg(brief)
        .current_dir(karo_text::layout::Layout::from_common(common).coordinator())
        .stdin(Stdio::null())
        .process_group(0);
    match marker {
        Some(m) => c.env(agent::ENV, m),
        None => c.env_remove(agent::ENV),
    };
    crate::ask::no_caller_words(&mut c);
    // the brief runs the tools as last built and waits on no build of them: a free tree would stand empty behind one, and the builder
    // itself, started apart, does not inherit this
    c.env("KARO_GATE_STALE_OK", "1");
    let out = karo_gate_core::spawn::output(&mut c).map_err(|e| e.to_string())?;
    let block = String::from_utf8_lossy(&out.stdout).into_owned();
    let said = || {
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        let all = format!("{block}\n{err}");
        let mut lines = all.lines().map(str::trim).filter(|l| !l.is_empty());
        let first = lines.clone().find(|l| l.contains("refused"));
        first
            .or_else(|| lines.next_back())
            .unwrap_or("no output")
            .to_owned()
    };
    match karo_lane_facts::builder_brief::parse(&block) {
        Some(m) if out.status.success() => Ok((block, m.tree)),
        _ => Err(said()),
    }
}

// The dispatch, where the knob is `runner`: the brief `brief_cmd` is run ([`brief`]) and the builder started in its tree on
// [`prompt`] over `mend`, for repair `repair` of batch `batch` in the clone of `common` (`env` names the programs,
// [`super::PROGRAM`] and [`SHELL`]).
//
// # Errors
//
// None where the knob is `session`, the program is refused under a test (`super::program`), no account may start a builder or the
// brief refused. Else the tree the brief claimed and why no builder started there: a live builder already works it, or the start
// failed. The `owed` line is then written unmoved ([`unstarted`]).
pub fn send(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (batch, repair): (&str, &str),
    brief_cmd: &str,
    mend: &[String],
) -> Result<Built, Option<(PathBuf, Unstarted)>> {
    send_as(common, env, batch, brief_cmd, None, |block| {
        prompt(block, (batch, repair), mend)
    })
}

// [`send`] with the agent's environment marker `marker`, `on` the model and effort it runs at where they are not the settings' own, and its prompt made from the brief's block by `prompt`, for the
// correctness tier's repair ([`tier`]) as for the lane's fix-up.
//
// # Errors
//
// [`send`]'s.
pub fn send_as(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    marker: &str,
    brief_cmd: &str,
    on: Option<(&str, &'static str)>,
    prompt: impl FnOnce(&str) -> String,
) -> Result<Built, Option<(PathBuf, Unstarted)>> {
    if !karo_lane::tiers::runner_dispatches(common) {
        return Err(None);
    }
    let program = super::program(env, crate::gate::exe().is_none()).ok_or(None)?;
    // the account is chosen before the brief takes a tree; a refused one leaves the `owed` line unmoved, the session's
    let account = super::account::at_dispatch(common, env).map_err(|_| None)?;
    let (block, tree) = brief(common, env, brief_cmd, marker).ok_or(None)?;
    let mut cmd = command(&program);
    cmd.extend(flags(env("HOME").as_deref(), &tree));
    let effort = on.map_or_else(
        || super::effort::of(common, super::effort::NO_TASK),
        |(_, e)| Some(e),
    );
    cmd.extend(
        effort
            .iter()
            .flat_map(|e| ["--effort".to_owned(), (*e).to_owned()]),
    );
    cmd.extend(
        on.iter()
            .flat_map(|(m, _)| ["--model".to_owned(), (*m).to_owned()]),
    );
    // launched under the pool's turn, refused where a live builder the runner launched works the tree
    match super::alone::start(common, &tree, marker, &cmd, (&prompt(&block), &account)) {
        Ok(sent) => Ok(Built { sent, tree, effort }),
        Err(u) => Err(Some((tree, u))),
    }
}

// The `owed` line `line` of a repair whose builder [`send_as`] did not start in the pool tree `tree` its brief claimed, for
// `what` (`fix-up`, `repair`). Where a live builder works the tree, the line names that builder and nothing is claimed, since a
// brief by the session there would add another. Where the start failed, the line says why and the tree is claimed for the
// session's brief. Returns the line and the claimed tree.
#[must_use]
pub fn unstarted(line: &str, tree: &Path, u: &Unstarted, what: &str) -> (String, Option<String>) {
    match u {
        Unstarted::Worked(w, _) => (
            format!("{line} - the runner's brief took the pool tree {} but started no builder: {w}", tree.display()),
            None,
        ),
        Unstarted::Failed(why) => (
            format!("{line} - the runner's brief claimed the pool tree {} but its builder did not start ({why}): that tree is held for this {what}", tree.display()),
            Some(tree.to_string_lossy().into_owned()),
        ),
    }
}

// Writes the `owed` line of a fix-up: `line` for repair `repair` of batch `batch`. Where the knob says so its builder is started
// by the runner ([`send`]), the line moved and the dispatch logged as a move; else the line stands as it is and wakes the
// session.
//
// # Errors
//
// A line that cannot be written.
pub fn owe(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (batch, repair): (&str, &str),
    brief_cmd: &str,
    line: &str,
) -> Result<Option<Built>, String> {
    let fields = json!({"batch": batch, "line": line, "repair": repair});
    owe_with(common, env, (batch, repair), brief_cmd, fields)
}

// [`owe`] of `fields`, the `owed` line's own (its `line` the first item to mend), kept whole, so a restart's `appended` and
// `root` stay with them.
//
// # Errors
//
// A line that cannot be written.
pub fn owe_with(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (batch, repair): (&str, &str),
    brief_cmd: &str,
    mut fields: Value,
) -> Result<Option<Built>, String> {
    let line = fields["line"].as_str().unwrap_or_default().to_owned();
    // a wind-down starts no fix-up builder: its line is written unmoved, saying so, and kept with its brief so the runner's sweep
    // briefs it once the hold is lifted (`wound.rs`)
    if let Some(why) = karo_lane::lane_hold::winding(common) {
        fields["line"] = json!(format!("{line} - no builder started: {why}; the runner briefs it once make lane-release lifts the hold"));
        fields[wound::WOUND] = json!(brief_cmd);
        fields[wound::LINE] = json!(line);
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // one repair is dispatched by one path: its turn is held until its line is written, and a builder the run list started on it
    // is left alone
    let turn = one_path::turn(common, repair, one_path::WAIT_S);
    if let Some(d) = one_path::at_work(common, &super::proc(), repair) {
        one_path::yielded(&mut fields, &d);
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // the ends' thread and the batch's step may both find this builder ended and restart it: the second, its turn come, rides the
    // builder the first started, as reds appended beside a live one do
    let lives = started(&log::read(common), batch, repair)
        .is_some_and(|l| agent::lives(&super::proc(), l[PID].as_u64().unwrap_or(0), batch));
    if lives && ride(common, (batch, repair), &mut fields) {
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // an account that refuses the start (every key spent, a key account missing its key) is said on the line, unmoved
    if karo_lane::tiers::runner_dispatches(common) {
        if let Err(why) = super::account::at_dispatch(common, env) {
            fields["line"] = json!(format!("{line} - no builder started: {why}"));
            let now = karo_gate_core::record::repo::utc_now();
            log::append(common, &now, "owed", &fields)?;
            return Ok(None);
        }
    }
    let (items, folds) = mend_folding(common, batch, &line);
    // while its brief is under way, the tree it makes ready stays outside the builder count until this fix-up's line is written
    if let Some(t) = &turn {
        t.briefs();
    }
    let sent = send(common, env, (batch, repair), brief_cmd, &items);
    match (&sent, fields.as_object_mut()) {
        (Ok(b), Some(m)) => m.extend(b.fields()),
        // the start failed after the brief claimed its tree: the session's line names the tree it is to brief into
        (Err(Some((tree, u))), Some(m)) => {
            let (said, claimed) = unstarted(&line, tree, u, "fix-up");
            m.insert("line".to_owned(), json!(said));
            if let Some(c) = claimed {
                m.insert(CLAIMED.to_owned(), json!(c));
            }
        }
        _ => {}
    }
    let built = sent.ok();
    let now = karo_gate_core::record::repo::utc_now();
    log::append(common, &now, "owed", &fields)?;
    if let Some(b) = &built {
        let mv = json!({"move": DISPATCH, "batch": batch, "repair": repair, super::silent::BRIEF: brief_cmd, "pid": b.sent.pid, "agent_log": b.sent.log.to_string_lossy(), FIELD: b.tree.to_string_lossy()});
        log::append(common, &now, moves::MOVE, &mv)?;
        // the folds its list named are marked as handed to this batch, so no later fix-up is handed them again
        karo_gate_reviews::reviews::tier_review::fold::hand(common, &now, batch, &folds)?;
    }
    Ok(built)
}

// Whether a wake of batch `batch`'s repair `repair` is the runner's to hold (see "Before the gate ends" in the module's comment):
// the knob is `runner` and the gate's end has not yet written that repair's line ([`ended_for`]). Its line is then written moved,
// [`DEFERRED`], so no session is woken.
#[must_use]
pub fn deferred(common: &Path, (batch, repair): (&str, &str)) -> bool {
    karo_lane::tiers::runner_dispatches(common) && !ended_for(&log::read(common), batch, repair)
}

// Whether `lines` (the lane's log) hold an `owed` line of batch `batch`'s repair `repair` not [`DEFERRED`]: the gate's end has
// written it, whether its builder started or its brief or start failed. To ask only whether a builder started would hold a repair
// whose brief failed deferred for good, and a later red's wake would never be read.
#[must_use]
pub fn ended_for(lines: &[Value], batch: &str, repair: &str) -> bool {
    lines.iter().any(|l| {
        l["event"] == "owed" && l["batch"] == batch && l["repair"] == repair && l[DEFERRED] != true
    })
}

// Batch `batch`'s repair `repair`, its last `owed` line among `lines` where that line is a builder the runner started (moved, its
// [`FIELD`]). Read by [`appended`] and [`ride`], and by the gate's end, which makes no second head start for it.
#[must_use]
pub fn started<'a>(lines: &'a [Value], batch: &str, repair: &str) -> Option<&'a Value> {
    lines
        .iter()
        .rev()
        .find(|l| l["event"] == "owed" && l["batch"] == batch && l["repair"] == repair)
        .filter(|l| l[MOVED] == true && l[FIELD].is_string())
}

// `fields` marked as the runner's to brief at the gate's end ([`DEFERRED`]).
pub fn defer(fields: &mut Value) {
    if let Some(m) = fields.as_object_mut() {
        m.insert(MOVED.to_owned(), json!(true));
        m.insert(DEFERRED.to_owned(), json!(true));
    }
}

// What to do when reds are appended to a repair whose builder the runner has already started ([`appended`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Appended {
    // The repair's last `owed` line is no builder's of the runner's: the line is the session's as it stands.
    Unowned,
    // Its hand-in is in (the batch's ref holds a commit) or under way (a `builder-done` runs under it), or the knob is no longer
    // `runner`: the line rides its own ([`ride`]), no builder stopped.
    Rides,
    // It is at work, no hand-in under it: the line rides its own ([`ride`]), no builder stopped, and its hand-in is refused once
    // for the reds it has not been told of, naming them (`hand_in/fixup/later.rs` in the land crate).
    AtWork,
    // It has ended with nothing handed in: started again on the repair's entry as it now stands, in its own tree ([`owe_with`]).
    Restart,
}

// What becomes of the runner's builder when reds are appended to batch `batch`'s repair `repair` after it started, where the
// repair's last `owed` line is that builder's, the knob is still `runner` and nothing has arrived at the batch's ref. At work, it
// works on. Ended (by `proc`, the `/proc` read), it is started again on the entry as it now stands, in the tree it held, where
// its uncommitted edits are kept.
//
// A builder at work is not stopped, because a batch gets one fix-up commit (`lane_batch/src/run/fixup.rs`) and the builder needs
// only to learn of each red before it, which the hand-in's refusal tells it. A `claude -p` takes no second prompt, so to tell it
// sooner would mean stopping it and starting another, which throws away its work so far and has the next one read the whole brief
// again.
//
// A hand-in in or under way (a `builder-done` under the builder) gives [`Appended::Rides`]: the refusal may come too late, so the
// next attempt finds those reds and handles them by the same rule of one fix-up a batch.
#[must_use]
pub fn appended(common: &Path, proc: &Path, (batch, repair): (&str, &str)) -> Appended {
    let lines = log::read(common);
    let Some(last) = started(&lines, batch, repair) else {
        return Appended::Unowned;
    };
    if !karo_lane::tiers::runner_dispatches(common) || !nothing_arrived(common, &lines, batch) {
        return Appended::Rides;
    }
    let pid = last[PID].as_u64().and_then(|p| u32::try_from(p).ok());
    let Some(pid) = pid.filter(|p| agent::lives(proc, u64::from(*p), batch)) else {
        return Appended::Restart;
    };
    // only the processes under the builder are read: its own command line may carry the block's HAND IN line, `make builder-done`
    // and all, which would make every live builder seem to be handing in
    if handing_in(proc, &descendants(proc, pid)) {
        Appended::Rides
    } else {
        Appended::AtWork
    }
}

// Whether one of `below` (processes in `proc`) runs a hand-in ([`HAND_IN`] on its command line): its builder is never cut.
#[must_use]
pub fn handing_in(proc: &Path, below: &[u32]) -> bool {
    below.iter().any(|p| {
        let cmd = std::fs::read(proc.join(p.to_string()).join("cmdline")).unwrap_or_default();
        cmd.windows(HAND_IN.len()).any(|w| w == HAND_IN.as_bytes())
    })
}

// The `make` one of `below` (processes in `proc`) runs - the outermost, its parent no `make` among them - as its command line
// reads, the program's own path cut to `make`. The fix-up ceiling's line says by it what a live builder is doing.
#[must_use]
pub fn making(proc: &Path, below: &[u32]) -> Option<String> {
    let argv = |p: &u32| -> Vec<String> {
        let cmd = std::fs::read(proc.join(p.to_string()).join("cmdline")).unwrap_or_default();
        cmd.split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect()
    };
    let is_make = |a: &[String]| a.first().is_some_and(|z| Path::new(z).ends_with("make"));
    let makes: Vec<u32> = below
        .iter()
        .copied()
        .filter(|p| is_make(&argv(p)))
        .collect();
    let parent = |p: u32| -> Option<u32> {
        let stat = std::fs::read_to_string(proc.join(p.to_string()).join("stat")).ok()?;
        stat[stat.rfind(')')? + 1..]
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    let outer = makes
        .iter()
        .find(|p| parent(**p).is_none_or(|pp| !makes.contains(&pp)))?;
    let mut words = argv(outer);
    "make".clone_into(&mut words[0]);
    Some(words.join(" "))
}

// The word of a hand-in's command line (`make builder-done`, `karo-gate builder-done`): a builder with a process under it running
// one is not stopped. The builder's own command line is never read for it, since a prompt in it would name the word too.
pub const HAND_IN: &str = "builder-done";

// Every process under `pid` in `proc` (`/proc`), by each one's parent in its `stat`.
#[must_use]
pub fn descendants(proc: &Path, pid: u32) -> Vec<u32> {
    descendants_outside(proc, pid, &|_| false)
}

// The same, but neither a process that is `apart` nor any under it.
#[must_use]
pub fn descendants_outside(proc: &Path, pid: u32, apart: &dyn Fn(u32) -> bool) -> Vec<u32> {
    let parents: Vec<(u32, u32)> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
        .filter_map(|p| {
            let stat = std::fs::read_to_string(proc.join(p.to_string()).join("stat")).ok()?;
            let after = &stat[stat.rfind(')')? + 1..];
            Some((p, after.split_whitespace().nth(1)?.parse().ok()?))
        })
        .collect();
    let mut out = Vec::new();
    let mut todo = vec![pid];
    while let Some(at) = todo.pop() {
        let new: Vec<u32> = parents
            .iter()
            .filter(|(p, pp)| *pp == at && !out.contains(p) && !apart(*p))
            .map(|(p, _)| *p)
            .collect();
        out.extend(&new);
        todo.extend(new);
    }
    out
}

// Sends TERM to `pids`, the first's process group with them (the runner starts each agent leading a group of its own). It is sent
// by `kill(2)` itself: a `kill` program cannot start where the container stands at its process limit, and the builder would run
// on, with nothing said, beside the one restarted in its tree. `karo_os::signal` holds each target to a pid above 1, since a 1
// as a group would reach every process and a 0 the runner's own group.
pub fn stop(pids: &[u32]) {
    signal(&stop_targets(pids), SIGTERM);
}

// What [`stop`] signals: the first pid's group, then each pid.
fn stop_targets(pids: &[u32]) -> Vec<Target> {
    let group = pids.first().map(|f| Target::Group(*f));
    group
        .into_iter()
        .chain(pids.iter().map(|p| Target::Process(*p)))
        .collect()
}

// Sends `sig` to each of `targets` by `kill(2)` through `karo_os::signal`, never by a `kill` program (see [`stop`]) and never to
// pid 0, 1 or one past `i32`, which is refused and said once. The lane's other stops (`runner.rs`'s group, `stream.rs`'s gate)
// send through it too. A target already gone (ESRCH) is ignored, since it is what the signal was for.
pub fn signal(targets: &[Target], sig: i32) {
    #[cfg(test)]
    if super::stand::signalled(targets, sig) {
        return;
    }
    karo_os::signal::send_all(targets, sig);
}

pub use karo_os::signal::{Target, SIGKILL, SIGTERM};

// Reds that ride the line of the runner's builder ([`Appended::Rides`], [`Appended::AtWork`]): `fields`, the appended reds'
// `owed` line, are given the builder fields of the repair's last owed line (moved, its pid, output and tree), so no session is
// woken; true where they are. The builder at work has its hand-in name the reds. With its hand-in in or under way, they are for
// the next attempt to show (a red placed on a change ejects that change). If it ends with nothing handed in after all,
// [`stranded`] finds this line, the last owed, and [`wake`] writes it unmoved, its brief then giving the entry as it stands.
#[must_use]
pub fn ride(common: &Path, (batch, repair): (&str, &str), fields: &mut Value) -> bool {
    let lines = log::read(common);
    let Some(last) = started(&lines, batch, repair) else {
        return false;
    };
    let Some(m) = fields.as_object_mut() else {
        return false;
    };
    for k in [MOVED, PID, LOG, FIELD] {
        if let Some(v) = last.get(k) {
            m.insert(k.to_owned(), v.clone());
        }
    }
    true
}

// Whether batch `id`'s fix-up has nothing at its ref yet: its last `fixup` line's `ref` at that line's `base` (or missing).
fn nothing_arrived(common: &Path, lines: &[Value], id: &str) -> bool {
    let Some(asked) = lines
        .iter()
        .rev()
        .find(|l| l["event"] == "fixup" && l["batch"] == id)
    else {
        return false;
    };
    let name = asked["ref"].as_str().unwrap_or_default();
    let mut ask = Command::new("git");
    ask.arg("-C")
        .arg(common)
        .args(["rev-parse", "--verify", "-q", name]);
    let out = karo_gate_core::spawn::output(&mut ask);
    let tip = out
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    tip.is_empty() || asked["base"].as_str() == Some(tip.as_str())
}

// The `owed` line of each open batch awaiting its fix-up whose builder the runner started (its last `owed` line names a [`FIELD`]
// and is moved), whose process no longer lives ([`agent::lives`], `proc`) and whose ref holds nothing yet.
#[must_use]
pub fn stranded(common: &Path, proc: &Path) -> Vec<Value> {
    started_fixups(common)
        .into_iter()
        .filter(|(b, x)| !agent::lives(proc, x[PID].as_u64().unwrap_or(0), &b.id))
        .filter(|(b, _)| nothing_arrived(common, &b.lines, &b.id))
        .map(|(_, x)| x)
        .collect()
}

// Whether a fix-up builder the runner started still runs (`proc`, by its pid and marker): the coordinator's quiet wait
// (`wake::quiet::alive`) reads it as work under way.
#[must_use]
pub fn running(common: &Path, proc: &Path) -> bool {
    started_fixups(common)
        .iter()
        .any(|(b, x)| agent::lives(proc, x[PID].as_u64().unwrap_or(0), &b.id))
}

// Each open batch awaiting its fix-up whose builder the runner started, with that builder's line: the batch's last `owed` line
// that owes something, moved and naming a [`FIELD`].
fn started_fixups(common: &Path) -> Vec<(log::Batch, Value)> {
    log::batches(&log::read(common))
        .into_iter()
        .filter(|b| b.open() && b.state == BatchState::Fixing)
        .filter_map(|b| {
            let line = b
                .lines
                .iter()
                .rev()
                // a line that owes nothing (`INFO`, such as the fix-up ceiling's of a builder at work) is passed over
                .find(|x| x["event"] == "owed" && x[karo_lane::lane_wake::INFO] != true)
                .filter(|x| x[MOVED] == true && x[FIELD].is_string())
                .cloned()?;
            Some((b, line))
        })
        .collect()
}

// The turn of the repair of stranded line `l` ([`one_path::turn`]), taken without waiting, where `again` - the stranded lines
// read once it is held - still has that line. None where the batch's step or the tier is itself restarting it, or has answered
// the line since it was read.
fn claimed(common: &Path, l: &Value, again: &dyn Fn() -> Vec<Value>) -> Option<one_path::Turn> {
    let turn = one_path::turn(common, l["repair"].as_str().unwrap_or_default(), 0.0)?;
    again().contains(l).then_some(turn)
}

// The wake (see the module's comment): each [`stranded`] line is written again unmoved at `now` under its repair's turn
// ([`claimed`]), and a `woke` move is logged. Returns the log's last line after each.
#[must_use]
pub fn wake(common: &Path, now: &str, proc: &Path) -> Vec<Value> {
    let mut made = Vec::new();
    for l in stranded(common, proc) {
        let Some(_turn) = claimed(common, &l, &|| stranded(common, proc)) else {
            continue;
        };
        // a stranded line is an `owed` event's, an object
        let mut m = l.as_object().cloned().unwrap_or_default();
        let out = m
            .get(LOG)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let tree = m
            .get(FIELD)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        for k in ["utc", "event", MOVED, PID, LOG, FIELD] {
            m.remove(k);
        }
        let said = m.get("line").and_then(Value::as_str).unwrap_or_default();
        let woke = format!(
            "lane: the runner's fix-up builder ended with nothing handed in ({}; its tree {tree} still held) - {said}",
            super::outputs(&out)
        );
        m.insert("line".to_owned(), json!(woke));
        let batch = m.get("batch").cloned().unwrap_or_default();
        let mv = json!({"move": WOKE, "batch": batch, "agent_log": out, FIELD: tree});
        if log::append(common, now, "owed", &Value::Object(m)).is_ok() {
            made.extend(log::written(common, now, moves::MOVE, &mv));
        }
    }
    made
}

pub mod tier;
pub mod wound;

#[cfg(test)]
mod tests;
