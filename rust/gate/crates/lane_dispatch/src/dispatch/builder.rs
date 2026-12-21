// THE RUNNER'S OWN FIX-UP BUILDER (feature 468 T87, T81's rest; the GM named it a priority 2026-12-03): where the clone's
// `lane-dispatch` knob is `runner`, a red batch's owed FIX-UP (the runner's `lane_batch/src/run/fixup.rs`, `owed`) is started by the runner
// itself, as its tier-cycle agent is ([`super`]): the lane's lint head start made first (468 T73, `fixup/head.rs`), then the very
// command the `owed` line names (`make builder-brief ... KIND=fixup [CRATE=] REPAIR=r<n>`) run in the coordinator's tree - which
// takes the pool tree from the registry and prints the block, its first line the marker ([`l7r_lane::builder_brief::parse`]) -
// and a headless `claude -p` started IN THAT TREE on the block and the task ([`prompt`]), the environment marker `L7R_LANE_AGENT`
// (the batch's id) on it, so the coordinator-only hooks pass it (468 T81) and [`agent::lives`] reads its end. Its `owed` line is
// written MOVED, the tree beside it ([`FIELD`]): no wake. WHY: before it the fix-up's builder waited for the coordinating session to
// read the owed line and brief it - the hops that cost batches hours (lane-118's r168, 2026-12-03).
//
// The coordinator is woken ONLY WHERE THE BUILDER ENDS WITH NOTHING HANDED IN ([`wake`], on the runner's thread of the ends): the batch still
// awaits its fix-up, its ref at the `fixup` line's base, the process gone - the line written again unmoved, its first words naming
// the output file and the tree still held. A brief the command refuses (no free tree, an entry no longer open) or a start that
// fails writes the line unmoved at once, the session's as before the knob.
//
// BEFORE THE GATE ENDS (468 T18's early fix-up; T227): the early `owed` line STARTS THE BUILDER, whatever gate runs - its lint head
// start made first in a tree of its own (`lane_batch/src/run/fixup.rs`, `early`; `fixup/head.rs`, `beside`), and the gate's later reds
// reaching it as AFTER THE START says; the gate's end makes no second head start for it ([`started`]). WHY: over the 27 runner
// fix-ups of 2026-12-05 the wait from the `fixup` line to the builder's launch held 66.1 of 426.6 minutes (median 1.7; the lint
// and coverage batches' median 3.8, 40.3 minutes), while the builder's own median was 11.0 (468 T220,
// `docs/records/measurements/2026-12-05/468-t220-fixup-time/results.md`). Until T227 only a gate beside the owed review (468 T206) started
// it there and every other gate held it for its end, one brief with every red: that cost is the restart's now. ONE LINE IS STILL
// HELD: a head start the side tree would take whole (468 T93, T207) starts no builder, and its line and each wake for reds
// appended before a start ([`deferred`]) are written moved with [`DEFERRED`] and no process - the gate's end (an attempt's, in the
// lane's tree) or the poll beside the review (`head::held`) takes it whole or briefs the builder.
//
// AFTER THE START (468 T92): the guards keyed on `agent_id` (the context cap, its band and handoff, the claims split, the
// confinement) know the headless builder by `L7R_LANE_AGENT` and the marker in its first prompt (`l7r_lane::context::headless`);
// reds appended to its repair after it started ride its own line ([`ride`]) and wake no session, which cannot message it. A
// builder at work is never stopped for them (468 T228): its hand-in names them (the land crate's `hand_in/fixup/later.rs`).
// A lint red the head start fixes whole starts no builder at all: its commit is the fix-up's (468 T93, `fixup/head.rs`).
//
// THE PROMPT IS A LIST OF WHAT TO MEND ([`prompt`]'s `mend`, made by [`mend`]): the `owed` line, then each tier review finding the
// batch has open, its text whole (468 T91) - the builder fixes the small ones in its one commit, a small behavior fix with its test
// among them, and says in its Decisions list why one pass cannot fix any it leaves; the fix-up check reviews both, and only what
// it leaves open is filed, by `make tier-review DO=fixed` (`scripts/container/builder/fixup.md`).

use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_lane::lane_wake::agent::{self, LOG, MOVED, PID};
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
// The `owed` line's field naming the pool tree the runner's brief claimed where its builder then failed to start (f168).
pub const CLAIMED: &str = "claimed";
// The environment variable naming the shell the brief's command runs under, `sh` where unset: a test's stand-in.
pub const SHELL: &str = "L7R_LANE_SHELL";

// A builder the runner started: its agent and the pool tree it works in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub sent: Sent,
    pub tree: PathBuf,
}

impl Built {
    // The fields its `owed` line carries: the agent's, moved, and its tree.
    #[must_use]
    pub fn fields(&self) -> Map<String, Value> {
        let mut m = self.sent.fields();
        m.insert(FIELD.to_owned(), json!(self.tree.to_string_lossy()));
        m
    }
}

// The command the runner starts a builder by: `program` (`claude`) headless on the builder's defined agent
// (`l7r_lane::builder_brief::AGENT`, 470 T103: its file carries `omitClaudeMd: true`, so the builder loads no root CLAUDE.md),
// its permissions those every lane session runs under; [`send_as`] adds [`super::cache_flags`] (470 T109), the user CLAUDE.md
// excluded but not appended (470 T115). Its prompt is no argument but its input (`super::alone::start`, 477 T586).
#[must_use]
pub fn command(program: &str) -> Vec<String> {
    [
        program,
        "-p",
        "--agent",
        l7r_lane::builder_brief::AGENT,
        "--permission-mode",
        "bypassPermissions",
    ]
    .map(str::to_owned)
    .to_vec()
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

// The bytes of a lane line a builder's prompt carries before it is cut ([`carried`]), a GUESS knob: a hand brief of r554, the
// repair whose 876,457-byte line no builder could start on, ran to 3.5 KB whole.
// PROCESS: GUESS
pub const CARRIED: usize = 3_000;

// Line `line` as a builder's prompt carries it (477 T586): whole up to [`CARRIED`] bytes, else cut at a character's edge there,
// with how many bytes more were cut and where the whole line stands - its `owed` line of the lane's log, which the lane's own
// writer keeps whole.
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

// WHAT THE BUILDER MENDS (468 T91; the GM 2026-12-03: "if we discover simple things which need to be fixed, like linting or some
// minor comment tweak or something at the develop -> main stage, why can't the tooling spawn an agent to do it without filing a
// task?"): `line`, the `owed` line, then each tier review finding batch `batch` has open as it stands (`tier_review::standing`: one
// on a change the batch ejected or holds out answers nothing here) - `review <id> (<class>, on <change>): <text>`. WHY the text:
// the block's RED line names a finding by its unit alone (`review f2 edge`), and the headless builder has no session to ask.
// Then each trivial finding an earlier fix-up check FOLDED (468 T152, `tier_review::fold`) - `folded <id> of <batch> ...` - which
// [`owe_with`] hands to this batch once its builder starts.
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
    Vec<l7r_gate_reviews::reviews::tier_review::fold::Folded>,
) {
    use l7r_gate_reviews::reviews::tier_review::{self, fold, State};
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

// THE BRIEF: `brief` (the `owed` line's `make builder-brief` command) run under the shell (`env`'s [`SHELL`], else `sh`) in the
// coordinator's tree of `common`, with what the lane's `make` never inherits removed and the agent's marker `marker` set
// ([`agent::ENV`], 468 T153: so `make builder-brief` reads the brief as the runner's own - a repair the runner owns passes, one
// whose tree a hand brief holds is refused); its block and the pool tree its marker names, none where it refused or printed no
// marker.
#[must_use]
pub fn brief(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    brief: &str,
    marker: &str,
) -> Option<(String, PathBuf)> {
    brief_as(common, env, brief, Some(marker)).ok()
}

// [`brief`] under the agent's marker `marker`, or none (477 T416: the run list's brief is an ordinary one, so `make builder-brief`
// holds it to the count and the memory line as it holds the session's, `env.lane_agent` unset): its block and tree, or what
// it printed where it refused or printed no marker.
//
// # Errors
//
// The brief's own words (its last line of output or error), where it refused, printed no marker or did not start.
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
        .current_dir(l7r_base::layout::Layout::from_common(common).coordinator())
        .stdin(Stdio::null())
        .process_group(0);
    match marker {
        Some(m) => c.env(agent::ENV, m),
        None => c.env_remove(agent::ENV),
    };
    for k in crate::ask::STRIPPED {
        c.env_remove(k);
    }
    let out = l7r_gate_core::spawn::output(&mut c).map_err(|e| e.to_string())?;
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
    match l7r_lane::builder_brief::parse(&block) {
        Some(m) if out.status.success() => Ok((block, m.tree)),
        _ => Err(said()),
    }
}

// THE DISPATCH, where the knob is `runner`: the brief `brief` run ([`brief`]) and the builder started in its tree on [`prompt`]
// over `mend`, for repair `repair` of batch `batch` in the clone of `common` (`env` names the programs, [`super::PROGRAM`] and [`SHELL`]).
//
// # Errors
//
// None where the knob is `session`, the program is refused under a test (`super::program`, 468 T158) or the brief refused; the
// tree the brief claimed and why no builder started there (468 T87, f168; 477 T556: a live builder already works it) - the
// `owed` line is then written unmoved ([`unstarted`]).
pub fn send(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (batch, repair): (&str, &str),
    brief_cmd: &str,
    mend: &[String],
) -> Result<Built, Option<(PathBuf, Unstarted)>> {
    send_as(common, env, batch, brief_cmd, |block| {
        prompt(block, (batch, repair), mend)
    })
}

// [`send`] with the agent's environment marker `marker` and its prompt made from the brief's block by `prompt` - the correctness
// tier's repair ([`tier`], 468 T98) as the lane's fix-up.
//
// # Errors
//
// [`send`]'s.
pub fn send_as(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    marker: &str,
    brief_cmd: &str,
    prompt: impl FnOnce(&str) -> String,
) -> Result<Built, Option<(PathBuf, Unstarted)>> {
    if !l7r_lane::tiers::runner_dispatches(common) {
        return Err(None);
    }
    let program = super::program(env, crate::gate::exe().is_none()).ok_or(None)?;
    // 499 T26: the account chosen before the brief takes a tree; a refused one leaves the `owed` line unmoved, the session's
    let account = super::account::at_dispatch(common, env).map_err(|_| None)?;
    let (block, tree) = brief(common, env, brief_cmd, marker).ok_or(None)?;
    let mut cmd = command(&program);
    cmd.extend(super::cache_flags(env("HOME").as_deref(), &tree, false));
    // 477 T556: launched under the pool's turn, refused where a live builder the runner launched works the tree
    match super::alone::start(common, &tree, marker, &cmd, (&prompt(&block), &account)) {
        Ok(sent) => Ok(Built { sent, tree }),
        Err(u) => Err(Some((tree, u))),
    }
}

// The `owed` line `line` of a repair whose builder [`send_as`] did not start in the pool tree `tree` its brief claimed, for
// `what` (`fix-up`, `repair`): a tree a live builder works named with it, nothing claimed (477 T556: the session's brief there
// would be a third); a failed start's tree claimed for the session's brief (f168), its words said. The line and the claimed tree.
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

// THE OWED LINE OF A FIX-UP, WRITTEN: `line` for repair `repair` of batch `batch`, its builder started by the runner where the knob
// says so ([`send`], the line moved and the dispatch logged as a move), else the line as it stood, the session's wake.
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

// [`owe`] of `fields`, the `owed` line's own (its `line` the first item to mend), kept whole: a restart's `appended` and `root`
// with them (468 T100).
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
    // 477 T751 (`wound.rs`): a wind-down starts no fix-up builder - its line written unmoved, saying so, and kept with its brief so
    // the runner's sweep briefs it once the hold is lifted
    if let Some(why) = l7r_lane::lane_hold::winding(common) {
        fields["line"] = json!(format!("{line} - no builder started: {why}; the runner briefs it once make lane-release lifts the hold"));
        fields[wound::WOUND] = json!(brief_cmd);
        fields[wound::LINE] = json!(line);
        let now = l7r_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // 489 T60: one repair, one path - its turn held to its line, and a builder the run list started on it left alone
    let turn = one_path::turn(common, repair, one_path::WAIT_S);
    if let Some(d) = one_path::at_work(common, Path::new("/proc"), repair) {
        one_path::yielded(&mut fields, &d);
        let now = l7r_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // 494 T90: the ends' thread and the batch's step may both find this builder ended and restart it: the second, its turn come,
    // rides the builder the first started, as reds appended beside a live one do
    let lives = started(&log::read(common), batch, repair)
        .is_some_and(|l| agent::lives(Path::new("/proc"), l[PID].as_u64().unwrap_or(0), batch));
    if lives && ride(common, (batch, repair), &mut fields) {
        let now = l7r_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &fields)?;
        return Ok(None);
    }
    // 499 T26: an account that refuses the start (every key spent, a key account missing its key) said on the line, unmoved
    if l7r_lane::tiers::runner_dispatches(common) {
        if let Err(why) = super::account::at_dispatch(common, env) {
            fields["line"] = json!(format!("{line} - no builder started: {why}"));
            let now = l7r_gate_core::record::repo::utc_now();
            log::append(common, &now, "owed", &fields)?;
            return Ok(None);
        }
    }
    let (items, folds) = mend_folding(common, batch, &line);
    // 497 T08: its brief under way, the tree it makes ready outside the builder count until this fix-up's line is written
    if let Some(t) = &turn {
        t.briefs();
    }
    let sent = send(common, env, (batch, repair), brief_cmd, &items);
    match (&sent, fields.as_object_mut()) {
        (Ok(b), Some(m)) => m.extend(b.fields()),
        // the start failed after the brief claimed its tree (f168): the session's line names the tree it is to brief into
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
    let now = l7r_gate_core::record::repo::utc_now();
    log::append(common, &now, "owed", &fields)?;
    if let Some(b) = &built {
        let mv = json!({"move": DISPATCH, "batch": batch, "repair": repair, super::silent::BRIEF: brief_cmd, "pid": b.sent.pid, "agent_log": b.sent.log.to_string_lossy(), FIELD: b.tree.to_string_lossy()});
        log::append(common, &now, moves::MOVE, &mv)?;
        // the folds its list named handed to this batch (468 T152): no later fix-up is handed them again
        l7r_gate_reviews::reviews::tier_review::fold::hand(common, &now, batch, &folds)?;
    }
    Ok(built)
}

// Whether a wake of batch `batch`'s repair `repair` is the runner's to hold (the module's doc, BEFORE THE GATE ENDS): the knob is
// `runner` and the gate's end has not yet written that repair's line ([`ended_for`]) - its line then written moved, [`DEFERRED`],
// so no session is woken.
#[must_use]
pub fn deferred(common: &Path, (batch, repair): (&str, &str)) -> bool {
    l7r_lane::tiers::runner_dispatches(common) && !ended_for(&log::read(common), batch, repair)
}

// Whether `lines` (the lane's log) hold an `owed` line of batch `batch`'s repair `repair` not [`DEFERRED`]: the gate's end has
// written it, whether its builder started or its brief or start failed (468 T87, f169: "no builder started yet" alone held a
// repair whose brief failed deferred for good, so a later red's wake was never read).
#[must_use]
pub fn ended_for(lines: &[Value], batch: &str, repair: &str) -> bool {
    lines.iter().any(|l| {
        l["event"] == "owed" && l["batch"] == batch && l["repair"] == repair && l[DEFERRED] != true
    })
}

// Batch `batch`'s repair `repair`, its last `owed` line among `lines` where that line is a builder the runner started (moved, its
// [`FIELD`]): what [`appended`] and [`ride`] read, and the gate's end, which makes no second head start for it (468 T227).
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

// THE RUNNER'S BUILDER, WHEN REDS ARE APPENDED TO ITS REPAIR AFTER IT STARTED (468 T92, T100): what the appended reds' wake does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Appended {
    // The repair's last `owed` line is no builder's of the runner's: the line is the session's as it stands.
    Unowned,
    // Its hand-in is in (the batch's ref holds a commit) or under way (a `builder-done` runs under it), or the knob is no longer
    // `runner`: the line rides its own ([`ride`]), no builder stopped.
    Rides,
    // It is at work, no hand-in under it: the line rides its own ([`ride`]), no builder stopped, and its hand-in names the reds -
    // refused until it mends them (468 T228; the land crate's `hand_in/fixup/later.rs`, 468 T28).
    AtWork,
    // It has ended with nothing handed in: started again on the repair's entry as it now stands, in its own tree ([`owe_with`]).
    Restart,
}

// WHAT BECOMES OF THE RUNNER'S BUILDER when reds are appended to batch `batch`'s repair `repair` after it started, where its last
// `owed` line is that builder's (moved, its [`FIELD`]), the knob still `runner` and nothing has arrived at the batch's ref: AT
// WORK, it works on and its hand-in names the reds (468 T228); ENDED (`proc`, the `/proc` read), it is started again on the
// entry as it now stands, in the tree it held, its uncommitted edits kept there (468 T100, tier review finding f171 of
// lane-123). WHY no stop: ONE FIX-UP A BATCH (`lane_batch/src/run/fixup.rs`) needs only that the builder learn of each red before its
// commit, and the hand-in's refusal tells it (the land crate's `hand_in/fixup/later.rs`, 468 T28); 468 T100 told it by stopping
// it and starting another (a `claude -p` takes no second prompt), which on 2026-12-05 stopped 6 builders (r236, r241, r255,
// r256 twice, r258), 10.5 builder minutes thrown away and each successor reading its brief again (468 T220,
// `docs/records/measurements/2026-12-05/468-t220-fixup-time/results.md`). A hand-in under way (a `builder-done` under it) or in reads
// [`Appended::Rides`]: the refusal may come too late, so the next attempt reads its reds by ONE FIX-UP A BATCH's rules.
#[must_use]
pub fn appended(common: &Path, proc: &Path, (batch, repair): (&str, &str)) -> Appended {
    let lines = log::read(common);
    let Some(last) = started(&lines, batch, repair) else {
        return Appended::Unowned;
    };
    if !l7r_lane::tiers::runner_dispatches(common) || !nothing_arrived(common, &lines, batch) {
        return Appended::Rides;
    }
    let pid = last[PID].as_u64().and_then(|p| u32::try_from(p).ok());
    let Some(pid) = pid.filter(|p| agent::lives(proc, u64::from(*p), batch)) else {
        return Appended::Restart;
    };
    // only the processes under the builder: its own `claude -p <prompt>` carries the block's HAND IN line, `make builder-done`
    // and all, so read with it every live builder seemed to be handing in (tier review finding f177 of lane-125)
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
// reads, the program's own path cut to `make` (468 T261: the fix-up ceiling's line names what a live builder is doing).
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

// The word of a hand-in's command line (`make builder-done`, `l7r-gate builder-done`): a builder with a process under it running
// it is not stopped (the builder's own command line, its prompt, names it too, so it is never read for it).
pub const HAND_IN: &str = "builder-done";

// Every process under `pid` in `proc` (`/proc`), by each one's parent in its `stat`.
#[must_use]
pub fn descendants(proc: &Path, pid: u32) -> Vec<u32> {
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
            .filter(|(p, pp)| *pp == at && !out.contains(p))
            .map(|(p, _)| *p)
            .collect();
        out.extend(&new);
        todo.extend(new);
    }
    out
}

// `pids` sent TERM, the first's process group with them (the runner starts each agent leading a group of its own), by `kill(2)`
// itself, no process started. WHY (468 T188): the `kill` program it started before failed to start where the container stood at its
// process limit (`pids.max` 2,048, reached 587 times by 2026-12-05) - three starts in 150 ms, then nothing sent and nothing said -
// so the builder at work ran on beside the one restarted in its tree (`lane_snapshot::run::tests::stream`'s restart test red at its
// 5 s wait for the old builder's end, in a whole-crate run beside other builds). Each target is held by `l7r_base::signal` to a
// pid above 1 (468 T190: a 1 first in the list was kill(-1), every process; a 0 the runner's own group).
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

// Each of `targets` sent `sig` by `kill(2)` through `l7r_base::signal`, never a `kill` program, which cannot start at the
// container's process limit (468 T188, [`stop`]), and never to pid 0, 1 or one past `i32` (468 T190: refused and said once); the
// lane's other stops (`runner.rs`'s group, `stream.rs`'s gate) send through it too. A target gone reads ESRCH, ignored as the
// program's failure was.
pub fn signal(targets: &[Target], sig: i32) {
    l7r_base::signal::send_all(targets, sig);
}

pub use l7r_base::signal::{Target, SIGKILL, SIGTERM};

// REDS THAT RIDE THE RUNNER'S BUILDER'S LINE ([`Appended::Rides`], [`Appended::AtWork`]): `fields` - the appended reds' `owed`
// line - carry the repair's last owed line's builder fields (moved, its pid, output and tree), so no session is woken; true
// where they do. At work, its hand-in names the reds (468 T228); its hand-in in or under way, they are the next attempt's to
// show, read by ONE FIX-UP A BATCH's rules (a placed red ejects its change); if it ends with nothing handed in after all, [`stranded`] finds THIS line, the last owed, and [`wake`] says it unmoved,
// its brief the entry as it now stands.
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
    let out = Command::new("git")
        .arg("-C")
        .arg(common)
        .args(["rev-parse", "--verify", "-q", name])
        .output();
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

// Whether a fix-up builder the runner started still runs (`proc`, by its pid and marker): the repair a quiet wait reads as work
// under way (477 T486, `wake::quiet::alive`).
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
                // a line that owes nothing (`INFO`, the fix-up ceiling's builder at work, 468 T261) is passed over
                .find(|x| x["event"] == "owed" && x[l7r_lane::lane_wake::INFO] != true)
                .filter(|x| x[MOVED] == true && x[FIELD].is_string())
                .cloned()?;
            Some((b, line))
        })
        .collect()
}

// The turn of the repair of stranded line `l` ([`one_path::turn`]), taken without waiting, where `again` - the stranded lines read
// once it is held - still has that line (494 T90): none where the batch's step or the tier's own restart of it is under way, or has
// answered the line since it was read.
fn claimed(common: &Path, l: &Value, again: &dyn Fn() -> Vec<Value>) -> Option<one_path::Turn> {
    let turn = one_path::turn(common, l["repair"].as_str().unwrap_or_default(), 0.0)?;
    again().contains(l).then_some(turn)
}

// THE WAKE (the module's doc): each [`stranded`] line written again unmoved at `now` under its repair's turn ([`claimed`]), and a
// `woke` move logged; the move lines written.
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
        let written = log::append(common, now, "owed", &Value::Object(m))
            .and_then(|()| log::append(common, now, moves::MOVE, &mv));
        if written.is_ok() {
            made.extend(log::read(common).last().cloned());
        }
    }
    made
}

pub mod tier;
pub mod wound;

#[cfg(test)]
mod tests;
