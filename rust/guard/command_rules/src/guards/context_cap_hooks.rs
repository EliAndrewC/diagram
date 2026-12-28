// `context-cap-hooks`: a builder past the context cap writes its handoff and stops. Running on in a long context costs
// more tokens than a fresh builder started from a handoff file, so past [`CONTEXT_CAP_TOKENS`] a builder's calls are
// refused, the refusal naming the handoff file and the next step.
//
// Who is a builder: a payload with an `agent_id`, which only a subagent's carries, whose `agent_type` is no defined
// check of the tree (`l7r_lane_facts::builder_brief::defined_check`). `context_cap_hooks/payloads.json` holds captured
// payloads of a builder, a defined agent and the main session. The main session and a defined agent pass before any
// transcript is read for its context, so a review agent is never stopped as it finishes. A headless builder is a
// top-level `claude -p` with no `agent_id`; it is known by the environment it was started with and the `BUILDER-BRIEF`
// marker in its first prompt ([`builder_of`]).
//
// Its context is read from its own transcript (`l7r_lane_facts::context`). For a subagent the payload's `transcript_path` is
// the session's, so the builder's own is derived from it; for a headless builder it is the builder's own. Where the
// context cannot be read the call passes: a guard that cannot see the context does not guess it.
//
// Under the cap: a code builder two thirds of the way to it with no edit made is told so once ([`unedited`]).
//
// The wrap-up band ([`band`]): from the cap to [`WRAP_UP_CEILING_TOKENS`] a builder may still run the steps of its stop
// point, where its brief tells it to stop building and hand in. Anything else is refused, naming what is still allowed.
// Past the ceiling only the exit is left.
//
// The exit: a Write, Edit or Read of the builder's handoff in `<git common dir>/l7r-handoffs/`, or of a report in `<git
// common dir>/l7r-reports/`. A handoff is any file there whose name ends `<agent_id>.md`, so that no two builders share
// one, or a file the builder's brief names there ([`named`]). The Read is let through because the Write tool refuses to
// overwrite a file it has not read. The git directory and the permit are those of the session's tree, not of the tree
// the builder's shell stands in ([`seat`]).
//
// The escapes: `CONTEXT_OK="<reason>"` in a Bash command, or, for any tool, the session's permit for one agent, `make
// context-ok AID= WHY=`, which lasts an hour. Each call let through is recorded. A call outside any clone passes.
//
// A builder resumed: a `SendMessage` to a builder is refused where that builder is past the cap, or where its task has
// landed since its dispatch or is ticked; the refusal names a fresh dispatch with the handoff. Under the cap a builder
// whose brief names no task passes, recorded. The escape is `CONTEXT_OK="<reason>"` in the message's `summary`.

use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::guards::guard_file_hooks::permit_reason;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_event_log::guards::event_log_hooks::filed_at;
use l7r_event_log::guards::event_log_hooks::read::pick_jsonl;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane_facts::{agent::headless_by, agent::ENV as LANE_ENV};
use l7r_lane_facts::{context::builder_transcript, context::context, context::own_transcript};
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_records::features::tasks::{all_text, archived};
use l7r_text::layout::{common_git_dir, log_path_in};

pub const GUARD: Guard = Guard {
    name: "context-cap-hooks",
    events: &["PreToolUse"],
    matcher: "*",
    decide,
};

// The context, in tokens, past which a builder's next tool call is refused. The value stands in the shared crate
// because the idle check reads it too, to tell a capped builder's wake from a stalled one's.
// PROCESS: BUILDER_CONTEXT_CAP.cap
pub const CONTEXT_CAP_TOKENS: u64 = l7r_lane_facts::context::CAP_TOKENS;

const TOKEN: &str = "CONTEXT_OK";

// The handoffs' directory under the clone's common git dir.
const HANDOFFS: &str = "l7r-handoffs";

// The directory beside it where each builder writes its full report, its final message holding only the headline.
const REPORTS: &str = "l7r-reports";

// What the guard says of a builder's call past the cap.
#[derive(Debug, PartialEq, Eq)]
enum Said {
    // The exit's own Write, Edit or Read: passed, recorded.
    Handoff(String),
    // Escaped by `CONTEXT_OK` and its reason.
    Escaped(String),
    // `CONTEXT_OK` with no reason: the escape's own refusal.
    NoReason(String),
    // Refused, naming the handoff file; `code` where its brief makes it a code builder ([`split`]).
    Refused {
        agent: String,
        tokens: u64,
        handoff: PathBuf,
        code: bool,
    },
    // A code builder's dispatch of an agent it may not start ([`split`]).
    Split(Split),
    // In the wrap-up band ([`band`]), a stop point's step: let through; the string is what the log records.
    Band(String),
    // In the wrap-up band, anything else: refused, naming what was refused and the handoff.
    BandRefused {
        agent: String,
        tokens: u64,
        handoff: PathBuf,
        what: String,
    },
    // Under the cap, the one look at a builder far into its context: told where it has edited nothing ([`unedited`]).
    Unedited(unedited::Look),
    // Past the cap, let through by the session's `make context-ok` permit for this agent, its reason.
    Permitted(String),
    // A resume of a builder whose brief names no task: passed, recorded.
    ResumeNoTask(String),
    // A resume of an agent with no meta file beside its transcript: passed, recorded.
    ResumeNoMeta(String),
    // A resume refused: the agent and why it is stale.
    Resume {
        agent: String,
        stale: Stale,
        handoff: PathBuf,
    },
}

// Why a resumed builder is stale.
#[derive(Debug, PartialEq, Eq)]
enum Stale {
    // Past the cap, its context.
    PastCap(u64),
    // Its task landed since its dispatch, or is ticked.
    Landed(String),
}

// The time a permit is judged at: `L7R_PERMIT_NOW`, with which a test sets the clock, else the clock.
fn now(env: &dyn Fn(&str) -> Option<String>) -> f64 {
    env("L7R_PERMIT_NOW")
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64())
        })
}

// The permit's key, which `make context-ok` grants as if it were a file: `<the top level of the session's
// tree>/context-cap:<agent id>`. It opens with the top level because the permit store is found by running git in the
// key's parent directory, which for a bare key would be `/`.
fn permit_key(tree: &Path, agent: &str) -> String {
    format!("{}/context-cap:{agent}", tree.display())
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
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("context-cap", kind, detail, rule, &event.input, session);
    };
    let clone = || session.clone_dir().map(Path::to_path_buf);
    let cap = l7r_lane_facts::knobs::context_cap_at(here);
    match judge(&event.input, here, env, cap, &clone) {
        None => Vec::new(),
        Some(Said::Handoff(path)) => {
            log("passed", &path, "handoff");
            Vec::new()
        }
        Some(Said::Escaped(why)) => {
            log("escaped", &why, "context-ok");
            Vec::new()
        }
        Some(Said::NoReason(text)) => {
            log(
                "blocked",
                "CONTEXT_OK with no reason",
                "CONTEXT_OK-no-reason",
            );
            vec![Answer::Refuse(text)]
        }
        Some(Said::Refused {
            agent,
            tokens,
            handoff,
            code,
        }) => {
            log("blocked", &format!("{agent}: {tokens} tokens"), "past-cap");
            vec![Answer::Refuse(refusal(tokens, cap, &handoff, code))]
        }
        Some(Said::Band(what)) => {
            log("passed", &what, "wrap-up");
            Vec::new()
        }
        Some(Said::BandRefused {
            agent,
            tokens,
            handoff,
            what,
        }) => {
            log(
                "blocked",
                &format!("{agent}: {tokens} tokens: {what}"),
                "wrap-up-refused",
            );
            vec![Answer::Refuse(band_refusal((tokens, cap), &handoff, &what))]
        }
        Some(Said::Split(Split::Refused(kind))) => {
            log("blocked", &kind, "builder-split");
            vec![Answer::Refuse(split::refusal(&kind))]
        }
        Some(Said::Split(Split::Spawned(kind))) => {
            log("blocked", &kind, "builder-spawn");
            vec![Answer::Refuse(split::spawn_refusal(&kind))]
        }
        Some(Said::Split(Split::Escaped(why))) => {
            log("escaped", &why, "split-ok");
            Vec::new()
        }
        Some(Said::Split(Split::NoReason(text))) => {
            log("blocked", "SPLIT_OK with no reason", "SPLIT_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Some(Said::Unedited(look)) => {
            let mut said = vec![unedited::marked(&look.mark)];
            if let Some(tree) = &look.bare {
                let detail = format!("{}: {} tokens", look.agent, look.tokens);
                log("reminded", &detail, "unedited");
                said.insert(0, Answer::Notice(unedited::notice(look.tokens, cap, tree)));
            }
            said
        }
        Some(Said::Permitted(why)) => {
            log("escaped", &why, "context-ok-permit");
            Vec::new()
        }
        Some(Said::ResumeNoTask(agent)) => {
            log(
                "passed",
                &format!("resume, no task: {agent}"),
                "resume-no-task",
            );
            Vec::new()
        }
        Some(Said::ResumeNoMeta(agent)) => {
            log(
                "passed",
                &format!("resume, no meta file: {agent}"),
                "resume-no-meta",
            );
            Vec::new()
        }
        Some(Said::Resume {
            agent,
            stale,
            handoff,
        }) => {
            let (detail, rule) = match &stale {
                Stale::PastCap(n) => (format!("resume {agent}: {n} tokens"), "resume-past-cap"),
                Stale::Landed(t) => (format!("resume {agent}: {t} landed"), "resume-landed"),
            };
            log("blocked", &detail, rule);
            vec![Answer::Refuse(resume_refusal(
                &agent, &stale, cap, &handoff,
            ))]
        }
    }
}

// The verdict on one hook input against the cap `cap`: None to pass it silently. The sender's own cap comes first, so a
// builder past its cap is refused a `SendMessage` or a dispatch as it is any other call. `clone` gives the session's
// tree, asked only past the cap or on a resume of a builder ([`seat`]).
fn judge(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    cap: u64,
    clone: &dyn Fn() -> Option<PathBuf>,
) -> Option<Said> {
    let own = own_cap(input, here, env, cap, clone);
    if matches!(
        own,
        Some(Said::Refused { .. } | Said::BandRefused { .. } | Said::NoReason(_))
    ) {
        return own;
    }
    // A claims agent's dispatch, told from the call alone, so the brief is read here only for a call that is one.
    if let Some((kind, text)) = split::dispatch(input) {
        if builder_of(input, here, env).is_some_and(|b| split::code_builder(&b.own)) {
            return Some(Said::Split(split::judge(kind, &text)));
        }
    }
    // A code builder's dispatch of any other agent is refused too, unless it is a defined check of its tree.
    if matches!(field(input, "tool_name"), "Agent" | "Task") {
        if let Some(b) = builder_of(input, here, env).filter(|b| split::code_builder(&b.own)) {
            if let Some((kind, text)) = split::spawn(input, &b.tree) {
                return Some(Said::Split(match split::judge(kind, &text) {
                    Split::Refused(k) => Split::Spawned(k),
                    other => other,
                }));
            }
        }
    }
    if field(input, "tool_name") != "SendMessage" {
        return own;
    }
    resume(input, here, env, cap, clone)
}

// The builder behind a call: the working tree it stands in, its id and its own transcript.
struct Builder {
    tree: PathBuf,
    agent: String,
    own: PathBuf,
}

// The builder behind a call: None for the main session, an id no path can take, a call in no tree, or a defined agent.
// A top-level `claude -p` that the lane's runner or another session started carries no `agent_id`, so it is known by
// its environment and by the `BUILDER-BRIEF` marker in its first prompt (`l7r_lane_facts::context::headless`); without that
// reading the cap would never see it. Only such a session's transcript is read here; the main session returns with
// nothing read.
// PROCESS: BUILDER_CONTEXT_CAP.builders_only
fn builder_of(input: &Value, here: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<Builder> {
    let (agent, own) = builder_transcript(input, headless_by(env))?;
    if !plain(&agent) {
        return None;
    }
    let tree = tree_of(&match field(input, "cwd") {
        "" => here.to_path_buf(),
        c => PathBuf::from(c),
    })?;
    let kind = field(input, "agent_type");
    let defined = plain(kind) && l7r_lane_facts::builder_brief::defined_check(&tree, kind);
    (!defined).then_some(Builder { tree, agent, own })
}

// The verdict on a call against its own builder's cap.
fn own_cap(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    cap: u64,
    clone: &dyn Fn() -> Option<PathBuf>,
) -> Option<Said> {
    // Every call of the main session and of a defined agent ends here.
    let builder = builder_of(input, here, env)?;
    let tokens = context(&builder.own)?;
    if tokens <= unedited::notice_at(cap) {
        return None;
    }
    if tokens <= cap {
        return unedited::look(&builder, tokens, field(input, "tool_name")).map(Said::Unedited);
    }
    let Builder { tree, agent, own } = builder;
    let agent = agent.as_str();
    // The handoff and the permit are the session's tree's, whatever tree the builder's shell stands in ([`seat`]).
    let home = seat(clone(), &tree);
    let (root, _, _, _) = filed_at(&with_cwd(input, &home), here, env)?;
    let dir = common_of(&root).join(HANDOFFS);
    // The exit takes the files its brief names there, and the refusal names the first ([`named`]).
    let brief = split::brief(&own);
    let briefed = named::named(&brief, &dir);
    // Its task is its brief's, else its runner's marker's, never the tree's last started one, which may be another
    // builder's.
    let task = own::of(&brief, env(LANE_ENV).as_deref()).map(|o| o.task);
    let handoff = briefed.first().cloned().unwrap_or_else(|| {
        dir.join(task.map_or_else(|| format!("{agent}.md"), |t| format!("{t}-{agent}.md")))
    });
    let tool = field(input, "tool_name");
    let ti = input.get("tool_input").unwrap_or(&Value::Null);
    let file = field(ti, "file_path");
    // The report is the stop point's last write, so a builder past the cap still leaves one.
    let reports = common_of(&root).join(REPORTS);
    if ["Write", "Edit", "Read"].contains(&tool)
        && (is_handoff(file, &dir, agent)
            || in_dir_named(file, &briefed)
            || is_report(file, &reports))
    {
        return Some(Said::Handoff(file.to_owned()));
    }
    let granted = permit_reason(&permit_key(&home, agent), now(env));
    if !granted.is_empty() {
        return Some(Said::Permitted(granted));
    }
    if tool == "Bash" {
        match escape_or_refuse(field(ti, "command"), TOKEN) {
            Escape::Escaped(why) => return Some(Said::Escaped(why)),
            Escape::Refused(text) => return Some(Said::NoReason(text)),
            Escape::None => {}
        }
    }
    if tokens <= ceiling_of(cap) {
        let home_dir = env("HOME").unwrap_or_default();
        let own = band::plan::Own::of(&brief);
        let at = band::At {
            own: own.as_ref(),
            cwd: Some(field(input, "cwd")).filter(|c| !c.is_empty()),
            home: &home_dir,
            handoff: &|p: &str| {
                is_handoff(p, &dir, agent) || in_dir_named(p, &briefed) || is_report(p, &reports)
            },
        };
        return Some(match band::judge(tool, ti, &at) {
            band::Band::Allowed(what) => Said::Band(what),
            band::Band::Refused(what) => Said::BandRefused {
                agent: agent.to_owned(),
                tokens,
                handoff,
                what,
            },
        });
    }
    Some(Said::Refused {
        agent: agent.to_owned(),
        tokens,
        handoff,
        code: split::is_code(&brief),
    })
}

// The verdict on a `SendMessage` resuming the agent `to`: refused where it is a builder past the cap, or one whose task
// has landed since its dispatch or is ticked; passed where nothing names it a builder, or anything the verdict needs
// will not read.
// PROCESS: BUILDER_CONTEXT_CAP.resume_refused
fn resume(
    input: &Value,
    here: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    cap: u64,
    clone: &dyn Fn() -> Option<PathBuf>,
) -> Option<Said> {
    let ti = input.get("tool_input")?;
    let to = field(ti, "to");
    if !plain(to) {
        return None;
    }
    let tree = tree_of(&match field(input, "cwd") {
        "" => here.to_path_buf(),
        c => PathBuf::from(c),
    })?;
    // Without its meta file, beside its transcript, a builder cannot be told from a defined agent: passed, recorded.
    let session = field(input, "transcript_path");
    let own = own_transcript(session, to)?;
    let Some(meta) = std::fs::read_to_string(own.with_extension("meta.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return Some(Said::ResumeNoMeta(to.to_owned()));
    };
    let kind = field(&meta, "agentType");
    if plain(kind) && l7r_lane_facts::builder_brief::defined_check(&tree, kind) {
        return None;
    }
    let past = context(&own).filter(|&n| n > cap);
    let home = seat(clone(), &tree);
    // The task is its brief's alone, never one a log line or the tree's last start names, which may be another
    // builder's.
    let probe = json!({"hook_event_name": "PreToolUse", "agent_id": to, "transcript_path": session, "cwd": home});
    let brief = split::brief(&own);
    let (task, landed) = match (filed_at(&probe, here, env), own::of(&brief, None)) {
        (Some((root, ..)), Some(o)) => {
            let landed = task_landed(&root, &o, env, &meta, to, &own);
            (Some(o.task), landed)
        }
        _ => (None, false),
    };
    let stale = match (past, &task) {
        (Some(n), _) => Stale::PastCap(n),
        (None, Some(t)) if landed => Stale::Landed(t.clone()),
        (None, Some(_)) => return None,
        (None, None) => return Some(Said::ResumeNoTask(to.to_owned())),
    };
    match escape_or_refuse(field(ti, "summary"), TOKEN) {
        Escape::Escaped(why) => Some(Said::Escaped(why)),
        Escape::Refused(text) => Some(Said::NoReason(text)),
        Escape::None => Some(Said::Resume {
            agent: to.to_owned(),
            stale,
            handoff: handoff_of(&home, task.as_deref(), to, &brief),
        }),
    }
}

// Whether a resumed builder's task `own` is ticked, or has landed since its dispatch: an `end` line of its feature's
// log, `landed` true, naming it. The dispatch is the Agent call's log line, found by the meta's `toolUseId`, else the
// builder's first log line, else its transcript's first row.
fn task_landed(
    root: &Path,
    own: &own::Own,
    env: &dyn Fn(&str) -> Option<String>,
    meta: &Value,
    agent: &str,
    transcript: &Path,
) -> bool {
    let feature = own::feature_dir(root, &own.feature);
    let call = field(meta, "toolUseId");
    let lines = rows(&log_path_in(root, &feature, env), agent, call);
    // The builder's own lines name it in `by`; its SubagentStart and its Agent call's PostToolUse name it in `aid`.
    let first = lines
        .iter()
        .find(|l| text(l, "by") == agent || text(l, "aid") == agent);
    let dispatch = lines
        .iter()
        .find(|l| {
            !call.is_empty()
                && text(l, "ev") == "PreToolUse"
                && text(l, "tool") == "Agent"
                && text(l, "id") == call
        })
        .or(first)
        .map(|l| stamp(text(l, "t")))
        .filter(|t| !t.is_empty())
        .or_else(|| first_timestamp(transcript));
    let since = |l: &&Value| {
        dispatch
            .as_deref()
            .is_some_and(|d| stamp(text(l, "t")).as_str() > d)
    };
    let ticked =
        all_text(&l7r_records::features::spec_dir::dir(root, &feature)).unwrap_or_default();
    // A list (`T12,T13`, or a runner's `T12-T13`) has landed once every task it names has.
    own.task.split([',', '-']).all(|task| {
        lines.iter().filter(since).any(|l| {
            text(l, "ev") == "Phase"
                && text(l, "step") == "end"
                && l.get("landed") == Some(&Value::Bool(true))
                && l.get("tasks")
                    .and_then(Value::as_array)
                    .is_some_and(|ts| ts.iter().any(|t| t.as_str() == Some(task)))
        }) || archived(&ticked, task)
    })
}

// The rows of the event log `log` that [`task_landed`] asks, the others never held (S1870): each `end` line, the line of the Agent call
// `call`, and the first that names `agent`.
fn rows(log: &Path, agent: &str, call: &str) -> Vec<Value> {
    let mut named = false;
    let kept = pick_jsonl(log, &mut |line| {
        let words = ["\"end\"", agent, call];
        if !words.iter().any(|w| !w.is_empty() && line.contains(w)) {
            return None;
        }
        let row: Value = serde_json::from_str(line).ok()?;
        let first = !named && (text(&row, "by") == agent || text(&row, "aid") == agent);
        named |= first;
        let ended = text(&row, "ev") == "Phase" && text(&row, "step") == "end";
        let called = !call.is_empty() && text(&row, "id") == call;
        (first || ended || called).then_some(row)
    });
    kept.unwrap_or_default()
}

fn text<'a>(line: &'a Value, k: &str) -> &'a str {
    line.get(k).and_then(Value::as_str).unwrap_or("")
}

// A time in the one form the comparison needs: some are written to the second, others to the millisecond, and the two
// do not compare as text.
fn stamp(t: &str) -> String {
    match t.strip_suffix('Z') {
        Some(head) if !head.contains('.') => format!("{head}.000Z"),
        _ => t.to_owned(),
    }
}

// The first `timestamp` among a transcript's first rows, which stands for the dispatch where the log holds none.
fn first_timestamp(own: &Path) -> Option<String> {
    BufReader::new(File::open(own).ok()?)
        .lines()
        .take(16)
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .map(|r| stamp(text(&r, "timestamp")))
        .find(|t| !t.is_empty())
}

// The handoff a resumed builder's refusal names: a written file its brief names, else one it wrote ending `<agent>.md`,
// else the first its brief names, else the one the cap would name.
fn handoff_of(tree: &Path, task: Option<&str>, agent: &str, brief: &str) -> PathBuf {
    let dir = common_of(tree).join(HANDOFFS);
    let briefed = named::named(brief, &dir);
    let mine = format!("{agent}.md");
    briefed
        .iter()
        .find(|p| p.is_file())
        .cloned()
        .or_else(|| {
            std::fs::read_dir(&dir).ok().and_then(|es| {
                es.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name()
                            .is_some_and(|n| n.to_string_lossy().ends_with(&mine))
                    })
                    .max()
            })
        })
        .or_else(|| briefed.first().cloned())
        .unwrap_or_else(|| dir.join(task.map_or_else(|| mine.clone(), |t| format!("{t}-{mine}"))))
}

// The git common directory of the tree `root`, where the handoffs and the reports are. A linked tree's `.git` is a file
// that points into the common directory, so the layout resolver reads it. A tree with no `.git` of its own is never
// resolved upward, which could find another repository's: it takes `event_log_hooks::common_git_dir`'s answer.
fn common_of(root: &Path) -> PathBuf {
    Some(root)
        .filter(|r| r.join(".git").exists())
        .and_then(l7r_text::layout::common_dir)
        .unwrap_or_else(|| common_git_dir(root))
}

// A name safe to join into a path: letters, digits, `-` and `_`, and not empty.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// The working tree holding `cwd`, walked up to its `.git`.
fn tree_of(cwd: &Path) -> Option<PathBuf> {
    let p = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    p.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// The tree a builder's handoff, its task's log and its permit are read in: the session's tree where it is a work tree,
// else `tree`, the one the call's cwd stands in. Without this, a builder whose shell was reset to another checkout is
// told to write its handoff under that checkout, where no successor looks, and its permit, keyed by the session's tree,
// goes unseen.
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
fn seat(clone: Option<PathBuf>, tree: &Path) -> PathBuf {
    clone.filter(|c| c.join(".git").exists()).map_or_else(
        || tree.to_path_buf(),
        |c| std::fs::canonicalize(&c).unwrap_or(c),
    )
}

// `input` with `home` as its `cwd`, so that the handoffs' and the reports' directories are found from the session's
// tree.
fn with_cwd(input: &Value, home: &Path) -> Value {
    let mut at = input.clone();
    if let Some(o) = at.as_object_mut() {
        o.insert("cwd".to_owned(), json!(home));
    }
    at
}

// Whether `file` is this agent's handoff: in `dir`, its name ending `<agent>.md`.
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
fn is_handoff(file: &str, dir: &Path, agent: &str) -> bool {
    let p = Path::new(file);
    p.file_name()
        .is_some_and(|n| n.to_string_lossy().ends_with(&format!("{agent}.md")))
        && p.parent().is_some_and(|d| real(d) == real(dir))
}

// Whether `file` is a builder's report: a `.md` file directly in `reports`, compared by its real directory.
fn is_report(file: &str, reports: &Path) -> bool {
    let p = Path::new(file);
    p.extension().is_some_and(|e| e == "md") && p.parent().is_some_and(|d| real(d) == real(reports))
}

// Whether `file` is one of `briefed`: its name one of theirs, in their directory, compared by its real path.
fn in_dir_named(file: &str, briefed: &[PathBuf]) -> bool {
    let p = Path::new(file);
    briefed.iter().any(|b| {
        p.file_name() == b.file_name()
            && p.parent()
                .zip(b.parent())
                .is_some_and(|(d, e)| real(d) == real(e))
    })
}

fn real(d: &Path) -> PathBuf {
    std::fs::canonicalize(d).unwrap_or_else(|_| d.to_path_buf())
}

// What a handoff holds, said wherever a refusal names it: the next builder reads again whatever it leaves out.
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
const HOLDS: &str = "It holds what is left, in order, with the next command; each changed file, what its change does and what is open in it;\n\
and what you read that the next step needs, as path:lines and what stands there, so that the next builder does not read it again.";

// The refusal: the context against the cap, the handoff file, the next step, the escape. A code builder's (`code`) also
// says that the claims round is not its own, since a builder that ran it could use up its context there.
fn refusal(tokens: u64, cap: u64, handoff: &Path, code: bool) -> String {
    let path = handoff.display();
    let split = if code {
        "\n     A code builder hands off at its STOP POINT and does not run the claims round: say what of it is left."
    } else {
        ""
    };
    format!(
        "\nBLOCKED: this builder's context is {tokens} tokens, past the cap of {cap}.\n\n\
Long contexts slow model calls, so the task goes on in a fresh builder:\n\n\
  1. Write the handoff file with the Write tool, the one call this guard lets through:\n\n       {path}{split}\n\n\
     {HOLDS}\n\n\
  2. Stop, and reply with that path; the main session dispatches a fresh builder from it.\n\n\
Escape: {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in a Bash command, recorded in the guard log.\n"
    )
}

// The wrap-up band's ceiling over the cap `cap`: as far above it as [`band::CEILING_TOKENS`] is above the default.
// PROCESS: BUILDER_CONTEXT_CAP.wrap_up_band
const fn ceiling_of(cap: u64) -> u64 {
    cap + (band::CEILING_TOKENS - CONTEXT_CAP_TOKENS)
}

// The wrap-up band's refusal: where the builder stands, what was refused, what it may still run, the handoff.
fn band_refusal((tokens, cap): (u64, u64), handoff: &Path, what: &str) -> String {
    let path = handoff.display();
    let ceiling = ceiling_of(cap);
    let make = band::MAKE.join(", ");
    format!(
        "\nBLOCKED: this builder's context is {tokens} tokens, past the cap of {cap}: in its wrap-up band, up to {ceiling}, it only finishes its stop point.\n\n\
Refused: {what}.\n\
Still allowed: make {make}; git status or git diff; a Read or Grep; the reads head, tail, grep, cut, cat, echo,\n\
ls, wc, sort, tr, date, and sed or awk that write no file; cd and export; an Edit of its own plan section;\n\
the one plan review `make decide` or `make plan-delta` prints (spec-fidelity, its prompt opening MODE 4: PLAN REVIEW);\n\
and the handoff's Write:\n\n       {path}\n\n\
{HOLDS}\n\n\
Code or a fix still owed goes in the handoff, for a fresh builder. Past {ceiling} only the handoff's Write is let through.\n\n\
Escape: {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in a Bash command, recorded in the guard log.\n"
    )
}

// A resume's refusal: why the builder is stale, the fresh dispatch with its handoff, the escape and the permit after
// it.
fn resume_refusal(agent: &str, stale: &Stale, cap: u64, handoff: &Path) -> String {
    let path = handoff.display();
    let (why, brief) = match stale {
        Stale::PastCap(n) => (
            format!("its context is {n} tokens, past the cap of {cap}"),
            "its handoff file as the brief",
        ),
        Stale::Landed(t) => (
            format!("its task {t} has landed or is ticked"),
            "the next task's brief (with its handoff file, if it wrote one)",
        ),
    };
    let written = if handoff.is_file() {
        String::new()
    } else {
        format!(
            "\n     The file is not written yet: to have it written, resume {agent} once with {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the\n     \
SendMessage's summary, telling it to write that file and stop (its cap lets that Write through at any size).\n"
        )
    };
    format!(
        "\nBLOCKED: resuming builder {agent}: {why}.\n\n\
Dispatch a fresh builder (the Agent tool) with {brief}:\n\n       {path}\n{written}\n\
Escape: {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the SendMessage's summary.\n\
Even resumed, a builder past the cap may run only its stop point's steps and its handoff up to {ceiling} tokens,\n\
and only its handoff past that, unless the session grants it an hour: make context-ok AID={agent} WHY=\"<reason: 2+ words, 8+ characters>\"\n",
        ceiling = ceiling_of(cap)
    )
}

mod band;
mod named;
mod own;
mod split;
mod unedited;

pub const WRAP_UP_CEILING_TOKENS: u64 = band::CEILING_TOKENS;

use split::Split;

#[cfg(test)]
mod tests;
