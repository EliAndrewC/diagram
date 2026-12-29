// PROCESS: HOOK_EVENTS_LOGGED
//
// `event-log-hooks`: one line for each hook event in the feature's event log, so that where a feature's time went is counted and
// not remembered (`make feature-report` and `make where-time` read it). It never refuses and never prints: a hook that adds a line
// to every tool call must not be able to stop one. `read.rs` is the reading half.
//
// A line is one JSON object, written to `<git common dir>/karo-events/<feature dir>.jsonl` (`_unassigned.jsonl` with no feature) of
// the session's clone, or of the tree the call ran in where the session has none ([`tree_of`]). A clone's git directory outlives
// its sessions, and `make feature-report` reads every clone's log for the feature. `filed.rs` says which feature's log a line goes
// to, and its task. The fields:
//
// - `t` (UTC), `sid` (the session) and `ev` (the event), on every line.
// - `tool`, `id` (the `tool_use_id`), `cat` ([`category`]) and `ms` (how long the call took, on its `PostToolUse`).
// - `by`: the subagent whose tool call it is. `tree`: the tree that agent's builder brief named (`dispatches.rs`).
// - `make`: a Bash call's first make target. `makes`: every target, where it runs more than one.
// - `task`: the task the line is booked to. `names`: the tasks that a main session's own call names itself.
// - `fallback`: nothing on the line named its feature, which is only feature.json's.
// - `path`, and the digests `old` and `new` of an Edit's strings, by which a reversal is seen; `heading`: the Edit wrote a heading
//   alone.
// - `agent`, `aid`, `manifest`, `unit` and `waiver`: an agent's type and id, the MANIFEST and the unit its prompt names, and a
//   check round that its prompt says was waived.
// - `gm`: whether a prompt is one the GM typed, and not a notification.
// - `verdict`: a returned agent's verdict word, or `clean` or `findings`.
// - `bg`: the task id of a run sent to the background. `inflight`: the background runs still going at a stop.
// - `tok`, `adv` and `ctx`: what an agent cost, on its `SubagentStop` ([`fields::agent_cost`]).
//
// `fields.rs` writes a few more, each said there. Two kinds of line are no hook event's own: `BgEnd`, the end of a background run
// ([`bg_end`]), and `Phase`, a step of a gate tool ([`append_row`]) or something a guard records in the same form, such as the soft
// cap's stop (`soft_cap.rs`). The readers set both aside from the stream of events, in which the gap from one `PostToolUse` to the
// next `PreToolUse` is the model's own time.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use karo_text::regex::Lazy;
use serde_json::{Map, Value};

use karo_base::make;
use karo_check_rounds::checks::{self, arbiter::REVIEW_CHECKS};
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log::civil;
use karo_os::session::Session;
use karo_os::sha1;

// PROCESS: HOOK_EVENTS_LOGGED.event_a_line
pub const GUARD: Guard = Guard {
    name: "event-log-hooks",
    events: &[
        "PreToolUse",
        "PostToolUse",
        "SubagentStart",
        "SubagentStop",
        "UserPromptSubmit",
        "Stop",
        "PostToolUseFailure",
        "",
    ],
    matcher: "*",
    decide,
};

const RECORD_CHECKS: &[&str] = &[
    "quote-check",
    "record-format",
    "source-applicability",
    "source-reader",
    "record-style",
    "translation-check",
    "intro-check",
    "modal-form",
    "modal-research",
    "modal-depiction",
];
const EDIT_TOOLS: [&str; 4] = ["Edit", "Write", "NotebookEdit", "MultiEdit"];

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

macro_rules! pattern {
    ($name:ident, $p:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re($p));
    };
}

// A pattern asked of every command, built only for a text that `could` hold a match (`karo_text::regex::Lazy`).
macro_rules! gated {
    ($name:ident, $could:expr, $p:expr) => {
        static $name: Lazy = Lazy::new($could, || re($p));
    };
}

pattern!(MANIFEST, r#"(/[^\s`"'<>)]*MANIFEST\.md)"#);
pattern!(
    FINDING_COUNT,
    r"\b[1-9]\d*\s+(?:findings?|unfootnoted|EDITs?|DOES-NOT-SUPPORT|DRIFTED|MISLABELED|FIX|VOCABULARY|SESSION NOTE|HISTORY)\b"
);
pattern!(CLEAN_SAID, r"(?i)\b(?:nothing to act on|no findings)\b");
pattern!(
    UNIT_SUMMARY,
    r"(?m)^[a-z-]+: \S+ - [A-Z]+ \d+ findings?;.*$"
);
pattern!(
    EMPTY_SAID,
    r"(?i)\blists no (?:changed pages|claims|units)\b|\bbundle (?:was|is) (?:built )?empty\b"
);
pattern!(
    VERDICT,
    r#"\b(NOT-REVIEWABLE|NOT[\s*_`"']+FAITHFUL|CHANGES REQUIRED|BLOCKED|FAITHFUL|CLEAR|NEEDS-WORK|PASS|FAIL)\b"#
);
pattern!(
    RECORDED,
    r"(?mi)\brecorded (PASS|NEEDS-WORK|NOT-REVIEWABLE) for\b|^\s*VERDICT:\s*(pass|needs-work|not-reviewable)\b"
);
pattern!(
    VERDICT_LINE,
    r"(?mi)^\s*VERDICT:\s*(pass|fail|needs-work|not-reviewable)\b"
);
// the verdict of one unit in a message-check's reply: a word after the unit's 16-digit hex key (`128dbdc56a2276e4 FAIL`) or after a
// FIDELITY or BREVITY label (`- **BREVITY:** FAIL`), never a word that the reply only quotes
pattern!(
    UNIT_VERDICT,
    r"(?:\b[0-9a-f]{16}\b`?|\b(?:FIDELITY|BREVITY))[*:\s]*(PASS|FAIL)\b"
);
pattern!(NUMBER, r"\b\d+\b");
// a command's `T=`, quoted or not; of a list (`T="T1,T2"`), the first task only
gated!(TASK, |t| t.contains("T="), r#"\bT=["']?([ST]\d+[a-z]?)\b"#);
// the `T<n>` an agent's brief names (`451 T07: ...`)
gated!(TASK_NAMED, names_task, r"\b([ST]\d+[a-z]?)\b");
pattern!(UNIT, r"\bUNIT:\s*(\S+)");

// Whether an `S` or a `T` stands before a digit in `text`, as in every task's id. `\d` is any script's digit, so a byte past ASCII counts.
fn names_task(text: &str) -> bool {
    let mut pairs = text.as_bytes().windows(2);
    pairs.any(|p| matches!(p[0], b'S' | b'T') && (p[1].is_ascii_digit() || !p[1].is_ascii()))
}

fn found(p: &Regex, text: &str) -> bool {
    p.is_match(text).unwrap_or(false)
}

// [`first_group`] of a pattern built only where it could match.
fn first_of(p: &Lazy, text: &str) -> Option<String> {
    let c = p.captures(text)?;
    c.get(1).map(|m| m.as_str().to_owned())
}

// The directory that the text of a `.git` file names, to its line's end.
fn gitdir_of(text: &str) -> Option<String> {
    let named = text.split_once("gitdir:")?.1.trim().lines().next()?;
    Some(named.to_owned())
}

fn first_group(p: &Regex, text: &str) -> Option<String> {
    p.captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

// The first `n` characters of `text`.
fn head(text: &str, n: usize) -> &str {
    text.char_indices().nth(n).map_or(text, |(i, _)| &text[..i])
}

fn numbers(text: &str) -> Vec<String> {
    NUMBER
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// The verdict of a returned agent's reply, `no verdict` where it opens by saying so, else `clean`, `findings` or `empty bundle` from
// what it says and counts, else "".
#[must_use]
pub fn verdict_of(text: &str) -> String {
    // a reply that says it gives no verdict quotes the words it does not give, so it is asked first
    if karo_records::features::no_verdict::gives_no_verdict(text) {
        return karo_records::features::no_verdict::NO_VERDICT.to_owned();
    }
    // a check that counts its findings is read by its counts, before any verdict word its reply quotes
    if let Some(any) = summary::has_findings(text) {
        return if any { "findings" } else { "clean" }.to_owned();
    }
    // a failing `VERDICT:` line wins over every passing word before it: a message-check's reply can hold `FIDELITY: PASS` above its
    // `VERDICT: FAIL`, and a reply on several units can pass the first and fail a later one
    if let Some(v) = VERDICT_LINE
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_uppercase()))
        .find(|v| v != "PASS")
    {
        return v;
    }
    // then a FAIL of any unit, whatever the first line says. Where every unit passes it is PASS, even where the reply quotes a word
    // like `BLOCKED:` or opens with a count of its units
    let units: Vec<String> = UNIT_VERDICT
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .collect();
    if units.iter().any(|u| u == "FAIL") {
        return "FAIL".to_owned();
    }
    if let Ok(Some(c)) = RECORDED.captures(text) {
        return c
            .get(1)
            .or_else(|| c.get(2))
            .map_or(String::new(), |m| m.as_str().to_uppercase());
    }
    if !units.is_empty() {
        return "PASS".to_owned();
    }
    let lead = head(text, 600);
    if let Some(v) = first_group(&VERDICT, lead) {
        // however its NOT is marked up (`**NOT** FAITHFUL`), a refusal is logged in one form
        return if karo_records::features::refusal::says_not_faithful(&v) {
            "NOT FAITHFUL".to_owned()
        } else {
            v
        };
    }
    // whitespace and line ends are Python's here, which are not quite Rust's
    let first = karo_text::py_text::py_lines(karo_text::py_text::strip(text))
        .into_iter()
        .find(|l| !karo_text::py_text::strip(l).is_empty())
        .unwrap_or("");
    if found(&FINDING_COUNT, first) {
        return "findings".to_owned();
    }
    if found(&CLEAN_SAID, lead) {
        return "clean".to_owned();
    }
    let nums = numbers(first);
    if !nums.is_empty() {
        return if nums.iter().all(|n| n == "0") {
            "clean"
        } else {
            "findings"
        }
        .to_owned();
    }
    let units: Vec<String> = UNIT_SUMMARY
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    if !units.is_empty() {
        let any = units.iter().any(|u| {
            u.split_once(" - ")
                .is_some_and(|(_, rest)| numbers(rest).iter().any(|n| n != "0"))
        });
        return if any { "findings" } else { "clean" }.to_owned();
    }
    if found(&EMPTY_SAID, lead) {
        return "empty bundle".to_owned();
    }
    String::new()
}

// The first make target a Bash command runs, or "", by the detector that the guards read too, so that a target behind `timeout N`
// or `flock F` is seen.
#[must_use]
pub fn make_target(command: &str) -> String {
    karo_base::make::invoked(command)
        .into_iter()
        .next()
        .unwrap_or_default()
}

// What kind of subagent this is, for the line's `cat`.
#[must_use]
pub fn agent_category(agent_type: &str, prompt: &str) -> &'static str {
    if agent_type == "impl-drift" || prompt.contains("claims-triage") {
        "claims check"
    } else if RECORD_CHECKS.contains(&agent_type) || prompt.contains("modal-triage") {
        "record check"
    } else if REVIEW_CHECKS.contains(&agent_type) {
        "review check"
    } else if [
        "plan-review",
        "spec-fidelity",
        "spec-fidelity-verify",
        "rule-check",
    ]
    .contains(&agent_type)
    {
        "spec review"
    } else if agent_type == "round-arbiter" {
        "round arbiter"
    } else {
        "other subagent"
    }
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null | Value::Bool(false)) | None => String::new(),
        Some(other) if truthy(other) => other.to_string(),
        _ => String::new(),
    }
}

// Whether a JSON value counts as given: null, false, zero, and an empty string, list or object do not.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

// The value, or "" where it does not count as given ([`truthy`]).
fn or_empty(v: Option<&Value>) -> Value {
    v.filter(|x| truthy(x))
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()))
}

// The category of one tool call.
#[must_use]
pub fn category(tool: &str, ti: &Map<String, Value>) -> &'static str {
    if EDIT_TOOLS.contains(&tool) {
        return "edit";
    }
    match tool {
        // a Bash call by its make target's bucket; `other` becomes `other tool`, the one word that every tool with nothing more
        // specific carries and that the readers' tables look for
        "Bash" => match bucket_of(&make_target(&text_of(ti.get("command")))) {
            "other" => "other tool",
            bucket => bucket,
        },
        "Agent" => agent_category(
            &text_of(ti.get("subagent_type")),
            &text_of(ti.get("prompt")),
        ),
        _ => "other tool",
    }
}

fn digest(text: &str) -> String {
    sha1::hex(text.as_bytes())[..12].to_owned()
}

// Whether the text is one Markdown heading line and nothing else.
fn heading_only(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines.len() == 1 && lines[0].trim_start().starts_with('#')
}

// Whether a user message is a prompt the GM typed, and not a tool's result or a message from the harness.
fn typed_prompt(content: &Value) -> bool {
    let text = match content {
        Value::Array(blocks) => {
            let texts: Vec<String> = blocks
                .iter()
                .filter(|b| b.get("type") == Some(&Value::from("text")))
                .map(|b| text_of(b.get("text")))
                .collect();
            if texts.is_empty()
                || blocks
                    .iter()
                    .any(|b| b.get("type") == Some(&Value::from("tool_result")))
            {
                return false;
            }
            texts.join("\n")
        }
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let text = text.trim_start();
    !text.is_empty()
        && ![
            "<task-notification>",
            "<system-reminder>",
            "<local-command",
            "Caveat:",
        ]
        .iter()
        .any(|p| text.starts_with(p))
}

// Now as the log writes it: UTC to the millisecond, `Z`.
#[must_use]
pub fn now_stamp(at: SystemTime) -> String {
    let d = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let (y, mo, day, h, mi, s) = civil(d.as_secs());
    format!(
        "{y:04}-{mo:02}-{day:02}T{h:02}:{mi:02}:{s:02}.{:03}Z",
        d.subsec_millis()
    )
}

// The log line for one hook payload, before it is filed: its feature is not known yet, and its task only where the command names
// one.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
#[must_use]
pub fn line(payload: &Value, t: &str) -> Map<String, Value> {
    let ev = text_of(payload.get("hook_event_name"));
    let mut out = Map::new();
    out.insert("t".into(), Value::from(t));
    out.insert("sid".into(), or_empty(payload.get("session_id")));
    out.insert("ev".into(), Value::from(ev.clone()));
    let tool = payload.get("tool_name").filter(|v| truthy(v));
    if let Some(tool) = tool {
        let empty = Map::new();
        let ti = payload
            .get("tool_input")
            .and_then(Value::as_object)
            .unwrap_or(&empty);
        let name = text_of(Some(tool));
        out.insert("tool".into(), tool.clone());
        out.insert("id".into(), or_empty(payload.get("tool_use_id")));
        out.insert("cat".into(), Value::from(category(&name, ti)));
        if let Some(by) = payload.get("agent_id").filter(|v| truthy(v)) {
            out.insert("by".into(), by.clone());
        }
        fields::tool_fields(&mut out, &name, ti, payload);
        if payload.get("duration_ms").is_some_and(Value::is_number) {
            out.insert("ms".into(), payload["duration_ms"].clone());
        }
    } else if ev == "UserPromptSubmit" && payload.get("prompt").is_some() {
        out.insert("gm".into(), Value::Bool(typed_prompt(&payload["prompt"])));
    } else if ev == "SubagentStart" || ev == "SubagentStop" {
        let agent = or_empty(payload.get("agent_type"));
        out.insert("agent".into(), agent.clone());
        out.insert("aid".into(), or_empty(payload.get("agent_id")));
        out.insert(
            "cat".into(),
            Value::from(agent_category(&text_of(Some(&agent)), "")),
        );
        let verdict = verdict_of(&text_of(payload.get("last_assistant_message")));
        if !verdict.is_empty() {
            out.insert("verdict".into(), Value::from(verdict));
        }
    }
    fields::run_fields(&mut out, &ev, payload);
    out
}

// Whether an agent's type is one whose check rounds are capped: the record checks, the claims check and the review checks.
#[must_use]
pub fn round_capped(agent_type: &str) -> bool {
    agent_type == "impl-drift"
        || RECORD_CHECKS.contains(&agent_type)
        || REVIEW_CHECKS.contains(&agent_type)
}

// The working tree holding `cwd`: the nearest directory upward that holds a `.git`.
fn clone_root(cwd: &Path) -> Option<PathBuf> {
    let p = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    p.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// The git directory of the working tree at `root` alone: `<root>/.git`, or the directory that a linked worktree's `.git` file names
// (`<clone>/.git/worktrees/<name>`), where git keeps that tree's own HEAD and index. It is the place for state that is the tree's
// and not its clone's.
#[must_use]
pub fn own_git_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    let Some(dir) = std::fs::read_to_string(&g).ok().and_then(|t| gitdir_of(&t)) else {
        return g;
    };
    std::fs::canonicalize(root.join(dir.trim())).unwrap_or_else(|_| root.join(dir.trim()))
}

// The active feature's directory name, or "": the environment's, else the one in the tree's feature.json.
fn feature_of(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> String {
    let own = env("KARO_FEATURE_DIRECTORY").unwrap_or_default();
    let own = own.trim().trim_end_matches('/');
    if let Some(name) = Path::new(own).file_name().filter(|_| !own.is_empty()) {
        return name.to_string_lossy().into_owned();
    }
    let named = env("SPECIFY_FEATURE").unwrap_or_default();
    let named = named.trim().trim_matches('/');
    if !named.is_empty() && karo_records::features::spec_dir::dir(root, named).is_dir() {
        return named.to_owned();
    }
    std::fs::read_to_string(karo_os::tooling_home::pointer(root))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .map(|d| text_of(d.get("feature_directory")))
        .and_then(|d| {
            Path::new(&d)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

// The directory a payload's call ran in: its `cwd`, else `here`.
fn cwd_of(payload: &Value, here: &Path) -> PathBuf {
    payload
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .map_or_else(|| here.to_path_buf(), PathBuf::from)
}

// The tree in whose clone a payload's line is filed: the session's clone where it is a working tree, else the tree the call ran in.
// None where the call ran outside any tree (`/`, `/tmp`), whatever the session's clone. The session's clone comes first because a
// builder's shell may be reset to another clone, and its lines filed there would stand apart from the rest of the session's, where
// a report made in the session's clone misses them.
//
// The clone is the coordinator's tree that the pool's registry names, else the one that the map of sessions to clones holds. A
// session's clone can also be told from its name, but the transcript and the sessions directory are blanked here so that the name
// is never read: this runs on every hook event, and finding the name reads the whole transcript, which took 143 ms a call on one of
// 122 MB against 2 ms without. The cost is that, where the registry names no coordinator, a session with no entry in the map is
// filed by the tree its call ran in.
// PROCESS: HOOK_EVENTS_LOGGED.session_tree_log
fn tree_of(payload: &Value, here: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let cwd = cwd_of(payload, here);
    let tree = clone_root(&cwd)?;
    let mut session = Session::with_env(payload, env);
    session.cwd = cwd.to_string_lossy().into_owned();
    session.transcript = String::new();
    session.sessions_dir = PathBuf::new();
    Some(
        session
            .clone_dir()
            .filter(|c| c.join(".git").exists())
            .map(Path::to_path_buf)
            .map_or(tree, |c| std::fs::canonicalize(&c).unwrap_or(c)),
    )
}

// Where [`append`] would file a payload's line: its clone, its feature, that feature's log and its task, with nothing written. A
// guard that counts a task's runs asks this, so that it reads the log and the task that the call's own line has and the main
// session and its builders share one count. None outside any clone.
pub fn filed_at(
    payload: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<(PathBuf, String, PathBuf, Option<String>)> {
    let root = tree_of(payload, here, env)?;
    let row = line(payload, "");
    let to = filed::filed(
        payload,
        row.get("task").and_then(Value::as_str),
        None,
        &root,
        &now_stamp(SystemTime::now()),
        env,
    );
    Some((root, to.feature, to.log, to.task))
}

// Append the payload's line to its feature's log ([`filed`]) in the session's clone ([`tree_of`]); None outside any clone. A file
// that is missing or unreadable is no task, never an error: the hook never refuses.
// PROCESS: HOOK_EVENTS_LOGGED.event_a_line
pub fn append(
    payload: &Value,
    t: &str,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    // a payload that names no event is no hook's but a test's, and its line would stand in the clone's real log, where the reports
    // would book it as idle time
    if text_of(payload.get("hook_event_name")).is_empty() {
        return None;
    }
    let root = tree_of(payload, here, env)?;
    let mut row = line(payload, t);
    let carried = row.get("task").and_then(Value::as_str).map(str::to_owned);
    let to = filed::filed(payload, carried.as_deref(), None, &root, t, env);
    let path = to.log;
    let base = path.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    std::fs::create_dir_all(&base).ok()?;
    // an agent's first start comes before its meta file exists, so the Agent call that started it is kept for that start to be
    // filed by
    dispatches::record(&base, payload, t);
    if let Some(task) = to.task {
        row.insert("task".into(), Value::from(task));
    }
    // the tree a builder's brief named, by which the status line counts a builder that runs inside the session
    if let Some(tree) = dispatches::agent_tree(&base, payload) {
        row.insert("tree".into(), Value::from(tree));
    }
    if to.fallback {
        row.insert("fallback".into(), Value::Bool(true));
    }
    if row.get("ev") == Some(&Value::from("SubagentStop")) {
        fields::agent_cost(&mut row, payload);
    }
    let edit = row.get("ev") == Some(&Value::from("PreToolUse"))
        && row.get("tool") == Some(&Value::from("Edit"));
    let null = Value::Null;
    let field = |k: &str| row.get(k).unwrap_or(&null);
    if edit
        && path.is_file()
        && row.get("heading").is_none()
        && reversal::reversal(&path, field("path"), field("old"), field("new"))
        && reversal::has_rounds(&root, &text_of(Some(field("path"))))
    {
        let p = text_of(Some(field("path")));
        // owed by the session and builder whose Edit put the text back, so that it holds only their dispatches and not every
        // builder's in the clone
        let (sid, by) = (text_of(row.get("sid")), text_of(row.get("by")));
        // filed under this line's feature where the root names none: owed under no feature, it would hold every builder for days
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
        let _ = checks::arbiter::trip_as(
            &root,
            &format!("reversal:{p}"),
            "reversal",
            &p,
            &format!("an Edit put back text an earlier Edit of {p} replaced (A -> B -> A)"),
            checks::arbiter::Who { sid: &sid, by: &by },
            &to.feature,
        );
    }
    // a builder's hand-in has returned: its own reversals, which hold only its own dispatches, are swept at once, since the builder
    // has ended and nobody will ask for a ruling on them
    let by = text_of(row.get("by"));
    if row.get("ev") == Some(&Value::from("PostToolUse"))
        && row.get("tool") == Some(&Value::from("Bash"))
        && !by.is_empty()
        && text_of(payload.pointer("/tool_input/command")).contains("make builder-done")
    {
        let sid = text_of(row.get("sid"));
        let common = checks::common_dir(&root);
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
        let _ = checks::arbiter::sweep_own(&common, checks::arbiter::Who { sid: &sid, by: &by });
        // and those of every builder that ended with no hand-in, stopped at its context cap or killed
        if let Some(home) = env("HOME") {
            let _ = checks::arbiter::sweep_ended(
                &common,
                &Path::new(&home).join(".claude/projects"),
                karo_os::iso::now(),
            );
        }
    }
    let notice = (row.get("ev") == Some(&Value::from("UserPromptSubmit")))
        .then(|| payload.get("prompt").and_then(Value::as_str))
        .flatten()
        .and_then(fields::notice_end);
    let sid = row.get("sid").cloned().unwrap_or(Value::Null);
    let task = row.get("task").and_then(Value::as_str).map(str::to_owned);
    // a main session's turn begins or ends: the soft cap's stop and raise are read then (`soft_cap.rs`)
    let edge = matches!(text_of(row.get("ev")).as_str(), "Stop" | "UserPromptSubmit");
    let written = write_line(&path, row)?;
    launch::keep(&base, payload, &written);
    if edge && !payload.get("agent_id").is_some_and(truthy) {
        soft_cap::note(&written, &text_of(Some(&sid)), env);
    }
    if let Some(end) = notice {
        bg_end(end, t, sid, &written, &base, (task, to.fallback));
    }
    Some(written)
}

// The end of a background run: the `BgEnd` line written when a run's completion notice arrives. It is filed beside its launch, in
// the log that holds the launching call's line, whose `make`, `cat`, `task` and `fallback` it copies and whose `t` is its `t0`, so
// that a run's span is one pair of lines in one log.
//
// It does not go where the notice's own line goes, because a notice names no command, agent or task and so falls to feature.json's
// feature. With two features worked in one clone the end could then stand in the other feature's log, and the readers of the launch
// would count the run as never ended. Only where no log holds the launch is the end filed beside the notice, under its feature and
// task. A notice whose launch is an Agent call writes nothing, since its `SubagentStop` is its end.
// PROCESS: HOOK_EVENTS_LOGGED.other_lines_kept
fn bg_end(
    mut end: Map<String, Value>,
    t: &str,
    sid: Value,
    prompt_log: &Path,
    logs: &Path,
    (task, fallback): (Option<String>, bool),
) {
    let id = text_of(end.get("id"));
    let mut row = Map::new();
    row.insert("t".into(), Value::from(t));
    row.insert("sid".into(), sid.clone());
    row.insert("ev".into(), Value::from("BgEnd"));
    row.append(&mut end);
    let to = match launch::launch_line(logs, &text_of(Some(&sid)), &id, SystemTime::now()) {
        Some((_, launch)) if launch.get("tool") == Some(&Value::from("Agent")) => return,
        Some((log, launch)) => {
            for key in ["make", "cat", "task", "fallback"] {
                if let Some(v) = launch.get(key) {
                    row.insert(key.into(), v.clone());
                }
            }
            if let Some(t0) = launch.get("t") {
                row.insert("t0".into(), t0.clone());
            }
            log
        }
        None => {
            if let Some(task) = task {
                row.insert("task".into(), Value::from(task));
            }
            if fallback {
                row.insert("fallback".into(), Value::Bool(true));
            }
            prompt_log.to_path_buf()
        }
    };
    let _ = write_line(&to, row);
}

// One line appended to a log, its directory made.
fn write_line(path: &Path, row: Map<String, Value>) -> Option<PathBuf> {
    std::fs::create_dir_all(path.parent()?).ok()?;
    let mut text = Value::Object(row).to_string();
    text.push('\n');
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .ok()?
        .write_all(text.as_bytes())
        .ok()?;
    Some(path.to_path_buf())
}

// A line that a gate tool writes from its own process, such as a make run's `Phase` lines. It is filed as a hook's line is: by the
// task it carries, else as a line of the main session, marked where only feature.json gave the feature. It is stamped now where it
// has no `t`. Where it names no session it takes the process's `CLAUDE_CODE_SESSION_ID`, since it has no hook payload. In a
// subagent's shell too that is the session's id, and nothing there names the agent, so such a line has no `by`. A row that names no
// `ev` writes nothing. None where nothing was written.
// PROCESS: HOOK_EVENTS_LOGGED.other_lines_kept
#[must_use]
pub fn append_row(root: &Path, row: Map<String, Value>) -> Option<PathBuf> {
    append_row_with(root, None, row, &karo_text::env::opt)
}

// [`append_row`] for a tool that knows the line's feature, such as a landing by its `F=`. `feature` is a directory of `specs/` or
// the number of one, read as a make command's `F=` is, and it comes before the feature of the task's start: the landing of a task
// never started in this clone would otherwise be filed in the session's feature, where no reader of its own feature's log sees it.
// A word that names no one feature changes nothing.
#[must_use]
pub fn append_row_for(root: &Path, feature: &str, row: Map<String, Value>) -> Option<PathBuf> {
    append_row_with(root, Some(feature), row, &karo_text::env::opt)
}

// [`append_row`] (`feature` None) or [`append_row_for`] with its environment given, so that a test's line never reaches the
// `KARO_EVENTS_DIR` that a session exports.
#[must_use]
pub fn append_row_with(
    root: &Path,
    feature: Option<&str>,
    row: Map<String, Value>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    append_row_in(root, feature, row, &now_stamp(SystemTime::now()), env)
}

// One `Phase` line, in the one form every gate tool writes: `src` the tool, `step` its step, `span` its start and end, `code` its
// exit, `make` the run's make target and `clone` the tree it ran in. `t` is its end, since the readers order lines by it. A writer
// adds its own fields and appends the row with [`append_row_with`].
//
// `asleep` is the seconds of the span in which the machine was suspended and nothing ran, told where the start came from [`began`].
//
// `run` is the pid of the outermost make it ran under, absent where there is none: steps of one run go side by side, so their minutes
// overlap, and a reader needs to know which steps share a run to tell the time they took from their sum.
#[must_use]
pub fn phase_row(
    src: &str,
    step: &str,
    span: (SystemTime, SystemTime),
    code: i32,
    make: &str,
    clone: &Path,
) -> Map<String, Value> {
    let t1 = now_stamp(span.1);
    let mut row = Map::new();
    for (k, v) in [
        ("ev", Value::from("Phase")),
        ("src", Value::from(src)),
        ("step", Value::from(step)),
        ("t0", Value::from(now_stamp(span.0))),
        ("t1", Value::from(t1.clone())),
        ("t", Value::from(t1)),
        ("code", Value::from(code)),
        ("make", Value::from(make)),
        ("clone", Value::from(clone.display().to_string())),
    ] {
        row.insert(k.into(), v);
    }
    row.extend(asleep::during(span).map(|s| ("asleep".to_owned(), Value::from(s))));
    static RUN: OnceLock<Option<u32>> = OnceLock::new();
    let run = RUN.get_or_init(|| make::outermost(Path::new("/proc"), std::process::id()));
    row.extend(run.map(|pid| ("run".to_owned(), Value::from(pid))));
    row
}

pub(crate) fn append_row_in(
    root: &Path,
    feature: Option<&str>,
    mut row: Map<String, Value>,
    t: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    // a process that a signal is ending says what it was stopped in, and no other of its threads a word after it (`steps`)
    if text_of(row.get("ev")).is_empty() || karo_os::steps::silenced() {
        return None;
    }
    row.entry("t").or_insert_with(|| Value::from(t));
    if !row.get("sid").is_some_and(truthy) {
        let sid = env("CLAUDE_CODE_SESSION_ID").unwrap_or_default();
        row.insert("sid".into(), Value::from(sid));
    }
    let carried = row.get("task").and_then(Value::as_str).map(str::to_owned);
    let to = filed::filed(&Value::Null, carried.as_deref(), feature, root, t, env);
    if let Some(task) = to.task {
        row.insert("task".into(), Value::from(task));
    }
    if to.fallback {
        row.insert("fallback".into(), Value::Bool(true));
    }
    write_line(&to.log, row)
}

// The payload's line appended now, from the process's directory and environment; nothing for a payload that is no object.
pub fn record(payload: &Value) {
    // the environment is read through `karo_text::env`, here and in the writers above, so that a test reads its own and a session's
    // exported `KARO_EVENTS_DIR` never takes a test's lines into the real log
    record_in(payload, &karo_text::env::opt);
}

// [`record`] with its environment given.
pub fn record_in(payload: &Value, env: &dyn Fn(&str) -> Option<String>) {
    if payload.is_object() {
        let here = std::env::current_dir().unwrap_or_default();
        let _ = append(payload, &now_stamp(SystemTime::now()), &here, env);
    }
}

// the session that the process shares is not asked: where neither the registry nor the map gives its clone, it reads the whole
// transcript for its name ([`tree_of`])
// PROCESS: HOOK_EVENTS_LOGGED.never_refuses
fn decide(event: &Event, _session: &Session) -> Vec<Answer> {
    record(&event.input);
    Vec::new()
}

mod asleep;
mod buckets;
mod dispatches;
mod fields;
mod filed;
mod launch;
pub mod read;
mod reversal;
mod soft_cap;
pub mod steps;
mod summary;

pub use asleep::began;
pub use buckets::{bucket_of, BUCKETS};
pub use fields::{blocks_line, own_task, review_bundle, session_names};
pub use filed::{brief_feature, every_start, in_force, started, starts, Start};

#[cfg(test)]
mod tests;
