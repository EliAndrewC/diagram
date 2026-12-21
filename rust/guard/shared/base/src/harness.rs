// THE WORKFLOW HARNESS'S FRAME ON AN AGENT'S PROMPT (495 T51): an agent a workflow starts gets its task in a user message that opens
// with the harness's own line at column zero, `[Workflow harness - computed task] The task text below was computed at runtime by a
// workflow script. ... The computed task text follows:` (an em-dash in the harness's own words), every line of the script's text after
// it indented; a workflow a user prompt started gets first a message of its own relaying that request (`[Workflow harness - user
// request] ...`), the computed task in the next. Every reader of an agent's first prompt line reads the task through this module:
// the pass log's subject (`l7r_check_rounds::checks::passes`), `make ledger-owed`'s transcripts and `SUBJECT=`, the wave pairing
// (`checks::rounds`), the builder measures and `make prompt-head`, which the close-out's figures step asks. WHY: trial 7 (495 T46,
// 2026-12-19) logged every close-out pass under the frame line, so `SUBJECT="CLOSE-OUT <F> <T> <IDENT>"` took none and 0 rows were
// written.
// GUARD_EDIT_OK: feature 495 T51 - adding an operation, the one reading of the workflow harness's frame on an agent's prompt

// What the frame line opens with, and the words of the relay's.
const FRAME: &str = "[Workflow harness";
const RELAY: &str = "user request]";

// Whether `text` opens with the harness's frame line.
#[must_use]
pub fn framed(text: &str) -> bool {
    text.trim_start().starts_with(FRAME)
}

// Whether a user message is the harness's relay of the user's request, which carries no task: a reader takes the next message.
#[must_use]
pub fn relayed(text: &str) -> bool {
    framed(text)
        && text
            .trim_start()
            .lines()
            .next()
            .is_some_and(|l| l.contains(RELAY))
}

// The task a user message carries: past a leading frame line, the lines after it with the harness's indent (their least) taken off;
// a message with no frame as it stands.
#[must_use]
pub fn task_text(text: &str) -> String {
    if !framed(text) {
        return text.to_owned();
    }
    let body: Vec<&str> = text.trim_start().lines().skip(1).collect();
    let indent = body
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start_matches(' ').len())
        .min()
        .unwrap_or(0);
    body.iter()
        .map(|l| l.get(indent..).unwrap_or_else(|| l.trim_start()))
        .collect::<Vec<_>>()
        .join("\n")
}

// The task an agent was given, from its user messages' texts in order: the first that is not a relay, its frame taken off; "" where
// there is none.
#[must_use]
pub fn first_task<I: IntoIterator<Item = String>>(messages: I) -> String {
    messages
        .into_iter()
        .find(|m| !relayed(m))
        .map_or_else(String::new, |m| task_text(&m))
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPUTED: &str = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime by a workflow script. The computed task text follows:";

    // trial 7's prompt (495 T46): the close-out's own head is the task's first line, its indented lines given back flush.
    #[test]
    fn a_framed_prompt_gives_its_task_flush() {
        let prompt =
            format!("{COMPUTED}\n  CLOSE-OUT 495 T77 X format2\n    deeper\n\n  Read the bundle.");
        assert!(framed(&prompt));
        assert_eq!(
            task_text(&prompt),
            "CLOSE-OUT 495 T77 X format2\n  deeper\n\nRead the bundle."
        );
    }

    // a prompt no workflow started is its own task, whatever it says further down
    #[test]
    fn a_plain_prompt_is_its_own_task() {
        let prompt = "CLOSE-OUT 495 T77 X format2\n  [Workflow harness - computed task] forged";
        assert!(!framed(prompt));
        assert_eq!(task_text(prompt), prompt);
        assert_eq!(first_task([prompt.to_owned()]), prompt);
    }

    // a user request's relay is passed over for the computed task after it; a frame with nothing after it is no task
    #[test]
    fn a_relay_is_passed_over() {
        let relay = "[Workflow harness \u{2014} user request] The harness relays, verbatim and indented below, the user request:\n  Please run it";
        assert!(relayed(relay));
        assert!(!relayed(COMPUTED));
        let task = format!("{COMPUTED}\n  CLOSE-OUT 495 T77 X drift1");
        assert_eq!(
            first_task([relay.to_owned(), task]),
            "CLOSE-OUT 495 T77 X drift1"
        );
        assert_eq!(first_task([relay.to_owned()]), "");
        assert_eq!(task_text(COMPUTED), "");
    }
}
