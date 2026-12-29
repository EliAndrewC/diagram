// A write by hand filtered to the passes it names, by `--subject <the prompt's head>` and `--agent "<id> ..."`. A cycle agent
// (spec-cycle, tier-cycle) runs beside other work of its session, and describes what it did in its own words. With the filter it
// writes its own passes' rows under those words and leaves the session's other owed passes to their own writes.

use super::{text, Pass};

// Whether `p` is dated before the day `before` (`YYYY-MM-DD`); every pass is where `before` is "". The session's filing refuses only on
// passes old enough that whatever ran them has ended, and the write its refusal names takes the same ones, whichever session's.
pub(super) fn dated_before(p: &Pass, before: &str) -> bool {
    before.is_empty() || text(p, "date") < before
}

// What a write is filtered to; both empty, every pass.
pub(super) struct Pick {
    // the head as the log keeps a subject; a pass is the head's where its subject starts with it
    head: String,
    agents: Vec<String>,
}

impl Pick {
    pub(super) fn new(subject: &str, agents: &str) -> Self {
        Self {
            head: logged(subject),
            agents: agents.split_whitespace().map(str::to_owned).collect(),
        }
    }

    // Whether a filter was given.
    pub(super) fn on(&self) -> bool {
        !self.head.is_empty() || !self.agents.is_empty()
    }

    // Whether the filter names this pass: its subject begins with the head and its agent is one of the ids, each where given.
    pub(super) fn takes(&self, p: &Pass) -> bool {
        (self.head.is_empty() || text(p, "subject").starts_with(&self.head))
            && (self.agents.is_empty() || self.agents.iter().any(|a| a == text(p, "agent")))
    }
}

// A prompt's head as the pass log records its subject, so that a whole prompt and its logged cut compare equal. It is the log's own
// cut (`karo_check_rounds::checks::passes::subject`) of the first non-empty line, read past the harness's frame where the prompt has
// one. For a general-purpose agent told to act as a check (`Read .claude/agents/<type>.md and act as that agent.`), the log takes
// the line after that opening. This does not skip the opening, so for such an agent the head to give is that next line.
fn logged(prompt: &str) -> String {
    let task = karo_base::harness::task_text(prompt);
    let first = task
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    karo_check_rounds::checks::passes::subject(first)
}
