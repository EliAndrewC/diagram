// An agent's reply, awaited in the dispatcher's own turn: `karo-gate reviews wait-reply <form> <output-file> <reply-file>`, run as
// `make wait-reply FORM= OUTPUT= REPLY=`. An agent that dispatched another (`spec-cycle` its `spec-amend` and `spec-fidelity` rounds, a
// builder its plan review) waits with it.
//
// A subagent's Agent dispatch is always asynchronous: asked for the foreground or not, it returns "Async agent launched" with the
// agent's `output_file`. A dispatcher that ends its turn to wait is gone when the reply comes: the notice that the agent has finished
// wakes the coordinating session instead, and the reply is lost. So the wait is a Bash call in the dispatcher's own turn: at most
// [`WAIT`] a call, exit 3 to be run again.
//
// An agent that ends its own turn on background work first sends an interim message ("I'll wait for the background task's completion
// notification."). So an agent's last message counts as its reply only where it holds the closing line of its form, and it is saved
// whole.

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;

use karo_gate_core::Reply;
use karo_gate_reviews::reviews::{reply, tier_review};

// A call's longest wait: under the 180 s at which a subagent's foreground call is moved to the background. How far under is a guess.
// PROCESS: GUESS
pub const WAIT: Duration = Duration::from_secs(160);
// How often the transcript is read again while it waits. A guess: a reading is cheap, a file of well under a megabyte.
// PROCESS: GUESS
pub const STEP: Duration = Duration::from_secs(2);

// The forms of reply, each known by the line that closes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    // The tier review's: a line opening `VERDICT:` (`tier_review::VERDICT`).
    Verdict,
    // `spec-fidelity`'s and `spec-fidelity-verify`'s: a line that opens with `FAITHFUL`, `CHANGES REQUIRED` or `NOT-REVIEWABLE`.
    SpecFidelity,
    // `spec-amend`'s report: a line opening `COMMIT:` or `NOT SETTLED:`.
    SpecAmend,
    // A plan review's (`spec-fidelity` MODE 4, which a builder dispatches): a line that opens with `CLEAR` or `BLOCKED`, its markup and
    // lead stripped as [`Form::SpecFidelity`]'s are, or that names one of them mid-sentence: bold, as `make plan-verdict` recorded it, or
    // behind the name of what was judged (`**S1783, round 2: CLEAR.**`).
    PlanReview,
    // The forms from here to [`Form::Builder`] are for agents waited on by hand, those of a procedure's close-out and of a decision quiz:
    // `process-format`'s line opening `process-format: `, `process-drift`'s opening `process-drift: `, the claims triage's `TOUCHES `
    // line or a lone `NONE`, the round arbiter's JSON ruling (a line naming `"ruling"`), the quiz agents' report opening
    // `decision-quiz: ` and a fix round builder's headline opening `STATE:`.
    ProcessFormat,
    // See [`Form::ProcessFormat`].
    ProcessDrift,
    // See [`Form::ProcessFormat`].
    ClaimsTriage,
    // See [`Form::ProcessFormat`].
    RoundArbiter,
    // See [`Form::ProcessFormat`].
    DecisionQuiz,
    // See [`Form::ProcessFormat`].
    Builder,
    // The verdict-apply step's (`.claude/agents/verdict-apply.md`): its one reply line, opening `verdict-apply: `.
    VerdictApply,
    // A workflow's result, awaited by the headless session that launched it. Its output file is no transcript: it stands empty while the
    // workflow runs, and the harness writes the whole result into it at the end, so any text in it is the reply.
    // PROCESS: NO_POLLING.workflow_waited_in_turn
    Workflow,
}

impl Form {
    // Every form's command-line name, as the usage line gives them.
    pub const NAMES: &'static str = "verdict|spec-fidelity|spec-amend|plan-review|process-format|process-drift|claims-triage|round-arbiter|decision-quiz|builder|verdict-apply|workflow";

    // The form a command line names, None for an unknown one.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "verdict" => Some(Self::Verdict),
            "spec-fidelity" => Some(Self::SpecFidelity),
            "spec-amend" => Some(Self::SpecAmend),
            "plan-review" => Some(Self::PlanReview),
            "process-format" => Some(Self::ProcessFormat),
            "process-drift" => Some(Self::ProcessDrift),
            "claims-triage" => Some(Self::ClaimsTriage),
            "round-arbiter" => Some(Self::RoundArbiter),
            "decision-quiz" => Some(Self::DecisionQuiz),
            "builder" => Some(Self::Builder),
            "verdict-apply" => Some(Self::VerdictApply),
            "workflow" => Some(Self::Workflow),
            _ => None,
        }
    }

    // Whether one line of a message closes a reply of this form. A `spec-fidelity` verdict word counts only where it opens the line, once
    // its markup and a `Verdict:` lead are stripped, so that a sentence naming the words in passing - an interim plan's "I will return
    // FAITHFUL or CHANGES REQUIRED" - is no verdict. A plan review's may also be named in mid-sentence (`verdict_named`, `verdict_follows`).
    fn closes(self, line: &str) -> bool {
        let bare = line.trim_start();
        match self {
            Self::Verdict => bare.starts_with(tier_review::VERDICT),
            Self::SpecAmend => bare.starts_with("COMMIT:") || bare.starts_with("NOT SETTLED:"),
            Self::SpecFidelity => {
                verdict_opens(bare, &["FAITHFUL", "CHANGES REQUIRED", "NOT-REVIEWABLE"])
            }
            Self::PlanReview => {
                verdict_opens(bare, &PLAN_VERDICTS)
                    || verdict_named(bare, &PLAN_VERDICTS)
                    || verdict_follows(bare, &PLAN_VERDICTS)
            }
            Self::ProcessFormat => bare.starts_with("process-format: "),
            Self::ProcessDrift => bare.starts_with("process-drift: "),
            Self::ClaimsTriage => bare.starts_with("TOUCHES ") || bare.trim_end() == "NONE",
            Self::RoundArbiter => bare.contains("\"ruling\""),
            Self::DecisionQuiz => bare.starts_with("decision-quiz: "),
            Self::Builder => bare.starts_with("STATE:"),
            Self::VerdictApply => bare.starts_with("verdict-apply: "),
            Self::Workflow => !bare.is_empty(),
        }
    }
}

const PLAN_VERDICTS: [&str; 2] = ["CLEAR", "BLOCKED"];

// Whether `line` names exactly one of `words` as a verdict in the middle of a sentence, as reviewers often do: bold (`**CLEAR**`), or in
// the line `make plan-verdict` prints on recording it (`plan-verdict: CLEAR recorded`), which a reviewer quotes. A line naming more than
// one - "I will record **CLEAR** or **BLOCKED**" - is a plan, not a verdict.
fn verdict_named(line: &str, words: &[&str]) -> bool {
    let named = |w: &&&str| {
        line.contains(&format!("**{w}**")) || line.contains(&format!("plan-verdict: {w} recorded"))
    };
    words.iter().filter(named).count() == 1
}

// What stands directly before a verdict word that gives the verdict of the thing named ahead of it: `T50: CLEAR`, `the plan is BLOCKED`.
const LEADS: [&str; 5] = [":", " is", " are", " came back", " recorded as"];

// Whether the first sentence of `line`, its markup dropped, gives one of `words` as the verdict of what it names first: the word whole and
// directly behind one of [`LEADS`]. A line that holds more than one of `words` is a plan, not a verdict, as in [`verdict_named`]; a word
// behind anything else ("round 3's CLEAR", "still records BLOCKED") speaks of another verdict.
fn verdict_follows(line: &str, words: &[&str]) -> bool {
    let plain = line.replace(['*', '`'], "");
    let first = plain.split(". ").next().unwrap_or_default();
    let given = |w: &&&str| {
        first.match_indices(**w).any(|(at, _)| {
            let whole = !first[at + w.len()..].starts_with(|c: char| c.is_alphanumeric());
            let before = &first[..at];
            let lead = before.trim_end();
            whole && lead.len() < before.len() && LEADS.iter().any(|l| lead.ends_with(l))
        })
    };
    words.iter().filter(|w| plain.contains(**w)).count() == 1 && words.iter().any(|w| given(&w))
}

// Whether `bare` opens with one of `words` once its markup (`#`, `*`, `` ` ``, `-`, `>`) and a `Verdict:` lead are stripped.
fn verdict_opens(bare: &str, words: &[&str]) -> bool {
    let markup = |c: char| c.is_whitespace() || "#*`->".contains(c);
    let mut word = bare.trim_start_matches(markup);
    if let Some(rest) = word
        .strip_prefix("Verdict")
        .or_else(|| word.strip_prefix("VERDICT"))
    {
        word = rest.trim_start_matches(|c: char| markup(c) || c == ':');
    }
    words.iter().any(|v| word.starts_with(v))
}

// An assistant record's message id and text blocks; None for any other record.
fn texts(record: &Value) -> Option<(Option<String>, Vec<String>)> {
    if record.get("type").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    let message = record.get("message")?;
    let said = message
        .get("content")?
        .as_array()?
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|b| b.get("text").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    Some((
        message.get("id").and_then(Value::as_str).map(str::to_owned),
        said,
    ))
}

fn records(transcript: &str) -> Vec<(Option<String>, Vec<String>)> {
    transcript
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|r| texts(&r))
        .collect()
}

// The agent's final reply in its JSONL `transcript`, in `form`, or None while it has none. It is the text of the last assistant message
// that has any, and only where one of its lines closes `form`. A streamed message is several records that share its id, so their texts
// are joined by a blank line.
#[must_use]
pub fn final_reply(transcript: &str, form: Form) -> Option<String> {
    if form == Form::Workflow {
        return form
            .closes(transcript)
            .then(|| transcript.trim().to_owned());
    }
    let records = records(transcript);
    let at = records.iter().rposition(|(_, t)| !t.is_empty())?;
    let reply = match &records[at].0 {
        Some(id) => records
            .iter()
            .filter(|(i, _)| i.as_ref() == Some(id))
            .flat_map(|(_, t)| t.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("\n\n"),
        None => records[at].1.join("\n\n"),
    };
    reply
        .lines()
        .any(|l| form.closes(l))
        .then(|| reply.trim().to_owned())
}

// The last assistant text of a transcript with no reply yet, cut short, for the line that says the reply is owed.
fn last_words(transcript: &str) -> String {
    records(transcript)
        .into_iter()
        .filter_map(|(_, t)| t.last().cloned())
        .next_back()
        .unwrap_or_else(|| "none yet".to_owned())
        .chars()
        .take(160)
        .collect::<String>()
        .replace('\n', " ")
}

// How long the transcript `out` has stood unchanged, for the line that says the reply is owed. An agent that ended with no reply in its
// form (a "Prompt is too long" error, a report with no verdict) would be waited on forever; this is how its dispatcher can tell.
fn idle(out: &Path) -> String {
    std::fs::metadata(out)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .map_or_else(
            || "its transcript not yet written".to_owned(),
            |d| format!("its transcript unchanged for {} min", d.as_secs() / 60),
        )
}

// Wait up to `wait` for the agent's final reply in `form` in its transcript `out`, reading it every `step`. Once it is there, write it
// whole to `reply`, its directory made (exit 0); else say that it is owed and how to wait on (exit 3). A transcript not yet written
// reads as no reply.
//
// # Errors
//
// The reply's file that cannot be written.
pub fn await_reply(
    out: &Path,
    reply: &Path,
    form: Form,
    wait: Duration,
    step: Duration,
) -> Result<(String, i32), String> {
    await_new_reply(out, reply, form, None, wait, step)
}

// [`await_reply`] for an agent resumed by `SendMessage`. Its transcript still ends in the reply to its previous prompt until the resume's
// own prompt lands, up to about 20 s after the send, and its new reply follows. So a final reply whose text is `prior`'s, the reply saved
// for that previous prompt, is no reply yet. The text is compared, not a count of prompts, because the harness writes prompts of its own
// into a transcript (a cut-off reply's "Write the complete response again"), while a new report of `spec-amend`, the agent that is
// resumed so, names a new commit.
//
// # Errors
//
// The prior reply's file that cannot be read, or the reply's file that cannot be written.
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE.earlier_reply_skipped
pub fn await_new_reply(
    out: &Path,
    reply: &Path,
    form: Form,
    prior: Option<&Path>,
    wait: Duration,
    step: Duration,
) -> Result<(String, i32), String> {
    let stale = match prior {
        Some(p) => Some(std::fs::read_to_string(p).map_err(|e| {
            format!(
                "wait-reply: cannot read the prior reply {}: {e}\n",
                p.display()
            )
        })?),
        None => None,
    };
    let start = Instant::now();
    loop {
        let transcript = std::fs::read_to_string(out).unwrap_or_default();
        let fresh = final_reply(&transcript, form)
            .filter(|text| stale.as_deref().map(str::trim) != Some(text.as_str()));
        if let Some(text) = fresh {
            let cannot = |e: std::io::Error| {
                format!(
                    "wait-reply: cannot write the reply to {}: {e}\n",
                    reply.display()
                )
            };
            if let Some(dir) = reply.parent() {
                std::fs::create_dir_all(dir).map_err(cannot)?;
            }
            std::fs::write(reply, format!("{text}\n")).map_err(cannot)?;
            return Ok((
                format!(
                    "wait-reply: the agent's reply saved to {} ({} bytes)\n",
                    reply.display(),
                    text.len() + 1
                ),
                0,
            ));
        }
        if start.elapsed() >= wait && form == Form::Workflow {
            return Ok((
                format!(
                    "wait-reply: the workflow has not ended: {} holds no result yet - run the same command again; it waits up to {} s a call. Never end your turn on it: no notice wakes a headless session. A notice in this turn that it failed or was stopped ends the wait\n",
                    out.display(),
                    WAIT.as_secs()
                ),
                3,
            ));
        }
        if start.elapsed() >= wait {
            return Ok((
                format!(
                    "wait-reply: no final reply yet in {} ({}; its last words: \"{}\") - run the same command again; it waits up to {} s a call. never end your turn on the agent: its later notice would wake the coordinating session, not you (468 T33)\n",
                    out.display(),
                    idle(out),
                    last_words(&transcript),
                    WAIT.as_secs()
                ),
                3,
            ));
        }
        sleep(step);
    }
}

// `karo-gate reviews wait-reply <form> <output-file> <reply-file> [<prior-reply-file>]`, the last for an agent resumed by `SendMessage`:
// exit 0 saved, 3 owed (run it again), 1 a file that cannot be read or written, 2 usage.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let usage = || {
        reply(
            String::new(),
            format!(
                "usage: karo-gate reviews wait-reply {} <output-file> <reply-file> [<prior-reply-file>] (make wait-reply FORM= OUTPUT= REPLY= [PRIOR=])\n",
                Form::NAMES
            ),
            2,
        )
    };
    let (name, out, file, prior) = match args {
        [name, out, file] => (name, out, file, None),
        [name, out, file, prior] => (name, out, file, Some(Path::new(prior))),
        _ => return usage(),
    };
    let Some(form) = Form::named(name) else {
        return usage();
    };
    match await_new_reply(Path::new(out), Path::new(file), form, prior, WAIT, STEP) {
        Ok((said, code)) => reply(said, String::new(), code),
        Err(e) => reply(String::new(), e, 1),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod close_out_dry;
