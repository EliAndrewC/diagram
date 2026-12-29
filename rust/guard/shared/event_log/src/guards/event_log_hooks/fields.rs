// The fields of a line beyond its base: a tool call's own ([`tool_fields`]), a background run's ([`run_fields`], and [`notice_end`]
// for its end), the files that a Bash call wrote ([`bash_writes`]), and what an agent cost ([`agent_cost`]).

use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use fancy_regex::Regex;
use karo_text::regex::Lazy;
use serde_json::{Map, Value};

use karo_lane_facts::{context::call_of, context::Call};

use super::{
    digest, first_group, first_of, heading_only, make_target, or_empty, re, text_of, truthy,
    EDIT_TOOLS, MANIFEST, TASK, UNIT,
};

pattern!(TOOL_USE, r"<tool-use-id>([^<]+)</tool-use-id>");
pattern!(TASK_ID, r"<task-id>([^<]+)</task-id>");
pattern!(STATUS, r"<status>([^<]+)</status>");
pattern!(SUMMARY, r"<summary>([^<]*)</summary>");
pattern!(EXIT_CODE, r"exit code (-?\d+)");
pattern!(BLOCKS_LINE, r"(?m)^Blocks:[ \t]*(\S[^\n]*?)[ \t]*$");
// `=` is left out of a path's characters because a prompt may name the bundle `BUNDLE=<file>`, and a mark that held the key would
// not be the end of the bundle's path
pattern!(
    REVIEW_BUNDLE,
    r#"([^\s`"'<>)=]*karo-lane/reviews/[^\s`"'<>)=]+\.md)"#
);
// The lane review bundle that a prompt reads, its path alone: the Agent line's `bundle`, which `lane_wake::owed::logged` matches as
// the end of the owed bundle's path. A test of the gate's asks it of the lane's own review prompts, so that the two stay in step.
#[must_use]
pub fn review_bundle(prompt: &str) -> Option<String> {
    first_group(&REVIEW_BUNDLE, prompt)
}

gated!(
    BLOCKS_ENV,
    |t| t.contains("KARO_BLOCKS="),
    r#"\bKARO_BLOCKS=(?:"([^"]*)"|'([^']*)'|(\S+))"#
);

// The task that a command's own `T=` names. A heredoc's body is left out, since it is text written to a file. The line's `own_t`
// and the static-runs guard's refusal of a bare `make closing-checks` share this one reading.
#[must_use]
pub fn own_task(command: &str) -> Option<String> {
    first_of(&TASK, &karo_text::shape::strip_heredocs(command))
}

// The task that a dispatch's or a page's brief says is waiting on this work, from its line `Blocks: <feature> T<n>`, `Blocks: T<n>`
// or `Blocks: none`, as written. The task time breakdown books by it.
#[must_use]
pub fn blocks_line(text: &str) -> Option<String> {
    first_group(&BLOCKS_LINE, text)
}

// The same said by a command, `KARO_BLOCKS=<feature>:T<n>` (or quoted, `"451 T5"`, or `none`), its `:` read as a space.
fn blocks_env(command: &str) -> Option<String> {
    let c = BLOCKS_ENV.captures(command)?;
    let v = (1..=3).find_map(|i| c.get(i))?.as_str();
    Some(v.replace(':', " ").trim().to_owned())
}

gated!(
    T_ARGS,
    |t| t.contains("T="),
    r#"\bT=(?:"([^"]*)"|'([^']*)'|(\S+))"#
);
// the first group is the name of a done ref, the second that of a task branch (`task/<feature>-<T1>[+<T2>...]`, bare or under
// `refs/heads/`); a `task/` directory inside a path does not match. `karo_lane_facts::ref_names::names` reads the tasks from each
gated!(
    HAND_IN_REF,
    |t| t.contains("refs/karo/done/") || t.contains("task/"),
    r"\brefs/karo/done/(\d+[\w-]*)|(?:\brefs/heads/|(?<![\w/.-]))task/(\d+[\w+-]*)"
);
pattern!(A_TASK, r"^[ST]\d+[a-z]?$");

// The task ids that the hand-in refs in `command` name: each done ref's and each task branch's, in order, without the feature. A
// name with no `T<n>` in it gives none.
fn hand_in_tasks(command: &str) -> Vec<String> {
    use karo_text::names::DONE_REFS;
    HAND_IN_REF
        .captures_iter(command)
        .map_while(Result::ok)
        .flat_map(|c| match (c.get(1), c.get(2)) {
            (Some(done), _) => {
                karo_lane_facts::ref_names::names(&format!("{DONE_REFS}{}", done.as_str()))
            }
            (None, branch) => karo_lane_facts::ref_names::names(&format!(
                "{}{}",
                karo_lane_facts::ref_names::TASK_BRANCHES,
                branch.map_or("", |m| m.as_str())
            )),
        })
        .filter_map(|name| name.rsplit_once('-').map(|(_, t)| t.to_owned()))
        .filter(|t| A_TASK.is_match(t).unwrap_or(false))
        .collect()
}

// The tasks that a main session's call names itself, in order, each once. For a Bash command they are every `T=` value outside its
// heredocs (`T=T5`, `T=T5,T6`, `T="T5 T6"`), else the tasks of the done refs (`refs/karo/done/451-T5`) and task branches
// (`task/451-T5+T6`) it names. For an Agent call they are the task ids of its description, else of its prompt's first line
// (`BUILDER-BRIEF 451 T5,T6`), else of its `Blocks:` line. A call that names none, and any other tool, gives none.
//
// The writer puts them on the session's own line as `names`, and `make task-time` books the call by them: the session that directs
// many builders has one last started task, which says nothing of which task a call is for. For a line written before the field,
// `make task-time` asks this same function of the transcript's call. It is asked of the main session's calls only, since a
// builder's `make plan-section T=<another>` reads another task's section for its own.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
#[must_use]
pub fn session_names(tool: &str, input: &Value) -> Vec<String> {
    let field = |k: &str| text_of(input.get(k));
    let ids = |text: &str| -> Vec<String> {
        super::TASK_NAMED
            .captures_iter(text)
            .map_while(Result::ok)
            .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
            .collect()
    };
    let named: Vec<String> = match tool {
        "Bash" => {
            let command = karo_text::shape::strip_heredocs(&field("command"));
            let given: Vec<String> = T_ARGS
                .captures_iter(&command)
                .map_while(Result::ok)
                .filter_map(|c| (1..=3).find_map(|i| c.get(i)).map(|m| ids(m.as_str())))
                .flatten()
                .collect();
            if given.is_empty() {
                hand_in_tasks(&command)
            } else {
                given
            }
        }
        "Agent" => {
            let prompt = field("prompt");
            let head = prompt.lines().next().unwrap_or_default();
            [
                ids(&field("description")),
                ids(head),
                blocks_line(&prompt).map_or_else(Vec::new, |b| ids(&b)),
            ]
            .into_iter()
            .find(|v| !v.is_empty())
            .unwrap_or_default()
        }
        _ => Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    for t in named {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

// The digests of the full lines that an Edit added and cut, as `adds` and `cuts` on its `PostToolUse` line, read from the file as
// the Edit left it. By them a landing holds a file that another task edited too only where its own diff carries one of those lines.
// None are written for a `replace_all`, a file that cannot be read, or a `new_string` that is empty or not found exactly once in
// it.
fn edit_lines(out: &mut Map<String, Value>, ti: &Map<String, Value>, payload: &Value, new: &str) {
    if text_of(payload.get("hook_event_name")) != "PostToolUse"
        || ti.get("replace_all").is_some_and(truthy)
    {
        return;
    }
    let Ok(after) = std::fs::read_to_string(text_of(ti.get("file_path"))) else {
        return;
    };
    let old = text_of(ti.get("old_string"));
    if let Some(lines) = karo_records::features::touch::edit_lines_of(&after, &old, new) {
        out.insert("adds".into(), Value::from_iter(lines.adds));
        out.insert("cuts".into(), Value::from_iter(lines.cuts));
    }
}

// The fields a tool's own call adds to its line.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
pub(super) fn tool_fields(
    out: &mut Map<String, Value>,
    tool: &str,
    ti: &Map<String, Value>,
    payload: &Value,
) {
    // a main session's own call: the tasks it names itself, beside `task`, which is the one the line is filed under
    if !payload.get("agent_id").is_some_and(truthy) {
        let names = session_names(tool, &Value::Object(ti.clone()));
        if !names.is_empty() {
            out.insert("names".into(), Value::from(names));
        }
    }
    if tool == "Bash" {
        let command = text_of(ti.get("command"));
        // every target, where the call runs more than one: `make` holds the first alone, so a guard that counts the runs of
        // `static` would miss the one in `make rust-test CRATE=x && make static`
        let mut all: Vec<String> = Vec::new();
        for t in karo_base::make::invoked(&command) {
            if !all.contains(&t) {
                all.push(t);
            }
        }
        let target = all.first().cloned().unwrap_or_default();
        out.extend(blocks_env(&command).map(|b| ("blocks".to_owned(), Value::from(b))));
        // PROCESS: STATIC_RUNS_PER_TASK.reached_runs_counted
        // whether a closing run names its own task. The static-runs guard counts such a run by the line that the run's script
        // writes under that task, and one that names none by this call's own line
        if all.iter().any(|t| t == "closing-checks") && own_task(&command).is_some() {
            out.insert("own_t".into(), Value::Bool(true));
        }
        if all.len() > 1 {
            out.insert("makes".into(), Value::from(all));
        }
        if !target.is_empty() {
            if ["tick", "task-start", "decide", "land"].contains(&target.as_str()) {
                if let Some(task) = own_task(&command) {
                    out.insert("make".into(), Value::from(target.clone()));
                    out.insert("task".into(), Value::from(task));
                    return;
                }
            }
            out.insert("make".into(), Value::from(target));
        }
    } else if EDIT_TOOLS.contains(&tool) {
        let path = ti
            .get("file_path")
            .filter(|v| truthy(v))
            .or_else(|| ti.get("notebook_path").filter(|v| truthy(v)));
        out.insert("path".into(), or_empty(path));
        if tool == "Edit" {
            out.insert(
                "old".into(),
                Value::from(digest(&text_of(ti.get("old_string")))),
            );
            let new = text_of(ti.get("new_string"));
            out.insert("new".into(), Value::from(digest(&new)));
            edit_lines(out, ti, payload, &new);
            if heading_only(&new) {
                out.insert("heading".into(), Value::Bool(true));
            }
        } else if tool == "Write" {
            out.insert(
                "new".into(),
                Value::from(digest(&text_of(ti.get("content")))),
            );
        }
    } else if tool == "Agent" {
        out.insert(
            "agent".into(),
            ti.get("subagent_type")
                .filter(|v| truthy(v))
                .cloned()
                .unwrap_or_else(|| Value::from("general-purpose")),
        );
        let prompt = text_of(ti.get("prompt"));
        out.extend(blocks_line(&prompt).map(|b| ("blocks".to_owned(), Value::from(b))));
        if let Some(m) = first_group(&MANIFEST, &prompt) {
            out.insert("manifest".into(), Value::from(m));
        }
        if let Some(u) = first_group(&UNIT, &prompt) {
            out.insert(
                "unit".into(),
                Value::from(u.trim_end_matches([',', ';', '.'])),
            );
        }
        // the bundle marks that a review has been dispatched. `lane_wake::owed::logged` reads it for a dispatch that the asking
        // session's own transcript does not hold: one made before a resume, by another session, or by one of its agents
        if let Some(b) = review_bundle(&prompt) {
            out.insert("bundle".into(), Value::from(b));
        }
        if prompt.contains("REVIEW_ROUNDS_OK=") {
            out.insert("waiver".into(), Value::from(1));
        }
        if let Some(aid) = payload
            .get("tool_response")
            .and_then(|r| r.get("agentId"))
            .filter(|v| truthy(v))
        {
            out.insert("aid".into(), aid.clone());
        }
    }
}

// A background run's fields. A call sent to the background has `bg` on its `PostToolUse`, the id by which the run's notice and a
// stop's list name it. A `Stop` or `SubagentStop` has `inflight`, each background run still going as `{id, type}` and, for a shell,
// its make target, so that a wait after the stop is booked to the runs it waited on. An empty list is written, since the reader
// books by nothing being in flight; a payload with no list writes none.
pub(super) fn run_fields(out: &mut Map<String, Value>, ev: &str, payload: &Value) {
    if matches!(ev, "PostToolUse" | "PostToolUseFailure") {
        bash_writes(out, payload);
    }
    if ev == "PostToolUse" {
        if let Some(bg) = payload
            .get("tool_response")
            .and_then(|r| r.get("backgroundTaskId"))
            .filter(|v| truthy(v))
        {
            out.insert("bg".into(), bg.clone());
        }
    } else if ev == "Stop" || ev == "SubagentStop" {
        if let Some(tasks) = payload.get("background_tasks").and_then(Value::as_array) {
            let runs = tasks
                .iter()
                .map(|r| {
                    let mut run = Map::new();
                    run.insert("id".into(), or_empty(r.get("id")));
                    run.insert("type".into(), or_empty(r.get("type")));
                    let target = make_target(&text_of(r.get("command")));
                    if !target.is_empty() {
                        run.insert("make".into(), Value::from(target));
                    }
                    Value::Object(run)
                })
                .collect();
            out.insert("inflight".into(), Value::Array(runs));
        }
    }
}

// The files that a Bash call wrote, as `writes` on the line of its end: what [`written`](karo_tree_walk::tree::written::written)
// says the command wrote, each an absolute path. By them the closing checks and a landing tell which task changed a file; without
// them a file written by a redirect or `sed -i` is nobody's. The readers match a path exactly and never by its start, since a
// directory would claim every file under it. A call that wrote nothing has no field.
//
// It is written on `PostToolUse` and `PostToolUseFailure` (a `sed -i F && make rust-test` whose test fails has still written F) and
// never on the start, since a started call may yet be refused. The end of a call sent to the background comes at its launch, before
// its command has run: its writes are named all the same, since they are read from the command, but for a file that a Python
// program has yet to make, which is missed.
//
// For a Python program the walk knows only the directory it runs in, so the files are those that its string literals name and that
// stand on disk at the call's end. A literal that is only read, or is joined onto a base that the program computes, names nothing.
// The reading leans toward too few names: one too many sets the caller's own file apart in the closing checks, which then pass
// without judging it, and one too few only costs a saving.
//
// No other guard's walk can be reused, since each hook event is a process of its own and those guards run on `PreToolUse`. It adds
// about 1 ms to a Bash call's end, nearly all of it the walk's patterns compiled at first use.
// PROCESS: HOOK_EVENTS_LOGGED.writes_named
// PROCESS: HOOK_EVENTS_LOGGED.program_writes_named
fn bash_writes(out: &mut Map<String, Value>, payload: &Value) {
    if text_of(payload.get("tool_name")) != "Bash" {
        return;
    }
    let command = text_of(payload.pointer("/tool_input/command"));
    if command.trim().is_empty() {
        return;
    }
    let cwd = text_of(payload.get("cwd"));
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    let paths = karo_tree_walk::tree::written::written(&command, &cwd, &home);
    if !paths.is_empty() {
        out.insert("writes".into(), Value::from(paths));
    }
}

// How long a stop waits for its agent's reply to reach the transcript. Claude Code writes a transcript's rows on a timer, so at
// `SubagentStop` the last call's rows are often not on disk yet, and without a wait most stops would leave that call out of `tok`.
// They land while the hook still runs, the latest seen after 89 ms; the wait is some ten times that, and past it what is on disk is
// counted.
const REPLY_WAIT: Duration = Duration::from_millis(1000);
// How often the wait looks again: each look reads only the bytes appended since the last.
const REPLY_POLL: Duration = Duration::from_millis(5);

// What an agent cost, on its `SubagentStop` line. `tok` is its transcript's `in`, `cached`, `created` and `out` tokens; `adv` is
// the same four of its advisor calls, which `tok` leaves out ([`advisor_of`]), zero where it made none; `ctx` is the context of its
// last call.
//
// Each model call counts once. A streamed reply is several `assistant` rows of one `message.id`, the last holding the whole output,
// so the last row of an id stands for the call: a sum over the rows would count its tokens several times. The whole file is read,
// because a resumed agent's file holds every earlier run and the readers keep the last line of each `aid`.
//
// The reply's row is waited for ([`REPLY_WAIT`]). The transcript is the payload's `agent_transcript_path`, else the one beside the
// session's. Where none is readable, or it holds no call, nothing is written: the hook never refuses.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
pub(super) fn agent_cost(out: &mut Map<String, Value>, payload: &Value) {
    agent_cost_within(out, payload, REPLY_WAIT);
}

// [`agent_cost`], waiting at most `wait` for the reply.
pub(super) fn agent_cost_within(out: &mut Map<String, Value>, payload: &Value, wait: Duration) {
    use karo_lane_facts::{context::context, context::own_transcript};
    use std::io::Read as _;
    let own = text_of(payload.get("agent_transcript_path"));
    let path = if own.is_empty() {
        own_transcript(
            &text_of(payload.get("transcript_path")),
            &text_of(payload.get("agent_id")),
        )
    } else {
        Some(own.into())
    };
    let Some(mut file) = path.as_ref().and_then(|p| std::fs::File::open(p).ok()) else {
        return;
    };
    let said = text_of(payload.get("last_assistant_message"));
    let said = said.trim();
    let start = Instant::now();
    let mut tally = Tally::default();
    // the bytes read past the last whole row
    let mut rest: Vec<u8> = Vec::new();
    let mut chunk = vec![0; 1 << 16];
    loop {
        // what was appended since the last look, a chunk at a time: a 50 MB transcript is streamed, never held whole
        while let Ok(n @ 1..) = file.read(&mut chunk) {
            rest.extend_from_slice(&chunk[..n]);
            // the last newline is looked for in the new bytes alone, so a row longer than a chunk is not scanned again each chunk
            let Some(i) = chunk[..n].iter().rposition(|&b| b == b'\n') else {
                continue;
            };
            let whole = rest.len() - n + i + 1;
            for row in rest[..whole].split(|&b| b == b'\n') {
                tally.row(row);
            }
            rest.drain(..whole);
        }
        if said.is_empty() || tally.replied(said) || start.elapsed() >= wait {
            break;
        }
        std::thread::sleep(REPLY_POLL);
    }
    // a last row with no newline counts too
    tally.row(&rest);
    if tally
        .calls
        .iter()
        .all(|c| c.input + c.cached + c.created + c.out == 0)
    {
        return;
    }
    out.insert("tok".into(), summed(&tally.calls));
    out.insert("adv".into(), summed(&tally.adv));
    if let Some(ctx) = path.as_deref().and_then(context) {
        out.insert("ctx".into(), Value::from(ctx));
    }
}

// `calls`' `in`, `cached`, `created` and `out` tokens, each summed.
fn summed(calls: &[Call]) -> Value {
    let n = |f: fn(&Call) -> u64| calls.iter().map(f).sum::<u64>();
    serde_json::json!({"in": n(|c| c.input), "cached": n(|c| c.cached), "created": n(|c| c.created), "out": n(|c| c.out)})
}

// The tokens of an `assistant` row's advisor calls: the entries of its `usage.iterations` of type `advisor_message`, summed. The
// row's top-level usage, which [`call_of`] reads, sums the agent's own iterations and leaves the advisor's out. Only a row that
// holds the type's name is parsed again, so that a transcript with no advisor call costs nothing more.
fn advisor_of(row: &[u8]) -> Call {
    const NEEDLE: &[u8] = b"advisor_message";
    let parsed = row
        .windows(NEEDLE.len())
        .any(|w| w == NEEDLE)
        .then(|| serde_json::from_slice::<Value>(row).ok())
        .flatten();
    parsed
        .as_ref()
        .and_then(|v| v.pointer("/message/usage/iterations"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|i| i.get("type").and_then(Value::as_str) == Some("advisor_message"))
        .fold(Call::default(), |a, i| {
            let n = |k: &str| i.get(k).and_then(Value::as_u64).unwrap_or(0);
            Call {
                input: a.input + n("input_tokens"),
                cached: a.cached + n("cache_read_input_tokens"),
                created: a.created + n("cache_creation_input_tokens"),
                out: a.out + n("output_tokens"),
                ..a
            }
        })
}

// What an agent's transcript rows have shown so far: each model call once, its advisor calls' tokens beside it (`adv`, at the same
// index), and the last `assistant` row since the last `user` row, which is the reply once that is on disk.
#[derive(Default)]
struct Tally {
    calls: Vec<Call>,
    adv: Vec<Call>,
    at: HashMap<String, usize>,
    last: Vec<u8>,
}

impl Tally {
    fn row(&mut self, row: &[u8]) {
        // a `user` row (a prompt, a tool's result) as Claude Code writes it: what came before it answers no later prompt
        const USER: &[u8] = br#""type":"user""#;
        if let Some(c) = call_of(row) {
            self.last = row.to_vec();
            let adv = advisor_of(row);
            // a row naming no id is a call of its own
            if let Some(&i) = self.at.get(&c.id).filter(|_| !c.id.is_empty()) {
                self.calls[i] = c;
                self.adv[i] = adv;
            } else {
                self.at.insert(c.id.clone(), self.calls.len());
                self.calls.push(c);
                self.adv.push(adv);
            }
        } else if row.windows(USER.len()).any(|w| w == USER) {
            self.last.clear();
        }
    }

    // Whether the last row is the reply: it has a `text` block that the agent's last message ends with. A reply of several blocks
    // is their text joined, so the end is compared and not the whole.
    fn replied(&self, said: &str) -> bool {
        let Ok(row) = serde_json::from_slice::<Value>(&self.last) else {
            return false;
        };
        row.pointer("/message/content")
            .and_then(Value::as_array)
            .is_some_and(|blocks| {
                blocks.iter().any(|b| {
                    let text = text_of(b.get("text"));
                    let text = text.trim();
                    !text.is_empty() && said.ends_with(text)
                })
            })
    }
}

// What a completion notice gives its `BgEnd` line: `id` (the launching call's `<tool-use-id>`), `bg` (its `<task-id>`), `status`
// and `exit`. The exit is the last `exit code N` of the summary, since the description quoted before it is free text; there is none
// where the run was stopped or its session ended.
//
// None for a prompt that does not open as a notice, such as one the GM typed that quotes one, and for a notice that names no
// launching call. None for an agent's notice too, whose `SubagentStop` is its end. An agent's notice usually names its launching
// call as a shell's does, so the summary's `Agent "` tells it apart; [`bg_end`](super::bg_end) also drops a notice whose launch
// line is an Agent call. Every other notice ends a run that the session can wait on: a shell's, a workflow's, a Monitor's stream.
// Only the tags before a `<result>` are read, since an agent's result is free text and can quote another notice.
pub(super) fn notice_end(prompt: &str) -> Option<Map<String, Value>> {
    let body = prompt.trim_start().strip_prefix("<task-notification>")?;
    let head = body.split("<result>").next().unwrap_or(body);
    let head = head.split("</task-notification>").next().unwrap_or(head);
    let id = first_group(&TOOL_USE, head)?;
    let summary = first_group(&SUMMARY, head).unwrap_or_default();
    if summary.starts_with("Agent \"") {
        return None;
    }
    let mut out = Map::new();
    out.insert("id".into(), Value::from(id));
    for (key, p) in [("bg", &TASK_ID), ("status", &STATUS)] {
        if let Some(v) = first_group(p, head) {
            out.insert(key.into(), Value::from(v));
        }
    }
    let code = EXIT_CODE
        .captures_iter(&summary)
        .map_while(Result::ok)
        .last()
        .and_then(|c| c.get(1).and_then(|m| m.as_str().parse::<i64>().ok()));
    if let Some(code) = code {
        out.insert("exit".into(), Value::from(code));
    }
    Some(out)
}
