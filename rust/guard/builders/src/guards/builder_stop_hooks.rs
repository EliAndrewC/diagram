// A BUILDER STOPS READY TO LAND. A builder can file its own follow-ups and dispatch its own plan review. One that ends with either left
// undone leaves it to the session, and each finding of a late review is then answered by a fresh builder that starts by re-reading a
// handoff.
//
// FIRST, ANY AGENT (`background.rs`): its stop is held while a background shell it launched still runs, whatever its kind or task, and the
// refusal names the foreground wait. Its exits are `BACKGROUND_STOP_OK="<reason>"`, which opens this hold alone, and the context cap, which
// passes a builder alone.
//
// WHO IS HELD BY THE REST: a `SubagentStop` of a builder that the session itself dispatched (its meta file's `spawnDepth` is 1: a builder's
// own helper is not held). Its `agent_type` is no defined check (`l7r_lane_facts::builder_brief::defined_check`), its brief names a feature and a
// task (the prompt's `BUILDER-BRIEF` marker, else the meta file's `description`; of a bundle the first member counts), and that task is
// started (`<git common dir>/task-starts.jsonl`) and open in the feature's tasks.md. Every other stop passes.
//
// WHAT HOLDS IT: the gate's own reading of the verdict store that `make plan-verdict` writes, asked per task (`l7r-gate plan decided <root>
// <feature> <task>`, `task::task_refusal`). It refuses where the task's plan section carries no current CLEAR verdict (a wording-only
// section, its task verdict typo aside, or every block CLEAR), or where a found-and-left deferral in it names no filed open task. The stop
// is answered with `decision: block` and that reason, so the builder keeps working: the refusal names `make decide F= T=` and the review to
// dispatch.
//
// WHAT PASSES, each recorded, in this order:
// - `STOP_OK="<reason>"` in the builder's final message (`last_assistant_message`);
// - a builder past the setting `builder-context-cap`, whose every call but its handoff is refused;
// - a task completed by a hand-in since its latest start, or whose build half this builder handed in ([`handed_in`]);
// - a spec-fidelity review the builder launched whose notification has not come: that notification wakes the builder, and its next stop is
//   judged again;
// - a gate that cannot answer within [`ASK_LIMIT`].
//
// ONLY AT REVIEW-TIER `builder` (`tiers::review_tier_at` of the tree): past it a builder writes no plan section and runs no
// `make decide`, so the gate is not asked. The background rule holds at every tier.
//
// A STOP THAT STANDS IS RECORDED: a builder's stop that this guard does not hold is written to the pool's log as the builder's end
// (`l7r_queue::handout::idle::hand`), except one passed because its review is still out. Until then the tree it holds counts as a builder
// at work. A headless builder's end is recorded too: a `claude -p` ends by its own session's Stop, which this guard never holds.
//
// PROCESS: `BUILDER_STOPS_READY_TO_LAND`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.other_holds`

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_event_log::agents::builder_brief;
use l7r_guard_run_state::guards::finished_run_hooks::runs::Procs;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane_facts::{context::context, context::headless, context::own_transcript};
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_os::tool::ask_gate_within;
use l7r_queue::handout::idle::hand;
use l7r_text::layout;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-stop-hooks",
    events: &["SubagentStop", "Stop"],
    matcher: "*",
    decide,
};

// PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
const TOKEN: &str = "STOP_OK";

// How long the gate is given to answer: GUESS, 40 s, under the hook's 60 s. The query builds nothing, so this bounds the gate's own reading.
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
    // Held while the agent's own background work runs: (the reason, the detail recorded).
    Running(String, String),
    // An escape token with no reason: held, its refusal the escape's - (the token, the refusal).
    NoReason(&'static str, String),
}

// The gate's answer: (exit code, its stdout), asked from `root` with `args`.
pub(crate) type Ask<'a> = &'a dyn Fn(&Path, &[&str]) -> (i32, String);

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let clone = session.clone_dir().map(Path::to_path_buf);
    // a headless builder's end is its own session's Stop, recorded and never held
    if event.name == "Stop" {
        let lane = l7r_lane_facts::agent::headless_here();
        session_end(&event.input, lane, session_tree(&event.input, &here, clone));
        return Vec::new();
    }
    let ask = |root: &Path, args: &[&str]| {
        // through the shared gate asker, so the walk of the tree is shared with this hook process's other gate calls
        let script = root.join("scripts/gates/l7r-gate.sh");
        let said = ask_gate_within(root, &script, args, ASK_LIMIT);
        (said.code, said.out)
    };
    let procs = Procs {
        root: PathBuf::from("/proc"),
        mine: std::process::id(),
    };
    let said = judge_at(&event.input, &here, clone.clone(), &ask, &procs);
    // the end of a builder whose stop stands is recorded, for the count of builders at work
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
            // ESCAPE RECORDED HERE: STOP_OK, BACKGROUND_STOP_OK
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
    let check = |t: &Path| plain(kind) && l7r_lane_facts::builder_brief::defined_check(t, kind);
    own_of(input).filter(|_| !tree.is_some_and(check))
}

// A session's own Stop with payload `input`: its end is recorded where it is a headless builder's. `lane` says whether this process is
// one's (`l7r_lane_facts::agent::headless_here`).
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

// Whether `name` is letters, digits, `-` and `_` alone, so that it can stand in a file's name; an id that is not is no agent's.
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

// The verdict on one stop. `clone` is the session's clone, asked before the event's directory since a builder's shell may stand in the
// mirror; `ask` is the gate; `procs` is the process table the agent's background shells are looked up in.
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
    // the background rule is asked of every agent, before any test of a builder
    let kind = field(input, "agent_type");
    let defined = plain(kind) && l7r_lane_facts::builder_brief::defined_check(&tree, kind);
    let brief = brief_of(&own).filter(|_| !defined);
    let who = brief
        .as_ref()
        .map_or_else(|| format!("{kind} {agent}"), |(f, t)| format!("{f} {t}"));
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.cap_passes
    // the cap refuses the calls of a builder alone, so a defined agent past it can still wait for its shell
    let past_cap =
        || context(&own).filter(|t| !defined && *t > l7r_lane_facts::knobs::context_cap_at(&tree));
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held
    let live = background::live(&own, procs);
    if live.is_empty() {
        return brief.map_or(Said::Quiet, |b| {
            not_ready(input, &tree, &own, b, past_cap(), ask)
        });
    }
    let ids = live
        .iter()
        .map(|l| l.id.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    match escape_or_refuse(field(input, "last_assistant_message"), background::TOKEN) {
        // PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
        // it opens this hold alone: a builder is judged on its task still, and where that passes too, its exit is told after this one
        Escape::Escaped(why) => {
            let escaped = format!("{who}: {ids}: {why}");
            let rest = brief.map_or(Said::Quiet, |b| {
                not_ready(input, &tree, &own, b, past_cap(), ask)
            });
            match rest {
                Said::Quiet => Said::Passed("background-stop-ok", escaped),
                Said::Passed(rule, detail) => {
                    Said::Passed("background-stop-ok", format!("{escaped}; {rule}: {detail}"))
                }
                held => held,
            }
        }
        Escape::Refused(text) => Said::NoReason(background::TOKEN, text),
        Escape::None => match past_cap() {
            Some(tokens) => {
                Said::Passed("past-cap", format!("{who}: {tokens} tokens, {ids} running"))
            }
            None => Said::Running(background::refusal(&live), format!("{who}: {ids}")),
        },
    }
}

// The verdict of the not-ready hold alone on the stop `input` of the builder whose transcript is `own`, its `brief` naming (feature, task);
// `past_cap` is its context where that is past the cap.
fn not_ready(
    input: &Value,
    tree: &Path,
    own: &Path,
    brief: (String, String),
    past_cap: Option<u64>,
    ask: Ask<'_>,
) -> Said {
    let (feature, task) = brief;
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
    // `BACKGROUND_STOP_OK` escapes the background rule alone, never the not-ready one: a token is read by its whole name
    match escape_or_refuse(field(input, "last_assistant_message"), TOKEN) {
        Escape::Escaped(why) => return Said::Passed("stop-ok", format!("{feature} {task}: {why}")),
        Escape::Refused(text) => return Said::NoReason(TOKEN, text),
        Escape::None => {}
    }
    if let Some(tokens) = past_cap {
        return Said::Passed("past-cap", format!("{feature} {task}: {tokens} tokens"));
    }
    // a builder briefed by a moved task's old reference is held where the task stands now
    let (feature, task) =
        l7r_records::features::moved::moved_to(tree, &feature, &task).unwrap_or((feature, task));
    let Some(dir) = spec_dir(tree, &feature) else {
        return Said::Quiet;
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
    let Some(since) = started_and_open(tree, &dir, &task) else {
        return Said::Quiet;
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.builder_tier_only
    // past review-tier `builder` the task owes no plan section, no `make decide` and no plan review, as `make decide` says: its review is the
    // tier's batched one, and a builder held here for either could only escape
    if !l7r_lane_facts::knobs::review_tier_at(tree).at_builder() {
        return Said::Quiet;
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
    // a task whose procedure replaces the plan review owes no plan section, `make decide` or plan review, and its close-out is the session's
    // dispatch after the hand-in: the stop asks neither, the tick and the push hold it
    if replaces_plan_review(tree, &dir, &task) {
        return Said::Quiet;
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
    // a task completed by a hand-in since its start passes: that hand-in's tick has judged its section. So does a build half's builder once
    // its half is handed in: the section is its closing half's
    if let Some(commit) = handed_in(tree, own, (&feature, &task), &since) {
        return Said::Passed("handed-in", format!("{feature} {task}: {commit}"));
    }
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_awaited
    if let Some(review) = review_in_flight(own) {
        return Said::Passed(
            "review-in-flight",
            format!("{feature} {task}: {}", review.id),
        );
    }
    let root = tree.to_string_lossy();
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.gate_unanswered
    let (code, out) = ask(tree, &["plan", "decided", &root, &feature, &task]);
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
// (feature, task) the builder's brief names, by its prompt's marker or else its meta file's description, and only of a builder the session
// dispatched (`spawnDepth` 1). The reader is the event log's `builder_brief`, which knows a bundle's description too (`449 bundle T258,
// T268, T269: ...`): a pattern of `<feature> T<n>` here would leave a bundle's builder unheld. A bundle is held on its first member, whose
// section is every member's.
fn brief_of(own: &Path) -> Option<(String, String)> {
    let id = own
        .file_stem()?
        .to_string_lossy()
        .strip_prefix("agent-")?
        .to_owned();
    let (feature, tasks) = builder_brief(own.parent()?, &id)?;
    Some((feature, tasks.into_iter().next()?))
}

// The one directory of feature `feature` with a tasks.md, open or closed.
fn spec_dir(tree: &Path, feature: &str) -> Option<PathBuf> {
    let mut found = l7r_records::features::spec_dir::matching(tree, feature)
        .into_iter()
        .filter(|p| l7r_records::features::spec_dir::has_tasks(p));
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

// The `utc` of the task's latest start in the clone's `task-starts.jsonl` ("" where it names none), where the task has a start there
// and an open box in its tasks.md; None otherwise.
fn started_and_open(tree: &Path, dir: &Path, task: &str) -> Option<String> {
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    // a start and its `make task-unstart` read as no start; the common directory is the layout resolver's, since a worktree's `.git` is a
    // file, under which no path can be joined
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
    // the open boxes tasks.md's lines and the tasks that are files
    l7r_records::features::tasks::open_text(dir)
        .unwrap_or_default()
        .lines()
        .any(|l| format!("{} ", l.trim_start()).starts_with(&open))
        .then_some(since)
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.build_half_later
// The commit of a hand-in of `feature` (`make builder-done`'s `done` line in the pool's log, `handed_in`) made at or after `since`, the
// latest start of `task`, that completed `task`, or that is a build half's made since the builder whose transcript is `own` was launched;
// None where there is none. One that completed it ran the tick's plan gate on the section the builder wrote, so its stop owes nothing more. The gate asked after it would be wrong: the clone may stand behind `staging`, where the
// task is still open with its unfilled stub, and a builder whose work is done would be held for a review. A hand-in that left the task
// open ([`completed`]) ticked nothing, so the task is held as any open one - but not for the builder of a build half, which owes no
// section. The closing half's builder, launched after that hand-in and often with no new start on record, is held.
fn handed_in(
    tree: &Path,
    own: &Path,
    (feature, task): (&str, &str),
    since: &str,
) -> Option<String> {
    let common = layout::common_dir(tree)?;
    let first = l7r_lane_facts::builder_brief::live::first(own);
    let launched = first["timestamp"].as_str().unwrap_or_default();
    let lines = l7r_lane::lane_log::kept::hand_in_lines(&common);
    l7r_lane::lane_log::hand_ins(&lines)
        .into_iter()
        .rev()
        .find(|h| {
            h.feature == feature
                && h.tasks.iter().any(|t| t == task)
                && h.at.as_str() >= since
                && ((h.build_half && h.at.as_str() >= launched) || completed(&common, h, task))
        })
        .map(|h| h.commit)
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
// Whether the hand-in `h` completed `task`, by its commit's message (`completes::ticked`, the reading its own tick takes): a task on a
// `Leaves open:` line is not, nor is any of a build half's, whose message has such a line for each. Where git cannot read the commit in
// `common`, the `done` line decides: each of its tasks but a build half's.
fn completed(common: &Path, h: &l7r_lane::lane_log::HandIn, task: &str) -> bool {
    let mut git = std::process::Command::new("git");
    git.arg("-C").arg(common);
    git.args(["log", "-1", "--format=%B", &h.commit]);
    match l7r_os::spawn::output(&mut git) {
        Ok(o) if o.status.success() => {
            let message = String::from_utf8_lossy(&o.stdout);
            l7r_queue::builder_queue::policy::completes::ticked(&h.feature, &h.tasks, &message)
                .iter()
                .any(|t| t == task)
        }
        _ => !h.build_half,
    }
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
// Whether `task`'s open line in `dir` tags a procedure under `tree` whose file says `replaces: plan review`. A tag with no file, or a file
// the reader refuses, runs the default.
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

// A spec-fidelity review the builder launched whose notification has not come: its id and, where the launch named it, its output file,
// the transcript `make wait-reply` reads.
pub(crate) struct InFlight {
    pub(crate) id: String,
    pub(crate) output: Option<String>,
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.review_awaited
// The plan review the builder launched whose notification has not come: its Agent call's result names the launched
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
                && b.pointer("/input/subagent_type")
                    .and_then(Value::as_str)
                    .is_some_and(|t| ["plan-review", "spec-fidelity", "rule-check"].contains(&t))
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

// The block: the gate's why, which names the decide, the review to dispatch and the fix, then what it does not. The review's own words
// ([`NO_CLEAR_TAIL`]) are put in place of the why's, so the block says the review once. "its notification wakes you" stays in them: without
// it a builder may poll or end its turn. A why without that tail (a deferral alone, which names its own `make task-add`) owes no review, so
// it is said as the gate gave it.
fn refusal(why: &str, feature: &str, _task: &str) -> String {
    let review = format!(", then dispatch the MODE 4 review it prints (subagent_type as its AGENT line says, in the background; its notification wakes you), fix its findings, and file each deferral with `make task-add F={feature} KIND=<kind>/<domain> TITLE=\"...\"`");
    let said = why.replacen(NO_CLEAR_TAIL, &review, 1);
    format!(
        "builder-stop: {said}\nA builder that cannot finish ends its final message with {TOKEN}=\"<reason: 2+ words, 8+ characters>\"; past the context cap it needs none - write the handoff and stop.\n"
    )
}

mod background;

#[cfg(test)]
mod tests;
