// A write by hand filtered to the passes it names (464 T87): `--subject <the prompt's head>` and `--agent "<id> ..."`, so a
// spec-cycle or tier-cycle agent (464 T84) writes its own passes' rows under its words and leaves the session's other owed passes
// to their own writes. Before it `make ledger-owed WRITE=` wrote every owed pass of the session under one description, and the two
// agents wrote nothing where another pass was listed.

use super::{text, Pass};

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

    // Whether this pass is one the filter names: its subject begins with the head, its agent is one of the ids - each where given.
    pub(super) fn takes(&self, p: &Pass) -> bool {
        (self.head.is_empty() || text(p, "subject").starts_with(&self.head))
            && (self.agents.is_empty() || self.agents.iter().any(|a| a == text(p, "agent")))
    }
}

// A prompt's head as the pass log records its subject, so a whole prompt and its logged cut compare equal: the log's own 100-character
// cut (`l7r_check_rounds::checks::passes::subject`) of its first non-empty line, a framed prompt read past the harness's frame (495 T51). A
// general-purpose stand-in's subject is the line after its `Read .claude/agents/<type>.md and act as that agent.` opening, logged
// under that type (485 T147), so a close-out's HEAD takes a stage run under 485 T145's fallback as it takes a typed one.
fn logged(prompt: &str) -> String {
    let task = l7r_base::harness::task_text(prompt);
    let first = task
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    l7r_check_rounds::checks::passes::subject(first)
}
