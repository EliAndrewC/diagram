// A write by hand filtered to the passes it names (464 T87): `--subject <the prompt's head>` and `--agent "<id> ..."`, so a
// spec-cycle or tier-cycle agent (464 T84) writes its own passes' rows under its words and leaves the session's other owed passes
// to their own writes. Before it `make ledger-owed WRITE=` wrote every owed pass of the session under one description, and the two
// agents wrote nothing where another pass was listed.

use super::{text, Pass};

// The log's 100-character cut of a prompt (`checks::passes::first_prompt`, rust/guard/shared/records/src/checks/passes.rs): its first
// non-empty line, pipes and whitespace as single spaces, trimmed. A general-purpose stand-in's subject is the line after its
// `Read .claude/agents/<type>.md and act as that agent.` opening, logged under that type (485 T147), so a close-out's HEAD takes
// a stage run under 485 T145's fallback as it takes a typed one.
const LOGGED: usize = 100;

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

// A prompt's head as the pass log records its subject, so a whole prompt and its logged cut compare equal.
fn logged(prompt: &str) -> String {
    let first = prompt
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let flat: String = first
        .chars()
        .map(|c| {
            if c == '|' || c.is_whitespace() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let squeezed = flat
        .split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    squeezed
        .chars()
        .take(LOGGED)
        .collect::<String>()
        .trim()
        .to_owned()
}
