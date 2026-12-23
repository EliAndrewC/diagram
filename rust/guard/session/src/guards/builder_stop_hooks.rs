// `builder-stop-hooks` (feature 451 T84): A BUILDER STOPS READY TO LAND. WHY: over the night of 2026-11-20/21 (29 tasks, 43 builders)
// about 16 builder reports asked the session to file a task and every MODE 4 plan review was left to it, each BLOCK answered by a fresh
// builder re-reading a handoff; a builder can dispatch its own review (measured 2026-11-21, the session's subagent transcripts: 27 of 205
// builders did, 35 calls, every one launched, none refused by a guard), so nothing but the briefs stood in the way.
//
// WHO IS HELD: a `SubagentStop` of a builder - `agent_id` present, its `agent_type` no `.claude/agents/<type>.md` of the clone, as
// `context_cap_hooks` reads one (D8) - dispatched by the session itself (its meta file's `spawnDepth` 1: a builder's own helper is not
// held), whose brief names a feature and a task (its meta `description` opening `<feature> T<n>`, or a bundle's, its first member - 449 T268), that task started
// (`<git common dir>/task-starts.jsonl`) and open in the feature's tasks.md. Every other stop passes once its own background work is
// read (the rule at the end of this header).
//
// WHAT HOLDS IT: the gate's own reading of the verdict store `make plan-verdict` writes, asked per task (`l7r-gate plan decided <root>
// <feature> <task>`, `task::task_refusal`): the task's plan section carries no current CLEAR verdict (a wording-only section, its task
// verdict typo aside, or every block CLEAR), or a found-and-left deferral in it names no filed open task. The stop is answered with
// `decision: block` and that reason, so the builder keeps working: the refusal names `make decide F= T=` and the review to dispatch.
//
// THE EXITS, in order: `STOP_OK="<reason>"` in the builder's final message (`last_assistant_message`), recorded; a builder past
// `CONTEXT_CAP_TOKENS`, whose every call but its handoff is refused, passes, recorded; a spec-fidelity review the builder launched and
// whose notification has not come passes, recorded - its notification wakes the builder, whose next stop is judged again (measured
// 2026-11-21: T71's builder stopped at 12:20:50Z, its review's notification woke it at 12:21:24Z, it stopped again at 12:21:28Z); a
// gate that cannot answer within [`ASK_LIMIT`] passes, recorded. Before the review in flight, a task handed in since its latest start
// passes, recorded ([`handed_in`], 497 T03; GUARD_EDIT_OK: 497 T03 the header names the new exit).
//
// ONLY AT REVIEW-TIER `builder` (464 T117): past it (`tiers::review_tier_at` of the tree) a builder writes no plan section and runs no
// `make decide`, so the not-ready rule holds nothing and the gate is not asked; the background rule below still holds.
//
// FIRST, ANY AGENT (464 T83, every agent since 489 T78, `background.rs`): its stop is held while a background shell it launched
// still runs, whatever its kind or task, naming the foreground wait; `BACKGROUND_STOP_OK="<reason>"` and the context cap its exits.
//
// A STOP THAT STANDS IS RECORDED (501 T09): a builder's stop this guard does not hold, no review it launched still out, is written to
// the pool's log as its end (`l7r_queue::handout::idle::hand`), so the tree it leaves held is no builder's place of the count.
// A HEADLESS BUILDER'S TOO (501 T68): a `claude -p` ends by its own session's Stop, which this guard records and never holds.
//
// PROCESS: `BUILDER_STOPS_READY_TO_LAND`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.other_holds`

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::layout;
use l7r_base::log::fire;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_base::tool::ask_gate_within;
use l7r_event_log::agents::builder_brief;
use l7r_guard_run_state::guards::finished_run_hooks::runs::Procs;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane::context::CAP_TOKENS as CONTEXT_CAP_TOKENS;
use l7r_lane::context::{context, headless, own_transcript};
use l7r_queue::handout::idle::hand;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-stop-hooks",
    events: &["SubagentStop", "Stop"],
    matcher: "*",
    decide,
};

// PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
const TOKEN: &str = "STOP_OK";

// How long the gate is given to answer: GUESS, 40 s - under the hook's 60 s, above the gate wrapper's rebuild of a changed plan crate.
// PROCESS: BUILDER_STOPS_READY_TO_LAND.gate_unanswered
pub const ASK_LIMIT: Duration = Duration::from_secs(40);

// What the guard says of one stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    // Not held, nothing recorded.
    Quiet,
    // Not held, recorded: (rule, detail).
    Passed(&'static str, String),
    // Held: (the reason the builder reads, the detail recorded).
    Held(String, String),
    // Held while the builder's own background work runs (464 T83): (the reason, the detail recorded).
    Running(String, String),
    // An escape token with no reason: held, its refusal the escape's - (the token, the refusal).
    NoReason(&'static str, String),
}

// The gate's answer: (exit code, its stdout), asked from `root` with `args`.
pub(crate) type Ask<'a> = &'a dyn Fn(&Path, &[&str]) -> (i32, String);

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let clone = session.clone_dir().map(Path::to_path_buf);
    // GUARD_EDIT_OK: 501 T68 - a new operation: a headless builder's end, its own session's Stop, recorded and never held
    if event.name == "Stop" {
        let lane = l7r_lane::lane_wake::agent::headless_here();
        session_end(&event.input, lane, session_tree(&event.input, &here, clone));
        return Vec::new();
    }
    let ask = |root: &Path, args: &[&str]| {
        // through the shared gate asker, its walk shared with this hook process's other gate calls (451 T504)
        let script = root.join("scripts/gates/l7r-gate.sh");
        let said = ask_gate_within(root, &script, args, ASK_LIMIT);
        (said.code, said.out)
    };
    let procs = Procs {
        root: PathBuf::from("/proc"),
        mine: std::process::id(),
    };
    let said = judge_at(&event.input, &here, clone.clone(), &ask, &procs);
    // GUARD_EDIT_OK: 501 T09 - a new operation: the end of a builder whose stop stands, recorded for the builder count
    if stands(&said) {
        let tree = session_tree(&event.input, &here, clone);
        record_end(agents_own(&event.input, tree.as_deref()), tree);
    }
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("builder-stop", kind, detail, rule, &event.input, session);
    };
    match said {
        Said::Quiet => Vec::new(),
        Said::Passed(rule, detail) => {
            log(
                if rule == "stop-ok" || rule == "background-stop-ok" {
                    "escaped"
                } else {
                    "passed"
                },
                &detail,
                rule,
            );
            Vec::new()
        }
        Said::Held(reason, detail) => {
            log("blocked", &detail, "not-ready");
            vec![Answer::StopBlock(reason)]
        }
        Said::Running(reason, detail) => {
            log("blocked", &detail, "background-live");
            vec![Answer::StopBlock(reason)]
        }
        Said::NoReason(token, text) => {
            log(
                "blocked",
                &format!("{token} with no reason"),
                &format!("{token}-no-reason"),
            );
            vec![Answer::StopBlock(text)]
        }
    }
}

// Whether the stop `said` judges ends its builder: not held, and waiting on no review whose notification wakes it.
fn stands(said: &Said) -> bool {
    match said {
        Said::Quiet => true,
        Said::Passed(rule, _) => *rule != "review-in-flight",
        Said::Held(..) | Said::Running(..) | Said::NoReason(..) => false,
    }
}

// The stopping agent's own transcript, by the event's `input`: the path it names, else the session's subagents' (none for no agent).
fn own_of(input: &Value) -> Option<PathBuf> {
    let agent = Some(field(input, "agent_id")).filter(|a| plain(a))?;
    match field(input, "agent_transcript_path") {
        "" => own_transcript(field(input, "transcript_path"), agent),
        p => Some(PathBuf::from(p)),
    }
}

// The transcript of the agent the event's `input` stops ([`own_of`]) where its end may be a builder's: none for a defined check of its
// session's `tree`, whose prompt may quote the brief of the builder it reviews.
fn agents_own(input: &Value, tree: Option<&Path>) -> Option<PathBuf> {
    let kind = field(input, "agent_type");
    let check = |t: &Path| plain(kind) && l7r_lane::builder_brief::defined_check(t, kind);
    own_of(input).filter(|_| !tree.is_some_and(check))
}

// A session's own Stop with payload `input`: its end recorded where it is a headless builder's (501 T68; `lane`, whether this process is
// one's: `lane_wake::agent::headless_here`).
fn session_end(input: &Value, lane: bool, tree: Option<PathBuf>) {
    record_end(headless(input, lane).map(|(_, own)| own), tree);
}

// The end of the agent whose transcript is `own` recorded under the git common directory of its session's `tree` ([`hand::record`],
// which writes a builder's alone).
fn record_end(own: Option<PathBuf>, tree: Option<PathBuf>) {
    if let (Some(own), Some(common)) = (own, tree.and_then(|t| layout::common_dir(&t))) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        hand::record(&common, &own, now.unwrap_or_default().as_secs());
    }
}

// An id no path can take is no agent's.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// The tree the stop is judged in: the session's `clone`, else the one the event's `cwd` (else `here`) stands in.
fn session_tree(input: &Value, here: &Path, clone: Option<PathBuf>) -> Option<PathBuf> {
    let cwd = match field(input, "cwd") {
        "" => here.to_path_buf(),
        c => PathBuf::from(c),
    };
    clone
        .filter(|c| c.join(".git").exists())
        .or_else(|| tree_of(&cwd))
}

fn tree_of(cwd: &Path) -> Option<PathBuf> {
    cwd.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// The verdict on one stop, on the real `/proc`.
#[cfg(test)]
pub(crate) fn judge(input: &Value, here: &Path, clone: Option<PathBuf>, ask: Ask<'_>) -> Said {
    let procs = Procs {
        root: PathBuf::from("/proc"),
        mine: std::process::id(),
    };
    judge_at(input, here, clone, ask, &procs)
}

// The verdict on one stop. `clone` is the session's clone (451 T60: a builder's shell may stand in the mirror); `ask` the gate;
// `procs` the process table the builder's background shells are looked up in.
pub(crate) fn judge_at(
    input: &Value,
    here: &Path,
    clone: Option<PathBuf>,
    ask: Ask<'_>,
    procs: &Procs,
) -> Said {
    let agent = field(input, "agent_id");
    if !plain(agent) {
        return Said::Quiet;
    }
    let Some(tree) = session_tree(input, here, clone) else {
        return Said::Quiet;
    };
    let Some(own) = own_of(input) else {
        return Said::Quiet;
    };
    // GUARD_EDIT_OK: 489 T78 - a new operation: the background rule asked of every agent, before any test of a builder
    let kind = field(input, "agent_type");
    let brief = brief_of(&own)
        .filter(|_| !(plain(kind) && l7r_lane::builder_brief::defined_check(&tree, kind)));
    let who = brief
        .as_ref()
        .map_or_else(|| format!("{kind} {agent}"), |(f, t)| format!("{f} {t}"));
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.cap_passes
    let past_cap = || context(&own).filter(|t| *t > CONTEXT_CAP_TOKENS);
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held
    let live = background::live(&own, procs);
    if !live.is_empty() {
        let ids = live
            .iter()
            .map(|l| l.id.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        match escape_or_refuse(field(input, "last_assistant_message"), background::TOKEN) {
            Escape::Escaped(why) => {
                return Said::Passed("background-stop-ok", format!("{who}: {ids}: {why}"))
            }
            Escape::Refused(text) => return Said::NoReason(background::TOKEN, text),
            Escape::None => {}
        }
        if let Some(tokens) = past_cap() {
            return Said::Passed("past-cap", format!("{who}: {tokens} tokens, {ids} running"));
        }
        return Said::Running(background::refusal(&live), format!("{who}: {ids}"));
    }
    let Some((feature, task)) = brief else {
        return Said::Quiet;
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
    // `BACKGROUND_STOP_OK` holds `STOP_OK`: it escapes the background rule alone, never the not-ready one
    let said = field(input, "last_assistant_message").replace(background::TOKEN, "");
    match escape_or_refuse(&said, TOKEN) {
        Escape::Escaped(why) => return Said::Passed("stop-ok", format!("{feature} {task}: {why}")),
        Escape::Refused(text) => return Said::NoReason(TOKEN, text),
        Escape::None => {}
    }
    if let Some(tokens) = past_cap() {
        return Said::Passed("past-cap", format!("{feature} {task}: {tokens} tokens"));
    }
    // GUARD_EDIT_OK: 489 T27 - a new operation: a builder briefed by a moved task's old reference held where the task stands now
    let (feature, task) =
        l7r_records::features::moved::moved_to(&tree, &feature, &task).unwrap_or((feature, task));
    let Some(dir) = spec_dir(&tree, &feature) else {
        return Said::Quiet;
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
    let Some(since) = started_and_open(&tree, &dir, &task) else {
        return Said::Quiet;
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.builder_tier_only
    // past review-tier `builder` the task owes no plan section, no `make decide` and no plan review (461 T171, as `make decide` says):
    // its review is the tier's batched one. WHY: 464 T113's builder was held asking for both and escaped with STOP_OK (464 T117)
    if !l7r_lane::tiers::review_tier_at(&tree).at_builder() {
        return Said::Quiet;
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
    // GUARD_EDIT_OK: 485 T04 (plan D5) a task whose procedure replaces the plan review owes no plan section, `make decide` or plan
    // review, and its close-out is the session's dispatch after the hand-in: the stop asks neither, the tick and the push hold it
    if replaces_plan_review(&tree, &dir, &task) {
        return Said::Quiet;
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.handed_in_passes
    // GUARD_EDIT_OK: 497 T03 - a new operation: a task handed in since its start passes, its section judged by the hand-in's tick
    if let Some(commit) = handed_in(&tree, &feature, &task, &since) {
        return Said::Passed("handed-in", format!("{feature} {task}: {commit}"));
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_awaited
    if let Some(review) = review_in_flight(&own) {
        return Said::Passed(
            "review-in-flight",
            format!("{feature} {task}: {}", review.id),
        );
    }
    let root = tree.to_string_lossy();
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.gate_unanswered
    let (code, out) = ask(&tree, &["plan", "decided", &root, &feature, &task]);
    match code {
        0 => Said::Quiet,
        1 => Said::Held(
            refusal(out.trim(), &feature, &task),
            format!("{feature} {task}: {}", out.trim()),
        ),
        _ => Said::Passed("gate-unanswered", format!("{feature} {task}: exit {code}")),
    }
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
// (feature, task) the builder's brief names, read from its meta file - only a builder the session dispatched (`spawnDepth` 1) - by the
// Stop hook's own reader (`set_down_hooks::builder_brief`, 449 T268): a bundle's builder is held on its first member, whose section
// is every member's (451 T141). WHY: this guard's `<feature> T<n>` brief matched no bundle description (`449 bundle T258, T268, T269:
// ...`, `449 record bundle: ...`, both live on 2026-11-22), so a bundle's builder stopped unheld (found by 449 T268, fixed here).
fn brief_of(own: &Path) -> Option<(String, String)> {
    let id = own
        .file_stem()?
        .to_string_lossy()
        .strip_prefix("agent-")?
        .to_owned();
    let (feature, tasks) = builder_brief(own.parent()?, &id)?;
    Some((feature, tasks.into_iter().next()?))
}

// The one `specs/<feature>-*` directory with a tasks.md.
fn spec_dir(tree: &Path, feature: &str) -> Option<PathBuf> {
    let mut found = std::fs::read_dir(tree.join("specs"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{feature}-")))
                && p.join("tasks.md").is_file()
        });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

// The `utc` of the task's latest start in the clone's `task-starts.jsonl` ("" where it names none), where the task has a start there
// and an open box in its tasks.md; None otherwise.
fn started_and_open(tree: &Path, dir: &Path, task: &str) -> Option<String> {
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    // a start and its `make task-unstart` read as no start (451 T359)
    // the common directory from the layout resolver (463 T015): a worktree's `.git` is a file, so none is joined onto the tree
    let starts = layout::common_dir(tree)
        .map(|c| l7r_records::features::marks::starts_text(&c))
        .unwrap_or_default();
    let since = starts
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| {
            v.get("feature").and_then(Value::as_str) == Some(name)
                && v.get("task").and_then(Value::as_str) == Some(task)
        })
        .map(|v| {
            v.get("utc")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        })
        .max()?;
    let open = format!("- [ ] {task} ");
    // GUARD_EDIT_OK: 477 T330 the open box read whole, a rolled-over tasks.md's parts too
    l7r_records::features::tasks::open_text(dir)
        .unwrap_or_default()
        .lines()
        .any(|l| format!("{} ", l.trim_start()).starts_with(&open))
        .then_some(since)
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.handed_in_passes
// The commit of `task`'s hand-in of `feature` (`make builder-done`'s `done` line in the pool's log, `handed_in`) made at or after
// `since`, its latest start; None where there is none. GUARD_EDIT_OK: 497 T03 (fixing a guard that fires on correct work): the
// hand-in ran the tick's plan gate on the section the builder wrote and handed in, so its stop owes nothing more, while the clone
// asked after it may stand behind `staging`, holding the task open with its unfilled stub. WHY: on 2026-12-19 495 T37's builder,
// its filing checklist answered and handed in as e3ef35560f at 16:46:31Z, was held at its stop for a CLEAR review: the coordinator's
// tree had not taken e3ef35560f and held T37's stub, whose checklist as filed leaves item 4 unanswered (`l7r-gate plan decided` on
// 495's specs at e3ef35560f^: exit 1). Its section's archive was not the cause.
fn handed_in(tree: &Path, feature: &str, task: &str, since: &str) -> Option<String> {
    let log = layout::common_dir(tree)?.join(l7r_base::names::POOL_LOG);
    let lines = l7r_lane::lane_log::lines_with(&log, &["\"handed_in\""]);
    l7r_lane::lane_log::hand_ins(&lines)
        .into_iter()
        .rev()
        .find(|h| {
            h.feature == feature && h.tasks.iter().any(|t| t == task) && h.at.as_str() >= since
        })
        .map(|h| h.commit)
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
// Whether `task`'s open line in `dir` tags a procedure under `tree` whose file says `replaces: plan review` (485 T04): a tag with no
// file, or a file the reader refuses, runs the default.
// GUARD_EDIT_OK: 485 T04 (plan D5) the builder-stop hold quiet for a procedure task, read by T02's l7r_records::procedure
fn replaces_plan_review(tree: &Path, dir: &Path, task: &str) -> bool {
    use l7r_records::procedure::{find, of, Replaces};
    let open = format!("- [ ] {task} ");
    l7r_records::features::tasks::open_text(dir)
        .unwrap_or_default()
        .lines()
        .filter(|l| format!("{} ", l.trim_start()).starts_with(&open))
        .filter_map(|l| of(l)?.ok())
        .any(|name| {
            find(tree, &name)
                .ok()
                .flatten()
                .is_some_and(|p| p.replaces == Replaces::PlanReview)
        })
}

// A spec-fidelity review the builder launched whose notification has not come: its id and, where the launch named it, its output
// file, the transcript `make wait-reply` reads (477 T413).
pub(crate) struct InFlight {
    pub(crate) id: String,
    pub(crate) output: Option<String>,
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.review_awaited
// The spec-fidelity review the builder launched whose notification has not come: its Agent call's result names the launched
// agent (`agentId: <id>`) and its transcript (`output_file: <path>`), its completion a `<task-id><id></task-id>` notification
// later in the transcript.
pub(crate) fn review_in_flight(own: &Path) -> Option<InFlight> {
    let text = std::fs::read_to_string(own).ok()?;
    let mut calls: Vec<String> = Vec::new();
    let mut launched: Vec<InFlight> = Vec::new();
    for row in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let content = row.pointer("/message/content").and_then(Value::as_array);
        for b in content.into_iter().flatten() {
            let kind = b.get("type").and_then(Value::as_str);
            if kind == Some("tool_use")
                && b.pointer("/input/subagent_type").and_then(Value::as_str)
                    == Some("spec-fidelity")
            {
                calls.push(b.get("id").and_then(Value::as_str).unwrap_or("").to_owned());
            }
            if kind == Some("tool_result")
                && calls
                    .iter()
                    .any(|c| Some(c.as_str()) == b.get("tool_use_id").and_then(Value::as_str))
            {
                let said = b.get("content").map(Value::to_string).unwrap_or_default();
                if let Some(id) = said
                    .split("agentId: ")
                    .nth(1)
                    .and_then(|r| r.split(|c: char| !c.is_ascii_alphanumeric()).next())
                {
                    // the content read as JSON text: a path ends at its escaped newline, a space or the closing quote
                    let output = said
                        .split("output_file: ")
                        .nth(1)
                        .and_then(|r| r.split(['\\', ' ', '"']).next())
                        .filter(|p| !p.is_empty())
                        .map(str::to_owned);
                    launched.push(InFlight {
                        id: id.to_owned(),
                        output,
                    });
                }
            }
        }
    }
    launched
        .into_iter()
        .rev()
        .find(|l| !text.contains(&format!("<task-id>{}</task-id>", l.id)))
}

// The tail of the gate's no-CLEAR why (`task::task_refusal`): the review to dispatch and the fix, which the block says once, with
// the review's type, its wake and the deferrals.
const NO_CLEAR_TAIL: &str =
    " and dispatch the MODE 4 review it prints yourself, then fix what it finds";

// The block: the gate's why, which names the decide, the review to dispatch and the fix, then what it does not. 451 T177
// (message-check): the block had said the decide and the review twice; "A builder ends ready to land (feature 451 T84)" and
// "(recorded)" were cut - the feature is this module's, the record the guard log's. Its second round (the round arbiter's
// ask:guard-wordings-third-round) put "its notification wakes you" back, since without it a builder may poll or end its turn, and
// merged the why's review into one sentence; a why without that tail (a deferral alone, which names its own `make task-add`) owes
// no review, so it is said as the gate gave it.
fn refusal(why: &str, feature: &str, _task: &str) -> String {
    let review = format!(", then dispatch the MODE 4 review it prints (subagent_type spec-fidelity, in the background; its notification wakes you), fix its findings, and file each deferral with `make task-add F={feature} TITLE=\"...\"`");
    let said = why.replacen(NO_CLEAR_TAIL, &review, 1);
    format!(
        "builder-stop: {said}\nA builder that cannot finish ends its final message with {TOKEN}=\"<reason>\"; past the context cap it needs none - write the handoff and stop.\n"
    )
}

mod background;

#[cfg(test)]
mod tests;
