// The closing step's order: the closing checks start in the background the moment the code is done, and the plan section and `make
// decide` are written while they run. None of that writing needs a check's result, so a builder that waits for its checks in the
// foreground first loses time in which it could have been done.
//
// Two rules. Both name the closing run as the caller starts it ([`closing_run`]), except where the lane runs the check: for the task
// and feature the call's own event-log line is filed under (`event_log_hooks::filed_at`), which are asked for only when something is
// said.
//
// First, a foreground `make static`, `make hooks-test` or `make closing-checks` (no `run_in_background`) is refused, naming
// `run_in_background` and `make closing-checks`; [`TOKEN`] with a reason escapes. It reads no log.
// - One suite (`make hooks-test SUITE=<guard>`) is no closing check: it is the edit loop of the hook or script being changed, and its
//   result decides the next edit. A dry run (`make -n static`) checks nothing. Both pass ([`closing`]).
// - It is a refusal, not a notice, because the caller has already chosen to run the check, so refusing changes only how it is
//   launched. The cost is a check run in mid-build whose result the caller needs at once, with nothing to do beside it: about one
//   foreground run in eleven, and the escape's case.
// - It is judged first, on every command of the chain: a `make decide` chained with a foreground closing check, in either order, is
//   refused, never covered by the decide notice.
// - `STATIC_OK` does not stand it aside: that escape is the run count's, and a builder past its count would get a foreground run with
//   it.
// - A builder whose tree's review tier is past `builder` (the `beside` reader) is not refused: it writes no plan section and runs no
//   `make decide`, so nothing runs beside its check, and a background run would only end its turn and wake the coordinating session
//   for nothing.
//
// Second, a `make decide` whose caller's last code edit has no `make closing-checks` started after it is told the order, in a notice.
// - It is a notice, not a refusal, because in about two firings of five the caller edits code again afterward: a decide in mid-build,
//   where a refusal would force a check run on unfinished code, or an escape. A Bash write (`sed -i`, a heredoc) leaves no Edit line
//   and so is no code edit here: the notice can miss one.
// - The caller is the builder by its `agent_id` (the log's `by`), else the main session by its `session_id` with no `by`. A builder
//   sharing the clone is another caller, so a neighbor's edits never fire it.
// - A start is a `PreToolUse` line naming `closing-checks` that ran: a `PostToolUse` carries its `id`, which for a backgrounded call
//   comes at once.
// - A landed edit is no code edit here: one after which a landing of its own task went out ([`landings`]), so the notice reads back
//   past it to the caller's last edit not landed. The landing is matched on the edit's task, not the decide's: the main session's
//   decides are filed under the task it is deciding, not yet landed, so keyed on that it would be told of an edit landed long before.
//   A landing line is the main session's, so it lands a builder's edits of its tasks too; an edit with no `task` is landed by none.
// - A builder (`l7r_lane_facts::context::builder_transcript`: a subagent's `agent_id`, or the lane runner's headless `--agent builder`, its
//   log lines its session's with no `by`) is told both tiers' runs, the first tier's `make builder-checks` first and in the
//   foreground, since `builder_confine_hooks/background.rs` makes a backgrounded one so. A `builder-checks` it started since its last
//   code edit is a start as `closing-checks` is.
// - The main session is told the closing run, unless work is carried in its clone for a batch landing ([`staged`]): the batch gate is
//   that work's check, and `make land` is refused outside the lane, so it is told that the lane runs it (`make lane-start`). It is
//   told nothing while a landing it started since the edit runs ([`landing_runs`]). Otherwise, after each small repair of a red batch
//   gate, it would be sent to run the full checks a second time on a tree whose gate is about to run or is running.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::{invoked_for_real, values_for_real};
use l7r_base::state::field;
use l7r_event_log::guards::event_log_hooks::read::pick_jsonl;

// The foreground rule's escape: its own token, not the run count's `STATIC_OK`.
// PROCESS: STATIC_RUNS_PER_TASK.foreground_closing_refused
pub(super) const TOKEN: &str = "FOREGROUND_OK";

// What the guard says of a call.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Told {
    // A `make decide` with no closing checks started since the caller's last code edit: a notice.
    Decide(String),
    // A closing check run in the foreground: refused.
    Foreground(String),
    // A closing check run in the foreground, escaped by [`TOKEN`] and its reason.
    Escaped(String),
    // [`TOKEN`] with no reason: the escape's own refusal.
    NoReason(String),
}

// The checks a closing run runs together, and the target that runs them.
const CLOSING: [&str; 3] = ["static", "hooks-test", "closing-checks"];
// The first tier's check run, a builder's in its own tree: the checks of the crates it changed, the full gate being run once at the
// landing. It counts as the start because a first-tier builder's brief forbids `make closing-checks`: otherwise the notice would tell
// it at every `make decide` to start a run it may not start.
const FIRST_TIER: &str = "builder-checks";

// The tools that edit a file.
const EDITS: [&str; 3] = ["Edit", "Write", "NotebookEdit"];

// The rows of the event log `log` that [`decide`] asks of the caller of `input`, the others never held (S1870): each `end` line, the
// caller's edits, and its runs of the targets asked for with the lines that say they ran.
pub(super) fn rows(input: &Value, log: &Path) -> Vec<Value> {
    let by = field(input, "agent_id");
    let me = if by.is_empty() {
        field(input, "session_id")
    } else {
        by
    };
    let mut ran = HashSet::new();
    let kept = pick_jsonl(log, &mut |line| {
        if !line.contains(me) && !line.contains("\"end\"") {
            return None;
        }
        let row: Value = serde_json::from_str(line).ok()?;
        let id = text(&row, "id");
        let asked = match text(&row, "ev") {
            "Phase" => text(&row, "step") == "end",
            "PreToolUse" => {
                let asked = ["closing-checks", FIRST_TIER, "land", "carry"];
                asked.iter().any(|t| names(&row, t)) && ran.insert(id.to_owned())
            }
            "PostToolUse" => EDITS.contains(&text(&row, "tool")) || ran.contains(id),
            _ => false,
        };
        asked.then_some(row)
    });
    kept.unwrap_or_default()
}

// Is `path` code a closing check checks: inside the clone `root`, and not its plan or tasks (`specs/`), a Markdown document or
// anything under `.git/` (a handoff file)?
pub(super) fn code_path(path: &str, root: &str) -> bool {
    let Some(rel) = path.strip_prefix(root).and_then(|r| r.strip_prefix('/')) else {
        return false;
    };
    let markdown = std::path::Path::new(rel)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"));
    !(rel.starts_with("specs/") || rel.starts_with(".git/") || markdown)
}

fn text<'a>(line: &'a Value, k: &str) -> &'a str {
    line.get(k).and_then(Value::as_str).unwrap_or("")
}

fn names(line: &Value, target: &str) -> bool {
    text(line, "make") == target
        || line
            .get("makes")
            .and_then(Value::as_array)
            .is_some_and(|ms| ms.iter().any(|m| m == target))
}

// The first closing check `cmd` runs, if any: a dry run is none, nor is `hooks-test` where each run of it names its one suite.
// PROCESS: STATIC_RUNS_PER_TASK.foreground_closing_refused
fn closing(cmd: &str, targets: &[String]) -> Option<String> {
    let one = |suite: &Option<String>| suite.as_ref().is_some_and(|s| !s.is_empty());
    let suites_alone = values_for_real(cmd, "hooks-test", "SUITE").iter().all(one);
    let checks =
        |t: &&String| CLOSING.contains(&t.as_str()) && !(*t == "hooks-test" && suites_alone);
    targets.iter().find(checks).cloned()
}

// What the guard says of one call, if anything; `root` (the clone) and `lines` (the event log) are asked only for a `make decide`,
// `caller` (the feature and task the call's own line is filed under) only for what is said.
pub(super) fn told(
    input: &Value,
    root: &dyn Fn() -> String,
    lines: &dyn Fn() -> Vec<Value>,
    caller: &dyn Fn() -> (String, Option<String>),
    beside: &dyn Fn() -> bool,
    builder: &dyn Fn() -> bool,
) -> Option<Told> {
    let tool = input.get("tool_input")?;
    let cmd = field(tool, "command");
    if !(cmd.contains("decide") || CLOSING.iter().any(|c| cmd.contains(c))) {
        return None;
    }
    let targets = invoked_for_real(cmd);
    let background = tool.get("run_in_background") == Some(&Value::Bool(true));
    // the foreground refusal before the decide branch: a decide in the chain must not cover a closing check run beside it
    // PROCESS: STATIC_RUNS_PER_TASK.foreground_closing_refused
    // a builder past the review tier `builder` writes no plan section and runs no decide, so nothing runs beside its check
    if let Some(ran) = closing(cmd, &targets).filter(|_| !background && (!builder() || beside())) {
        return Some(match escape_or_refuse(cmd, TOKEN) {
            Escape::Escaped(why) => Told::Escaped(why),
            Escape::Refused(text) => Told::NoReason(text),
            Escape::None => Told::Foreground(foreground(&ran, &run_of(caller))),
        });
    }
    if targets.iter().any(|t| t == "decide") {
        return decide(input, builder(), &root(), &lines(), &|| run_of(caller));
    }
    None
}

// PROCESS: STATIC_RUNS_PER_TASK.closing_order_told
fn decide(
    input: &Value,
    builder: bool,
    root: &str,
    lines: &[Value],
    run: &dyn Fn() -> String,
) -> Option<Told> {
    let by = field(input, "agent_id");
    let sid = field(input, "session_id");
    let mine = |l: &Value| {
        if by.is_empty() {
            text(l, "by").is_empty() && text(l, "sid") == sid
        } else {
            text(l, "by") == by
        }
    };
    let landed = landings(lines);
    let (at, edit) = lines.iter().enumerate().rev().find(|(at, l)| {
        text(l, "ev") == "PostToolUse"
            && EDITS.contains(&text(l, "tool"))
            && mine(l)
            && code_path(text(l, "path"), root)
            && landed.get(text(l, "task")).is_none_or(|went| went < at)
    })?;
    let after = &lines[at + 1..];
    // a builder's check run is the first tier's too; the main session builds under no tier
    let started = after.iter().any(|l| {
        text(l, "ev") == "PreToolUse"
            && mine(l)
            && (names(l, "closing-checks") || (builder && names(l, FIRST_TIER)))
            && after
                .iter()
                .any(|p| text(p, "ev") == "PostToolUse" && text(p, "id") == text(l, "id"))
    });
    if started || (!builder && landing_runs(after, &mine)) {
        return None;
    }
    let staged = !builder && staged(lines, &mine);
    Some({
        let path = text(edit, "path");
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .trim_start_matches('/');
        let (at, run) = (text(edit, "t"), run());
        Told::Decide(if staged {
            format!(
                "T55 order: your last code edit not landed ({rel}, {at}) has no check started after it, and work is carried here for a \
                 batch landing: the batch gate is its check, and the lane runs it (`make lane-start`; a `make builder-done` hand-in starts it too). \
                 Write the plan section and run `make decide` while it runs; nothing here is landed with `make land`."
            )
        } else if builder {
            format!(
                "T55 order: your last code edit not landed ({rel}, {at}) has no check run started after it. Neither needs the other's \
                 result: start one now - under FIRST TIER (your brief says so) `make {FIRST_TIER} CRATE=\"<the crates you changed>\"` \
                 in the foreground (the harness backgrounds it at 180 s, or at its timeout if you are headless), otherwise `{run}` with \
                 run_in_background: true - and write the plan section and run `make decide` while it runs."
            )
        } else {
            format!(
                "T55 order (feature 451): your last code edit not landed ({rel}, {at}) has no `make closing-checks` started after it. \
                 Neither needs the other's result: start `{run}` now with run_in_background: true (it runs make static, make hooks-test \
                 and make quick at once), and write the plan section and run `make decide` while it runs. When it ends, if you edited \
                 the section after it started, `make quick` (seconds) covers the section."
            )
        })
    })
}

// Did the caller's `make <target>` on `l` run: a `PreToolUse` line of its own naming the target, with its `PostToolUse` in `lines`?
fn ran(l: &Value, target: &str, lines: &[Value], mine: &dyn Fn(&Value) -> bool) -> bool {
    let post = |p: &Value| text(p, "ev") == "PostToolUse" && text(p, "id") == text(l, "id");
    text(l, "ev") == "PreToolUse" && mine(l) && names(l, target) && lines.iter().any(post)
}

// A landing's `end` line, written whether it went out or was refused.
fn landing_end(l: &Value) -> bool {
    text(l, "ev") == "Phase" && text(l, "src") == "land" && text(l, "step") == "end"
}

// Is a landing running: a `make land` the caller started in `after` (the lines since its last code edit) with no landing's `end` line
// after it? The notice is silent then, because the batch gate is the check and it is already running. A landing killed before its
// `end` line keeps the notice silent until the next landing ends: it can miss, never wrongly tell.
fn landing_runs(after: &[Value], mine: &dyn Fn(&Value) -> bool) -> bool {
    let start = after.iter().rposition(|l| ran(l, "land", after, mine));
    start.is_some_and(|at| !after[at + 1..].iter().any(landing_end))
}

// Is work staged for a batch landing: a `make carry` the caller ran since the last landing that went out? A carry that stopped on a
// conflict counts as one too, so the notice can say that the lane will check work that is not yet carried, which is acceptable in a
// notice.
fn staged(lines: &[Value], mine: &dyn Fn(&Value) -> bool) -> bool {
    let out = |l: &Value| landing_end(l) && l.get("landed") == Some(&Value::Bool(true));
    let since = lines.iter().rposition(out).map_or(0, |at| at + 1);
    lines[since..].iter().any(|l| ran(l, "carry", lines, mine))
}

// Each task's last landing that went out, by its line's place in the log: `static_runs_hooks`' landed rule (`runs`) - a `Phase` `end`
// line whose `landed` is true and whose `tasks` names the task, whatever its exit code; a refused landing is none.
fn landings(lines: &[Value]) -> HashMap<&str, usize> {
    let mut last = HashMap::new();
    for (at, l) in lines.iter().enumerate() {
        if text(l, "ev") == "Phase"
            && text(l, "step") == "end"
            && l.get("landed") == Some(&Value::Bool(true))
        {
            let tasks = l
                .get("tasks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten();
            for task in tasks.filter_map(Value::as_str) {
                last.insert(task, at);
            }
        }
    }
    last
}

// The closing run a caller is told to start: `make closing-checks` for the task and feature its own call is filed under.
fn run_of(caller: &dyn Fn() -> (String, Option<String>)) -> String {
    let (feature, task) = caller();
    closing_run(&feature, task.as_deref())
}

// `make closing-checks` as the caller starts it: `T=` its task and `F=` its feature's number, so the run judges the files and crates
// that task changed. With no `T=` it would judge the whole clone, another builder's half-done crate counted. A call filed under no
// task, or outside any clone, gets the placeholders.
pub(super) fn closing_run(feature: &str, task: Option<&str>) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    let feature = if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) {
        number
    } else if feature.is_empty() {
        "<feature>"
    } else {
        feature
    };
    format!(
        "make closing-checks T={} F={feature}",
        task.unwrap_or("<your task>")
    )
}

fn foreground(target: &str, run: &str) -> String {
    format!(
        "\nBLOCKED (static-runs, the closing step's order - feature 451 T55): `make {target}` in the foreground.\n\n\
It blocks you on a check while the work beside it waits: after builders' last code edits, 63 min of closing checks ran in the\n\
foreground beside 158 min of writing that needs no check's result.\n\n\
Do this instead: the same call with run_in_background: true; its completion notice wakes you. Once the code is done,\n\
`{run}` runs make static, make hooks-test and make quick at once with one combined result: start it with\n\
run_in_background: true, then write the plan section and run `make decide` while it runs.\n\n\
Escape: {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the command, recorded in the guard log - for a run whose result your very next step needs, with\n\
nothing to do beside it. (STATIC_OK is the run count's escape, not this one's.)\n"
    )
}

#[cfg(test)]
mod tests;
