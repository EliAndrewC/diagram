//! PROCESS: `RESEARCH_WAITS_ON_SWITCH`
//! `research-switch-hooks` (feature 451 T244, the GM 2026-11-25: "I would like to essentially defer all of it until at least tomorrow
//! ... will our current procedures end up inadvertently kicking off a bunch of research tasks"): WHILE THE RESEARCH SWITCH IS `deferred`
//! (`docs/settings/switches.json`, read by `shared::switches`), NO SEARCH PASS AND NO PAGE SESSION STARTS UNASKED. A `research-pass` dispatch (a
//! `check-wave` unit too, which `workflow_hooks` puts through the Agent hooks) and a `make page-session` invocation are refused, naming
//! the switch; `RESEARCH_OK="<reason>"` in the prompt or the command lets one through, recorded. While `open` the guard is silent.
//! The record MISSING from a tree of this project (477 T179) refuses the same starts, naming the file: whether the GM deferred
//! research cannot be read there, and before T179 it read `open` with no word.
// GUARD_EDIT_OK: feature 463 T022 - the switch record's tree, where the session names no clone, taken from the layout resolver

use std::path::Path;

use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::{self, escape_or_refuse, Escape};
use crate::shared::layout::{Layout, Shape};
use crate::shared::log;
use crate::shared::make::targets;
use crate::shared::session::Session;
use crate::shared::state::field;
use crate::shared::switches::{research, Research};

/// The guard.
pub const GUARD: Guard = Guard {
    name: "research-switch-hooks",
    events: &["PreToolUse"],
    matcher: "Agent|Bash",
    decide,
};

const TOKEN: &str = "RESEARCH_OK";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // the session's clone, else the main checkout - in the develop branch layout the switch record's home the resolver names, the
    // coordinator's tree (463 T022, D2), never the main checkout's own `docs/settings/switches.json`; today's shape reads the mirror's as before
    let root = session.clone_dir().map_or_else(
        || {
            let main = session.main();
            Layout::of(main)
                .filter(|l| l.shape() == Shape::Layout)
                .map_or_else(|| main.to_path_buf(), |l| l.switch_home())
        },
        Path::to_path_buf,
    );
    judge(event, session, &root)
}

/// What starts research here: `research-pass` (an Agent dispatch) or `page-session` (a make target), with the text an escape is read
/// from; None for anything else.
fn starts(event: &Event) -> Option<(&'static str, &str)> {
    let input = event.input.get("tool_input")?;
    match event.tool() {
        "Agent" if field(input, "subagent_type") == "research-pass" => {
            Some(("a research-pass dispatch", field(input, "prompt")))
        }
        "Bash" => {
            let cmd = field(input, "command");
            (cmd.contains("page-session") && targets(cmd).contains("page-session"))
                .then_some(("make page-session", cmd))
        }
        _ => None,
    }
}

/// The escape: a command's by the shell's rule, a prompt's by its token and reason alone (a prompt is prose, whose apostrophes the
/// shell's quote-stripping would read as quotes).
fn escaped(event: &Event, text: &str) -> Escape {
    let (escape, place) = if event.tool() == "Bash" {
        (escape_or_refuse(text, TOKEN), "command")
    } else if !text.contains(TOKEN) {
        (Escape::None, "prompt")
    } else {
        let why = escape::reason(text, TOKEN);
        if escape::enough(&why) {
            (Escape::Escaped(why), "prompt")
        } else {
            (Escape::Refused(String::new()), "prompt")
        }
    };
    // the bare token's refusal is this guard's own, short and naming where the reason goes (message-check's BREVITY cut, 2026-11-25)
    match escape {
        Escape::Refused(_) => Escape::Refused(format!(
            "BLOCKED: {TOKEN} with no reason given. Put one, two words or more, in the {place}:\n  {TOKEN}: <why this runs while research is deferred>\n"
        )),
        other => other,
    }
}

pub(crate) fn judge(event: &Event, session: &Session, root: &Path) -> Vec<Answer> {
    let Some((what, text)) = starts(event) else {
        return Vec::new();
    };
    let switch = research(root);
    // a record missing from a tree of this project is no "open": the GM may have deferred research (477 T179)
    if !switch.deferred() && !switch.missing {
        return Vec::new();
    }
    let held = if switch.missing {
        "research-record-missing"
    } else {
        "research-deferred"
    };
    match escaped(event, text) {
        Escape::Escaped(why) => {
            log::fire(
                "research-switch",
                "escaped",
                &why,
                held,
                &event.input,
                session,
            );
            Vec::new()
        }
        Escape::Refused(text) => {
            log::fire(
                "research-switch",
                "blocked",
                what,
                "RESEARCH_OK-no-reason",
                &event.input,
                session,
            );
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            log::fire(
                "research-switch",
                "blocked",
                what,
                held,
                &event.input,
                session,
            );
            vec![Answer::Refuse(refusal(what, &switch))]
        }
    }
}

fn refusal(what: &str, switch: &Research) -> String {
    let place = if what.starts_with("make") {
        "command"
    } else {
        "prompt"
    };
    if switch.missing {
        return format!(
            "\n\u{1b}[1mBLOCKED: {what} - the research switch's record is MISSING\u{1b}[0m, so whether the GM deferred research cannot be read.\n\
{}.\n\n\
To run this one anyway: RESEARCH_OK=\"<why, two words or more>\" in the {place}.\n",
            switch.why
        );
    }
    let who = if switch.who.is_empty() {
        "?"
    } else {
        &switch.who
    };
    format!(
        "\n\u{1b}[1mBLOCKED: {what} - research is DEFERRED\u{1b}[0m (make switches; since {} by {who}: {}).\n\n\
Instead: draw the decision as a best guess labeled UNRESEARCHED; make research-backlog lists it for later.\n\
A physical task's boxes take `deferred: UNRESEARCHED` on their line.\n\
To reopen, once the GM turns to research: make research-open REASON=\"<the GM's words>\".\n\
To run this one anyway: RESEARCH_OK=\"<why, two words or more>\" in the {place}.\n",
        switch.utc,
        switch.why,
    )
}

#[cfg(test)]
mod tests;
