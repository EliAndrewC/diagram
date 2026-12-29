// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
//
// ONE SPEC-CYCLE A FEATURE: the session's `Agent` dispatch of `spec-cycle` or `spec-amend` whose prompt names a feature is refused at
// `PreToolUse` while a `spec-cycle` or `spec-amend` of the session's on that feature still runs, since two drafters would write the
// same `specs/` directory. A session can miss that one runs: an agent resumed by a `SendMessage` may end with a notice that repeats
// an earlier stop.
//
// A running agent is one whose meta file (`<session>/subagents/agent-<id>.meta.json`) carries no `"finished": true` - the harness
// writes it when the agent stops, and drops it again when a `SendMessage` resumes the agent - and whose transcript moved within
// [`WINDOW_S`] (an agent killed with its session never writes the flag). The feature is the prompt's first `FEATURE=<n>`,
// `SPECIFY_FEATURE=<n>-`, `Feature <n>` or feature directory (`specs/open/features/<n>-`), the forms tried in that order. The refusal names the
// running agent's id, description and the age of its last write.
//
// A RESUME TOO: a `SendMessage` is no `Agent` dispatch, yet it sets a drafter to work as one does. So the session's `SendMessage` to
// a drafter of its own (`to` an agent id whose meta names a `spec-cycle` or `spec-amend`, the feature its transcript's first prompt
// names) is refused while another drafter of that feature runs - the resumed one itself is not counted. The escape is the same token
// in the message.
//
// A PROGRAM'S CYCLE TOO: `make spec-cycle` leaves its ask at `<common>/karo-spec-cycle/asks/<feature>.json` until its end is said, and while
// that file stands the feature's drafter is the program's.
//
// IT PASSES: a subagent's dispatch (a spec-cycle's own spec-amend: the payload carries `agent_id`), another agent type, a prompt
// naming no feature, another feature's agent, a finished one. THE ESCAPE: `SPEC_CYCLE_OK: <why, two words or more>` in the prompt
// (`karo_base::escape`), recorded. ITS COST: only a spec-cycle or spec-amend dispatch reads anything - the subagents directory listed
// once, each transcript's mtime from its entry, and the meta and first line of the few moved within the window; a session's
// `SendMessage` reads its target's meta, and the rest only where that names a drafter.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

use fancy_regex::Regex;
use serde_json::Value;

use super::re;
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::log::fire;
use karo_os::session::Session;

// The escape token, in the dispatch's prompt or the resuming message.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
const TOKEN: &str = "SPEC_CYCLE_OK";

// The agent types that draft in a feature's `specs/` directory.
const DRAFTERS: [&str; 2] = ["spec-cycle", "spec-amend"];

// How recently a running agent's transcript must have moved to count as running.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
// A guess: past `.claude/agents/spec-cycle.md`'s 45-minute ceiling on a child's unchanged transcript, so a cycle
// waiting on its spec-fidelity still counts; an agent killed with its session stops counting an hour after its last write.
const WINDOW_S: u64 = 3_600;

// The longest first line (the prompt) read from a transcript.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
// A guess, far above a drafter's prompt: the longest measured was 9,872 bytes.
const FIRST_LINE_MAX: u64 = 262_144;

// The feature a prompt names, by its first match of each form in turn.
static FORMS: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        re(r"\bFEATURE=(\d+)"),
        re(r"\bSPECIFY_FEATURE=(\d+)-"),
        re(r"\b[Ff]eature (\d+)\b"),
        re(&[r"\b", karo_records::features::spec_dir::PATTERN, r"(\d+)-"].concat()),
    ]
});

// The feature `prompt` names, if any.
fn feature_of(prompt: &str) -> Option<String> {
    FORMS.iter().find_map(|form| {
        let caps = form.captures(prompt).ok()??;
        caps.get(1).map(|m| m.as_str().to_owned())
    })
}

// A running drafter: its agent id and type, its description and the seconds since its transcript moved.
#[derive(Debug, PartialEq, Eq)]
struct Running {
    id: String,
    kind: String,
    description: String,
    age: u64,
}

impl std::fmt::Display for Running {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            id,
            kind,
            description,
            age,
        } = self;
        write!(
            f,
            "a {kind} running (agent {id}, \"{description}\", last written {age} s ago)"
        )
    }
}

// The prompt a transcript opens with: its first record's message text.
fn prompt_of(transcript: &Path) -> Option<String> {
    let mut line = Vec::new();
    BufReader::new(File::open(transcript).ok()?.take(FIRST_LINE_MAX))
        .read_until(b'\n', &mut line)
        .ok()?;
    let first: Value = serde_json::from_slice(&line).ok()?;
    let content = &first["message"]["content"];
    content
        .as_str()
        .or_else(|| content[0]["text"].as_str())
        .map(str::to_owned)
}

// The drafters of `feature` running in the subagents directory `dir`.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
fn running(dir: &Path, feature: &str) -> Vec<Running> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let now = SystemTime::now();
    let mut out: Vec<Running> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name
                .strip_prefix("agent-")?
                .strip_suffix(".jsonl")?
                .to_owned();
            let at = e.metadata().and_then(|m| m.modified()).ok()?;
            let age = now.duration_since(at).map_or(0, |d| d.as_secs());
            (age <= WINDOW_S).then_some((id, age))
        })
        .filter_map(|(id, age)| {
            let meta: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.join(format!("agent-{id}.meta.json"))).ok()?,
            )
            .ok()?;
            let kind = meta["agentType"].as_str().unwrap_or_default();
            let named =
                || prompt_of(&dir.join(format!("agent-{id}.jsonl"))).and_then(|p| feature_of(&p));
            (DRAFTERS.contains(&kind)
                && meta["finished"] != true
                && named().as_deref() == Some(feature))
            .then(|| Running {
                kind: kind.to_owned(),
                description: meta["description"].as_str().unwrap_or_default().to_owned(),
                id,
                age,
            })
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

// The session's subagents directory beside its transcript `transcript`.
fn subagents(transcript: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/subagents",
        transcript.strip_suffix(".jsonl").unwrap_or(transcript)
    ))
}

// A session call that would set a drafter to work: its feature, what it starts (`a second spec-cycle`, or `resuming spec-cycle <id>`), the
// text its escape is read from, and the agent it resumes (none for a dispatch).
struct Start<'a> {
    feature: String,
    what: String,
    text: &'a str,
    resumed: Option<&'a str>,
}

// An agent id a path can take: letters, digits, `-` and `_` (a name, a `../` or a session address is none).
fn plain(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

// The drafter `event` starts from the subagents directory `dir`: an `Agent` dispatch of a drafter type naming a feature, or a
// `SendMessage` resuming a drafter of the session's whose meta and first prompt name its type and feature.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
fn start<'a>(event: &'a Event, dir: &Path) -> Option<Start<'a>> {
    let input = event.input.get("tool_input")?;
    match event.tool() {
        "Agent" => {
            let kind = field(input, "subagent_type");
            let text = field(input, "prompt");
            DRAFTERS.contains(&kind).then_some(())?;
            Some(Start {
                feature: feature_of(text)?,
                what: format!("a second {kind}"),
                text,
                resumed: None,
            })
        }
        "SendMessage" => {
            let to = field(input, "to");
            plain(to).then_some(())?;
            let meta: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.join(format!("agent-{to}.meta.json"))).ok()?,
            )
            .ok()?;
            let kind = meta["agentType"]
                .as_str()
                .filter(|k| DRAFTERS.contains(k))?;
            Some(Start {
                feature: feature_of(&prompt_of(&dir.join(format!("agent-{to}.jsonl")))?)?,
                what: format!("resuming {kind} {to}"),
                text: field(input, "message"),
                resumed: Some(to),
            })
        }
        _ => None,
    }
}

// The verdict on one `PreToolUse` call: a refusal where the session dispatches a second drafter on a feature, or resumes one
// beside another of its feature that runs.
pub(crate) fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let transcript = field(&event.input, "transcript_path");
    if !field(&event.input, "agent_id").is_empty() || transcript.is_empty() {
        return Vec::new();
    }
    let dir = subagents(transcript);
    let Some(Start {
        feature,
        what,
        text: prompt,
        resumed,
    }) = start(event, &dir)
    else {
        return Vec::new();
    };
    let live = running(&dir, &feature);
    let first = live.iter().find(|r| Some(r.id.as_str()) != resumed);
    let theirs = match first {
        Some(first) => first.to_string(),
        None if asked(field(&event.input, "cwd"), &feature) => {
            "a cycle by `make spec-cycle` standing".to_owned()
        }
        None => return Vec::new(),
    };
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    match escape_or_refuse(prompt, TOKEN) {
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: SPEC_CYCLE_OK
            log("escaped", &why, "spec-cycle-twice-ok");
            Vec::new()
        }
        Escape::Refused(text) => {
            log("blocked", &feature, "SPEC_CYCLE_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            log("blocked", &feature, "spec-cycle-twice");
            vec![Answer::Refuse(refusal(
                &feature,
                &what,
                resumed.is_some(),
                &theirs,
            ))]
        }
    }
}

// Whether a cycle that `make spec-cycle` asked for stands on `feature`, in the repository of `cwd`.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
fn asked(cwd: &str, feature: &str) -> bool {
    let ask = format!("karo-spec-cycle/asks/{feature}.json");
    karo_text::layout::common_dir(Path::new(cwd)).is_some_and(|common| common.join(ask).is_file())
}

// The refusal of `what` (a dispatch, or a resume where `resume`) on `feature` while `theirs` drafts.
fn refusal(feature: &str, what: &str, resume: bool, theirs: &str) -> String {
    let anyway = if resume {
        "To resume it anyway: a message line"
    } else {
        "To dispatch one anyway: a prompt line"
    };
    format!(
        "pool-idle: feature {feature} already has {theirs}; {what} would draft beside it in the same specs/ directory. Wait for its notice that it finished - one that repeats an earlier stop is not its end. {anyway} {TOKEN}=\"<why, two words and eight characters or more>\".\n"
    )
}

#[cfg(test)]
mod tests;
