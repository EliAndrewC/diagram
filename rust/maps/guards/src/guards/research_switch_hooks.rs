// PROCESS: `RESEARCH_WAITS_ON_SWITCH`
// `research-switch-hooks`: WHILE THE RESEARCH SWITCH IS `deferred` (`.settings/switches.toml`, read by `karo_maps_shared::switches`), NO SEARCH
// PASS AND NO PAGE SESSION STARTS UNASKED, since the project's own procedures would otherwise start research the GM has put off. A
// `research-pass` dispatch (a `check-wave` unit too, which `workflow_hooks` puts through the Agent hooks) and a `make page-session`
// invocation that does not say `WORK=documentation` are refused, naming the switch; `RESEARCH_OK="<reason>"` in the prompt or the command lets one through, recorded. While
// `open` the guard is silent. The record MISSING from a tree of this project refuses the same starts, naming the file: whether the GM
// deferred research cannot be read there.
//
// A `research-pass` dispatch that may start is asked one thing more, whatever the switch says: which task waits on its result, or none, on
// a `Blocks:` line of its prompt, by which `make task-time` books the pass. The page sessions' runner asks the same of each brief.

use std::path::Path;

use karo_base::escape::{self, escape_or_refuse, Escape};
use karo_base::make::{invoked, targets, values};
use karo_base::state::field;
use karo_event_log::waiter::{waiter, SAY_WAITER};
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_maps_shared::switches::{research, Research};
use karo_os::log;
use karo_os::session::Session;
use karo_text::layout::{Layout, Shape};

// The guard.
pub const GUARD: Guard = Guard {
    name: "research-switch-hooks",
    events: &["PreToolUse"],
    matcher: "Agent|Bash",
    decide,
};

const TOKEN: &str = "RESEARCH_OK";
// The make target of the page sessions.
const PAGES: &str = "page-session";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // PROCESS: RESEARCH_WAITS_ON_SWITCH.coordinator_record
    // the session's clone, else the switch record's home: in the develop branch layout the coordinator's tree, which the resolver
    // names, never the main checkout's own `.settings/switches.toml`; in the clones' layout the main checkout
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

// PROCESS: RESEARCH_WAITS_ON_SWITCH.starts_refused
// What starts research here: `research-pass` (an Agent dispatch) or `page-session` (a make target), with the text an escape is read
// from; None for anything else.
fn starts(event: &Event) -> Option<(&'static str, &str)> {
    let input = event.input.get("tool_input")?;
    match event.tool() {
        "Agent" if field(input, "subagent_type") == "research-pass" => {
            Some(("a research-pass dispatch", field(input, "prompt")))
        }
        "Bash" => {
            let cmd = field(input, "command");
            let starts = cmd.contains(PAGES) && targets(cmd).contains(PAGES);
            (starts && !stops(cmd) && !documentation(cmd)).then_some(("make page-session", cmd))
        }
        _ => None,
    }
}

// Whether every `make page-session` of `cmd` ends a queue (`STOP=<tree>`), which starts nothing.
fn stops(cmd: &str) -> bool {
    let calls = invoked(cmd);
    let calls = calls.iter().filter(|c| c.contains(PAGES)).count();
    let said = values(cmd, PAGES, "STOP");
    said.len() >= calls && said.iter().all(|t| !t.is_empty())
}

// Whether every `make page-session` of `cmd` says that its work is documentation (`WORK=documentation`): on the record, its archive and
// the sources cited there, with no internet search for new ones.
fn documentation(cmd: &str) -> bool {
    let calls = invoked(cmd);
    let calls = calls.iter().filter(|c| c.contains(PAGES)).count();
    let said = values(cmd, PAGES, "WORK");
    said.len() >= calls && said.iter().all(|w| w == "documentation")
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.escape_with_reason
// The escape: a command's by the shell's rule, a prompt's by its token and reason alone (a prompt is prose, whose apostrophes the
// shell's quote-stripping would read as quotes).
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
    // the bare token's refusal is this guard's own, short and naming where the reason goes
    match escape {
        Escape::Refused(_) => Escape::Refused(format!(
            "BLOCKED: {TOKEN} with no reason given. Put one (2+ words, 8+ characters) in the {place}:\n  {TOKEN}: <why this runs while research is deferred>\n"
        )),
        other => other,
    }
}

// The refusal of a `research-pass` dispatch whose prompt does not say which task waits on its result. It has no escape: `Blocks: none` is
// always open to it.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.waiter_asked
fn unwaited(event: &Event, session: &Session, prompt: &str) -> Vec<Answer> {
    if event.tool() != "Agent" || waiter(prompt).is_some() {
        return Vec::new();
    }
    log::fire(
        "research-switch",
        "blocked",
        "a research-pass dispatch",
        "no-waiter",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "BLOCKED: a research-pass dispatch whose prompt does not say which task waits on its result. {SAY_WAITER}.\n"
    ))]
}

pub(crate) fn judge(event: &Event, session: &Session, root: &Path) -> Vec<Answer> {
    let Some((what, text)) = starts(event) else {
        return Vec::new();
    };
    let switch = research(root);
    // PROCESS: RESEARCH_WAITS_ON_SWITCH.open_is_silent
    // PROCESS: RESEARCH_WAITS_ON_SWITCH.missing_record_refused
    // a record missing from a tree of this project is no "open": the GM may have deferred research
    if !switch.deferred() && !switch.missing {
        return unwaited(event, session, text);
    }
    let held = if switch.missing {
        "research-record-missing"
    } else {
        "research-deferred"
    };
    match escaped(event, text) {
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: RESEARCH_OK
            log::fire(
                "research-switch",
                "escaped",
                &why,
                held,
                &event.input,
                session,
            );
            unwaited(event, session, text)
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

// PROCESS: RESEARCH_WAITS_ON_SWITCH.starts_refused
fn refusal(what: &str, switch: &Research) -> String {
    let pages = what.starts_with("make");
    let place = if pages { "command" } else { "prompt" };
    let documents = if pages {
        "Work on the record, its archive or the sources cited there is documentation and goes on: say so, WORK=documentation in the command.\n\
An internet search for new sources waits.\n"
    } else {
        ""
    };
    if switch.missing {
        return format!(
            "\nBLOCKED: {what} - the research switch's record is MISSING, so whether the GM deferred research cannot be read.\n\
{}.\n\n\
{documents}To run this one anyway: RESEARCH_OK=\"<why: 2+ words, 8+ characters>\" in the {place}.\n",
            switch.why
        );
    }
    let who = if switch.who.is_empty() {
        "?"
    } else {
        &switch.who
    };
    format!(
        "\nBLOCKED: {what} - research is DEFERRED (make switches; since {} by {who}: {}).\n\n\
{documents}Instead: draw the decision as a best guess labeled UNRESEARCHED; make research-backlog lists it for later.\n\
A physical task's boxes take `deferred: UNRESEARCHED` on their line.\n\
To reopen, once the GM turns to research: make research-open REASON=\"<the GM's words>\".\n\
To run this one anyway: RESEARCH_OK=\"<why: 2+ words, 8+ characters>\" in the {place}.\n",
        switch.utc,
        switch.why,
    )
}

#[cfg(test)]
mod tests;
