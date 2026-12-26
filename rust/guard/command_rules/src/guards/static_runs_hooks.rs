// `static-runs-hooks`: a task's third `make static` since its last landing is refused. `make static` runs every crate's lint, format,
// coverage and dead-code checks and the repository's static checks, so it is far too slow to iterate with; the refusal names the
// crate-scoped checks for the crates the task's change touches.
//
// How the runs are counted. They are read from the event log the call's own line goes to, under the task that line carries
// ([`filed_at`], the same reading the log's writer uses), so the main session and its builders share one count for a task.
// - A run is a `PreToolUse` line whose `make` is `static`, or whose `makes` holds it (`make rust-test CRATE=x && make static`), and
//   whose call ran: a `PostToolUse` or `PostToolUseFailure` line carries its `id`. A call that another guard refused leaves a
//   `PreToolUse` line and no other, and ran nothing. The call being judged is never counted: `event_log_hooks` has written its
//   `PreToolUse` line before this guard reads the log, so its `id` is set aside.
// - A `make closing-checks` whose call names its own `T=` (its line's `own_t`) is a run only where its script reached `make static`,
//   which the script says with a [`REACHED`] `Phase` line filed under that task. Its call cannot say so: it is backgrounded, so its
//   end line comes back at the launch, whether or not the run then dies at the disk floor. A call with no `T=` writes no such line and
//   is counted by its call; it is refused before it runs unless its escape is given ([`bare_answer`]).
// - The count starts at the task's last landing that succeeded: a landing's `end` line whose `landed` is true and whose `tasks` names
//   the task, whatever its exit code. With no landing it starts at the task's first `task-starts.jsonl` entry for the feature, and
//   with no entry it takes the whole log. Neither a later `make task-start` nor a `make task-unstart` resets it.
// - [`STATIC_RUNS_A_TASK`] such runs pass and the next is refused. `STATIC_OK="<reason>"` escapes, recorded.
//
// A call whose line carries no task is passed, and the pass recorded as `no-task`: there is nothing to count by.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::invoked_for_real;
use l7r_base::state::field;
use l7r_check_rounds::checks::git_stdout;
use l7r_event_log::guards::event_log_hooks::read::pick_jsonl;
use l7r_event_log::guards::event_log_hooks::{filed_at, own_task};
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_os::tool::ask_git_private;
use l7r_text::layout::common_git_dir;
use l7r_tree_walk::tree::walk;

mod order;

// The guard.
pub const GUARD: Guard = Guard {
    name: "static-runs-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The runs of `make static` a task may make between landings before the next is refused: a guess of two, one to see the static checks'
// findings and one to confirm them fixed before the landing.
// PROCESS: STATIC_RUNS_PER_TASK.third_run_refused
pub const STATIC_RUNS_A_TASK: usize = 2;

const TOKEN: &str = "STATIC_OK";

// The escape of [`bare_answer`]'s refusal: a token of its own, so that escaping the run count does not escape this too.
const BARE_TOKEN: &str = "CLOSING_BARE_OK";

// The `src` and `step` of the `Phase` line `scripts/gates/closing-checks.sh` writes as it launches `make static`: a `make
// closing-checks T=` is counted by this line, never by its call.
pub(crate) const REACHED: (&str, &str) = ("closing-checks", "static-started");

// What the guard says of a `make static` call it does not simply pass.
#[derive(Debug, PartialEq, Eq)]
enum Said {
    // The call's line carries no task: passed, the pass recorded.
    NoTask,
    // Past the knob: refused, naming the task, its runs and the crates the delta of `tree` changes - the tree its `make` runs in.
    Refused {
        feature: String,
        task: String,
        runs: usize,
        crates: Vec<String>,
        tree: String,
    },
    // Past the knob, escaped by `STATIC_OK` and its reason.
    Escaped(String),
    // Past the knob, `STATIC_OK` with no reason: the escape's own refusal.
    NoReason(String),
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    answer(event, session, &here, &|k| std::env::var(k).ok())
}

// The answers to one call, its environment read through `env`, and each firing recorded.
fn answer(
    event: &Event,
    session: &Session,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Vec<Answer> {
    let said = judge(&event.input, here, env, &delta_crates);
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("static-runs", kind, detail, rule, &event.input, session);
    };
    // every rule's answers together: a call that breaks several hears them all at once
    let mut out = refusals(said, &log);
    out.extend(bare_answer(&event.input, here, env, &log));
    out.extend(order_answer(&event.input, here, env, &log));
    out
}

// A `make closing-checks` with no `T=` of its own ([`own_task`], the reading that marks a line's `own_t`) is refused. It writes no
// launch line, so the count has to read its call, and a start that died at the disk floor, before `make static`, would cost the task a
// run. Refused before it runs, it leaves no end line and is no run; the refusal names the caller's own closing run. It is refused, not
// tied to a launch line of its own, because callers give `T=`, so the refusal costs next to nothing. [`BARE_TOKEN`] with a reason
// escapes, recorded, for a call whose task the pattern misreads or a caller filed under no task; such a call is counted by its call.
// PROCESS: STATIC_RUNS_PER_TASK.bare_closing_refused
fn bare_answer(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    log: &dyn Fn(&str, &str, &str),
) -> Option<Answer> {
    let cmd = input.get("tool_input").map_or("", |t| field(t, "command"));
    if !cmd.contains("closing-checks")
        || !invoked_for_real(cmd).iter().any(|t| t == "closing-checks")
        || own_task(cmd).is_some()
    {
        return None;
    }
    match escape_or_refuse(cmd, BARE_TOKEN) {
        Escape::Escaped(why) => {
            log("escaped", &why, "closing-bare-ok");
            return None;
        }
        Escape::Refused(text) => {
            let rule = format!("{BARE_TOKEN}-no-reason");
            log("blocked", &format!("{BARE_TOKEN} with no reason"), &rule);
            return Some(Answer::Refuse(text));
        }
        Escape::None => {}
    }
    let (feature, task) = filed_at(input, here, env)
        .map(|(_, feature, _, task)| (feature, task))
        .unwrap_or_default();
    log(
        "blocked",
        "make closing-checks with no T=",
        "closing-checks-bare",
    );
    Some(Answer::Refuse(bare(&order::closing_run(
        &feature,
        task.as_deref(),
    ))))
}

fn bare(run: &str) -> String {
    format!(
        "\n\u{1b}[1mBLOCKED (static-runs): `make closing-checks` with no `T=` of its own.\u{1b}[0m\n\n\
Without `T=` its start counts as a `make static` run even if it dies before static (disk floor).\n\
Start `{run}` with run_in_background: true (`T=a,b` for a bundle).\n\n\
Escape: {BARE_TOKEN}=\"<reason, two words or more>\" in the command.\n"
    )
}

// The closing step's order (`order.rs`): a `make decide` told it, a foreground closing check refused, each firing recorded.
fn order_answer(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    log: &dyn Fn(&str, &str, &str),
) -> Option<Answer> {
    let filed = std::cell::OnceCell::new();
    let at = || filed.get_or_init(|| filed_at(input, here, env)).clone();
    let read = || {
        at().map(|(_, _, log, _)| order::rows(input, &log))
            .unwrap_or_default()
    };
    let root = || {
        at().map(|(root, ..)| root.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    // the feature and task the call's own line is filed under: the notice and the refusal name the closing run for them
    let caller = || {
        at().map(|(_, feature, _, task)| (feature, task))
            .unwrap_or_default()
    };
    // whether the caller has a plan section and a `make decide` to do beside a check, which it has only where its tree's review tier
    // is `builder`; the tree is the one the command's `cd` reaches, else the call's cwd
    let beside = || {
        let start = input
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|c| !c.is_empty())
            .map_or(here, Path::new);
        let cmd = input.get("tool_input").map_or("", |t| field(t, "command"));
        let home = env("HOME").unwrap_or_default();
        let tree = run_tree(cmd, start, &home).unwrap_or_else(|| start.to_path_buf());
        l7r_lane_facts::knobs::review_tier_at(&tree).at_builder()
    };
    // a builder, dispatched or the lane runner's headless one; a headless session's transcript is read only when this is asked
    let builder = || {
        let lane = l7r_lane_facts::agent::headless_by(env);
        l7r_lane_facts::context::builder_transcript(input, lane).is_some()
    };
    match order::told(input, &root, &read, &caller, &beside, &builder)? {
        order::Told::Decide(text) => {
            log(
                "noticed",
                "decide-before-closing-checks",
                "decide-before-closing-checks",
            );
            Some(Answer::Notice(text))
        }
        order::Told::Foreground(text) => {
            log(
                "blocked",
                "a closing check in the foreground",
                "closing-check-foreground",
            );
            Some(Answer::Refuse(text))
        }
        order::Told::Escaped(why) => {
            log("escaped", &why, "foreground-ok");
            None
        }
        order::Told::NoReason(text) => {
            let rule = format!("{}-no-reason", order::TOKEN);
            log(
                "blocked",
                &format!("{} with no reason", order::TOKEN),
                &rule,
            );
            Some(Answer::Refuse(text))
        }
    }
}

// A verdict's answers, each firing recorded.
fn refusals(said: Option<Said>, log: &dyn Fn(&str, &str, &str)) -> Vec<Answer> {
    match said {
        None => Vec::new(),
        Some(Said::NoTask) => {
            log("passed", "make static, no task", "no-task");
            Vec::new()
        }
        Some(Said::Escaped(why)) => {
            log("escaped", &why, "static-ok");
            Vec::new()
        }
        Some(Said::NoReason(text)) => {
            log("blocked", "STATIC_OK with no reason", "STATIC_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Some(Said::Refused {
            feature,
            task,
            runs,
            crates,
            tree,
        }) => {
            log(
                "blocked",
                &format!("{feature} {task}: {runs} runs, crates read in {tree}"),
                "third-static",
            );
            vec![Answer::Refuse(refusal(&feature, &task, runs, &crates))]
        }
    }
}

// The tree a call's `make static` runs in: the work tree of the directory its first such `make` stands in, as the walk reads the
// command's `cd`s; None where it stands in no work tree, or the walk finds no such `make`. It is asked because a call is filed, and
// its runs counted, in the session's clone, while a builder's `cd <worktree> && make closing-checks` runs in its worktree: the clone's
// delta would show none of the crates the builder edited. The walk also places a `make -C <dir>` in its directory, so the `-C` is not
// read here as well: it would be joined twice.
// PROCESS: STATIC_RUNS_PER_TASK.third_run_refused
fn run_tree(cmd: &str, start: &Path, home: &str) -> Option<PathBuf> {
    let walk = walk(cmd, Some(&start.to_string_lossy()), "", home);
    let dir = walk
        .targets
        .iter()
        .find(|t| invoked_for_real(&t.head).iter().any(|g| is_run(g)))
        .and_then(|t| t.path.clone())?;
    let top = git_stdout(Path::new(&dir), &["rev-parse", "--show-toplevel"]);
    (!top.is_empty()).then(|| PathBuf::from(top))
}

// The verdict on one hook input: None to pass it silently. `crates` lists the crates a tree's delta changes, asked only to refuse.
fn judge(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    crates: &dyn Fn(&Path) -> Vec<String>,
) -> Option<Said> {
    let cmd = input.get("tool_input").map_or("", |t| field(t, "command"));
    // most Bash calls end here, before any log is read: neither `static` nor `closing-checks`, which runs it, is named
    if !(cmd.contains("static") || cmd.contains("closing-checks"))
        || !invoked_for_real(cmd).iter().any(|t| is_run(t))
    {
        return None;
    }
    let (root, feature, log, task) = filed_at(input, here, env)?;
    let Some(task) = task else {
        return Some(Said::NoTask);
    };
    let lines = rows(&log, &task);
    // The raw log is read, every start as written: `marks::live_starts`, the view with undone starts taken out, would date the count
    // from the start made after an undo, which would make `make task-unstart` an escape with no reason recorded. An `unstart` row
    // names its feature and task under `unstart`, so `runs` reads it as no start of any task.
    let starts =
        std::fs::read_to_string(common_git_dir(&root).join(l7r_records::features::marks::STARTS))
            .unwrap_or_default();
    let runs = runs(
        &lines,
        &starts,
        &feature,
        &task,
        field(input, "tool_use_id"),
    );
    if runs < STATIC_RUNS_A_TASK {
        return None;
    }
    Some(match escape_or_refuse(cmd, TOKEN) {
        Escape::Escaped(why) => Said::Escaped(why),
        Escape::Refused(text) => Said::NoReason(text),
        Escape::None => {
            let start = input
                .get("cwd")
                .and_then(Value::as_str)
                .filter(|c| !c.is_empty())
                .map_or(here, Path::new);
            let home = env("HOME").unwrap_or_default();
            let tree = run_tree(cmd, start, &home).unwrap_or(root);
            Said::Refused {
                feature,
                task,
                runs,
                crates: crates(&tree),
                tree: tree.to_string_lossy().into_owned(),
            }
        }
    })
}

// A target that is a run of `make static`: itself, or `make closing-checks`, which runs it beside `make hooks-test` and `make quick`.
// That is one run, counted once: by its launch line where it names its own `T=`, else by its call.
// PROCESS: STATIC_RUNS_PER_TASK.reached_runs_counted
fn is_run(target: &str) -> bool {
    target == "static" || target == "closing-checks"
}

fn text<'a>(line: &'a Value, k: &str) -> &'a str {
    line.get(k).and_then(Value::as_str).unwrap_or("")
}

// A time as one form compares: `task-starts.jsonl`'s `utc` is to the second (`...:26Z`) and a log line's `t` to the millisecond
// (`...:26.500Z`), and as strings `.` sorts before `Z`, so a second's stamp is written `.000Z`.
fn stamp(t: &str) -> String {
    match t.strip_suffix('Z') {
        Some(head) if !head.contains('.') => format!("{head}.000Z"),
        _ => t.to_owned(),
    }
}

// The rows of the event log `log` that [`runs`] asks of `task`, the others never held (S1870): its landings, its launch lines, and its
// runs with the lines that say they ran.
fn rows(log: &Path, task: &str) -> Vec<Value> {
    let mut ran: HashSet<String> = HashSet::new();
    let kept = pick_jsonl(log, &mut |line| {
        if !line.contains(task) && !ran.iter().any(|id| line.contains(id.as_str())) {
            return None;
        }
        let row: Value = serde_json::from_str(line).ok()?;
        let id = text(&row, "id");
        let asked = match text(&row, "ev") {
            "Phase" => ["end", REACHED.1].contains(&text(&row, "step")),
            "PreToolUse" if text(&row, "task") == task => {
                let makes = row.get("makes").and_then(Value::as_array);
                let mut makes = makes.into_iter().flatten().filter_map(Value::as_str);
                (is_run(text(&row, "make")) || makes.any(is_run)) && ran.insert(id.to_owned())
            }
            "PostToolUse" | "PostToolUseFailure" => ran.contains(id),
            _ => false,
        };
        asked.then_some(row)
    });
    kept.unwrap_or_default()
}

// The task's `make static` runs the log records since its last landing, else its first start for `feature`, else ever; `own` is the
// call being judged, never counted.
// PROCESS: STATIC_RUNS_PER_TASK.count_from_landing
// PROCESS: STATIC_RUNS_PER_TASK.reached_runs_counted
// PROCESS: STATIC_RUNS_PER_TASK.whole_task_counted
fn runs(lines: &[Value], starts: &str, feature: &str, task: &str, own: &str) -> usize {
    let landed = lines
        .iter()
        .filter(|l| {
            text(l, "ev") == "Phase"
                && text(l, "step") == "end"
                && l.get("landed") == Some(&Value::Bool(true))
                && l.get("tasks")
                    .and_then(Value::as_array)
                    .is_some_and(|ts| ts.iter().any(|t| t == task))
        })
        .map(|l| stamp(text(l, "t")))
        .max();
    // after a landing, strictly; from a start, the start's own second on
    let since = landed.map(|t| (t, false)).or_else(|| {
        starts
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
            .find(|e| text(e, "feature") == feature && text(e, "task") == task)
            .map(|e| (stamp(text(&e, "utc")), true))
    });
    let ran: HashSet<&str> = lines
        .iter()
        .filter(|l| ["PostToolUse", "PostToolUseFailure"].contains(&text(l, "ev")))
        .map(|l| text(l, "id"))
        .collect();
    let after = |l: &Value| {
        let t = stamp(text(l, "t"));
        since
            .as_ref()
            .is_none_or(|(s, from)| t > *s || (*from && t == *s))
    };
    // a `make closing-checks` naming its own `T=` (`own_t`) is counted by the line its script writes as it launches `make static`,
    // never by its call, whose end line comes back at once even where the run dies before static
    let reached = |l: &Value| {
        text(l, "ev") == "Phase"
            && (text(l, "src"), text(l, "step")) == REACHED
            && text(l, "task") == task
    };
    let own_t = |l: &Value| l.get("own_t") == Some(&Value::Bool(true));
    let counts = |m: &str| m == "static" || m == "closing-checks";
    let names_run = |l: &Value| {
        let named = |m: &str| counts(m) && !(m == "closing-checks" && own_t(l));
        named(text(l, "make"))
            || l.get("makes")
                .and_then(Value::as_array)
                .is_some_and(|ms| ms.iter().any(|m| m.as_str().is_some_and(named)))
    };
    lines
        .iter()
        .filter(|l| {
            let id = text(l, "id");
            let call = text(l, "ev") == "PreToolUse"
                && text(l, "task") == task
                && names_run(l)
                && id != own
                && ran.contains(id);
            (call || reached(l)) && after(l)
        })
        .count()
}

// The crates the delta of the tree `root` changes: the files `git diff --name-only` of `develop`'s merge base names, and the
// untracked ones, each under `rust/` mapped to the nearest directory above it whose `Cargo.toml` is a package's.
fn delta_crates(root: &Path) -> Vec<String> {
    let base = l7r_os::work_base::merge_base(root);
    let mut paths = String::new();
    if !base.is_empty() {
        // on a private index: a work-tree diff takes the tree's index lock where an entry is stale
        let at = root.to_string_lossy();
        paths = ask_git_private(Path::new("/"), &at, &["diff", "--name-only", &base]).out;
    }
    paths.push('\n');
    paths.push_str(&l7r_base::untracked::lines(root));
    crates_of(root, paths.lines())
}

#[must_use]
pub fn crates_of<'a>(root: &Path, paths: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out = BTreeSet::new();
    for p in paths.filter(|p| p.starts_with("rust/")) {
        let found = Path::new(p).ancestors().skip(1).find(|a| {
            std::fs::read_to_string(root.join(a).join("Cargo.toml"))
                .is_ok_and(|t| t.contains("[package]"))
        });
        if let Some(c) = found {
            out.insert(c.to_string_lossy().into_owned());
        }
    }
    out.into_iter().collect()
}

// The refusal: the count, the crate-scoped checks as one command, `make static` once before the landing, the escape. The crates are
// named once in one command because a few lines for each crate made a message of thousands of characters; its longest case, every
// crate of the workspace, is held by `rust/guard/src/suite_tools/messages/worst.rs`. Where it finds no crate it says what it measured.
// The tree is named on the guard log's line and never in the message, whose key a path would change at every run.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn refusal(feature: &str, task: &str, runs: usize, crates: &[String]) -> String {
    let checks = if crates.is_empty() {
        "  make quick   (this tree has no Rust crate change against its merge base with develop, uncommitted edits included)\n"
            .to_owned()
    } else {
        format!("  make crate-checks CRATE=\"{}\"\n", crates.join(" "))
    };
    let run = order::closing_run(feature, Some(task));
    format!(
        "\n\u{1b}[1mBLOCKED: {task} of {feature} has run `make static` {runs} times since its last landing.\u{1b}[0m\n\n\
While iterating, run:\n\n{checks}\n\
then `make static` once before your hand-in, or `{run}` in the background. A landing resets it.\n\n\
Escape: {TOKEN}=\"<reason, two words or more>\" in the command.\n"
    )
}

#[cfg(test)]
mod tests;
